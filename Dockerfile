FROM rust:1.91-bookworm AS build
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
COPY companion ./companion
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
  && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/rival-line /usr/local/bin/rival-line
COPY companion ./companion
ENV PORT=8080
EXPOSE 8080
CMD ["rival-line"]
