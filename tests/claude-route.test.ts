import { test } from "node:test";
import assert from "node:assert/strict";
import { byRoute, modelsFor } from "../src/shared/providers.ts";

// Opus both ways, Haiku only through Claude Agent, Sonnet only through a sign-in, and an
// Anthropic API key's prefixed Opus: the same profile as by_route's Rust test.
const profile = [
  "agent/claude-opus-5-5",
  "claude-opus-5-5",
  "agent/claude-haiku-5-5",
  "claude-sonnet-5-5",
  "anthropic/claude-opus-5-5",
].map((id) => ({ id, owned_by: "anthropic" }));
const ids = (models: { id: string }[]) => models.map(({ id }) => id);

test("each Claude model goes one way and falls back to the other", () => {
  assert.deepEqual(ids(byRoute(profile, "agent")), [
    "agent/claude-opus-5-5",
    "agent/claude-haiku-5-5",
    "claude-sonnet-5-5",
    "anthropic/claude-opus-5-5",
  ]);
  assert.deepEqual(ids(byRoute(profile, "proxy")), [
    "claude-opus-5-5",
    "agent/claude-haiku-5-5",
    "claude-sonnet-5-5",
    "anthropic/claude-opus-5-5",
  ]);
});

test("Claude Code's own models follow its route too", () => {
  const withGpt = [...profile, { id: "gpt-5", owned_by: "openai" }];
  assert.deepEqual(ids(modelsFor("claude", withGpt, false, "proxy")), [
    "claude-opus-5-5",
    "agent/claude-haiku-5-5",
    "claude-sonnet-5-5",
    "anthropic/claude-opus-5-5",
  ]);
});
