FROM rust:1-slim AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock* build.rs VERSION ./
COPY src ./src
COPY tests ./tests
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/homeos /usr/local/bin/homeos
COPY static ./static
COPY icon.ico ./icon.ico
COPY VERSION ./VERSION

ENV HOMEOS_BIND=0.0.0.0:18610
ENV HOMEOS_DATA_DIR=/data
ENV HOMEOS_STATIC_DIR=/app/static
ENV HOMEOS_UPDATES_DIR=/app/updates

VOLUME ["/data"]
EXPOSE 18610
CMD ["homeos"]
