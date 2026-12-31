# Builds the Rust server for Vercel. You don't need Docker on your own computer.
FROM rust:1.95-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev build-essential
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
# Builds the libraries first, so later builds can reuse them.
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release --locked && rm -r src
COPY migrations ./migrations
COPY src ./src
RUN touch src/main.rs build.rs && cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/front-desk /usr/local/bin/front-desk
USER nobody
# Passwords and keys are never written here. They are typed into Vercel.
ENV HOST=0.0.0.0 PORT=80 BUSINESS_NAME=BSD \
    GEMINI_MODEL=gemini-3.5-flash-lite GEMINI_BACKUP_MODEL=gemini-3.8-flash
CMD ["front-desk"]
