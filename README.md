# quantum-rev

Exact-reversible quantum error correction (QEC) kernels for cryogenic and near-quantum control stacks. The repository is a standalone, pure-Rust + `coyote-apple` (`.cy`) proof-and-demo bundle:

- a sub-150 µs surface-code syndrome decoder with a 3D space-time lattice,
- a zero-checkpoint cosmic-ray phonon burst rewind engine on a 3D `2x2x2` substrate,
- a 4 MiB constant-memory online Pauli/crosstalk noise calibrator,
- a blind verifiable quantum cloud protocol (`circuit_verify` + `blind_release`) with garbled circuits and differential privacy,
- a 512-qubit dual-shard lattice mesh with a SHA-256 mutual witness.

Every reversible map is generated deterministically from `tools/gen_quantum.rs`, checked with `coyote-apple check`, `coyote-apple revcheck --tol 0`, `coyote-apple rev_emit`, structural Verilog emission, and three-plane parity (`Verilog sim == Coyote VM == HWX/e5rt ANE`).

## Constraints

- Zero Python, zero CoreML, zero external scientific libraries.
- Pure Rust (`rustc` / `cargo`) and `coyote-apple` `.cy` kernels.
- `ffmpeg` is used only for final MP4 encoding and decode verification of the showcase videos.
- ANE execution uses the local `mil_infer` crate through bare `HWX`/`e5rt` graphs with wired `IOSurface` buffers (`external_model_runtime 0`).
- Generator-first: do not hand-edit `src/*.cy`, `examples/*`, fixtures, VM wrappers, or the 4 MiB state binary. Run `make gen`.

## Toolchain

- Rust (`rustc`, `cargo`) on macOS with Apple Neural Engine / `e5rt` support.
- `coyote-apple` at `$HOME/coyote-apple/target/release/coyote-apple`, overridable with `COYOTE=...`.
- `ffmpeg`, or set `FFMPEG=...`. The Makefile also finds the local imageio-ffmpeg binary.
- `swift` only if font atlases need regeneration (`make fonts`).

## Build and prove

```sh
make gen                  # regenerate .cy kernels, fixtures, vectors, VM wrappers, 4 MiB state
make prove_qec_decoder
make prove_burst_rewind
make prove_qec_revtrain
make prove_blind_qverify
make prove_lattice_mesh
make prove_ane_latency
make prove_verilog
make demo                 # renders 4K60 master and checks it
make demo_1080            # transcodes 1080p30 deliverable and checks it
make prove_demo_hq
make prove_demo
make audit_bundle
make verify_audit
make prove                # runs every proof target end-to-end and updates receipts below
```

`make prove` runs all proof targets, updates the measured receipts block in this README from `artifacts/`, builds the audit bundle, verifies it offline with `shasum -a 256 -c`, and fails on any missing assertion or parity mismatch.

## Kernels

| Module | Function(s) | Purpose | Key invariants |
| --- | --- | --- | --- |
| `src/qec_decoder.cy` | `decode_step`, `syndrome_corrector` | 32-lane distance-3 rotated surface-code decoder on a 3D space-time syndrome lattice, 48 QEC cycles | `energy_initial 132`, `syndrome_step_delta 0`, `syndrome_corrector_delta 0`, `energy_final 132`, `logical_drift 0`, `rewind_max_delta 0`, single-tick and 10k-tick p99 `< 150 µs` |
| `src/burst_rewind.cy` | `burst_step`, `dynamical_decoupling_gate` | 40-lane 3D `2x2x2` substrate with quasiparticle, phonon, T1 and burst cells | trigger cell `(1, 0, 0)` at tick `13`, 11-cycle `uncall` rewind, `stored_snapshots 0`, `rewind_max_delta 0` |
| `src/qec_revtrain.cy` | `qec_revtrain_step` | 24-lane online fit of 8 Pauli and 8 crosstalk drift cells on a constant 4 MiB (`2,097,152` fp16) wired e5rt state | SALC / TV fit, cost `180 -> 12`, skips `4 -> 0`, sharpness `2 -> 26`, `unlearn_max_delta 0`, `birth_noise_params_restored 1`, `qec_graph_identity_ok 1` |
| `src/blind_qverify.cy` | `circuit_verify`, `blind_release` | 40-field Yao garbled circuit with trap-qubit fidelity and stabilizer witness | `enc_wrong_key_collisions 0`, DP releases `0.5 x 3` compose to `ε = 1.5 <= 2.0`, over-budget fails closed (`rc=1`), `unlearn_max_delta 0` |
| `src/lattice_mesh.cy` | `shard_a_step`, `shard_b_step` | 512 qubits in two 256-lane shards with a 32-lane seam | SHA-256 mutual witness, `seam_state_max_delta 0`, single-bit tamper rejected, both-shard ANE parity |

## Showcase

- `demo/quantum_rev_showcase_4k60.mp4`: 3840x2160, 60 fps, 30 s, H.264 High + AAC stereo 48 kHz.
- `demo/quantum_rev_showcase.mp4`: 1920x1080, 30 fps, 30 s, transcoded from the 4K master.
- The renderer is pure Rust (`demo/render_hq.rs`, `demo/hq/*.rs`). `ffmpeg` performs only the final encode and decode checks.

## Receipts

<!-- RECEIPTS:BEGIN -->
### Measured receipts (generated from `artifacts/logs`)

| Kernel / proof | Measured |
| --- | --- |
| `qec_decoder` decode_step | 127463 gates, single-tick ANE 44.916 us, 10k-tick p99 128.125 us (p50 85.458 us) |
| `burst_rewind` burst_step | 179070 gates, trigger cell (1,0,0), tick 13, stored_snapshots 0, max delta 0 |
| `qec_revtrain` qec_revtrain_step | 55173 gates, 4 MiB / 2,097,152 fp16 constant state, unlearn max delta 0 |
| `blind_qverify` circuit_verify | 62205 gates, 40 fields, 0 wrong-key collisions, DP eps 1.5 <= 2.0, fail-closed |
| `lattice_mesh` shard_a_step / shard_b_step | 232320 / 232320 gates, 512 qubits, seam delta 0, tamper detected 1 |
| 4K60 showcase film | `demo/quantum_rev_showcase_4k60.mp4`, 15036682 bytes, 3840x2160 60 fps 30 s AAC stereo |
<!-- RECEIPTS:END -->

## Honest scope

- The `.cy` kernels are exact-integer linear reversible maps over their declared fields. `coyote-apple check`, `revcheck --tol 0` (`max|Δ| 0.000000`), `rev_emit` (`garbage_bits_max 0`, `landauer_floor_joules 0.0`), and three-plane parity are verified for the functions and fixtures named in `tests/prove_verilog.sh`.
- The QEC decoder runs a distance-3 rotated surface-code availability model with 9 data qubits, 4 X + 4 Z stabilizers, 8 decoder cells, and a discrete quadratic invariant. It is not a full logical-qubit fault-tolerance simulation.
- The burst model uses a `2x2x2` substrate and deterministic lattice rules; trigger timing, cell coordinates, and rewind deltas are measured from the generated `.cy` run, not inferred from hardware telemetry.
- `qec_revtrain` fits the declared 8 Pauli and 8 crosstalk drift cells on the generated 4 MiB state. The weighted fit and SALC/TV objectives are exact integers inside the reversible map; host-side reporting summarizes those fields.
- `blind_qverify` implements a deterministic Yao garbled-circuit model of `circuit_verify` and `blind_release` over 40 fields. The `@dp` privacy schedule is checked by the local `coyote-apple` tooling; it is not a claim about deployed cloud infrastructure.
- `lattice_mesh` checks a 512-qubit dual-shard construction with a 32-lane seam and SHA-256 mutual witnesses. The single-bit tamper probe is a local witness negative test.
- ANE latency values are measured on this Mac's bare `HWX`/`e5rt` path with wired `IOSurface` buffers and `external_model_runtime 0`. They are machine- and OS-dependent; rerun `make prove_ane_latency` for this host.
- The showcase video is an explanatory film rendered from generator outputs and measured receipts. It is not a recording of external quantum hardware.
- No Python, CoreML, or external scientific library is used anywhere in the build, proofs, generator, witnesses, Verilog path, or renderer. `ffmpeg` is used strictly for final MP4 encoding and decode validation.
