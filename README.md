# AoE2 Guess the Elo

[![CI](https://github.com/ZetaTwo/aoe2-guess-the-elo/actions/workflows/ci.yml/badge.svg)](https://github.com/ZetaTwo/aoe2-guess-the-elo/actions/workflows/ci.yml)

Anonymizes Age of Empires II: Definitive Edition replays for a game of "Guess the Elo": player
names, profile ids, lobby details, the chat and the post-game ratings are removed, and the real
ratings go to a separate answers file. The site, <https://aoe2gte.zeta-two.com>, does this in
the browser: replays are never uploaded.

Parsing and writing use [aoe2rec](https://github.com/ZetaTwo/aoe2rec).

## Layout

- `crates/guess-elo`: the library (`anonymize`, `find_leaks`, the answers table and Markdown).
- `crates/guess-elo-cli`: the `guess-elo` command line tool.
- `crates/guess-elo-wasm`: the library for the browser (wasm-bindgen).
- `frontend/`: the site (Vue 3, TypeScript, Pinia, Vite).
- `tools/hero-names`: lists the game's heroes for `crates/guess-elo/src/heroes.txt`, which is
  compiled into the library. Not in the workspace (see [Hero names](#hero-names)).
- `testdata/`: replays for the tests, not committed (see `testdata/README.md`).

## Prerequisites

Rust with the `wasm32-unknown-unknown` target, [wasm-pack](https://github.com/drager/wasm-pack),
Node.js and pnpm. Browser tests use the system's Chrome.

## Site

```sh
cd frontend
pnpm install
pnpm dev          # builds the WebAssembly, then serves on http://localhost:5173
pnpm build        # frontend/dist, a static site
pnpm test         # Vitest
pnpm test:e2e     # Playwright against the production build (run pnpm build first)
```

The image (`frontend/Dockerfile`) serves `dist` with Caddy on port 80: run `pnpm build` before
building it.

## Command line

```sh
cargo run --release -p guess-elo-cli -- anonymize game.aoe2record -o anonymized.aoe2record
cargo run --release -p guess-elo-cli -- check game.aoe2record anonymized.aoe2record
cargo run --release -p guess-elo-cli -- bisect game.aoe2record out/   # one file per edit
```

`anonymize --help` lists the options (keep the chat, the intro, names, profile ids, colours,
played-at time).

## Hero names

`crates/guess-elo/src/heroes.txt` is generated from the game's data and committed. To update it
after a game update:

```sh
cd tools/hero-names
cargo run --release -- "/path/to/steamapps/common/AoE2DE" > ../../crates/guess-elo/src/heroes.txt
```

Units with the hero flag that are not named characters are left out by the `SKIPPED` list in its
`src/main.rs`; check the new names in the diff.

## Tests

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Deploying

Every push to `main` is tested and pushed as `ghcr.io/zetatwo/aoe2gte-frontend:<sha>`. Pushing
a `vX.Y.Z` tag promotes that image and deploys it to production through
[ZetaTwo/infrastructure](https://github.com/ZetaTwo/infrastructure).
