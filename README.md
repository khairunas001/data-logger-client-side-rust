# Temperature Data Logger — Frontend (Rust/WASM)

Client-side frontend for the temperature data logger, built with Rust, WebAssembly, and Trunk. This replaces the previous React frontend with a lightweight implementation and no UI framework.

## Preview

### Desktop

![Desktop view](docs/screenshot-desktop.png)

### Mobile

<img src="docs/screenshot-mobile.png" width="300" alt="Mobile view with hamburger navigation">

### Time zone search

![Time zone search by UTC offset](docs/screenshot-timezone-search.png)

## Features

- Live Process Value and Set Value with a clock in the selected time zone
- Searchable time zone picker: type a city or IANA zone name (`Jakarta`, `Tokyo`) or an offset (`UTC+7`), with fixed-offset options and keyboard navigation; persisted in the browser
- Latest 30 readings in a table, displayed in the selected time zone
- Temperature chart rendered as SVG directly from Rust
- Combined Chart & Table view
- History filter by local date and time range (converted to UTC for the API) with JSON download
- Responsive layout with mobile hamburger navigation
- Consistent solid color palette, custom favicon

## Stack

- Rust, `wasm-bindgen`, `web-sys`, `gloo-net`, `gloo-timers`, `serde`
- Trunk v0.22.3 for WASM bundling
- Nginx Alpine runtime with `/api/*` reverse proxy to the backend

## Time handling

- The backend stores timestamps in UTC (`recorded_at`, PostgreSQL `TIMESTAMPTZ`).
- The frontend formats the clock, tables, chart labels, and history results in the selected time zone using `Intl.DateTimeFormat`.
- History filters are entered in the selected local time zone and converted to ISO 8601 UTC before calling the API.
- The selected time zone is stored in `localStorage` under `datalogger_timezone`; `Auto` follows the browser time zone.
- The picker matches zone names, common aliases (for example `WIB` or `EST`), and UTC/GMT offsets such as `UTC+7` or `UTC-8`. Selecting an offset uses a fixed offset that does not observe daylight saving.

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
src/timezone.rs     Time zone picker, display formatting, local-to-UTC conversion
src/api.rs          Backend API client
src/views/          Table, chart, current values, and Get Loggers views
Dockerfile          Multi-stage Rust/WASM build + Nginx runtime
docker-compose.yml  Local deployment definition
```

## Rebuild after changes

```bash
docker compose up -d --build
```
