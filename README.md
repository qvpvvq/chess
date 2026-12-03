# 4ass

Инструкция по локальному запуску проекта.

## Предварительные требования

* Docker и Docker Compose
* Node.js и pnpm
* Python 3.10+

## Настройка окружения

Перед запуском создайте файлы `.env` в директориях сервисов (`chess-front`, `chess-back`, `chess-llm`, `chess-analyzer`), ориентируясь на соответствующие файлы `.env.example`.

## Запуск проекта

### 1. Инфраструктура (Docker)

Запустите необходимые контейнеры из корневой директории проекта:

```bash
docker-compose up
```

### 2. Frontend (`chess-front`)

```bash
cd chess-front
pnpm install
pnpm run dev
```

### 3. Backend (`chess-back`)

```bash
cd chess-back
pnpm install
npx prisma generate
npx prisma migrate deploy
pnpm run start:dev
```

### 4. LLM Worker (`chess-llm`)

```bash
cd chess-llm
python -m venv venv
```

Активируйте виртуальное окружение:
* **Windows:** `venv\Scripts\activate`
* **Linux / macOS:** `source venv/bin/activate`

Установите зависимости и запустите воркер:

```bash
pip install -r requirements.txt
python -m app.worker
```
