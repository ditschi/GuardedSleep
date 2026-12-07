#!/usr/bin/env bash
# Test certificates for the dev, e2e and gate signaling servers (openspec add-offline-lan, design
# "TLS for the test servers"). Writes only into target/dev-tls/ (git-ignored, never committed,
# AGENTS.md section 7.7):
#   ca.crt / ca.key      the test CA, kept between runs so an Android debug build can trust ca.crt
#   leaf.crt / leaf.key  a fresh leaf per call, signed by the CA
# The leaf names localhost, 127.0.0.1, ::1, 10.0.2.2 (the emulator's alias of the host) and the
# private LAN addresses of this machine, so a phone on the Wi-Fi can reach it too.
# Usage: scripts/dev-tls-cert.sh [out-dir]   (prints the out dir)
# openssl CLI: https://docs.openssl.org/3.0/man1/openssl-x509/
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/target/dev-tls}"
mkdir -p "$OUT"
command -v openssl >/dev/null 2>&1 || { echo "dev-tls-cert: openssl is required" >&2; exit 1; }

if [ ! -s "$OUT/ca.crt" ] || [ ! -s "$OUT/ca.key" ]; then
  (umask 077; openssl ecparam -name prime256v1 -genkey -noout -out "$OUT/ca.key")
  openssl req -x509 -new -key "$OUT/ca.key" -sha256 -days 3650 -subj "/CN=GuardedSleep dev test CA" \
    -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign" \
    -out "$OUT/ca.crt"
fi

# Private LAN addresses (RFC 1918) of this machine, when `hostname -I` exists.
lan_ips="$( (hostname -I 2>/dev/null || true) | tr ' ' '\n' | grep -E '^(10\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.)' || true)"
san="DNS:localhost,IP:127.0.0.1,IP:::1,IP:10.0.2.2"
for ip in $lan_ips; do san="$san,IP:$ip"; done

(umask 077; openssl ecparam -name prime256v1 -genkey -noout -out "$OUT/leaf.key")
ext="$(mktemp)"
trap 'rm -f "$ext" "$OUT/leaf.csr" "$OUT/ca.srl"' EXIT
printf 'subjectAltName=%s\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\n' "$san" >"$ext"
openssl req -new -key "$OUT/leaf.key" -subj "/CN=localhost" -out "$OUT/leaf.csr"
openssl x509 -req -in "$OUT/leaf.csr" -CA "$OUT/ca.crt" -CAkey "$OUT/ca.key" -CAcreateserial \
  -days 30 -sha256 -extfile "$ext" -out "$OUT/leaf.crt" 2>/dev/null
echo "$OUT"
