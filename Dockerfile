# syntax=docker/dockerfile:1

# Build stage. mise installs the Rust toolchain and the Topcoat CLI at the versions
# pinned in mise.toml, so the image builds with the same tools as a local checkout.
FROM ghcr.io/jdx/mise:2026.12.7-debian AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# flyctl only runs on the machine that deploys, not inside the image.
ENV MISE_DISABLE_TOOLS=flyctl
COPY mise.toml ./
RUN mise trust && mise install

COPY Cargo.toml Cargo.lock styles.css ./
COPY src ./src

# Build the binary, then bundle its assets into an `assets` directory beside it. The
# target directory is a cache mount, so copy both out before the step ends.
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && topcoat asset bundle --release \
    && mkdir /out \
    && cp target/release/todo-rs /out/ \
    && cp -r target/release/assets /out/assets

# Runtime stage. Same Debian release as the build stage, so glibc matches.
FROM debian:trixie-slim

WORKDIR /app

COPY --from=builder /out/ ./
# The migrations, read from `./toasty` by `todo-rs toasty migration apply`.
COPY toasty ./toasty

ENV HOST=0.0.0.0 \
    PORT=8080
EXPOSE 8080

# Apply pending migrations, then replace the shell with the server so it receives
# SIGTERM directly and shuts down cleanly.
CMD ["sh", "-c", "./todo-rs toasty migration apply && exec ./todo-rs"]
