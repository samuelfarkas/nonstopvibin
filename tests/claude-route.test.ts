import { test } from "node:test";
import assert from "node:assert/strict";
import { byRoute, modelsFor, servedBothWays } from "../src/shared/providers.ts";

// Claude Agent serves Opus and Haiku, the sign-in Opus and Sonnet; an Anthropic API key
// has its own prefix, and Codex its model: the same profile as by_route's Rust test.
const profile = [
  ["agent/claude-opus-5-5", "anthropic"],
  ["agent/claude-haiku-5-5", "anthropic"],
  ["claude-opus-5-5", "anthropic"],
  ["claude-sonnet-5-5", "anthropic"],
  ["anthropic/claude-opus-5-5", "anthropic"],
  ["gpt-5", "openai"],
].map(([id, owned_by]) => ({ id: id!, owned_by }));
const ids = (models: { id: string }[]) => models.map(({ id }) => id);

test("a route takes every Claude model from its source while it has any", () => {
  assert.deepEqual(ids(byRoute(profile, "agent")), [
    "agent/claude-opus-5-5",
    "agent/claude-haiku-5-5",
    "anthropic/claude-opus-5-5",
    "gpt-5",
  ]);
  assert.deepEqual(ids(byRoute(profile, "proxy")), [
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "anthropic/claude-opus-5-5",
    "gpt-5",
  ]);
  assert.equal(servedBothWays(profile), true);
  // With one source, every agent gets it and there is nothing to choose.
  const agentOnly = profile.filter(({ id }) => !id.startsWith("claude-"));
  assert.deepEqual(byRoute(agentOnly, "proxy"), agentOnly);
  assert.equal(servedBothWays(agentOnly), false);
});

test("Claude Code's own models follow its route too", () => {
  assert.deepEqual(ids(modelsFor("claude", profile, false, "proxy")), [
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "anthropic/claude-opus-5-5",
  ]);
});
