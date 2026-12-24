#!/bin/sh
set -eu

RCLONE_IMAGE="rclone/rclone:1.69"
MIRROR_DIR="${HOME}/rustfs-mirror"
SECRETS_DIR="${HOME}/rustfs/secrets"
REMOTE_HOST="raspi"
REMOTE_DIR="kilat-backups"
DUMP_KEEP_DAYS="14"

mkdir -p "${MIRROR_DIR}"
docker run --rm --network host --user "$(id -u):$(id -g)" \
  -e HOME=/tmp -e RCLONE_CONFIG=/tmp/rclone.conf \
  -e RCLONE_CONFIG_RUSTFS_TYPE=s3 -e RCLONE_CONFIG_RUSTFS_PROVIDER=Other \
  -e RCLONE_CONFIG_RUSTFS_ENDPOINT=http://127.0.0.1:9000 \
  -v "${MIRROR_DIR}:/mirror" -v "${SECRETS_DIR}:/secrets:ro" \
  --entrypoint sh "${RCLONE_IMAGE}" -c '
    export RCLONE_CONFIG_RUSTFS_ACCESS_KEY_ID="$(cat /secrets/access_key)"
    export RCLONE_CONFIG_RUSTFS_SECRET_ACCESS_KEY="$(cat /secrets/secret_key)"
    rclone copy --quiet rustfs: /mirror'
find "${MIRROR_DIR}/kilat-backups/surrealdb" -name "*.surql.gz" -mtime "+${DUMP_KEEP_DAYS}" -delete
ssh -o BatchMode=yes "${REMOTE_HOST}" "mkdir -p ${REMOTE_DIR}"
rsync -a --delete "${MIRROR_DIR}/" "${REMOTE_HOST}:${REMOTE_DIR}/rustfs/"
rsync -a "${HOME}/backups/" "${REMOTE_HOST}:${REMOTE_DIR}/host/"
echo "Copied $(du -sh "${MIRROR_DIR}" | cut -f1) of RustFS data to ${REMOTE_HOST}:${REMOTE_DIR}."
