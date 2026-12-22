# kilat.app

Multi-tenant platform that collects sales and ads, finds marketing techniques, and makes video ads. Built in Rust.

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
- [moon](https://moonrepo.dev) 2.3+
- Node.js 20+ and the Dioxus CLI (`dx`), for the UI only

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
moon run api:dev

# Run worker (separate terminal)
DATABASE_URL=postgres://localhost/kilat \
PROXY_PASS=dev_secret \
moon run worker:dev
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

### Marketing (X-Api-Key header)

```
POST /api/v1/products                 import products as JSON
POST /api/v1/products/csv             import products as CSV
GET  /api/v1/products                 list products, highest sold count first
GET  /api/v1/products/{id}/history    list price and sold count over time
POST /api/v1/ads                      import ads as JSON
POST /api/v1/ads/csv                  import ads as CSV
GET  /api/v1/ads                      list ads, highest click rate first
POST /api/v1/ads/{id}/technique       find the technique in an ad
GET  /api/v1/techniques               list techniques
POST /api/v1/videos                   make a video from a product and a technique
GET  /api/v1/videos                   list videos
GET  /api/v1/videos/{id}              get the status and script
GET  /api/v1/videos/{id}/file         download the MP4 file
```

One import has 1 to 500 rows. The CSV columns have the same names as the JSON fields:

- Products: `source`, `source_url`, `title`, `price`, `currency`, `sold_count`, `rating`, `shop_name`, `image_url`, `description`
- Ads: `source`, `source_url`, `title`, `brand`, `body`, `landing_url`, `video_url`, `industry`, `objective`, `like_count`, `click_rate`

`click_rate` is a percentage from 0 to 100. If you import the same `source_url` again, the row changes and the product gets a new snapshot.

The analysis needs `OPENROUTER_API_KEY`. Video production needs `OPENROUTER_API_KEY` and `BYTEPLUS_API_KEY`.

CAUTION: Set `VIDEO_DAILY_LIMIT` before you share an API key. Each video is a paid render.

The platform does not collect data from TikTok automatically. The terms of TikTok do not permit it, and no official API has this data for Indonesia.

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

This repository is a [moon](https://moonrepo.dev) monorepo and a Cargo workspace.

```
kilat.app/
├── .moon/                    Workspace settings and shared Rust tasks
├── moon.yml                  Repository tasks (Docker, STE, start)
├── apps/
│   ├── api/                  HTTP API and SQL migrations
│   ├── worker/               Scrape jobs and video production
│   └── ui/                   Dioxus dashboard
└── packages/
    ├── core/                 Entities, ports, repositories, and queue
    ├── sources/              CSV import and row checks
    ├── insights/             Technique analysis and script writer
    └── video/                Video producer and Seedance client
```

## Tasks

Use `moon run <project>:<task>`. Omit the project name to run the task in each project.

| Command | Result |
|---|---|
| `moon run :check` | Compiles each project without a binary. |
| `moon run :fmt` | Formats each project. |
| `moon run :lint` | Runs clippy in each project. |
| `moon run :test` | Runs the tests in each project. |
| `moon run :build` | Builds each project. |
| `moon run :build-release` | Builds each project in release mode. |
| `moon run api:dev` | Starts the API server. |
| `moon run worker:dev` | Starts the worker. |
| `moon run ui:dev` | Builds the styles and starts the UI. |
| `moon run api:db-create` | Creates the `kilat` database. |
| `moon run api:db-migrate` | Runs the SQL migrations. |
| `moon run workspace:docker-up` | Starts the Docker Compose services. |
| `moon run workspace:ste` | Runs the STE checks. |
| `moon ci` | Runs the CI tasks for the changed projects. |

## License

MIT
