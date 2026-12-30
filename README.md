# Temperature Data Logger — Frontend (Rust/WASM)

Client-side frontend for the temperature data logger, built with Rust, WebAssembly, and Trunk. This replaces the previous React frontend with a lightweight implementation and no UI framework.

## Preview

### Desktop

![Desktop view](docs/screenshot-desktop.png)

### Mobile

<img src="docs/screenshot-mobile.png" width="300" alt="Mobile view with hamburger navigation">

## Features

- Live Process Value and Set Value with a UTC+7 (WIB) clock
- Latest 30 readings in a table
- Temperature chart rendered as SVG directly from Rust
- Combined Chart & Table view
- History filter by date and time range with JSON download
- Responsive layout with mobile hamburger navigation
- Consistent solid color palette, custom favicon

## Stack

- Rust, `wasm-bindgen`, `web-sys`, `gloo-net`, `gloo-timers`, `serde`
- Trunk v0.22.3 for WASM bundling
- Nginx Alpine runtime with `/api/*` reverse proxy to the backend

## Run with Docker

```bash
cp .env.example .env
docker compose up -d --build
```

The app is served on port `9000` by default. Nginx proxies `/api/*` to the backend at `host.docker.internal:3000`, which is mapped to the host gateway by `docker-compose.yml`.

## Project layout

```text
index.html          HTML shell and view containers
styles/app.css      Responsive dashboard styles
src/lib.rs          App entry point, view switching, polling loop
src/api.rs          Backend API client
src/views/          Table, chart, current values, and Get Loggers views
Dockerfile          Multi-stage Rust/WASM build + Nginx runtime
docker-compose.yml  Local deployment definition
```

## Rebuild after changes

```bash
docker compose up -d --build
```
