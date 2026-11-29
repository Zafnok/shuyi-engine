#!/usr/bin/env bash
# Holds site/static/install.sh to HTTPS through redirects (ticket 3562),
# against scripts/install-redirect-servers.py: HTTPS, then plain HTTP,
# then HTTPS again, with the test's own certificate trusted through
# CURL_CA_BUNDLE. An unrestricted curl must reach the plain HTTP server
# (the control); the script must fail, and nothing may reach it.
#
# Usage: bash scripts/install-redirect-test.sh <install.sh> <version>
# Needs python3, openssl and curl; binaries.yml runs it on Linux.

set -u
script="$1"
version="$2"
servers="$(cd "$(dirname "$0")" && pwd)/install-redirect-servers.py"
d=$(mktemp -d)
cd "$d"
openssl req -x509 -newkey rsa:2048 -nodes -keyout key.pem -out cert.pem -days 1 \
  -subj /CN=localhost -addext subjectAltName=DNS:localhost 2> /dev/null
python3 "$servers" cert.pem key.pem 2> servers.log &
server=$!
trap 'kill $server' EXIT
for _ in $(seq 40); do
  code=$(curl -s --cacert cert.pem -o /dev/null -w '%{http_code}' https://localhost:18443/ping || true)
  [ "$code" = 302 ] && break
  sleep 0.25
done
# The control: an unrestricted curl follows the chain through plain HTTP.
curl -fsSL --cacert cert.pem https://localhost:18443/control -o /dev/null
if ! grep -qx /control contacted 2> /dev/null; then
  echo "::error::the test's HTTPS server did not redirect to plain HTTP"
  exit 1
fi
rm contacted
if CURL_CA_BUNDLE="$d/cert.pem" SHUYI_INSTALL_FROM=https://localhost:18443 sh "$script" --version "$version" 2> err.txt; then
  echo "::error::install.sh followed a redirect to plain HTTP"
  exit 1
fi
cat err.txt
if [ -e contacted ]; then
  echo "::error::install.sh reached the plain HTTP address: $(cat contacted)"
  exit 1
fi
echo "refused, and the plain HTTP address was never contacted"
