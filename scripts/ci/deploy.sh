#!/usr/bin/env bash
set -euo pipefail

KUBE_CONTEXT="${KUBE_CONTEXT:-vivobook-rke2}"
NAMESPACE="${NAMESPACE:-kilat}"
HEALTH_URL="${HEALTH_URL:-https://api.kilat.app/api/v1/health}"
KUSTOMIZATION="deploy/k8s/kustomization.yaml"
APPS=(api worker ui)
NODES=(10.77.0.11 10.77.0.12 10.77.0.13)
CTR="/var/lib/rancher/rke2/bin/ctr --address /run/k3s/containerd/containerd.sock -n k8s.io"
SSH=(ssh -o BatchMode=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR)
HEALTH_TRIES=10
PUSH_TRIES=3
ROLLOUT_TIMEOUT="300s"
TAG="$(git rev-parse --short HEAD)"

MIN_FREE_GB="${MIN_FREE_GB:-40}"

assert_free_disk() {
  local free_gb
  free_gb="$(df -BG --output=avail / | tail -1 | tr -dc '0-9')"
  if [ "$free_gb" -lt "$MIN_FREE_GB" ]; then
    echo "The disk has ${free_gb} GB free. The limit is ${MIN_FREE_GB} GB, because a full disk pauses the cluster VMs. Free space on vivobook, then run again." >&2
    exit 1
  fi
}

kube() {
  kubectl --context "$KUBE_CONTEXT" -n "$NAMESPACE" "$@"
}

load_images() {
  for app in "${APPS[@]}"; do
    docker build -q -t "kilat-${app}:${TAG}" -f "apps/${app}/Dockerfile" . >/dev/null
    for node in "${NODES[@]}"; do
      docker save "kilat-${app}:${TAG}" | "${SSH[@]}" "root@${node}" "$CTR images import -" >/dev/null
    done
    echo "Loaded kilat-${app}:${TAG} on ${#NODES[@]} nodes."
  done
}

assert_images_loaded() {
  for node in "${NODES[@]}"; do
    local count
    count="$("${SSH[@]}" "root@${node}" "$CTR images ls -q" | grep -c "kilat-.*:${TAG}" || true)"
    if [ "$count" -lt "${#APPS[@]}" ]; then
      echo "Node $node has $count of ${#APPS[@]} kilat images for tag $TAG. The deploy stopped before kubectl apply." >&2
      exit 1
    fi
  done
}

save_tags() {
  for app in "${APPS[@]}"; do
    sed -i -E "/name: kilat-${app}\$/{n;s/newTag: .*/newTag: \"${TAG}\"/}" "$KUSTOMIZATION"
  done
}

is_healthy() {
  for _ in $(seq "$HEALTH_TRIES"); do
    if [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 10 "$HEALTH_URL")" = "200" ]; then
      return 0
    fi
    sleep 6
  done
  return 1
}

roll_back() {
  echo "The deploy of $TAG failed. Rolled back each app to its last version." >&2
  for app in "${APPS[@]}"; do
    kube rollout undo "deploy/kilat-${app}" || true
  done
  git checkout -- "$KUSTOMIZATION"
  exit 1
}

save_deploy_commit() {
  git config user.name "kilat-ci"
  git config user.email "kilat-ci@users.noreply.github.com"
  for _ in $(seq "$PUSH_TRIES"); do
    git checkout -q -- "$KUSTOMIZATION"
    git fetch -q origin develop
    git checkout -q --detach FETCH_HEAD
    save_tags
    if git diff --quiet -- "$KUSTOMIZATION"; then
      echo "The newest develop has the tag ${TAG} already."
      return 0
    fi
    git commit -q -m "build: deploy ${TAG} to api, worker and ui" -- "$KUSTOMIZATION"
    if git push -q origin HEAD:develop; then
      echo "Pushed the deploy commit for ${TAG}."
      return 0
    fi
  done
  echo "The images of ${TAG} are live, but the deploy commit did not reach develop." >&2
  exit 1
}

assert_free_disk
load_images
assert_images_loaded
save_tags
kube apply -k deploy/k8s >/dev/null
for app in "${APPS[@]}"; do
  kube rollout status "deploy/kilat-${app}" --timeout="$ROLLOUT_TIMEOUT" || roll_back
done
is_healthy || roll_back
echo "Deployed ${TAG}. The health check gave 200."
save_deploy_commit
