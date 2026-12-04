# syntax=docker/dockerfile:1
# Built from the repository root (the site needs the Rust crates):
#   docker build -f frontend/Dockerfile .

# The anonymizer as WebAssembly. The path remapping matches build-wasm.mjs: no build machine
# paths in the bundle.
FROM docker.io/library/rust:1 AS wasm
RUN rustup target add wasm32-unknown-unknown \
 && cargo install wasm-pack --version 0.15.1 --locked
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
SHELL ["/bin/bash", "-c"]
RUN sysroot="$(rustc --print sysroot)" \
 && CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${sysroot}=/rust"$'\x1f'"--remap-path-prefix=${CARGO_HOME}=/cargo" \
    wasm-pack build crates/guess-elo-wasm --target bundler --release --out-dir pkg

FROM docker.io/library/node:26-alpine AS site
# Node 25+ no longer bundles corepack.
RUN npm install -g corepack && corepack enable
WORKDIR /src/frontend
COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY frontend .
COPY --from=wasm /src/crates/guess-elo-wasm/pkg /src/crates/guess-elo-wasm/pkg
RUN pnpm run build:site

FROM docker.io/library/caddy:2-alpine
COPY frontend/Caddyfile /etc/caddy/Caddyfile
COPY --from=site /src/frontend/dist /srv
EXPOSE 80
