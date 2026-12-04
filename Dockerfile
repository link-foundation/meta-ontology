FROM rust:1.99-bookworm AS native
WORKDIR /workspace
COPY . .
RUN cargo build --locked --release --bin meta-ontology

FROM native AS wasm
RUN rustup target add wasm32-unknown-unknown \
 && cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm \
 && target/release/meta-ontology --data data export-json > /catalog.json

FROM debian:bookworm-slim AS rust-service
COPY --from=native /workspace/target/release/meta-ontology /usr/local/bin/meta-ontology
COPY data /usr/share/meta-ontology/data
USER 65532:65532
EXPOSE 3000
ENTRYPOINT ["meta-ontology", "--data", "/usr/share/meta-ontology/data", "serve"]
CMD ["--bind", "0.0.0.0:3000"]

FROM node:24-bookworm-slim AS js-service
WORKDIR /srv/meta-ontology
COPY js/package.json js/package-lock.json ./
RUN npm ci --omit=dev --ignore-scripts
COPY js/kernel.mjs ./
COPY js/src ./src
COPY --from=wasm /catalog.json ./catalog.json
COPY --from=wasm /workspace/target/wasm32-unknown-unknown/release/meta_ontology_kernel_wasm.wasm ./kernel.wasm
ENV NODE_ENV=production META_ONTOLOGY_HOST=0.0.0.0
USER node
EXPOSE 3000
ENTRYPOINT ["node", "src/cli.mjs", "serve"]
