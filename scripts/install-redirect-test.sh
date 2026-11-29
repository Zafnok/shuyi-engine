#!/usr/bin/env bash
# Holds site/static/install.sh to HTTPS through redirects (ticket 3562):
# a local HTTPS server, with its own certificate (trusted through
# CURL_CA_BUNDLE), sends every request on to a plain HTTP one that
# records each request it gets. An unrestricted curl must reach it (the
# control); the script must fail, and nothing may reach it.
#
# Usage: bash scripts/install-redirect-test.sh <install.sh> <version>
# Needs python3, openssl and curl; binaries.yml runs it on Linux.

set -u
script="$1"
version="$2"
d=$(mktemp -d)
cd "$d"
openssl req -x509 -newkey rsa:2048 -nodes -keyout key.pem -out cert.pem -days 1 \
  -subj /CN=localhost -addext subjectAltName=DNS:localhost 2> /dev/null
cat > servers.py << 'PY'
import http.server, ssl, threading

class Plain(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        with open("contacted", "a") as f:
            f.write(self.path + "\n")
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"plain http")

class Redirect(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(302)
        self.send_header("Location", "http://localhost:18080" + self.path)
        self.end_headers()

plain = http.server.HTTPServer(("localhost", 18080), Plain)
tls = http.server.HTTPServer(("localhost", 18443), Redirect)
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain("cert.pem", "key.pem")
tls.socket = ctx.wrap_socket(tls.socket, server_side=True)
threading.Thread(target=plain.serve_forever, daemon=True).start()
tls.serve_forever()
PY
python3 servers.py 2> servers.log &
server=$!
trap 'kill $server' EXIT
for _ in $(seq 40); do
  code=$(curl -s --cacert cert.pem -o /dev/null -w '%{http_code}' https://localhost:18443/ping || true)
  [ "$code" = 302 ] && break
  sleep 0.25
done
# The control: an unrestricted curl follows the redirect to plain HTTP.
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
