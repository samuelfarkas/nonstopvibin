<div align="center">

<img src="docs/media/banner.png" width="880" alt="NonstopVibin">

**Use the AI subscriptions you already pay for with Claude Code, Codex and pi.**

A local proxy for macOS and Linux. It pools your Claude, ChatGPT/Codex and OpenCode Go
accounts into separate profiles, shows how much of every limit is left, and logs each
request your agents make. Powered by [CLIProxyAPI](https://github.com/router-for-me/CLIProxyAPI).

[![Latest release](https://img.shields.io/github/v/release/samuelfarkas/nonstopvibin?style=flat-square&color=e8a33d)](https://github.com/samuelfarkas/nonstopvibin/releases/latest)
[![Desktop build](https://img.shields.io/github/actions/workflow/status/samuelfarkas/nonstopvibin/build.yml?branch=main&style=flat-square&label=build)](https://github.com/samuelfarkas/nonstopvibin/actions/workflows/build.yml)
[![Security checks](https://img.shields.io/github/actions/workflow/status/samuelfarkas/nonstopvibin/security.yml?branch=main&style=flat-square&label=security)](https://github.com/samuelfarkas/nonstopvibin/actions/workflows/security.yml)
[![MIT license](https://img.shields.io/github/license/samuelfarkas/nonstopvibin?style=flat-square&color=blue)](LICENSE)
![macOS and Linux](https://img.shields.io/badge/platform-macOS%20%7C%20Linux-555?style=flat-square)

**[Download](https://github.com/samuelfarkas/nonstopvibin/releases/latest)** ·
[Quick start](#quick-start) ·
[Providers](docs/providers.md) ·
[Linux server](docs/server.md) ·
[Changelog](CHANGELOG.md)

<a href="docs/media/nonstopvibin.mp4"><img src="docs/media/nonstopvibin-preview.webp" width="880" alt="NonstopVibin tour: profiles with remaining limits, the activity log and connecting an agent"></a>

<sub><a href="docs/media/nonstopvibin.mp4">Watch the 20-second video with sound</a> · Sample accounts and simulated quotas (<a href="docs/media/production.md">media notes</a>)</sub>

</div>

## What it does

<img src="docs/media/quota-popup.png" align="right" width="250" alt="The menu-bar popup: what is left on average per provider in each profile">

- **Separate account pools.** Work, personal and side-project profiles each get their
  own endpoint and key. An agent connected to a profile uses only that profile's
  accounts. When none of them can serve a request, the request fails instead of
  spilling into another pool.
- **Remaining limits at a glance.** 5-hour, weekly and per-model limits with reset
  times, per account and per provider, in the app and in a menu-bar popup.
- **Routing you choose.** **Fill first** sends each request to the highest-priority
  account with headroom left. **Round robin** spreads requests and skips accounts
  that are out of the limit the request needs. New profiles start on fill first with
  session affinity on.
- **One-click agent setup.** **Connect agents** writes Claude Code's, Codex's or pi's
  own configuration. Agents get their key from a local credential helper, so no key
  is written into their config files.
- **Activity and API value.** Requests with tokens, latency, errors and what the same
  traffic would cost at API prices. Filter it, or export it as CSV. Charts, tables and
  exports show the latest 500 requests of the period; totals cover all of it. Prompts
  and responses are never stored.
- **Resets without the browser.** Review and redeem banked Codex resets and Claude
  limit resets, each after you confirm it.
- **Light enough to forget.** One Rust daemon, plus a proxy core for each running
  profile. On Linux it starts in about 3 ms, idles at about 10 MiB and does not wake
  up while idle. [The numbers](#resource-use).

<table>
  <tr>
    <td colspan="2"><img src="docs/media/subscriptions.png" alt="The Work profile: remaining Claude, Codex and OpenCode Go limits with reset times and banked resets"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/activity.png" alt="Seven days of activity: requests, tokens, failures and estimated API value"></td>
    <td width="50%"><img src="docs/media/connect.png" alt="Codex connected to the Work profile, with its launch command"></td>
  </tr>
</table>

## Install

Download the latest build from [GitHub Releases](https://github.com/samuelfarkas/nonstopvibin/releases/latest).

| Platform                   | Package                                        | Updates                                                                   |
| -------------------------- | ---------------------------------------------- | ------------------------------------------------------------------------- |
| macOS, Apple Silicon       | `NonstopVibin-<version>-mac-arm64.dmg`         | In the app: **Restart to update** when one is downloaded                  |
| Linux, x86_64              | `.AppImage` or `.deb`                          | The AppImage updates itself; install a newer `.deb` by hand               |
| Linux server, x64 or arm64 | `nonstopvibin-server-<version>-linux-*.tar.gz` | Install the newer archive; see [the server guide](docs/server.md#upgrade) |

> [!NOTE]
> Apple has not notarized the macOS app, so macOS blocks its first launch. Drag
> NonstopVibin from the DMG to Applications, open it once, then click **Open Anyway**
> in **System Settings → Privacy & Security**.

The updater checks each download against the release's checksums before it swaps
anything in. See [releases and app updates](docs/releases.md).

## Quick start

Install your coding agent first, then:

1. **Create a profile** and choose **Add subscription**.
2. **Sign in** to Claude or ChatGPT/Codex, enter an OpenCode Go or API key, or import
   an existing CLIProxyAPI account file.
3. **Start the profile** and open **Connect agents**.
4. **Pick Claude Code, Codex or pi** and run the command it shows. Claude Code is
   connected one project folder at a time.

Keep NonstopVibin and the profile running while you work. Closing the window leaves
the proxy in the menu bar, and **Quit** stops it. **Start at login** is in Settings.
Switching profiles in the app changes what you see, not which profile a running
agent uses. [Agent setup](docs/agent-setup.md) covers client versions, model
selection, reconnecting and disconnecting.

## Supported agents and providers

| Agent       | How it connects                                                 |
| ----------- | --------------------------------------------------------------- |
| Claude Code | Project settings and a generated `claude --settings …` command  |
| Codex       | A `nonstopvibin-<profile>` Codex profile, used from any project |
| pi          | A provider extension; choose the profile once with `/nv`        |

| Provider                             | Connect with                               | Limits shown in the app                             |
| ------------------------------------ | ------------------------------------------ | --------------------------------------------------- |
| Claude                               | Sign-in, personal or organization seats    | 5-hour, weekly and per-model weekly; resets         |
| ChatGPT / Codex                      | Sign-in, Plus, Pro, Business or Enterprise | The plan's usage windows; banked resets             |
| OpenCode Go                          | Subscription key                           | Rolling, weekly and monthly                         |
| Anthropic, OpenAI or compatible      | API key, base URL and protocol             | None; API keys have no subscription quota           |
| Gemini, Kimi Code, Antigravity, Grok | Import an existing CLIProxyAPI auth file   | Kimi, Antigravity and Grok windows; none for Gemini |

Cross-provider models are opt-in for Claude Code and Codex, and rely on CLIProxyAPI's
experimental protocol translation. [Provider support](docs/providers.md) lists what
each provider has been tested against.

## How it works

```mermaid
flowchart LR
  subgraph agents["Coding agents"]
    CC["Claude Code"]
    CX["Codex"]
    PI["pi"]
  end
  subgraph daemon["nonstopvibin daemon"]
    GW["Agent gateway on 127.0.0.1<br/>an endpoint and key per profile"]
    MG["Management API<br/>and the interface"]
  end
  subgraph cores["CLIProxyAPI cores"]
    WK["Work profile"]
    PE["Personal profile"]
  end
  UP["Claude · ChatGPT<br/>OpenCode Go · APIs"]
  WIN["nonstopvibin-window<br/>only while a window is open"]
  CC & CX & PI --> GW
  GW --> WK & PE
  WK & PE --> UP
  WIN --> MG
```

- **`nonstopvibin`** is a single Rust daemon. It serves the agent gateway, the
  management API and the React interface, records usage in SQLite and, on the desktop,
  runs the tray.
- **`nonstopvibin-window`** is the only process that links WebKit. It shows the window
  and the quota popup, and exits when the last one closes, so no web engine runs while
  the app sits in the menu bar.
- **CLIProxyAPI** does the upstream work. Each running profile gets its own core with
  only that profile's accounts. The core is pinned by version and checksum, and newer
  reviewed cores can be installed from **Settings → Proxy core**.

[The decision record](docs/decisions/rust-port.md) explains this design and what
each crate owns.

## Resource use

NonstopVibin 0.3 replaced the Electron app and the Bun server with the Rust daemon.
On the same synthetic workload with three profiles, on Linux x64:

| Linux x64, NonstopVibin process       | Electron app, no window | Rust daemon  |
| ------------------------------------- | ----------------------- | ------------ |
| Start-up to first accepted connection | 164–995 ms              | 2.8–3.0 ms   |
| Memory while idle (PSS)               | 179–185 MiB             | 9.4–11.4 MiB |
| Wakeups per second while idle         | 2.0–2.6                 | 0            |
| Desktop app on disk, unpacked         | 362 MB                  | about 91 MB  |

The figures cover the NonstopVibin process, not the CLIProxyAPI cores, except the disk
sizes, which both include the same bundled core. Opening the window starts the window process, which exits soon after the
last close. [The measurements](docs/decisions/rust-port-evidence.md) give the method,
CPU per request, the desktop-mode runs and what is not measured yet on macOS.

## Show limits in T3 Code

> [!NOTE]
> New on `main` since 0.3.1: it ships in the next release. Until then, build from source
> to use it.

T3 Code can show a profile's subscription limits in its usage panel. Each profile
serves a CLIProxyAPI-compatible usage hub for this.

1. Start the profile and open **Connect agents → Show limits in T3 Code**.
2. Copy the hub URL, `http://127.0.0.1:<port>/p/<slug>`, and the hub key.
3. In T3 Code, open **Settings → Usage → Add a CLIProxyAPI hub** and paste them.

The hub key reads the Codex and Claude limits of this profile's subscriptions and
redeems their banked Codex resets, so redeeming one in T3 Code spends it. The key cannot reach the agent API
or other management endpoints, and **Replace key** locks out the old one.

- The hub answers on the loopback address only, never on `--allow-host` names.
- It reads limits only while the profile runs. A stopped profile answers HTTP 409, and
  T3 Code shows its last reading.
- T3 Code pools every hub you add into each thread whose agent base URL has the hub's
  origin, `http://127.0.0.1:<port>`. Add only the hub of the profile your T3 Code
  agents use.

## Run on a Linux server

The headless build runs on glibc-based Linux, x64 or arm64, with no desktop. Use it
next to trusted coding agents, or under a dedicated user behind a separate private
gate. From a checkout of this repository, after `bun run setup`, install it and open
its interface through SSH:

```sh
bun run server:deploy myserver   # build, copy, and install a systemd user service
bun run server:open myserver     # open an SSH tunnel and the interface
```

The deploy builds the server archive on your laptop, which needs the Rust musl target
and a C compiler for it; you can also install a release archive by hand.
[Run on a Linux server](docs/server.md) covers both ways, provider sign-in,
Tailscale, upgrades and the [protected-upstream contract](docs/server.md#protected-upstream).

## Build from source

You need Git, [Bun 1.4.2](https://bun.com/docs/installation) and [rustup](https://rustup.rs);
`rust-toolchain.toml` pins Rust. On macOS, install the Xcode Command Line Tools. On
Linux, install the WebKitGTK 4.1 and GTK 3 development files, such as
`libwebkit2gtk-4.1-dev` and `libgtk-3-dev` on Debian and Ubuntu.

```sh
bun run setup    # locked dependencies and the checksum-verified CLIProxyAPI core
bun run build    # the React interface and the release Rust binaries
bun run start    # the desktop app, from this checkout
```

`bun run dist:mac` builds the DMG and ZIP on macOS, and `bun run dist:linux` builds
the AppImage and deb on Linux (it also needs `musl-tools` and the
`x86_64-unknown-linux-musl` Rust target). For day-to-day work, `bun run dev` runs the daemon with Vite. It uses the desktop
app's `~/.nonstopvibin` and refuses to start while the app runs, so quit the app or set
a separate data folder. See [Development](docs/development.md) and
[Contributing](CONTRIBUTING.md).

## Data, privacy and security

- **Your data stays on your machine.** It lives in `~/.nonstopvibin` (**Settings →
  Open data folder**), and the proxy listens on `127.0.0.1` only. Besides the providers,
  the app contacts models.dev for model prices, frankfurter.dev for an exchange rate
  and GitHub for updates.
- **Metadata, not content.** Activity records models, token counts, latency and status
  codes, never prompts, responses or keys. History is kept until you choose a 30, 90 or 365-day retention. A crash can lose usage
  records, and estimated API values are not subscription charges.
- **Keys stay scoped.** A profile key cannot reach management endpoints. API keys in
  SQLite are encrypted with an owner-only `vault.key`. CLIProxyAPI needs its own
  credential files in plaintext, also owner-only.
- **Profiles are not OS users.** Software running as your OS user can read these
  credentials. The same subscription added to two profiles still shares one quota.

[Storage and profile boundaries](docs/architecture.md) has the details and how to
reset. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Project status

NonstopVibin is in the 0.x series, and only the latest release gets fixes. CI runs the
gateway through the real proxy core against local fixtures and tests the agent
connection files and credential helpers; the agent clients themselves were checked by
hand. Live subscription inference, quota checks and reset redemption have not been
tested against real accounts yet, apart from listing Claude resets on two seats
([provider support](docs/providers.md)). Installation and tray behaviour in an
interactive Linux desktop session also still need verification. Using a subscription through a proxy is subject to its provider's terms;
the [Claude notes](docs/providers.md#claude-usage-resets) describe the account risk.

## Documentation

| Guide                                                    | What it covers                                               |
| -------------------------------------------------------- | ------------------------------------------------------------ |
| [Agent setup](docs/agent-setup.md)                       | Connecting Claude Code, Codex and pi; models; disconnecting  |
| [Provider support](docs/providers.md)                    | What each provider supports, resets and what has been tested |
| [Run on a Linux server](docs/server.md)                  | The headless build, SSH and Tailscale access, upgrades       |
| [Storage and profile boundaries](docs/architecture.md)   | Data folder, credentials, cores, accounting                  |
| [Releases and app updates](docs/releases.md)             | Update checks, core updates, publishing a release            |
| [Development](docs/development.md)                       | Running from source, checks, the proxy core                  |
| [Rust port decision record](docs/decisions/rust-port.md) | Why one daemon and a separate window process                 |

## Acknowledgements

NonstopVibin runs [CLIProxyAPI](https://github.com/router-for-me/CLIProxyAPI) for
every upstream request, and reads model prices and limits from
[models.dev](https://models.dev).

## License

[MIT](LICENSE), with [third-party notices](licenses/NOTICE.md) for bundled
components. Provider names and logos belong to their owners. NonstopVibin is not
affiliated with Anthropic, OpenAI, OpenCode or any other provider.
