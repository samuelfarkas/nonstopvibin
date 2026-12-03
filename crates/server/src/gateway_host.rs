//! The gateway's view of the daemon: the store's key snapshot, the scheduler's wake and the
//! agents' curated catalogs. It holds no management key.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use nsv_accounts::catalog::ProfileModels;
use nsv_accounts::cores::Cores;
use nsv_agents::{CatalogAnswer, curated, gateway_catalog};
use nsv_domain::error::AppError;
use nsv_domain::id::ProfileId;
use nsv_domain::registry::{Agent, ClaudeRoute};
use nsv_domain::secret::KeyDigest;
use nsv_domain::sync::locked;
use nsv_gateway::{Activity, Catalog, Host, ProfileAuth, Refusal};
use nsv_store::{AuthSnapshot, Store};

use crate::failure;
use crate::shared::Shared;

/// One auth snapshot as the gateway takes it, shared per request instead of copied.
struct GatewayProfiles {
    source: Arc<AuthSnapshot>,
    entries: HashMap<KeyDigest, Arc<ProfileAuth>>,
}

impl GatewayProfiles {
    /// A store that could not read the keys has no entries: every key fails closed.
    fn of(source: Arc<AuthSnapshot>) -> Self {
        let entries = source
            .entries()
            .into_iter()
            .flatten()
            .filter_map(|(digest, entry)| {
                let auth = ProfileAuth::new(
                    entry.profile.clone(),
                    entry.slug.clone(),
                    entry.client_key.clone(),
                    &entry.core_key,
                )?;
                Some((*digest, Arc::new(auth)))
            })
            .collect();
        Self { source, entries }
    }
}

pub(crate) struct GatewayHost {
    shared: Arc<Shared>,
    store: Store,
    /// The gateway's entries for the store's latest snapshot, built when it changes.
    profiles: Mutex<Option<GatewayProfiles>>,
    cores: Arc<Cores>,
    models: ProfileModels,
}

impl GatewayHost {
    pub(crate) fn new(
        shared: Arc<Shared>,
        store: &Store,
        cores: Arc<Cores>,
        models: ProfileModels,
    ) -> Self {
        Self {
            shared,
            store: store.clone(),
            profiles: Mutex::default(),
            cores,
            models,
        }
    }

    async fn curated(
        &self,
        profile: &ProfileId,
        agent: Agent,
        route: ClaudeRoute,
        others: bool,
    ) -> Result<Catalog, AppError> {
        let models = self.cores.models(profile).await?;
        let offered = curated(agent, models, others, route, |models| async move {
            Ok(self.models.of(profile, &models).await?)
        })
        .await?;
        Ok(match gateway_catalog(agent, &offered)? {
            CatalogAnswer::List(body) => Catalog::List(body.into()),
            CatalogAnswer::Entries(body) => Catalog::Entries(body.into()),
        })
    }
}

impl Host for GatewayHost {
    async fn profile(&self, digest: &KeyDigest) -> Option<Arc<ProfileAuth>> {
        // The current snapshot on every request, so a deleted or rotated key fails at once, also
        // when another process or a hand edit changed it. A closed store accepts no key.
        let snapshot = self.store.current_auth().await.ok()?;
        let mut profiles = locked(&self.profiles);
        if !profiles
            .as_ref()
            .is_some_and(|profiles| Arc::ptr_eq(&profiles.source, &snapshot))
        {
            *profiles = Some(GatewayProfiles::of(snapshot));
        }
        profiles.as_ref()?.entries.get(digest).cloned()
    }

    async fn wake(&self, profile: &ProfileId) -> Result<SocketAddr, Refusal> {
        self.cores
            .wake(profile)
            .await
            .map_err(|error| failure::refusal(error, &self.shared.errors))?;
        let port = self
            .cores
            .port(profile)
            .map_err(|error| failure::refusal(error, &self.shared.errors))?;
        Ok(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
    }

    async fn catalog(
        &self,
        profile: &ProfileId,
        agent: Agent,
        route: ClaudeRoute,
        others: bool,
    ) -> Result<Catalog, Refusal> {
        self.curated(profile, agent, route, others)
            .await
            .map_err(|error| failure::refusal(error, &self.shared.errors))
    }

    fn activity(&self, profile: &ProfileId, activity: Activity) {
        let open = match activity {
            Activity::Opened { .. } => true,
            Activity::Closed { last } => !last,
        };
        self.cores.activity(profile, open);
    }
}
