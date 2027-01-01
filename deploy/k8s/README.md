# Kubernetes deploy

These manifests run kilat on the `vivobook-rke2` cluster. The cluster is the RKE2 lab in `infra.msdqn.dev` (`hosts/workstation/vivobook/k8s.nix`).

| File | What |
|---|---|
| `storage/local-path-storage.yaml` | The local-path provisioner v0.0.39. It keeps volumes in `/var/lib/local-path-provisioner` on each node. |
| `namespace.yaml` | The `kilat` namespace. |
| `surrealdb.yaml` | SurrealDB 4.1.5 with SurrealKV storage on a 10 GiB volume. The API and the worker keep all data here. |
| `rustfs.yaml` | The Service `rustfs` for the RustFS S3 store on the vivobook host. Images and videos go here. |
| `rabbitmq.yaml` | RabbitMQ 4 with the management plugin on a 2 GiB volume. It holds the job queue and the video queue. |
| `config.yaml` | The settings that are not secret. `PROXY_API_URL` and `PROXY_HOST` point to parallax, see `deploy/parallax/README.md`. |
| `api.yaml` | The API and the Ingress for `api.kilat.app`. |
| `worker.yaml` | The worker. It saves videos in RustFS, like the API saves images. |
| `ui.yaml` | The Dioxus UI server, the rate limit proxy for `kilat.app/api`, and the Ingress for `kilat.app`. |
| `collect-cron.yaml` | The daily collection: a CronJob and the list of sources and keywords. |
| `backup-cron.yaml` | The daily SurrealDB backup to the RustFS bucket `kilat-backups`. |
| `cosmium.yaml` | Four Cosmium browser pods (`cosmium serve`) and the `cosmium` Service on port 3000. |
| `tunnel.yaml` | Two `cloudflared` replicas. They send `kilat.app` and `api.kilat.app` from Cloudflare to Traefik. |

The root file system of each node VM is a tmpfs. Thus the provisioner path is in `/var`, which is on the persistent disk of the VM. The upstream path, `/opt`, loses its data when a VM stops.

The storage class has the reclaim policy `Delete`. If you delete a volume claim, the data on the node is also deleted.

## Secret

The `kilat-env` secret is not in this repository. It holds `SURREAL_PASS`, `API_ADMIN_KEY`, `PROXY_PASS` and `BROWSER_API_KEY`. The worker and the Cosmium pods use the same `BROWSER_API_KEY`. To read the admin key, run this command:

```sh
kubectl -n kilat get secret kilat-env -o jsonpath='{.data.API_ADMIN_KEY}' | base64 -d
```

To turn on the technique analysis and the video production, add the two keys to the secret. Then restart the API and the worker:

```sh
kubectl -n kilat patch secret kilat-env --type merge \
  -p '{"stringData":{"OPENROUTER_API_KEY":"...","BYTEPLUS_API_KEY":"..."}}'
kubectl -n kilat rollout restart deploy/kilat-api deploy/kilat-worker
```

CAUTION: Set `VIDEO_DAILY_LIMIT` before you add `BYTEPLUS_API_KEY`. The restart starts the video producer, and each video is a paid render.

### Questions of buyers

The tab "Questions" reads public comments on YouTube. To show it, make a key for the YouTube Data API v3 in the Google Cloud Console, and permit only this API for the key. Add it to the secret and restart the API:

```sh
kubectl -n kilat patch secret kilat-env --type merge \
  -p '{"stringData":{"YOUTUBE_API_KEY":"..."}}'
kubectl -n kilat rollout restart deploy/kilat-api
```

CAUTION: Look at `QUESTION_DAILY_LIMIT` before you add the key. Each search makes one paid model call.

### Requests from Discord

CAUTION: Do not add these values before the owner reads the Developer Policy of Discord and says yes.

Make an application in the Discord Developer Portal, and set these points:

- Installation: permit only "User Install", with the scope `applications.commands`
- OAuth2: add the redirect `https://kilat.app/discord/connected`

Add the three values to the secret and restart the API:

```sh
kubectl -n kilat patch secret kilat-env --type merge \
  -p '{"stringData":{"DISCORD_APP_ID":"...","DISCORD_CLIENT_SECRET":"...","DISCORD_PUBLIC_KEY":"..."}}'
kubectl -n kilat rollout restart deploy/kilat-api
```

Then set the "Interactions Endpoint URL" of the application to `https://kilat.app/api/v1/discord/calls`. Discord tests the address when you save it. Make the command one time with the bot token of the application. Do not add this token to the secret, because kilat does not use it:

```sh
curl -X POST "https://discord.com/api/v10/applications/$DISCORD_APP_ID/commands" \
  -H "Authorization: Bot $DISCORD_BOT_TOKEN" -H "Content-Type: application/json" \
  -d '{"name":"Add to kilat","type":3,"integration_types":[1],"contexts":[0]}'
```

### Emails

kilat sends its emails through a mail server. The owner chose Resend. The API reads three values:

- `SMTP_URL`: the address of the mail server with the user name and the password. For Resend, the server is `smtp.resend.com`, the port is 465, the user name is `resend` and the password is the API key
- `MAIL_FROM`: the sender, for example `kilat <hello@kilat.app>`. Resend must know this domain first
- `STAFF_EMAILS`: the emails of the kilat team, with a comma between them

To turn on the emails, add the three values to the secret. Then restart the API:

```sh
kubectl -n kilat patch secret kilat-env --type merge \
  -p '{"stringData":{"SMTP_URL":"smtps://resend:...@smtp.resend.com:465","MAIL_FROM":"...","STAFF_EMAILS":"..."}}'
kubectl -n kilat rollout restart deploy/kilat-api
```

CAUTION: Do not write the key in a file of this repository. The domain `kilat.app` has no MX record, so nobody can receive an email there yet.

## Payments

To let posts go out to WordPress by themselves, add a key to the secret. The same key lets people log in with a code from their code app. Then restart the API:

```bash
kubectl -n kilat patch secret kilat-env --type merge \
  -p "{\"stringData\":{\"BLOG_KEY\":\"$(openssl rand -base64 32)\"}}"
kubectl -n kilat rollout restart deployment/kilat-api
```

Keep the same key at each release. With a new key, each person must log in to WordPress again. A person with a code app can then log in only with a backup code. WordPress puts the app password in the address of the page `/blog/connected`. Do not write the query of that address in a log.

To turn on the test payments, make two monthly prices in the test mode of Stripe. Add a webhook to `https://kilat.app/api/v1/billing/events` with these events: `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted` and `invoice.paid`. Add the four values to the secret:

```bash
kubectl -n kilat patch secret kilat-env --type merge \
  -p '{"stringData":{"STRIPE_KEY":"sk_test_...","STRIPE_HOOK_SECRET":"whsec_...","STRIPE_PRICE_STARTER":"price_...","STRIPE_PRICE_PRO":"price_..."}}'
```

Then set `PLANS_OPEN` to `true` and `PAYMENTS` to `stripe` in `config.yaml`, and restart the API. The API does not start with a live key.

## RabbitMQ

RabbitMQ holds the job queue. The API and the worker read `AMQP_URL` and `RABBITMQ_API_URL` from the Secret `rabbitmq-credentials`. The Secret also holds `RABBITMQ_DEFAULT_USER` and `RABBITMQ_DEFAULT_PASS` for the broker.

The queues are:

- `kilat.jobs`: the jobs that wait for a worker, with priorities from 0 to 10.
- `kilat.jobs.delay.<seconds>`: the retries and scheduled jobs. Each queue sends its jobs back to `kilat.jobs` after its delay: 5, 30, 120, 300, 900 or 3600 seconds.
- `kilat.jobs.dead`: the jobs that failed on each retry. `POST /api/v1/admin/queue/retry-dead` sends them back.
- `kilat.videos`: the videos that wait for a render. The worker renders one video at a time. If the worker stops during a render, RabbitMQ sends the video again, and the worker continues the same paid render.

The memory limit of the broker is 450 MiB. If RabbitMQ reaches the limit, it stops new jobs until the workers take jobs out.

To open the management console, run `kubectl -n kilat port-forward svc/rabbitmq 15672`. Then open `http://127.0.0.1:15672`. To read the password, run this command:

```sh
kubectl -n kilat get secret rabbitmq-credentials -o jsonpath='{.data.RABBITMQ_DEFAULT_PASS}' | base64 -d
```

The vhost `kilat_test` is for the integration tests. To run them, set `KILAT_TEST_AMQP_URL` to that vhost.

## Backups

There are 2 backup steps:

1. At 02:30 WIB, the CronJob `kilat-backup-daily` exports SurrealDB. It saves the dump as `surrealdb/kilat-<time>.surql.gz` in the RustFS bucket `kilat-backups`. It keeps 7 days.
2. At 03:30 WIB, the user timer `kilat-backup-copy.timer` on the vivobook copies all RustFS buckets to `~/rustfs-mirror`. Then it copies that folder and `~/backups` to `raspi:kilat-backups`. The copy keeps SurrealDB dumps for 14 days.

The files for step 2 are in `deploy/backup`. To install them, copy `copy-to-raspi.sh` to `~/kilat-backup/` and the unit files to `~/.config/systemd/user/` on the vivobook. Then run `systemctl --user enable --now kilat-backup-copy.timer`.

To start a backup now, run `kubectl -n kilat create job backup-now --from=cronjob/kilat-backup-daily`.

To restore a dump, run `surreal import --endpoint http://<host>:8000 -u root -p <password> --ns kilat --db main kilat.surql`. Unzip the file first.

WARNING: Import into an empty database first, and compare the row counts. `surreal import` writes into the database that you name.

## Old Postgres database

The data moved from PostgreSQL to SurrealDB on 2026-12-23. We deleted the Postgres database from the cluster on 2026-12-24. A full dump from `pg_dumpall` is in `~/backups/kilat-postgres-2026-12-24.sql.gz` on the vivobook host. To read it, run `zcat` on the file.

## Tunnel

The cluster is behind the home router. The Cloudflare tunnel `kilat` (`d3db9d03-6e19-403b-99ec-401540b27ce5`) connects it to the internet, so no router port is open. The DNS records for `kilat.app` and `api.kilat.app` are CNAME records to the tunnel.

`tunnel.yaml` is not in `kustomization.yaml`, because it needs the `cloudflared-credentials` secret. The secret holds the credentials file that `cloudflared tunnel create` wrote to `~/.cloudflared/` on the Mac. To make the secret again, run this command:

```sh
kubectl -n kilat create secret generic cloudflared-credentials \
  --from-file=credentials.json=$HOME/.cloudflared/d3db9d03-6e19-403b-99ec-401540b27ce5.json
kubectl apply -f deploy/k8s/tunnel.yaml
```

## Images

The cluster has no image registry. Build the images on the vivobook, which is x86_64 like the nodes. Then load them into the containerd of each node. The pods use `imagePullPolicy: Never`.

```sh
TAG=$(git rev-parse --short HEAD)
git archive --format=tar HEAD | ssh vivobook 'rm -rf ~/build/kilat && mkdir -p ~/build/kilat && tar -x -C ~/build/kilat'
ssh vivobook "cd ~/build/kilat && docker build -f apps/api/Dockerfile -t kilat-api:$TAG . && docker build -f apps/worker/Dockerfile -t kilat-worker:$TAG . && docker build -f apps/ui/Dockerfile -t kilat-ui:$TAG ."
ssh vivobook "for n in 11 12 13; do docker save kilat-api:$TAG kilat-worker:$TAG kilat-ui:$TAG | ssh root@10.77.0.\$n /var/lib/rancher/rke2/bin/ctr --address /run/k3s/containerd/containerd.sock -n k8s.io images import -; done"
```

Then set the new tag in `kustomization.yaml` and apply:

```sh
kubectl apply -k deploy/k8s
```

## Scraping

The worker sends each scrape to `BROWSER_URL`, which is `http://cosmium:3000`. The `cosmium` Service spreads the scrapes over 4 pods. Each pod runs `cosmium serve` with up to 2 browsers, so the worker runs 8 jobs at a time (`WORKER_CONCURRENCY`).

Each pod runs 1 scrape at a time (`COSMIUM_MAX_SCRAPES`). One long scroll of the Meta Ad Library uses up to 1.4 GB. With 2 scrolls in one 2 GiB pod, the kernel stopped the pod.

Other scrapes wait 10 seconds in the pod (`COSMIUM_SCRAPE_QUEUE_SECS`). Then the pod answers `503` with `Retry-After`. The worker waits, sends the scrape again and tries up to 24 times. A busy answer does not open the circuit breaker.

The Cosmium image uses the release files, not the source. `deploy/cosmium/build.sh` downloads the Cosmium browser and CLI, checks their SHA-256 sums and builds `kilat-cosmium:<version>`. To build a new version on the vivobook and load it into the nodes, run these commands:

```sh
scp -r deploy/cosmium vivobook:build/
ssh vivobook 'cd ~/build/cosmium && ./build.sh v0.7.5 v0.7.5'
ssh vivobook 'for n in 11 12 13; do docker save kilat-cosmium:v0.7.5 | ssh root@10.77.0.$n /var/lib/rancher/rke2/bin/ctr --address /run/k3s/containerd/containerd.sock -n k8s.io images import -; done'
```

Then set the new tag for `kilat-cosmium` in `kustomization.yaml` and apply.

There is no proxy service. The default proxy strategy (`auto`) then uses no proxy, so the scrapes leave from the home internet connection. A request with a named carrier fails.

## Daily collection

The CronJob `kilat-collect-daily` runs at 05:00 UTC. This is before the morning in the EU and in the US. It uses the key of the `research` tenant from the secret `kilat-research-key`. It calls the API service in the cluster, not the tunnel. A run has three parts:

1. It sends `POST /api/v1/collect/failed`, which looks one more time for each search of a person that failed
2. It sends `POST /api/v1/collect` for each followed Shopify shop and for each line in the ConfigMap `kilat-collect-targets`
3. It sends `POST /api/v1/collect/brands` one time each minute until `left` is 0

The API makes the list of part 3 from the brands of the customers. The list has each product type and each followed brand, in each country of the brand. Two brands with the same product and country need one search. Each request starts 20 searches, so a person who waits still gets a page from the same source. The list has no brand that nobody opened for 14 days.

`targets` is empty. Each line that you add has a source and a query. For `google_ads`, the query is an advertiser domain. Each run saves a new snapshot of each product that it finds again, so the history of the product grows by one row each day.

To change the list, edit `collect-cron.yaml` and run `kubectl apply -k deploy/k8s`.

To start a run now and read its log, run these commands:

```sh
kubectl -n kilat create job --from=cronjob/kilat-collect-daily kilat-collect-now
kubectl -n kilat logs -f job/kilat-collect-now
```
