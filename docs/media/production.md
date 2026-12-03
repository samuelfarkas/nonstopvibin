# README media notes

The README screenshots and video show the real React interface, built from source
`49625f3` (0.3.1 and the T3 Code usage hub) with `bun run build:client`. A small local
stand-in for the management API served that build with invented data, because the Rust
daemon has no sample-data mode. No real credentials, provider accounts or requests
were used. Every account, email address and organization name is fictional.

- `subscriptions.png`: the Work profile's remaining limits, reset times and banked
  resets for Claude, Codex and OpenCode Go.
- `activity.png`: seven days of simulated requests, tokens, failures and estimated
  API value.
- `connect.png`: Codex shown as connected to the Work profile, with its launch command.
  No agent configuration was written and Codex was not launched.
- `quota-popup.png`: the menu-bar quota popup (`?view=tray`) at its real width.
- `banner.png`: the README header, the app's icon and wordmark styles rendered in
  Chromium.
- `nonstopvibin.mp4` and `nonstopvibin-preview.webp`: the 20-second launch video
  and the looping README preview cut from its first 8 seconds. The video was
  built with the `/brag-slim` skill from the same interface and data. Its music and
  sound effects were synthesised for it.

Captured December 3, 2026 in Chromium at a 1440 × 810 viewport with 2× scale
(2880 × 1620); the popup at 386 × 640 with 2× scale. These are browser captures, not
captures of the app window or tray. Live inference, quota retrieval, reset redemption
and menu-bar behaviour are outside their scope.

To refresh them, build the interface, serve `dist/client` with fixed answers for the
routes it reads (`GET /api/state`, `/api/profiles/:id/usage`, `/models`, `/key`,
`/usage-hub` and `/agent-setup`, typed by `src/shared/api.ts`), open it with any
`#session=` fragment, and capture each view at the sizes above.
