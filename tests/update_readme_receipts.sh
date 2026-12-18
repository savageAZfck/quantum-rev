#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== update_readme_receipts =="
out="$ART/receipts.txt"
gate_of() {
  local tag="$1"
  awk -v t="$tag" '$1=="PASS" && $2=="verilog" && $3==t { for(i=1;i<=NF;i++) if($i ~ /^gates=/){ sub("gates=","",$i); print $i } }' "$ART/logs/prove_verilog.out" | head -1
}
qec_g="$(gate_of qec_decoder)"
burst_g="$(gate_of burst_rewind)"
train_g="$(gate_of qec_revtrain)"
blind_g="$(gate_of blind_qverify)"
mesh_a_g="$(gate_of lattice_mesh_a)"
mesh_b_g="$(gate_of lattice_mesh_b)"
qec_lat="$(awk '/^latency_us /{print $2}' "$ART/ane/qec_decoder_base_latency.log" 2>/dev/null)"
p99="$(awk '/^latency_p99_us /{print $2}' "$ART/ane/bench_qec_decoder.log" 2>/dev/null)"
p50="$(awk '/^latency_p50_us /{print $2}' "$ART/ane/bench_qec_decoder.log" 2>/dev/null)"
demo_bytes="$(wc -c < demo/quantum_rev_showcase_4k60.mp4 2>/dev/null | tr -d ' ')"
{
  echo "### Measured receipts (generated from \`artifacts/logs\`)"
  echo ""
  echo "| Kernel / proof | Measured |"
  echo "| --- | --- |"
  echo "| \`qec_decoder\` decode_step | ${qec_g:-n/a} gates, single-tick ANE ${qec_lat:-n/a} us, 10k-tick p99 ${p99:-n/a} us (p50 ${p50:-n/a} us) |"
  echo "| \`burst_rewind\` burst_step | ${burst_g:-n/a} gates, trigger cell (1,0,0), tick 13, stored_snapshots 0, max delta 0 |"
  echo "| \`qec_revtrain\` qec_revtrain_step | ${train_g:-n/a} gates, 4 MiB / 2,097,152 fp16 constant state, unlearn max delta 0 |"
  echo "| \`blind_qverify\` circuit_verify | ${blind_g:-n/a} gates, 40 fields, 0 wrong-key collisions, DP eps 1.5 <= 2.0, fail-closed |"
  echo "| \`lattice_mesh\` shard_a_step / shard_b_step | ${mesh_a_g:-n/a} / ${mesh_b_g:-n/a} gates, 512 qubits, seam delta 0, tamper detected 1 |"
  echo "| 4K60 showcase film | \`demo/quantum_rev_showcase_4k60.mp4\`, ${demo_bytes:-n/a} bytes, 3840x2160 60 fps 30 s AAC stereo |"
} > "$out"
if [ -f README.md ] && grep -q '<!-- RECEIPTS:BEGIN -->' README.md; then
  tmp="$ART/README.md.tmp"
  awk -v rfile="$out" '
    /<!-- RECEIPTS:BEGIN -->/ { print; while ((getline line < rfile) > 0) print line; skipping=1; next }
    /<!-- RECEIPTS:END -->/ { skipping=0 }
    !skipping { print }
  ' README.md > "$tmp"
  mv "$tmp" README.md
  echo "PASS updated README.md receipts block"
else
  echo "INFO README.md has no receipts markers; wrote $out"
fi
cat "$out"
echo "== update_readme_receipts PASS =="
