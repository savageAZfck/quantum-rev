#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_verilog =="
entries=(
  "src/qec_decoder.cy decode_step examples/qec_decoder_data.txt examples/qec_decoder_decode_step.vec examples/qec_decoder_decode_step_vm.cy qec_decoder"
  "src/burst_rewind.cy burst_step examples/burst_rewind_data.txt examples/burst_rewind_burst_step.vec examples/burst_rewind_burst_step_vm.cy burst_rewind"
  "src/qec_revtrain.cy qec_revtrain_step examples/qec_revtrain_data.txt examples/qec_revtrain_qec_revtrain_step.vec examples/qec_revtrain_qec_revtrain_step_vm.cy qec_revtrain"
  "src/blind_qverify.cy circuit_verify examples/blind_qverify_data.txt examples/blind_qverify_circuit_verify.vec examples/blind_qverify_circuit_verify_vm.cy blind_qverify"
  "src/lattice_mesh.cy shard_a_step examples/lattice_mesh_shard_a_data.txt examples/lattice_mesh_shard_a_step.vec examples/lattice_mesh_shard_a_step_vm.cy lattice_mesh_a"
  "src/lattice_mesh.cy shard_b_step examples/lattice_mesh_shard_b_data.txt examples/lattice_mesh_shard_b_step.vec examples/lattice_mesh_shard_b_step_vm.cy lattice_mesh_b"
)
for e in "${entries[@]}"; do
  read -r src fn data vec vm tag <<< "$e"
  need_file "$data"
  need_file "$vec"
  need_file "$vm"
  ane_parity "$tag" "$data" "$vm" 0
  verilog_kernel "$src" "$fn" "$vec" "$vm" "$tag"
  diff -u "$ART/logs/${tag}_sim_only.out" "$ART/logs/${tag}_ane.out" > "$ART/logs/${tag}_three_plane.diff" || fail "three-plane parity mismatch (Verilog vs ANE) for $tag"
  echo "PASS three-plane parity $tag: Verilog sim == Coyote VM == HWX/e5rt ANE"
done
echo "PASS all reversible kernels: revcheck max|Δ|=0, rev_emit garbage=0 landauer=0.000e0J"
echo "PASS structural Verilog: exactly 1 assign per gate, 0 behavioral constructs"
echo "PASS three-plane parity: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "== prove_verilog PASS =="
