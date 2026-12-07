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

# Устанавливаем runtime-зависимости и wget для загрузки Stockfish
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    wget \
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
    && mv stockfish/stockfish-linux-x86-64-universal bin/stockfish \
    && chmod +x bin/stockfish \
    && rm -rf stockfish stockfish-linux-x86-64-universal.tar.gz

# Копируем скомпилированный Rust-бинарник
COPY --from=builder /app/target/release/analys-backend /usr/local/bin/analys-backend

# Права на директорию для непривилегированного пользователя
RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 3000

CMD ["analys-backend"]
