# ── Этап 1: сборка Rust-бинарника ──────────────────────────────────────────
FROM rust:1.97-slim-bookworm AS builder

WORKDIR /app

# Зависимости для сборки: pkg-config и libssl-dev нужны для async-nats
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Сначала копируем манифесты для кэширования слоя зависимостей
COPY Cargo.toml Cargo.lock ./

# Создаём заглушку main.rs, собираем только зависимости
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Копируем реальный код и собираем финальный бинарник
COPY src ./src
RUN touch src/main.rs && cargo build --release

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

# Приложение ждёт ./bin/stockfish, ставим симлинк на пакетный бинарник
RUN mkdir -p bin && ln -s /usr/games/stockfish bin/stockfish

# Копируем скомпилированный Rust-бинарник
COPY --from=builder /app/target/release/analys-backend /usr/local/bin/analys-backend

# Права на директорию для непривилегированного пользователя
RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 3000

CMD ["analys-backend"]
