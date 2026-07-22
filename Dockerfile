# Multi-stage local-only Living World image (public alpha).
# Do NOT publish the TCP port beyond 127.0.0.1.

FROM rust:1.85.1-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY apps ./apps
RUN cargo build -p living-world --release --locked \
    && cargo build -p nexus-cli --release --locked

FROM debian:bookworm-slim AS runtime
RUN useradd --create-home --uid 10001 --shell /usr/sbin/nologin nexus \
    && apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /home/nexus
COPY --from=builder /src/target/release/living-world /usr/local/bin/living-world
COPY --from=builder /src/target/release/nexus /usr/local/bin/nexus
RUN mkdir -p /var/lib/nexus && chown -R nexus:nexus /var/lib/nexus
USER nexus
ENV NEXUS_BIND=0.0.0.0:7420 \
    NEXUS_ALLOW_INSECURE_REMOTE=1 \
    NEXUS_DATA_DIR=/var/lib/nexus \
    NEXUS_TICK_MS=1000 \
    RUST_LOG=info
EXPOSE 7420
VOLUME ["/var/lib/nexus"]
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 \
  CMD-SHELL "bash -c 'exec 3<>/dev/tcp/127.0.0.1/7420'"
ENTRYPOINT ["/usr/local/bin/living-world"]
