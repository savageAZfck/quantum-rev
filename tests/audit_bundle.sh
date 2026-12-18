#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== audit_bundle =="
AUD="$ROOT/artifacts/audit"
rm -rf "$AUD"
mkdir -p "$AUD/artifacts/logs" "$AUD/artifacts/certs" "$AUD/artifacts/ane" "$AUD/src" "$AUD/tests" "$AUD/tools"
cp README.md Makefile "$AUD/" 2>/dev/null || true
cp src/*.cy "$AUD/src/" 2>/dev/null || true
cp tests/*.sh "$AUD/tests/" 2>/dev/null || true
cp tools/gen_quantum.rs tools/quantum_witness.rs tools/sha256.rs "$AUD/tools/" 2>/dev/null || true
cp artifacts/logs/*.log "$AUD/artifacts/logs/" 2>/dev/null || true
[ -f "$ART/receipts.txt" ] && cp "$ART/receipts.txt" "$AUD/artifacts/receipts.txt"
cp artifacts/certs/*.json "$AUD/artifacts/certs/" 2>/dev/null || true
cp artifacts/ane/*.log "$AUD/artifacts/ane/" 2>/dev/null || true
cat > "$AUD/README.txt" <<'EOF'
quantum-rev audit bundle
Offline verification: cd artifacts/audit && shasum -a 256 -c SHA256SUMS.txt
Contents: README.md, Makefile, src/*.cy, tests/*.sh, tools (generator + witness + SHA-256), proof logs, ANE logs, energy certificates, receipts.
No Python and no CoreML are used. ffmpeg is used only for final MP4 encoding and decode checks.
EOF
(
  cd "$AUD"
  find . -type f ! -name SHA256SUMS.txt -print0 | sort -z | xargs -0 shasum -a 256 > SHA256SUMS.txt
)
files="$(wc -l < "$AUD/SHA256SUMS.txt" | tr -d ' ')"
echo "audit_bundle_dir artifacts/audit files=$files"
echo "audit_sha256sums artifacts/audit/SHA256SUMS.txt"
echo "result ok"
echo "== audit_bundle PASS =="
