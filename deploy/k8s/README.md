# Kubernetes deploy

These manifests run kilat on the `vivobook-rke2` cluster. The cluster is the RKE2 lab in `infra.msdqn.dev` (`hosts/workstation/vivobook/k8s.nix`).

| File | What |
|---|---|
| `storage/local-path-storage.yaml` | The local-path provisioner v0.0.39. It keeps volumes in `/var/lib/local-path-provisioner` on each node. |
| `namespace.yaml` | The `kilat` namespace. |
| `surrealdb.yaml` | SurrealDB 4.1.5 with SurrealKV storage on a 10 GiB volume. The API and the worker keep all data here. |
| `postgres.yaml` | The old PostgreSQL 17 database. Only `kilat-copy-postgres` reads it. |
| `rustfs.yaml` | The Service `rustfs` for the RustFS S3 store on the vivobook host. Images and videos go here. |
| `redis.yaml` | Redis 7 with an append-only file on a 1 GiB volume. |
| `config.yaml` | The settings that are not secret. |
| `api.yaml` | The API and the Ingress for `api.kilat.app`. |
| `worker.yaml` | The worker. It saves videos in RustFS, like the API saves images. |
| `ui.yaml` | The Dioxus UI server, the key proxy for `kilat.app/api`, and the Ingress for `kilat.app`. |
| `collect-cron.yaml` | The daily collection: a CronJob and the list of sources and keywords. |
| `cosmium.yaml` | Four Cosmium browser pods (`cosmium serve`) and the `cosmium` Service on port 3000. |
| `tunnel.yaml` | Two `cloudflared` replicas. They send `kilat.app` and `api.kilat.app` from Cloudflare to Traefik. |

The root file system of each node VM is a tmpfs. Thus the provisioner path is in `/var`, which is on the persistent disk of the VM. The upstream path, `/opt`, loses its data when a VM stops.

The storage class has the reclaim policy `Delete`. If you delete a volume claim, the data on the node is also deleted.

## Secret

The `kilat-env` secret is not in this repository. It holds `SURREAL_PASS`, `API_ADMIN_KEY`, `PROXY_PASS` and `BROWSER_API_KEY`. It also holds `POSTGRES_PASSWORD` and `DATABASE_URL` for the old database. The worker and the Cosmium pods use the same `BROWSER_API_KEY`. To read the admin key, run this command:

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

## Copy from Postgres

The data moved from PostgreSQL to SurrealDB on 2026-12-23. The `kilat-copy-postgres` program in the API image copied each table with the same ids. The program uses `UPSERT`, so you can run it again. A new run writes the Postgres rows over the SurrealDB rows with the same ids. To run it as a pod, use this command:

```sh
kubectl -n kilat run kilat-copy --rm -i --restart=Never --image=kilat-api:TAG --overrides='
{"spec":{"nodeSelector":{"kubernetes.io/arch":"amd64"},"containers":[{"name":"kilat-copy",
"image":"kilat-api:TAG","imagePullPolicy":"Never","command":["kilat-copy-postgres"],
"envFrom":[{"configMapRef":{"name":"kilat-config"}},{"secretRef":{"name":"kilat-env"}}]}]}}'
```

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

The Cosmium image uses the release files, not the source. `deploy/cosmium/build.sh` downloads the Cosmium browser and CLI, checks their SHA-256 sums and builds `kilat-cosmium:<version>`. To build a new version on the vivobook and load it into the nodes, run these commands:

```sh
scp -r deploy/cosmium vivobook:build/
ssh vivobook 'cd ~/build/cosmium && ./build.sh v0.7.4 v0.7.4'
ssh vivobook 'for n in 11 12 13; do docker save kilat-cosmium:v0.7.4 | ssh root@10.77.0.$n /var/lib/rancher/rke2/bin/ctr --address /run/k3s/containerd/containerd.sock -n k8s.io images import -; done'
```

Then set the new tag for `kilat-cosmium` in `kustomization.yaml` and apply.

There is no proxy service. The default proxy strategy (`auto`) then uses no proxy, so the scrapes leave from the home internet connection. A request with a named carrier fails.

## Daily collection

The CronJob `kilat-collect-daily` runs at 06:00 Asia/Jakarta time. It sends `POST /api/v1/collect` for each line in the ConfigMap `kilat-collect-targets`. It uses the key of the `research` tenant from the secret `kilat-research-key`. It calls the API service in the cluster, not the tunnel.

Each line of `targets` has a source and a query. For `google_ads`, the query is an advertiser domain. Each run saves a new snapshot of each product that it finds again, so the history of the product grows by one row each day.

To change the list, edit `collect-cron.yaml` and run `kubectl apply -k deploy/k8s`.

To start a run now and read its log, run these commands:

```sh
kubectl -n kilat create job --from=cronjob/kilat-collect-daily kilat-collect-now
kubectl -n kilat logs -f job/kilat-collect-now
```
