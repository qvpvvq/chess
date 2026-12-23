# analyzer-backend

Сервис анализа шахматных позиций на базе Stockfish. Принимает запросы через **NATS JetStream** (очередь сообщений). На
каждый запрос возвращает лучший ход или ошибку валидации.

## Стек

- **Rust** + **Tokio** (асинхронный рантайм)
- **Axum** — HTTP-сервер
- **Stockfish** — шахматный движок (запускается как дочерний процесс)
- **NATS JetStream** — очередь запросов/ответов
- **tracing** — логирование

## Требования

- Rust (edition 2021+)
- Бинарник Stockfish в `./bin/` (имя файла указывается в .env: `STOCKFISH_NAME`)
- Запущенный NATS-сервер с включённым JetStream

## Переменные окружения (`.env`)

| Переменная         | Описание                    | Пример                  |
|--------------------|-----------------------------|-------------------------|
| `NATS_URL`         | Адрес NATS-сервера          | `nats://localhost:4222` |
| `STOCKFISH_PATH`   | Путь к бинарнику stockfish  | `stockfish`             |

В Dockerfile бинарник по умолчанию ставится в `/usr/games/stockfish` (`ENV STOCKFISH_PATH=/usr/games/stockfish`) — это значение по умолчанию.

Переопределить путь можно в `docker-compose.yml` — `environment:`, он перекрывет дефолтную переменную.

## Запуск

Запуск для отладки

```bash
cargo run
```

Запуск для релиза **(Stockfish от этого быстрее работать не станет)**

```bash
cargo run --release
```

Сервис поднимает HTTP-сервер (эндпоинты в разработке) на `0.0.0.0:3000` и параллельно запускает
NATS-воркер.

## API

Воркер слушает поток **`CHESS`**, консьюмер **`engine_worker`**.

### Subjects

| Subject                          | Назначение                                                     |
|----------------------------------|----------------------------------------------------------------|
| `chess.engine.request.*`         | Запрос на анализ (входящий)                                    |
| `chess.engine.response.<gameId>` | Ответ на запрос (исходящий)                                    |
| `chess.engine.analysis.*`        | Зарезервировано, пока не реализовано (сообщение терминейтится) |

### Формат запроса (`NatsBotRequestEvent`)

```json
{
  "gameId": "test-002",
  "version": 1,
  "fen": "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
  "color": "white",
  "history": []
}
```

### Формат ответа (`NatsBotResponseEvent`)

Успех:

```json
{
  "gameId": "test-002",
  "version": 1,
  "uci": "e2e4",
  "eval": {
    "type": "cp",
    "value": 32
  }
}
```

Ошибка валидации:

```json
{
  "gameId": "test-002",
  "version": 1,
  "error": "Невалидный FEN: invalid board part in fen"
}
```

### Публикация тестового запроса

```bash
nats pub --jetstream chess.engine.request.bot '{"gameId":"test-002","version":1,"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","color":"white","history":[]}'
```

### Просмотр ответа

Ответы сохраняются в потоке `CHESS`. Посмотреть последнее сообщение по subject:

```bash
nats stream get CHESS --last-for chess.engine.response.test-002
```

Или по номеру последовательности:

```bash
nats stream get CHESS 25
```

## Логика обработки сообщений

1. Сообщение читается из консьюмера `engine_worker`.
2. В зависимости от subject:
    - `chess.engine.request.*` → парсинг JSON, вызов Stockfish, публикация ответа в `chess.engine.response.<gameId>`.
    - `chess.engine.analysis.*` → пока не реализовано, сообщение терминейтится (`AckKind::Term`).
    - Неизвестный subject → терминейтится.
3. Подтверждение (Ack):
    - Успешная публикация ответа → `AckKind::Ack`.
    - Ошибка публикации → `Nak` с задержкой 5 сек, после 3 попыток → `Term`.
    - Невалидный запрос (не парсится JSON) → `Term` (повтор не поможет).
    - Неизвестный/нереализованный subject → `Term`.

## Известные ограничения (TODO)

- `NATS_URL` читается внутри `run_nats`, а не в `main` — вынести в `main` и передавать параметром.
- `chess.engine.analysis.*` не реализовано.
- Нет graceful shutdown для HTTP-сервера.
- Логи в текстовом формате (не JSON).

## Структура сервиса

```
src/
├── core/           # Анализ партии, ответный ход от движка
├── service/
│   ├── http/       # Axum-хендлеры
│   └── nats/       # NATS-воркер, события, хендлеры
├── errors.rs       # Типы ошибок
└── main.rs         # Точка входа
```

