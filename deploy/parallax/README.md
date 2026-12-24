# Parallax on the cluster

This folder runs [parallax](https://github.com/maulanasdqn/parallax) in the namespace `parallax`. Kilat uses it as its proxy service. The parallax repository does not change. The Dockerfile and the manifests are here.

| File | What it does |
|---|---|
| `Dockerfile` | Builds `parallax-server` and `parallax-api` into one image. |
| `k8s/postgres.yaml` | PostgreSQL 17 on a 1 GiB volume. Only parallax uses it. |
| `k8s/api.yaml` | The parallax API on port 3001. It makes the tables at each start. Kilat reads `GET /api/carriers` from it. |
| `k8s/seed-job.yaml` | A Job that waits for `parallax-api` and then adds the first carrier, `home`, through the API. It does not change a carrier that exists. |
| `k8s/proxy.yaml` | The proxy pod on port 1080. |

## How a request goes

1. Kilat sends the browser to `socks5://<carrier>-<session>:<PROXY_PASS>@parallax-proxy.parallax:1080`.
2. The `entry` container runs in routing mode. It checks the password and reads the carrier from the user name.
3. For the carrier `home`, it sends the request to the `exit-home` container on `127.0.0.1:1081`.
4. The `exit-home` container runs in direct mode. The request leaves from the home IP of the cluster.

The `exit-home` container listens only inside the pod, so it needs no password.

## Secret

The Secret `parallax-credentials` holds `PROXY_PASS`, `POSTGRES_PASSWORD` and `DATABASE_URL`. It is not in the repository. `PROXY_PASS` must be the same value as `PROXY_PASS` in the Secret `kilat-env`.

## Build and deploy

1. Copy the parallax source to the vivobook. Copy this Dockerfile into the same folder.
2. Run `docker build -t parallax:<commit> .` and import the image on each node with `ctr`.
3. Set `newTag` in `k8s/kustomization.yaml`.
4. Run `kubectl apply -k deploy/parallax/k8s`.

## Add a carrier

Use the parallax API to add a carrier. The API has no login. Do not expose it outside the cluster. Do these steps:

1. Start an exit node, for example a `parallax-server` next to a USB modem.
2. Add the route to `ROUTES` in `k8s/proxy.yaml`, for example `home=127.0.0.1:1081,telkomsel=10.77.1.2:1081`.
3. Open a tunnel to the API with `kubectl -n parallax port-forward svc/parallax-api 3001:3001`.
4. Add the carrier with `curl -X POST localhost:3001/api/carriers -H 'Content-Type: application/json' -d '{"name":"telkomsel","country":"ID","upstream_addr":"10.77.1.2:1081"}'`.
5. Set the carrier online with `curl -X PATCH localhost:3001/api/carriers/<id>/toggle`. The `id` is in the reply to step 4.

A new carrier is offline. To remove a carrier, send `curl -X DELETE localhost:3001/api/carriers/<id>`.

CAUTION: Do not keep a carrier online if it does not work. Toggle it to offline. Kilat sends each scrape with the `auto` strategy through an online carrier.
