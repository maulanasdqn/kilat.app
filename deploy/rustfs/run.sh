#!/bin/sh
set -eu

RUSTFS_IMAGE="rustfs/rustfs:1.1.0"
RUSTFS_HOME="${HOME}/rustfs"
BRIDGE_ADDRESS="10.77.0.1"
RUSTFS_USER_ID="10001"

mkdir -p "${RUSTFS_HOME}/data" "${RUSTFS_HOME}/secrets"
if [ ! -s "${RUSTFS_HOME}/secrets/access_key" ]; then
  printf "kilat%s" "$(head -c 8 /dev/urandom | od -An -tx1 | tr -d ' \n')" > "${RUSTFS_HOME}/secrets/access_key"
fi
if [ ! -s "${RUSTFS_HOME}/secrets/secret_key" ]; then
  head -c 32 /dev/urandom | base64 | tr -d '\n/+=' > "${RUSTFS_HOME}/secrets/secret_key"
fi
docker run --rm --user 0 --entrypoint chown -v "${RUSTFS_HOME}/data:/data" "${RUSTFS_IMAGE}" -R "${RUSTFS_USER_ID}:${RUSTFS_USER_ID}" /data
docker rm -f rustfs >/dev/null 2>&1 || true
docker run -d --name rustfs --restart unless-stopped \
  -p "${BRIDGE_ADDRESS}:9000:9000" -p 127.0.0.1:9000:9000 -p 127.0.0.1:9001:9001 \
  -v "${RUSTFS_HOME}/data:/data" -v "${RUSTFS_HOME}/secrets:/run/secrets/rustfs:ro" \
  -e RUSTFS_VOLUMES=/data -e RUSTFS_ADDRESS=:9000 \
  -e RUSTFS_CONSOLE_ENABLE=true -e RUSTFS_CONSOLE_ADDRESS=:9001 \
  -e RUSTFS_ACCESS_KEY_FILE=/run/secrets/rustfs/access_key \
  -e RUSTFS_SECRET_KEY_FILE=/run/secrets/rustfs/secret_key \
  "${RUSTFS_IMAGE}"
echo "Started RustFS ${RUSTFS_IMAGE} on ${BRIDGE_ADDRESS}:9000."
