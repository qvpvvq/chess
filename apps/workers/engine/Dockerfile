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

# Runtime-зависимости + Stockfish из репозитория Debian (без скачивания с GitHub)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    stockfish \
    && rm -rf /var/lib/apt/lists/*

# Создаём непривилегированного пользователя
RUN useradd -r -s /bin/false appuser

WORKDIR /app

# Загружаем Linux-бинарник Stockfish в ./bin/stockfish
# Используем universal binary из Stockfish 19 — он сам определяет набор инструкций CPU
# Если Stockfish 19 ещё недоступен, можно заменить URL на sf_17 с суффиксом avx2
RUN mkdir -p bin \
    && wget -q https://github.com/official-stockfish/Stockfish/releases/download/sf_19/stockfish-linux-x86-64-universal.tar.gz \
    && tar -xzf stockfish-linux-x86-64-universal.tar.gz \
    && mv stockfish/stockfish-linux-x86-64-universal /usr/local/bin/stockfish \
    && chmod +x /usr/local/bin/stockfish \
    && rm -rf stockfish stockfish-linux-x86-64-universal.tar.gz

# Копируем скомпилированный Rust-бинарник
COPY --from=builder /app/target/release/chess-analyzer /usr/local/bin/chess-analyzer

# Права на директорию для непривилегированного пользователя
RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 3000

CMD ["chess-analyzer"]
