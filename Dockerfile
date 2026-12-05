# syntax=docker/dockerfile:1
FROM rust:1.95-slim-bookworm AS native-build
ARG CARGO_BUILD_JOBS=2
WORKDIR /work
COPY Cargo.toml Cargo.lock README.md LICENSE ./
COPY rust ./rust
COPY examples ./examples
COPY experiments/*.rs ./experiments/
COPY data ./data
COPY networks ./networks
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/work/target \
    cargo build --locked --release --bin meta-ontology && \
    cp target/release/meta-ontology /usr/local/bin/meta-ontology

FROM debian:bookworm-slim AS rust
LABEL org.opencontainers.image.source="https://github.com/link-foundation/meta-ontology"
COPY --from=native-build /usr/local/bin/meta-ontology /usr/local/bin/meta-ontology
ENV META_ONTOLOGY_BIND=0.0.0.0:3000
EXPOSE 3000
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/meta-ontology"]
CMD ["serve"]

FROM native-build AS wasm-build
RUN rustup target add wasm32-unknown-unknown
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/work/target \
    cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm && \
    cp target/wasm32-unknown-unknown/release/meta_ontology_kernel_wasm.wasm /kernel.wasm

FROM node:24-bookworm-slim AS node-bundle
COPY LICENSE /work/LICENSE
WORKDIR /work
COPY --from=wasm-build /kernel.wasm ./target/wasm32-unknown-unknown/release/meta_ontology_kernel_wasm.wasm
COPY --from=native-build /usr/local/bin/meta-ontology /usr/local/bin/meta-ontology
COPY data ./data
COPY networks ./networks
COPY js ./js
RUN npm ci --prefix js --omit=dev --ignore-scripts
RUN META_ONTOLOGY_BIN=/usr/local/bin/meta-ontology node js/scripts/bundle.mjs

FROM node:24-bookworm-slim AS js
LABEL org.opencontainers.image.source="https://github.com/link-foundation/meta-ontology"
WORKDIR /opt/meta-ontology
COPY --from=node-bundle /work/js/node_modules ./node_modules
COPY --from=node-bundle /work/js/src ./src
COPY --from=node-bundle /work/js/networks ./networks
COPY --from=node-bundle /work/js/package.json /work/js/kernel.wasm /work/js/catalog.json /work/js/schema.json /work/js/networks.json ./
ENV META_ONTOLOGY_BIND=0.0.0.0:3000
EXPOSE 3000
USER node
ENTRYPOINT ["node", "/opt/meta-ontology/src/cli.mjs"]
CMD ["serve"]

# Preserve the original service targets and their service-only arguments.
FROM rust AS rust-service
ENTRYPOINT ["/usr/local/bin/meta-ontology", "serve"]
CMD []

FROM js AS js-service
ENV NODE_ENV=production META_ONTOLOGY_BIND="" META_ONTOLOGY_HOST=0.0.0.0
ENTRYPOINT ["node", "/opt/meta-ontology/src/cli.mjs", "serve"]
CMD []
