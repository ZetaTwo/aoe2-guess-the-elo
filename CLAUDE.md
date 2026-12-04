# Notes for Claude

- What the game and CaptureAge accept in an edited rec was found by testing in the game; the
  rules are in the code's doc comments (`crates/guess-elo/src/chat.rs`, `postgame.rs`, `lib.rs`
  `ProfileIds`). Check new kinds of edits in the game (playback, the stats screen, the replay
  preview) and in CaptureAge, one change per test file (`guess-elo bisect`).
- Never commit replays: they hold real player names. Tests read `testdata/*.aoe2record`
  (gitignored) and skip when there are none, as in CI.

## Deviations from fullstack-webapp

- 2026-12-04 — No backend: the anonymizer runs in the browser as WebAssembly, so there is no
  axum, database, auth, config file or OpenAPI — the first version is a static site and replays
  stay on the user's machine — Stack, Repo layout, Config & secrets, Operational hooks
- 2026-12-04 — No router and no auth store: one page — Frontend
- 2026-12-04 — Rust crates in a root Cargo workspace (`crates/`) beside `frontend/`, not
  `backend/` — Repo layout
- 2026-12-04 — Styling follows the replay packer: its tokens as the `packer` theme and CSS
  modules in components, no utility classes in `style.css` — Frontend (Theming)
