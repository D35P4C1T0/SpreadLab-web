FROM rust:1.94.1-bookworm AS builder

WORKDIR /app
COPY . .
RUN cargo build --release --locked -p spreadlab-web

FROM debian:bookworm-slim

WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home-dir /app --shell /usr/sbin/nologin spreadlab

COPY --from=builder /app/target/release/spreadlab-web /usr/local/bin/spreadlab-web
COPY --from=builder /app/crates/spreadlab-web/assets crates/spreadlab-web/assets

RUN mkdir -p crates/spreadlab-web/assets/sprites-static/showdown-gen5 crates/spreadlab-web/assets/item-sprites \
    && chown -R spreadlab:spreadlab crates/spreadlab-web/assets/sprites-static crates/spreadlab-web/assets/item-sprites

USER spreadlab

EXPOSE 3000

CMD ["spreadlab-web", "serve", "--host", "0.0.0.0"]
