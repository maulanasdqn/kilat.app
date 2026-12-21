# kilat.app

Multi-tenant scraping API platform built in Rust.

## Features

- **Synchronous and asynchronous scraping.** Use long-poll or fire-and-forget mode.
- **Batch job submission.** Send up to 100 URLs per request.
- **Redis job queue.** Supports priority lanes (high, default, low), scheduled jobs, and a dead-letter queue.
- **Multi-tenant.** Uses API key auth with per-tenant rate limits and concurrency limits.
- **Retry with diversification.** Rotates carrier and profile on each retry attempt.
- **Usage tracking.** Records per-tenant bandwidth and request counts.

## Prerequisites

- Rust 1.85+
- PostgreSQL 15+
- Redis 7+

## Configuration

```env
# Required
DATABASE_URL=postgres://user:pass@localhost:5432/kilat
API_ADMIN_KEY=sk_admin_your_secret_key
PROXY_PASS=shared_secret

# Optional (defaults shown)
API_LISTEN=0.0.0.0:3002
REDIS_URL=redis://localhost:6379
WORKER_CONCURRENCY=4
```

## Getting Started

```bash
# Create database
createdb kilat

# Run API server (auto-runs migrations)
DATABASE_URL=postgres://localhost/kilat \
API_ADMIN_KEY=sk_admin_dev \
PROXY_PASS=dev_secret \
cargo run --bin kilat-api

# Run worker (separate terminal)
DATABASE_URL=postgres://localhost/kilat \
PROXY_PASS=dev_secret \
cargo run --bin kilat-worker
```

## API

### Public

```
GET  /api/v1/health
```

### Authenticated (X-Api-Key header)

```
POST /api/v1/scrape              — synchronous scrape (long-poll)
POST /api/v1/jobs                — create async job
POST /api/v1/jobs/batch          — batch create jobs
GET  /api/v1/jobs                — list jobs (?status=completed&page=1&per_page=20)
GET  /api/v1/jobs/{id}           — get job + result
DELETE /api/v1/jobs/{id}         — cancel pending job
GET  /api/v1/usage               — monthly usage summary
```

### Admin (X-Api-Key: admin key)

```
GET  /api/v1/admin/tenants
POST /api/v1/admin/tenants
PATCH /api/v1/admin/tenants/{id}
POST /api/v1/admin/tenants/{id}/regenerate-key
GET  /api/v1/admin/queue/stats
POST /api/v1/admin/queue/retry-dead
GET  /api/v1/admin/carriers
```

### Example: Synchronous Scrape

```bash
curl -X POST http://localhost:3002/api/v1/scrape \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://example.com",
    "extract": [".title", ".content"],
    "screenshot": true
  }'
```

### Example: Async Job

```bash
# Submit
curl -X POST http://localhost:3002/api/v1/jobs \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: application/json" \
  -d '{"url": "https://example.com", "extract": [".title"]}'

# Poll
curl http://localhost:3002/api/v1/jobs/{job_id} \
  -H "X-Api-Key: sk_your_api_key"
```

## Project Structure

```
kilat/
├── apps/api/           API server + shared library
│   ├── migrations/           SQL migrations
│   └── src/
│       ├── domain/           Entities, ports, errors
│       ├── application/      Business logic (AppService)
│       ├── adapter/
│       │   ├── http/         Axum handlers, auth, routing
│       │   └── postgres/     Repository implementations
│       └── infrastructure/
│           ├── clients/      HTTP clients for external services
│           ├── queue/        Redis job queue & worker
│           └── intelligence/ Proxy selector & profile rotator
├── apps/worker/        Standalone worker binary
└── apps/ui/            Native desktop UI (GPUI)
```

## License

MIT
