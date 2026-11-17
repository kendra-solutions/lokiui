# Loki Log Explorer

A lightweight Rust and plain-JavaScript UI for Loki. The browser talks only to this app; the app forwards LogQL range queries to Loki, keeping authentication credentials server-side.

## Run

```bash
export LOKI_URL=https://loki.example.com
cargo run
```

Open `http://localhost:3000`.

## Environment

| Variable | Required | Purpose |
| --- | --- | --- |
| `LOKI_URL` | Yes | Loki base URL, without `/loki/api/v1`. |
| `LOKI_TENANT_ID` | No | Sends Loki's `X-Scope-OrgID` header. |
| `LOKI_BEARER_TOKEN` | No | Bearer-token auth; cannot combine with username auth. |
| `LOKI_USERNAME` / `LOKI_PASSWORD` | No | HTTP Basic authentication. |
| `LISTEN_ADDR` | No | Bind address; default: `0.0.0.0:3000`. |
