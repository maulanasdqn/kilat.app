#!/usr/bin/env bash
set -euo pipefail

version="${1:?Give the Cosmium release, for example v0.7.4.}"
tag="${2:?Give the image tag.}"
release="https://github.com/maulanasdqn/cosmium/releases/download/${version}"
here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

cd "${work}"
curl -fsSL -O "${release}/cosmium-browser-linux-x86_64.tar.gz"
curl -fsSL -O "${release}/cosmium-linux-x86_64.tar.gz"
curl -fsSL -O "${release}/SHA256SUMS"
curl -fsSL -O "${release}/cosmium-browser-linux-x86_64.tar.gz.sha256"
grep cosmium-linux-x86_64.tar.gz SHA256SUMS | sha256sum -c -
sha256sum -c cosmium-browser-linux-x86_64.tar.gz.sha256

mv cosmium-browser-linux-x86_64.tar.gz browser.tar.gz
tar -xzf cosmium-linux-x86_64.tar.gz
mv cosmium-linux-x86_64 cosmium
chmod +x cosmium

mkdir source
curl -fsSL "https://github.com/maulanasdqn/cosmium/archive/refs/tags/${version}.tar.gz" | tar -xz -C source --strip-components=1
mkdir profiles
cp source/profiles/*.json profiles/
rm -f profiles/schema.json

cp "${here}/Dockerfile" "${here}/start.sh" .
docker build -t "kilat-cosmium:${tag}" .
echo "Built kilat-cosmium:${tag}."
