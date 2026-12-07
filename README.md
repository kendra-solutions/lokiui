# Loki Log Explorer

A lightweight Rust and plain-JavaScript UI for Loki. The browser talks only to this app; the app forwards LogQL range queries to Loki, keeping authentication credentials server-side.

## Run

```bash
export LOKI_URL=https://loki.example.com
cargo run
```

Open `http://localhost:3000`.

## Run with Docker

Pull and run the published image, replacing the Loki URL with one reachable
from the container:

```bash
docker run --rm -p 3000:3000 \
  -e LOKI_URL=https://loki.example.com \
  ghcr.io/kendra-solutions/lokiui:latest
```

Open `http://localhost:3000`. You can use a release tag such as `0.1.0`
in place of `latest` to run a specific version. For additional configuration,
pass environment variables with `-e` or use `--env-file` with a file based on
`.env.example`. Keep `LISTEN_ADDR` bound to `0.0.0.0:3000` when using the port
mapping above.

## Environment

| Variable | Required | Purpose |
| --- | --- | --- |
| `LOKI_URL` | Yes | Loki base URL, without `/loki/api/v1`. |
| `LOKI_TENANT_ID` | No | Sends Loki's `X-Scope-OrgID` header. |
| `LOKI_BEARER_TOKEN` | No | Bearer-token auth; cannot combine with username auth. |
| `LOKI_USERNAME` / `LOKI_PASSWORD` | No | HTTP Basic authentication. |
| `LISTEN_ADDR` | No | Bind address; default: `0.0.0.0:3000`. |
