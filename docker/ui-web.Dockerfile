FROM alpine:3.25 AS builder

RUN apk add --no-cache cargo bash git rust-wasm pkgconf openssl-dev

WORKDIR /usr/src/nertsio

RUN sh -c "echo -e '[workspace]\nresolver = \"2\"\nmembers = [\"types\", \"common\", \"textures\", \"ui_metrics\", \"ui\", \"wasm_bindgen_cli\"]' > Cargo.toml"
COPY Cargo.toml ./
RUN sed -i 's/^members =.*$/members = [\"types\", \"common\", \"textures\", \"ui_metrics\", \"ui\", \"wasm_bindgen_cli\"]/' Cargo.toml

COPY Cargo.lock mkWasmUi.sh ./
COPY .cargo ./.cargo
COPY types ./types
COPY common ./common
COPY textures ./textures
COPY ui_metrics ./ui_metrics
COPY ui ./ui
COPY wasm_bindgen_cli ./wasm_bindgen_cli
COPY misc ./misc

RUN ./mkWasmUi.sh

FROM nginx:1.31-alpine
COPY --from=builder /usr/src/nertsio/target/wasm32-unknown-unknown/dist /usr/share/nginx/html
