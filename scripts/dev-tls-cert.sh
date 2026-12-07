#!/usr/bin/env bash
# Test certificates for the dev, e2e and gate signaling servers (openspec add-offline-lan, design
# "TLS for the test servers"). Writes only into target/dev-tls/ (git-ignored, never committed,
# AGENTS.md section 7.7):
#   ca.crt / ca.key      the test CA (name-constrained, 90 days), kept between runs so an Android debug
#                        build can trust ca.crt
#   leaf.crt / leaf.key  a fresh leaf per call, signed by the CA
# The leaf names localhost, 127.0.0.1, ::1, 10.0.2.2 (the emulator's alias of the host) and the
# private LAN addresses of this machine (IPv4 RFC 1918 only, which the CA constraints cover), so a
# phone on the Wi-Fi can reach it too.
# Usage: scripts/dev-tls-cert.sh [out-dir]   (prints the out dir; the directory is mode 700, keys 600)
# openssl CLI: https://docs.openssl.org/3.0/man1/openssl-x509/
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/target/dev-tls}"
mkdir -p "$OUT"
chmod 700 "$OUT"
command -v openssl >/dev/null 2>&1 || { echo "dev-tls-cert: openssl is required" >&2; exit 1; }

# The CA key persists on disk (and its certificate is embedded in debug APKs), so the CA is
# constrained: it can only vouch for localhost and private addresses, never a public host name, and
# it lives 90 days. A CA that is missing, expired, about to expire or has no nameConstraints (an older
# unconstrained one) is replaced, and the leaf below is re-issued anyway.
# nameConstraints: https://docs.openssl.org/3.0/man5/x509v3_config/#name-constraints
ca_ok() {
  [ -s "$OUT/ca.crt" ] && [ -s "$OUT/ca.key" ] \
    && openssl x509 -in "$OUT/ca.crt" -noout -checkend 86400 >/dev/null 2>&1 \
    && openssl x509 -in "$OUT/ca.crt" -noout -text 2>/dev/null | grep -q "X509v3 Name Constraints"
}
if ! ca_ok; then
  rm -f "$OUT/ca.crt" "$OUT/ca.key"
  (umask 077; openssl ecparam -name prime256v1 -genkey -noout -out "$OUT/ca.key")
  openssl req -x509 -new -key "$OUT/ca.key" -sha256 -days 90 -subj "/CN=GuardedSleep dev test CA" \
    -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign" \
    -addext "nameConstraints=critical,permitted;DNS:localhost,permitted;IP:127.0.0.0/255.0.0.0,permitted;IP:10.0.0.0/255.0.0.0,permitted;IP:172.16.0.0/255.240.0.0,permitted;IP:192.168.0.0/255.255.0.0,permitted;IP:::1/ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff" \
    -out "$OUT/ca.crt"
fi
chmod 600 "$OUT/ca.key"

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
chmod 600 "$OUT/leaf.key"
echo "$OUT"
