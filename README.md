# Blog Project – Rust full‑stack блог

Проект состоит из четырёх крейтов:
- **blog-server** – веб‑сервер с HTTP (actix-web, порт 8080) и gRPC (tonic, порт 50051) API, PostgreSQL, JWT, argon2.
- **blog-client** – клиентская библиотека, поддерживает HTTP и gRPC.
- **blog-cli** – CLI на основе `clap` для управления блогом.
- **blog-wasm** – фронтенд на WebAssembly (wasm-bindgen, gloo-net) с HTML/JS.

## Требования
- Rust (stable)
- PostgreSQL
- wasm-pack для сборки WASM (`cargo install wasm-pack`)

## Настройка окружения
1. Создайте базу данных PostgreSQL:
   ```bash
   docker compose up -d