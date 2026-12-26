# ── Этап 1: сборка проекта ─────────────────────────────────────
FROM rust:1.97-slim-bookworm AS chef
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/

RUN cargo install cargo-chef --locked

FROM chef AS planner
WORKDIR /app

# Копируем всё — контекст теперь корень монорепо
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
WORKDIR /app
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json --bin analyzer-backend
COPY . .
RUN cargo build --release --bin analyzer-backend

# ── Этап 2: минимальный runtime-образ ─────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
     ca-certificates \
     libssl3 \
    && rm -rf /var/lib/apt/lists/* \

# Создаём непривилегированного пользователя
RUN useradd -r -s /bin/false appuser

WORKDIR /app

# Копируем скомпилированный Rust-бинарник
COPY --from=builder /app/target/release/analyzer-backend /usr/local/bin/analyzer-backend

# Права на директорию для непривилегированного пользователя
RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 3010

CMD ["analyzer-backend"]
