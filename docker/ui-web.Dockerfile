FROM alpine:3.25 AS builder

RUN apk add --no-cache cargo bash git rust-wasm pkgconf openssl-dev

WORKDIR /usr/src/nertsio

COPY Cargo.lock ./
COPY .cargo ./.cargo

COPY Cargo.toml ./

COPY common/Cargo.toml common/
COPY types/Cargo.toml types/
COPY ui/Cargo.toml ui/
COPY textures/Cargo.toml textures/
COPY gameserver/Cargo.toml gameserver/
COPY coordinator/Cargo.toml coordinator/
COPY ui_metrics/Cargo.toml ui_metrics/
COPY overseer/Cargo.toml overseer/

RUN bash -c "for i in common types textures ui_metrics; do mkdir -p \$i/src; touch \$i/src/lib.rs; done"
RUN bash -c "for i in ui gameserver coordinator overseer; do mkdir -p \$i/src; touch \$i/src/main.rs; done"

COPY wasm_bindgen_cli ./wasm_bindgen_cli
RUN cargo build --locked --release -p wasm_bindgen_cli

COPY mkWasmUi.sh ./
COPY types ./types
COPY common ./common
COPY textures ./textures
COPY ui_metrics ./ui_metrics
COPY ui ./ui
COPY misc ./misc

RUN bash -c "for i in common types textures ui_metrics; do mkdir -p \$i/src; touch \$i/src/lib.rs; done"
RUN bash -c "for i in ui gameserver coordinator overseer; do mkdir -p \$i/src; touch \$i/src/main.rs; done"

RUN ./mkWasmUi.sh --locked

FROM nginx:1.31-alpine
COPY --from=builder /usr/src/nertsio/target/wasm32-unknown-unknown/dist /usr/share/nginx/html
COPY misc/nginx.conf /etc/nginx/
