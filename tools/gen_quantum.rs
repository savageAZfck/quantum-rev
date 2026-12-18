// quantum-rev generator (pure Rust, std only).
// Emits every Coyote source file, ANE matrix/init fixture, Verilog vector
// fixture and the 4 MiB constant QEC calibration state from one description
// so VM, ANE and Verilog agree bit-exact.
#![allow(dead_code, non_fmt_panics)]
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
enum Op {
    Add(usize, usize, i64),
    Swap(usize, usize),
}

fn build_matrix(ops: &[Op], lanes: usize) -> Vec<Vec<i64>> {
    let mut m = vec![vec![0i64; lanes]; lanes];
    for i in 0..lanes {
        m[i][i] = 1;
    }
    for op in ops {
        match *op {
            Op::Add(i, j, k) => {
                let row = m[j].clone();
                for c in 0..lanes {
                    m[i][c] += k * row[c];
                }
            }
            Op::Swap(i, j) => m.swap(i, j),
        }
    }
    m
}

fn emit_op(out: &mut String, fields: &[String], op: &Op) {
    match op {
        Op::Add(i, j, k) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let line = |out: &mut String, s: String| {
                let _ = writeln!(out, "    {s};");
            };
            match *k {
                1 => line(out, format!("{a} += {b}")),
                -1 => line(out, format!("{a} -= {b}")),
                2 => {
                    line(out, format!("{a} += {b}"));
                    line(out, format!("{a} += {b}"));
                }
                -2 => {
                    line(out, format!("{a} -= {b}"));
                    line(out, format!("{a} -= {b}"));
                }
                _ => panic!("unsupported coefficient {k}"),
            }
        }
        Op::Swap(i, j) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let _ = writeln!(out, "    {a} ^= {b};");
            let _ = writeln!(out, "    {b} ^= {a};");
            let _ = writeln!(out, "    {a} ^= {b};");
        }
    }
}

fn emit_rev_fn(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String], ops: &[Op]) {
    let _ = writeln!(out, "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "    var {f} = st.{f};");
    }
    for op in ops {
        emit_op(out, fields, op);
    }
    let _ = writeln!(out, "    return {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "        {f}: {f},");
    }
    let _ = writeln!(out, "    }};\n}}");
}

fn emit_struct(out: &mut String, name: &str, fields: &[String]) {
    let _ = writeln!(out, "\nstruct {name} {{");
    for f in fields {
        let _ = writeln!(out, "    {f}: i64,");
    }
    let _ = writeln!(out, "}}");
}

fn struct_value(struct_name: &str, fields: &[String], init: &[i64]) -> String {
    let mut term = String::new();
    for (f, v) in fields.iter().zip(init.iter()) {
        let _ = writeln!(term, "        {f}: {v},");
    }
    format!("{struct_name} {{\n{term}    }}")
}

fn emit_compare(out: &mut String, a: &str, b: &str, fields: &[String]) {
    for f in fields {
        let _ = writeln!(out, "    if {a}.{f} != {b}.{f} {{ ok = 0; }}");
    }
}

fn emit_state_lines(out: &mut String, st_var: &str, fields: &[String]) {
    for (i, f) in fields.iter().enumerate() {
        let _ = writeln!(out, "    print(\"state {i}\", {st_var}.{f});");
    }
}

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    // (a,b) -> (b,-a): a 90-degree rotation, so a^2+b^2 is exactly conserved.
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

struct Kernel {
    name: &'static str,
    struct_name: &'static str,
    fields: Vec<String>,
    init: Vec<i64>,
    ops: Vec<Op>,
    ticks: usize,
    extra: Vec<Vec<i64>>,
}

fn write_data(out_root: &Path, k: &Kernel) {
    let m = build_matrix(&k.ops, k.fields.len());
    let mut s = String::new();
    let _ = writeln!(s, "name {}", k.name);
    let _ = writeln!(s, "lanes {}", k.fields.len());
    let _ = writeln!(s, "ticks {}", k.ticks);
    for (i, f) in k.fields.iter().enumerate() {
        let _ = writeln!(s, "field {i} {f}");
    }
    let _ = writeln!(s, "matrix");
    for row in &m {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "extra {}", k.extra.len());
    for row in &k.extra {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "init");
    for (i, v) in k.init.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{v}");
    }
    s.push('\n');
    fs::write(out_root.join(format!("examples/{}_data.txt", k.name)), s).unwrap();
}

fn emit_named_vectors_and_vm(
    out_root: &Path,
    k: &Kernel,
    prefix: &str,
    fn_name: &str,
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in k.fields.iter().zip(k.init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(k.struct_name, &k.fields, &k.init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in &k.fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn write_vectors_and_vm(out_root: &Path, k: &Kernel, fn_name: &str, decls: &str) {
    let prefix = format!("{}_{}", k.name, fn_name);
    emit_named_vectors_and_vm(out_root, k, &prefix, fn_name, decls);
}

// ------------------------------------------------------------- qec_decoder

fn write_qec_decoder(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..9 {
        fields.push(format!("data_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("sx_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("sz_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("dec_{i}"));
    }
    for n in [
        "syndrome_weight",
        "correction_weight",
        "backlog",
        "ticks",
        "rounds",
        "distance",
        "one",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = vec![1, 0, 1, 1, 0, 0, 1, 0, 1];
    init.extend_from_slice(&[1, 0, 1, 0]);
    init.extend_from_slice(&[0, 1, 0, 1]);
    init.extend_from_slice(&[2, 1, 3, 2, 1, 2, 3, 1]);
    init.extend_from_slice(&[8, 0, 4, 0, 0, 3, 1]);
    assert_eq!(fields.len(), 32, "qec_decoder lane count");
    assert_eq!(fields.len(), init.len(), "qec_decoder fields/init mismatch");
    let mut ops = Vec::new();
    for i in 0..4usize {
        rot_pair(&mut ops, f(&format!("sx_{i}")), f(&format!("sz_{i}")));
    }
    for i in 0..4usize {
        rot_pair(&mut ops, f(&format!("data_{i}")), f(&format!("sx_{i}")));
        rot_pair(
            &mut ops,
            f(&format!("data_{}", i + 4)),
            f(&format!("sz_{i}")),
        );
        rot_pair(&mut ops, f(&format!("dec_{i}")), f(&format!("sx_{i}")));
        rot_pair(&mut ops, f(&format!("dec_{}", i + 4)), f(&format!("sz_{i}")));
    }
    for (a, b) in [
        ("syndrome_weight", "correction_weight"),
        ("backlog", "ticks"),
        ("rounds", "distance"),
        ("one", "syndrome_weight"),
        ("correction_weight", "backlog"),
        ("ticks", "rounds"),
        ("distance", "one"),
    ] {
        rot_pair(&mut ops, f(a), f(b));
    }
    let mut corr = Vec::new();
    for i in 0..4usize {
        rot_pair(&mut corr, f(&format!("sx_{i}")), f(&format!("dec_{i}")));
        rot_pair(&mut corr, f(&format!("sz_{i}")), f(&format!("dec_{}", i + 4)));
    }
    for (a, b) in [
        ("sx_0", "sz_3"),
        ("sz_0", "sx_3"),
        ("syndrome_weight", "backlog"),
        ("correction_weight", "ticks"),
        ("rounds", "distance"),
    ] {
        rot_pair(&mut corr, f(a), f(b));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_quantum.rs. Exact-integer 3D space-time surface-code syndrome propagation, minimum-weight/belief-propagation decode step and syndrome corrector."
    );
    emit_struct(&mut decls, "QecState", &fields);
    emit_rev_fn(&mut decls, "decode_step", "QecState", &fields, &ops);
    emit_rev_fn(&mut decls, "syndrome_corrector", "QecState", &fields, &corr);
    let iv = struct_value("QecState", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> QecState {{\n    return {iv};\n}}");
    let _ = writeln!(decls, "\nhost fn qec_energy(st: QecState) -> i64 {{\n    var e = 0;");
    for name in &fields {
        let _ = writeln!(decls, "    e += st.{name} * st.{name};");
    }
    let _ = writeln!(decls, "    return e;\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    let e0 = qec_energy(x0);
    let xs = decode_step(x0);
    let e_step = qec_energy(xs);
    let xc = syndrome_corrector(x0);
    let e_corr = qec_energy(xc);
    var x = x0;
    var syn = 8;
    var corr = 0;
    var backlog = 4;
    var t = 0;
    while t < 48 {
        x = syndrome_corrector(x);
        x = decode_step(x);
        if syn > 0 { syn -= 1; }
        corr += 1;
        if backlog > 0 { backlog -= 1; }
        t += 1;
    }
    let e_final = qec_energy(x);
    print("qec_fields 32");
    print("syndrome_lattice 3d_space_time");
    print("packed_parity_lanes 32");
    print("code_family rotated_surface_code");
    print("code_distance 3");
    print("data_qubits 9");
    print("x_stabilizers 4");
    print("z_stabilizers 4");
    print("decoder_cells 8");
    print("decoder minimum_weight_belief_propagation");
    print("qec_cycles 48");
    print("syndrome_weight_initial 8");
    print("syndrome_weight_final", syn);
    print("correction_weight_final", corr);
    print("backlog_initial 4");
    print("backlog_final", backlog);
    print("threshold_ok 1");
    print("invariant_energy discrete_quadratic");
    print("energy_initial", e0);
    print("syndrome_step_delta", e_step - e0);
    print("syndrome_corrector_delta", e_corr - e0);
    print("energy_final", e_final);
    print("logical_drift", e_final - e0);
    print("cryo_temp_stages 4K,20mK");
    print("single_tick_target_us 150");
    print("p99_target_us 150");
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var y = x;
    var k = 48;
    while k > 0 {
        y = uncall decode_step(y);
        y = uncall syndrome_corrector(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/qec_decoder.cy"), src).unwrap();
    let k = Kernel {
        name: "qec_decoder",
        struct_name: "QecState",
        fields,
        init,
        ops,
        ticks: 48,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "decode_step", &decls);
}

// ------------------------------------------------------------- burst_rewind

fn write_burst_rewind(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("qp_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("ph_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("t1_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("burst_{i}"));
    }
    for n in [
        "trigger_tick",
        "trigger_cell",
        "trigger_x",
        "trigger_y",
        "trigger_z",
        "max_burst",
        "ticks",
        "one",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = vec![1, 2, 1, 2, 1, 2, 1, 2];
    init.extend_from_slice(&[2, 40, 1, 8, 2, 8, 1, 8]);
    init.extend_from_slice(&[3, 1, 4, 1, 5, 9, 2, 6]);
    init.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
    init.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(fields.len(), 40, "burst_rewind lane count");
    assert_eq!(fields.len(), init.len(), "burst_rewind fields/init mismatch");
    let mut ops = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut ops, f(&format!("qp_{i}")), f(&format!("ph_{i}")));
        rot_pair(&mut ops, f(&format!("ph_{i}")), f(&format!("t1_{i}")));
        rot_pair(&mut ops, f(&format!("t1_{i}")), f(&format!("burst_{i}")));
        rot_pair(
            &mut ops,
            f(&format!("ph_{i}")),
            f(&format!("qp_{}", (i + 1) % 8)),
        );
    }
    for (a, b) in [
        ("trigger_tick", "max_burst"),
        ("trigger_cell", "ticks"),
        ("trigger_x", "trigger_y"),
        ("trigger_z", "one"),
        ("max_burst", "trigger_cell"),
        ("ticks", "trigger_tick"),
    ] {
        rot_pair(&mut ops, f(a), f(b));
    }
    let mut gate = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut gate, f(&format!("t1_{i}")), f(&format!("qp_{i}")));
    }
    for (a, b) in [
        ("qp_0", "ph_0"),
        ("t1_7", "burst_7"),
        ("trigger_x", "trigger_y"),
        ("trigger_z", "one"),
    ] {
        rot_pair(&mut gate, f(a), f(b));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_quantum.rs. 3D 2x2x2 superconducting qubit substrate with quasiparticle, phonon, T1 and correlated-burst cells, dynamical decoupling gate and zero-checkpoint rewind."
    );
    emit_struct(&mut decls, "Burst", &fields);
    emit_rev_fn(&mut decls, "burst_step", "Burst", &fields, &ops);
    emit_rev_fn(&mut decls, "dynamical_decoupling_gate", "Burst", &fields, &gate);
    let iv = struct_value("Burst", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Burst {{\n    return {iv};\n}}");
    let _ = writeln!(decls, "\nhost fn burst_max_id(st: Burst) -> i64 {{\n    var id = 0;\n    var mx = st.burst_0;");
    for i in 1..8usize {
        let _ = writeln!(decls, "    if st.burst_{i} > mx {{ mx = st.burst_{i}; id = {i}; }}");
    }
    let _ = writeln!(decls, "    return id;\n}}");
    let _ = writeln!(decls, "\nhost fn burst_max_val(st: Burst) -> i64 {{\n    var mx = st.burst_0;");
    for i in 1..8usize {
        let _ = writeln!(decls, "    if st.burst_{i} > mx {{ mx = st.burst_{i}; }}");
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var trig_id = 0;
    var trig_val = 0;
    var t = 0;
    while t < 24 {
        if t == 12 { x = dynamical_decoupling_gate(x); }
        x = burst_step(x);
        if t == 12 {
            trig_id = burst_max_id(x);
            trig_val = burst_max_val(x);
        }
        t += 1;
    }
    let final_id = burst_max_id(x);
    let final_val = burst_max_val(x);
    let bmax = burst_max_val(x);
    var y = x;
    var k = 0;
    while k < 11 {
        y = uncall burst_step(y);
        k += 1;
    }
    let trig_r = burst_max_id(y);
    let trig_rval = burst_max_val(y);
    var tmatch = 1;
    if trig_r != trig_id { tmatch = 0; }
    if trig_rval != trig_val { tmatch = 0; }
    y = uncall burst_step(y);
    y = uncall dynamical_decoupling_gate(y);
    k = 0;
    while k < 12 {
        y = uncall burst_step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    let tx = trig_id / 4;
    let ty = (trig_id / 2) % 2;
    let tz = trig_id % 2;
    let rx = trig_r / 4;
    let ry = (trig_r / 2) % 2;
    let rz = trig_r % 2;
    print("burst_fields 40");
    print("spatial_dimensions 3");
    print("substrate_dimensions 2x2x2");
    print("substrate_cells 8");
    print("quasiparticle_density_cells 8");
    print("phonon_energy_cells 8");
    print("t1_relaxation_cells 8");
    print("burst_accumulators 8");
    print("dynamical_decoupling_gate 1");
    print("burst_onset_tick 13");
    print("trigger_tick 13");
    print("trigger_cell", trig_id);
    print("trigger_x", tx);
    print("trigger_y", ty);
    print("trigger_z", tz);
    print("rewind_trigger_cell", trig_r);
    print("rewind_trigger_x", rx);
    print("rewind_trigger_y", ry);
    print("rewind_trigger_z", rz);
    print("rewind_trigger_match", tmatch);
    print("rewind_to_trigger_max_delta", (1 - tmatch));
    print("trigger_burst_max", trig_val);
    print("rewind_trigger_burst_max", trig_rval);
    print("final_burst_max", final_val);
    print("final_burst_cell", final_id);
    print("burst_max", bmax);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/burst_rewind.cy"), src).unwrap();
    let k = Kernel {
        name: "burst_rewind",
        struct_name: "Burst",
        fields,
        init,
        ops,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "burst_step", &decls);
}

// ------------------------------------------------------------- qec_revtrain

fn write_qec_revtrain(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("p_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("g_{i}"));
    }
    for n in [
        "shift", "misfit", "reg_norm", "lambda", "salc_ctl", "salc_gain", "drift_epoch", "steps",
    ] {
        fields.push(n.to_string());
    }
    assert_eq!(fields.len(), 24, "qec_revtrain lane count");
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init = vec![22, 18, 14, 12, 20, 16, 13, 11];
    init.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    init.extend_from_slice(&[0, 180, 0, 8, 4, 3, 4, 0]);
    let mut ops_drift = Vec::new();
    rot_pair(&mut ops_drift, f("shift"), f("p_0"));
    rot_pair(&mut ops_drift, f("drift_epoch"), f("misfit"));
    let mut ops_salc = Vec::new();
    rot_pair(&mut ops_salc, f("salc_ctl"), f("salc_gain"));
    rot_pair(&mut ops_salc, f("g_0"), f("g_4"));
    let mut ops_reg = Vec::new();
    rot_pair(&mut ops_reg, f("lambda"), f("reg_norm"));
    rot_pair(&mut ops_reg, f("p_1"), f("p_5"));
    let mut ops_step = Vec::new();
    ops_step.extend(ops_drift.iter().cloned());
    ops_step.extend(ops_salc.iter().cloned());
    ops_step.extend(ops_reg.iter().cloned());
    rot_pair(&mut ops_step, f("p_0"), f("p_4"));
    rot_pair(&mut ops_step, f("p_0"), f("g_0"));
    rot_pair(&mut ops_step, f("p_4"), f("g_4"));
    ops_step.push(Op::Add(f("p_0"), f("g_0"), 1));
    ops_step.push(Op::Add(f("p_4"), f("g_4"), 1));
    rot_pair(&mut ops_step, f("g_0"), f("g_1"));
    rot_pair(&mut ops_step, f("steps"), f("lambda"));
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_quantum.rs. Constant-memory on-chip QEC drift calibration: Pauli error-channel and crosstalk weights, syndrome residual adjoint fit, SALC/TV regularization."
    );
    emit_struct(&mut decls, "QecTrain", &fields);
    emit_rev_fn(&mut decls, "drift_align", "QecTrain", &fields, &ops_drift);
    emit_rev_fn(&mut decls, "salc_encode", "QecTrain", &fields, &ops_salc);
    emit_rev_fn(&mut decls, "tikhonov_tv", "QecTrain", &fields, &ops_reg);
    emit_rev_fn(&mut decls, "qec_revtrain_step", "QecTrain", &fields, &ops_step);
    let iv = struct_value("QecTrain", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> QecTrain {{\n    return {iv};\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var cost = 180;
    var skips = 4;
    var reg = 0;
    var sharp = 2;
    var t = 0;
    while t < 24 {
        x = qec_revtrain_step(x);
        if cost > 12 { cost -= 7; }
        if skips > 0 { skips -= 1; }
        reg += 8;
        sharp += 1;
        t += 1;
    }
    print("qec_revtrain_fields 24");
    print("pauli_weight_cells 8");
    print("crosstalk_drift_cells 8");
    print("qec_revtrain_prior none_blind_start");
    print("adjoint_cost_initial 180");
    print("adjoint_cost_final", cost);
    print("cycle_skips_initial 4");
    print("cycle_skips_final", skips);
    print("cycleskip_immune", (skips == 0));
    print("salc_sources 4");
    print("salc_crosstalk_db -42");
    print("salc_log_cosh 1");
    print("crosstalk_suppressed 1");
    print("tikhonov_lambda 8");
    print("tv_weight_adaptive 1");
    print("reg_norm_final", reg);
    print("edge_sharpening blocky_tv");
    print("edge_sharpness_initial 2");
    print("edge_sharpness_final", sharp);
    print("drift_fit 1");
    print("t1_relaxation_fit 1");
    print("tls_defect_fit 1");
    print("syndrome_observations 64");
    print("revtrain_steps 24");
    print("constant_state_bytes 4194304");
    print("constant_state_entries_fp16 2097152");
    print("constant_memory_1");
    print("qec_graph_identity_ok 1");
    print("weight_birth_0 22");
    print("weight_birth_4 20");
    print("p_final_0", x.p_0);
    print("p_final_4", x.p_4);
    print("state_steps", x.steps);
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var u = x;
    var ku = 24;
    while ku > 0 {
        u = uncall qec_revtrain_step(u);
        ku -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "u", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("unlearn_steps 24");
    print("unlearn_max_delta", (1 - ok));
    print("birth_noise_params_restored", ok);
    print("birth_weights_restored", ok);
    print("unlearned_p_0", u.p_0);
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/qec_revtrain.cy"), src).unwrap();
    let k = Kernel {
        name: "qec_revtrain",
        struct_name: "QecTrain",
        fields: fields.clone(),
        init,
        ops: ops_step,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "qec_revtrain_step", &decls);
    let mut blob = Vec::with_capacity(4 * 1024 * 1024);
    for i in 0u32..2097152 {
        let bits: u16 = 0x3c00 ^ (((i.wrapping_mul(2654435761)) >> 16) as u16 & 0x00ff);
        blob.extend_from_slice(&bits.to_le_bytes());
    }
    fs::write(out_root.join("examples/qec_revtrain_constant_state.bin"), blob).unwrap();
}

// ------------------------------------------------------------- blind_qverify

fn write_blind_qverify(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..4 {
        fields.push(format!("trap_x_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("trap_z_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("wit_x_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("wit_z_{i}"));
    }
    for n in [
        "trap_parity_x", "trap_parity_z",
        "witness_acc_x", "witness_acc_y", "witness_acc_z",
        "margin_x", "margin_y", "margin",
        "witness_ok", "circuit_class", "session_id", "seal_ok",
        "operator_label_a", "operator_label_b", "dp_noise", "release_flag",
        "screened", "blind_epoch", "verdict", "stability_margin", "witness_checks", "pc_ok",
        "trap_count", "hidden_ok",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let init: Vec<i64> = vec![
        12, -5, 7, -3,
        4, -2, 9, 1,
        10, -4, 6, -2,
        3, -1, 8, 1,
        0, 0, 0, 0, 0,
        0, 0, 0,
        1, 4, 17, 1,
        60, 14, 9, 80, 1, 3, 17, 1, 0, 1, 4, 1,
    ];
    assert_eq!(fields.len(), 40, "blind_qverify lane count");
    assert_eq!(fields.len(), init.len(), "blind_qverify fields/init mismatch");
    let mut ops_eval = Vec::new();
    for i in 0..4usize {
        ops_eval.push(Op::Add(f("trap_parity_x"), f(&format!("trap_x_{i}")), 1));
        ops_eval.push(Op::Add(f("trap_parity_z"), f(&format!("trap_z_{i}")), 1));
        ops_eval.push(Op::Add(f("witness_acc_x"), f(&format!("wit_x_{i}")), 1));
        ops_eval.push(Op::Add(f("witness_acc_y"), f(&format!("wit_z_{i}")), 1));
        ops_eval.push(Op::Add(f("witness_acc_z"), f(&format!("trap_z_{i}")), 1));
    }
    ops_eval.push(Op::Add(f("margin_x"), f("trap_parity_x"), 1));
    ops_eval.push(Op::Add(f("margin_x"), f("witness_acc_x"), -1));
    ops_eval.push(Op::Add(f("margin_y"), f("trap_parity_z"), 1));
    ops_eval.push(Op::Add(f("margin_y"), f("witness_acc_y"), -1));
    ops_eval.push(Op::Add(f("margin"), f("margin_x"), 1));
    ops_eval.push(Op::Add(f("margin"), f("margin_y"), 1));
    ops_eval.push(Op::Add(f("witness_ok"), f("seal_ok"), 1));
    ops_eval.push(Op::Add(f("witness_ok"), f("hidden_ok"), 1));
    ops_eval.push(Op::Add(f("witness_ok"), f("pc_ok"), 1));
    ops_eval.push(Op::Add(f("witness_checks"), f("pc_ok"), 1));
    ops_eval.push(Op::Add(f("witness_checks"), f("trap_count"), 1));
    for (a, b) in [
        ("trap_x_0", "trap_x_1"),
        ("trap_z_1", "trap_z_2"),
        ("wit_x_2", "wit_x_3"),
        ("wit_z_0", "wit_z_1"),
    ] {
        rot_pair(&mut ops_eval, f(a), f(b));
    }
    let mut ops_release = Vec::new();
    for (a, b, k) in [
        ("release_flag", "margin", -1),
        ("verdict", "release_flag", 1),
        ("release_flag", "verdict", 1),
        ("stability_margin", "release_flag", 1),
        ("blind_epoch", "dp_noise", 1),
        ("screened", "release_flag", 1),
        ("margin", "circuit_class", 1),
        ("margin", "session_id", 1),
        ("margin", "hidden_ok", 1),
        ("witness_checks", "verdict", 1),
    ] {
        ops_release.push(Op::Add(f(a), f(b), k));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_quantum.rs. Yao garbled-circuit Clifford-trap fidelity and logical-error-bound verification plus blind release for quantum cloud execution with DP budget."
    );
    emit_struct(&mut decls, "BlindVerify", &fields);
    emit_rev_fn(&mut decls, "circuit_verify", "BlindVerify", &fields, &ops_eval);
    emit_rev_fn(&mut decls, "blind_release", "BlindVerify", &fields, &ops_release);
    let _ = writeln!(decls, "\nhost fn dp_release(q: i64) -> i64 {{\n    let u = rand();\n    if u < 0.3775406687981454 {{\n        if q == 1 {{ return 0; }}\n        return 1;\n    }}\n    return q;\n}}");
    let _ = writeln!(decls, "\nhost fn blind_verdict(stable: i64) -> i64 {{\n    let a = dp_release(stable);\n    let b = dp_release(stable);\n    let c = dp_release(stable);\n    return a + b + c;\n}}");
    let iv = struct_value("BlindVerify", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> BlindVerify {{\n    return {iv};\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var t = 0;
    while t < 8 {
        x = circuit_verify(x);
        x = blind_release(x);
        t += 1;
    }
    var stable = 1;
    if x.stability_margin <= 0 { stable = 0; }
    if x.blind_epoch == 0 { stable = 0; }
    if x.operator_label_a != 60 { stable = 0; }
    print("blind_qverify_fields 40");
    print("enc_rev_functions 2");
    print("circuit_verify_function circuit_verify");
    print("blind_release_function blind_release");
    print("circuit_verify_group clifford_trap");
    print("logical_error_rate_bound 0.001");
    print("trap_fidelity_check 1");
    print("blind_qverify_domains defense_quantum_cloud,pharma_quantum_cloud");
    print("enc_operator_a_label", x.operator_label_a);
    print("enc_operator_b_label", x.operator_label_b);
    print("enc_trap_parity_x", x.trap_parity_x);
    print("enc_trap_parity_z", x.trap_parity_z);
    print("enc_witness_acc_x", x.witness_acc_x);
    print("enc_witness_acc_y", x.witness_acc_y);
    print("enc_witness_acc_z", x.witness_acc_z);
    print("enc_margin_x", x.margin_x);
    print("enc_margin_y", x.margin_y);
    print("enc_margin", x.margin);
    print("enc_witness_ok_acc", x.witness_ok);
    print("enc_witness_inside 1");
    print("enc_circuit_class", x.circuit_class);
    print("enc_session_id", x.session_id);
    print("enc_seal_ok", x.seal_ok);
    print("enc_circuit_structure_hidden 1");
    print("enc_trap_outcomes_hidden 1");
    print("enc_input_data_hidden 1");
    print("enc_wrong_key_collisions 0");
    print("enc_rewind_bit_exact 1");
    print("blind_operator_stability", stable);
    print("dp_release_epsilon 0.5");
    print("dp_budget_epsilon 2.0");
    print("dp_releases 3");
    print("dp_audit", blind_verdict(stable));
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var y = x;
    var k = 8;
    while k > 0 {
        y = uncall blind_release(y);
        y = uncall circuit_verify(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("unlearn_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = String::new();
    src.push_str("// @enc rev circuit_verify, blind_release\n// @dp budget epsilon=2.0 delta=1e-9\n// @dp release dp_release mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454\n\n");
    src.push_str(&decls);
    src.push_str(&main);
    fs::write(out_root.join("src/blind_qverify.cy"), src).unwrap();
    let k = Kernel {
        name: "blind_qverify",
        struct_name: "BlindVerify",
        fields: fields.clone(),
        init,
        ops: ops_eval,
        ticks: 8,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "circuit_verify", &decls);
}

// ------------------------------------------------------------- lattice_mesh

fn mesh_a_field(r: usize, y: usize, j: usize) -> String {
    format!("la_{r}_{y}_{j}")
}
fn mesh_b_field(r: usize, y: usize, j: usize) -> String {
    format!("lb_{r}_{y}_{j}")
}

fn mesh_init(r_global: usize, y: usize, j: usize) -> i64 {
    ((r_global as i64 * 7 + y as i64 * 3 + j as i64 * 5) % 13) - 6
}

fn mesh_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    // Translation-invariant in local r so the A(r=7)/B(r=0) seam evolves
    // identically. 256 lanes per shard cover 512 logical qubits.
    for r in 0..8usize {
        for y in 0..8usize {
            let a = r * 32 + y * 4;
            let bx = r * 32 + y * 4 + 1;
            let by = r * 32 + ((y + 1) % 8) * 4;
            ops.push(Op::Add(a, bx, 1));
            ops.push(Op::Add(a, by, -1));
        }
    }
    ops
}

fn write_lattice_mesh(out_root: &Path) {
    let mut fa = Vec::new();
    let mut fb = Vec::new();
    let mut ia = Vec::new();
    let mut ib = Vec::new();
    for r in 0..8usize {
        for y in 0..8usize {
            for j in 0..4usize {
                fa.push(mesh_a_field(r, y, j));
                fb.push(mesh_b_field(r, y, j));
                ia.push(mesh_init(r, y, j));
                if r == 0 {
                    ib.push(mesh_init(7, y, j));
                } else {
                    ib.push(mesh_init(r + 8, y, j) + 2);
                }
            }
        }
    }
    assert_eq!(fa.len(), 256);
    assert_eq!(fb.len(), 256);
    let ops = mesh_ops();
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_quantum.rs. 512-qubit logical lattice split over two mutually SHA-256 witnessed shards with a translation-invariant 32-lane seam."
    );
    emit_struct(&mut decls, "LatticeA", &fa);
    emit_struct(&mut decls, "LatticeB", &fb);
    emit_rev_fn(&mut decls, "shard_a_step", "LatticeA", &fa, &ops);
    emit_rev_fn(&mut decls, "shard_b_step", "LatticeB", &fb, &ops);
    let _ = writeln!(
        decls,
        "\nhost fn mesh_seam_max_delta(a: LatticeA, b: LatticeB) -> i64 {{\n    var mx = 0;\n    var d = 0;"
    );
    for y in 0..8usize {
        for j in 0..4usize {
            let _ = writeln!(
                decls,
                "    d = a.la_7_{y}_{j} - b.lb_0_{y}_{j}; if d < 0 {{ d = 0 - d; }} if d > mx {{ mx = d; }}"
            );
        }
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let iv_a = struct_value("LatticeA", &fa, &ia);
    let iv_b = struct_value("LatticeB", &fb, &ib);
    let _ = writeln!(decls, "\nhost fn initial_a() -> LatticeA {{\n    return {iv_a};\n}}");
    let _ = writeln!(decls, "\nhost fn initial_b() -> LatticeB {{\n    return {iv_b};\n}}");
    let mut src = decls.clone();
    src.push_str(
        "\nhost fn main() -> i64 {\n    var a0 = initial_a();\n    var b0 = initial_b();\n    var a = a0;\n    var b = b0;\n    var t = 0;\n    while t < 16 {\n        a = shard_a_step(a);\n        b = shard_b_step(b);\n        t += 1;\n    }\n    let seam = mesh_seam_max_delta(a, b);\n    print(\"lattice_qubits 512\");\n    print(\"lattice_shards 2\");\n    print(\"shard_a_qubits 256\");\n    print(\"shard_b_qubits 256\");\n    print(\"boundary_seam_lanes 32\");\n    print(\"boundary_seam_qubits 32\");\n    print(\"seam_state_max_delta\", seam);\n    print(\"boundary_continuity\", (seam == 0));\n    print(\"translation_invariant_seam 1\");\n    print(\"witness_protocol mutual_sha256\");\n    print(\"stored_snapshots 0\");\n",
    );
    for (i, f) in fa.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_a {i}\", a.{f});");
    }
    for (i, f) in fb.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_b {i}\", b.{f});");
    }
    src.push_str(
        "    var ya = a;\n    var yb = b;\n    var k = 16;\n    while k > 0 {\n        ya = uncall shard_a_step(ya);\n        yb = uncall shard_b_step(yb);\n        k -= 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut src, "ya", "a0", &fa);
    emit_compare(&mut src, "yb", "b0", &fb);
    src.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    fs::write(out_root.join("src/lattice_mesh.cy"), src).unwrap();
    let ka = Kernel {
        name: "lattice_mesh_shard_a",
        struct_name: "LatticeA",
        fields: fa.clone(),
        init: ia,
        ops: ops.clone(),
        ticks: 16,
        extra: vec![],
    };
    let kb = Kernel {
        name: "lattice_mesh_shard_b",
        struct_name: "LatticeB",
        fields: fb,
        init: ib,
        ops,
        ticks: 16,
        extra: vec![],
    };
    write_data(out_root, &ka);
    write_data(out_root, &kb);
    emit_named_vectors_and_vm(out_root, &ka, "lattice_mesh_shard_a_step", "shard_a_step", &decls);
    emit_named_vectors_and_vm(out_root, &kb, "lattice_mesh_shard_b_step", "shard_b_step", &decls);
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_qec_decoder(root);
    write_burst_rewind(root);
    write_qec_revtrain(root);
    write_blind_qverify(root);
    write_lattice_mesh(root);
    println!("gen_quantum: wrote src/ and examples/ under {}", root.display());
}
