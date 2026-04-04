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
Создайте базу данных PostgreSQL:
   ```bash
   docker compose up -d
   ```

## Использование CLI
CLI поддерживает оба транспорта. По умолчанию используется HTTP.

Регистрация (HTTP):

```bash
cargo run --bin blog-cli -- register --username alice --email alice@ex.com --password 123
```
Логин (HTTP):

```bash
cargo run --bin blog-cli -- login --username alice --password 123
```
Создать пост (HTTP):

```bash
cargo run --bin blog-cli -- create --title "Hello" --content "World"
```
Список постов (HTTP):

```bash
cargo run --bin blog-cli -- list --limit 5
```
Использование gRPC: добавьте флаги --grpc и --server http://localhost:50051:

```bash
cargo run --bin blog-cli -- --grpc --server http://localhost:50051 register --username bob --email bob@ex.com --password 123
cargo run --bin blog-cli -- --grpc --server http://localhost:50051 login --username bob --password 123
cargo run --bin blog-cli -- --grpc --server http://localhost:50051 create --title "gRPC post" --content "Content"
```
Запуск WASM фронтенда
Соберите WASM модуль:

```bash
cd blog-wasm
wasm-pack build --target web
```
Запустите HTTP сервер для статики:

```bash
python3 -m http.server 8000```
Откройте в браузере http://localhost:8000.
