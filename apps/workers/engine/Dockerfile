# ── Этап 1: сборка проекта ─────────────────────────────────────
FROM rust:1.97-slim-bookworm AS chef
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*
RUN cargo install cargo-chef --locked

FROM chef AS planner
WORKDIR /app
# Копируем всё — контекст теперь корень монорепо
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
WORKDIR /app
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json --bin chess-analyzer
COPY . .
RUN cargo build --release --bin chess-analyzer

# ── Этап 2: минимальный runtime-образ ─────────────────────────────────────
FROM debian:bookworm-slim

# Устанавливаем runtime-зависимости и wget для загрузки Stockfish
# Runtime-зависимости + Stockfish из репозитория Debian (без скачивания с GitHub)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    stockfish \
    && rm -rf /var/lib/apt/lists/*

ENV STOCKFISH_PATH=/usr/games/stockfish

# Создаём непривилегированного пользователя
RUN useradd -r -s /bin/false appuser


WORKDIR /app


# Копируем скомпилированный Rust-бинарник
COPY --from=builder /app/target/release/chess-analyzer /usr/local/bin/chess-analyzer

# Права на директорию для непривилегированного пользователя
RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 3000

CMD ["chess-analyzer"]
