// QUANTUM-REV HQ demo: cinematic scene drawing (pure Rust, std only).
use crate::gfx::*;

fn panel_header(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, title: &str, sub: &str, accent: Col) {
    c.add_rect(x + 30.0, y + 32.0, 4.0, 30.0, accent, 1.0);
    c.text(x + 48.0, y + 50.0, 26.0, &pre.f_display, title, 0.9, WHITE, 0.98, Align::Left);
    c.text(x + 48.0, y + 78.0, 10.5, &pre.f_medium, sub, 1.2, MUTED, 0.92, Align::Left);
    c.add_rect(x + 30.0, y + 98.0, w - 60.0, 0.8, accent, 0.30);
}

struct RowSpec<'a> {
    label: &'a str,
    value: &'a str,
    vcol: Col,
    vk: f32,
}

fn receipt_row(
    c: &mut Canvas,
    pre: &Pre,
    x: f32,
    right: f32,
    y: f32,
    tl: f32,
    reveal: f32,
    row: &RowSpec,
    accent: Col,
) {
    let p = ease_out_cubic(((tl - reveal) / 0.40).max(0.0));
    if p <= 0.001 {
        return;
    }
    let alpha = p.min(1.0);
    let slide = (1.0 - p) * -12.0;
    c.rrect(x + slide, y + 11.0, 7.0, 7.0, 2.0, accent, 0.95 * alpha);
    c.text(x + 24.0 + slide, y + 20.0, 11.5, &pre.f_medium, row.label, 1.1, [0.62, 0.74, 0.87], 0.95 * alpha, Align::Left);
    c.text(right + slide, y + 20.5, 15.0, &pre.f_mono, row.value, 0.6, row.vcol, row.vk * alpha, Align::Right);
    c.add_rect(x, y + 42.0, right - x, 0.7, accent, 0.14 * alpha);
}

fn bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, accent: Col, marker: Option<f32>) {
    c.rrect(x, y, w, h, h * 0.5, [0.07, 0.11, 0.16], 0.92);
    c.rrect_stroke(x, y, w, h, h * 0.5, 0.8, [0.35, 0.48, 0.60], 0.30);
    let fw = (w * clamp01(frac)).max(0.0);
    if fw > 0.5 {
        c.rrect(x, y, fw.max(h), h, h * 0.5, accent, 0.82);
        c.rrect(x, y, fw.max(h), h * 0.45, h * 0.25, lerp3(accent, [1.0, 1.0, 1.0], 0.35), 0.35);
    }
    if let Some(t) = marker {
        let mx = x + w * clamp01(t);
        c.add_rect(mx - 1.0, y - 4.0, 2.0, h + 8.0, [1.0, 1.0, 1.0], 0.85);
    }
}

fn draw_stars(c: &mut Canvas, pre: &Pre, t: f32) {
    for s in &pre.stars {
        let tw = 0.62 + 0.38 * (t * s.speed + s.phase).sin();
        let col = match s.tint {
            0 => [0.72, 0.86, 1.0],
            1 => [1.0, 0.90, 0.78],
            _ => [0.86, 0.80, 1.0],
        };
        c.glow(s.x, s.y, s.rad * 3.8, col, s.bright * tw * 0.55);
    }
}

fn legend(c: &mut Canvas, pre: &Pre, x: f32, y: f32, col: Col, label: &str, alpha: f32) {
    let w = pre.f_mono.width(9.5, label, 0.8);
    c.text(x - w, y, 9.5, &pre.f_mono, label, 0.8, MUTED, 0.85 * alpha, Align::Left);
    c.glow(x - w - 14.0, y - 4.0, 7.0, col, 0.55 * alpha);
    c.rrect(x - w - 17.0, y - 7.0, 5.0, 5.0, 1.2, col, 0.95 * alpha);
}

fn tag_line(c: &mut Canvas, pre: &Pre, x: f32, y: f32, s: &str, col: Col, alpha: f32) {
    c.tag(x, y, 10.0, &pre.f_mono, s, col, alpha);
}

fn iso(x: f32, y: f32, z: f32, cx: f32, cy: f32, s: f32, rot: f32) -> (f32, f32, f32) {
    let (sn, cs) = rot.sin_cos();
    let xr = x * cs - y * sn;
    let yr = x * sn + y * cs;
    (cx + xr * s, cy + yr * s * 0.42 - z * s * 0.88, yr * 0.55 + z * 0.65)
}

// ------------------------------------------------------------ scene 1: sub-microsecond QEC decoder

pub fn draw_scene1(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A1;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 360.0, PY + 360.0, 420.0, [0.08, 0.28, 0.62], 0.14);

    // Distance-3 rotated surface-code lattice.
    let gx = PX + 140.0;
    let gy = PY + 176.0;
    let step = 138.0f32;
    // Edges between data qubits.
    for j in 0..3 {
        for i in 0..3 {
            let x = gx + i as f32 * step;
            let y = gy + j as f32 * step;
            if i < 2 {
                c.line_a(x, y, x + step, y, [0.38, 0.72, 0.95], 0.42, 1.4);
            }
            if j < 2 {
                c.line_a(x, y, x, y + step, [0.38, 0.72, 0.95], 0.42, 1.4);
            }
        }
    }
    // Stabilizer plaquettes (4 X, 4 Z).
    for j in 0..2 {
        for i in 0..2 {
            let cx = gx + (i as f32 + 0.5) * step;
            let cy = gy + (j as f32 + 0.5) * step;
            let is_x = (i + j) % 2 == 0;
            let col = if is_x { A1 } else { A2 };
            let ph = 0.55 + 0.35 * (tl * 2.3 + (i + j * 2) as f32 * 0.7).sin().abs();
            c.rrect(cx - 48.0, cy - 48.0, 96.0, 96.0, 12.0, mulc(col, 0.10), 0.85);
            c.rrect_stroke(cx - 48.0, cy - 48.0, 96.0, 96.0, 12.0, 1.6, col, 0.40 + 0.40 * ph);
            c.text(cx, cy + 6.0, 14.0, &pre.f_display, if is_x { "X" } else { "Z" }, 0.0, col, 0.92, Align::Center);
        }
    }
    // Data qubits with syndrome flicker.
    for j in 0..3 {
        for i in 0..3 {
            let x = gx + i as f32 * step;
            let y = gy + j as f32 * step;
            let id = i + j * 3;
            let syn = if id == 4 {
                0.25 + 0.75 * (tl * 3.2).sin().abs()
            } else {
                0.35 + 0.25 * (tl * 1.8 + id as f32).sin().abs()
            };
            let col = if id == 4 { A4 } else { [0.70, 0.92, 1.0] };
            c.glow(x, y, 38.0, col, 0.22 + 0.30 * syn);
            c.dot(x, y, 5.5, col, 0.95);
            c.ring(x, y, 14.0, 1.4, col, 0.35 + 0.45 * syn);
            c.text(x + 14.0, y - 12.0, 8.5, &pre.f_mono, &format!("D{id}"), 0.5, [0.62, 0.82, 0.95], 0.85, Align::Left);
        }
    }
    c.tag(gx - 64.0, gy - 44.0, 9.5, &pre.f_mono, "DISTANCE-3 ROTATED SURFACE CODE", [0.78, 0.94, 1.0], 0.92);

    // Decoder cell strip.
    let dx0 = PX + 92.0;
    let dy0 = PY + 548.0;
    c.text(dx0, dy0 - 18.0, 9.5, &pre.f_mono, "LOCAL CELLULAR-AUTOMATON DECODER CELLS", 0.7, [0.72, 0.90, 1.0], 0.90, Align::Left);
    for k in 0..8 {
        let on = 0.35 + 0.65 * (tl * 2.6 + k as f32 * 0.55).sin().abs();
        let xx = dx0 + k as f32 * 72.0;
        c.rrect(xx, dy0, 56.0, 38.0, 8.0, [0.07, 0.13, 0.22], 0.94);
        c.rrect_stroke(xx, dy0, 56.0, 38.0, 8.0, 1.0, accent, 0.30 + 0.50 * on);
        c.add_rect(xx + 8.0, dy0 + 17.0, 40.0 * on, 4.0, accent, 0.35 + 0.50 * on);
        c.text(xx + 28.0, dy0 + 13.0, 8.0, &pre.f_mono, &format!("C{k}"), 0.4, [0.70, 0.88, 1.0], 0.80, Align::Center);
    }

    // Gauges inside viewport.
    let gxr = PX + 704.0;
    let gyr = PY + 152.0;
    c.text(gxr, gyr, 10.0, &pre.f_mono, "CRYOGENIC DECODE BUDGET", 0.8, [0.76, 0.92, 1.0], 0.92, Align::Left);
    c.text(gxr, gyr + 42.0, 9.5, &pre.f_mono, "SINGLE TICK 45.3 / 150 US", 0.7, [0.74, 0.90, 1.0], 0.92, Align::Left);
    bar(c, gxr, gyr + 54.0, 322.0, 11.0, 45.3 / 150.0, A1, Some(1.0));
    c.text(gxr, gyr + 104.0, 9.5, &pre.f_mono, "P99 120.9 / 150 US", 0.7, [0.74, 0.90, 1.0], 0.92, Align::Left);
    bar(c, gxr, gyr + 116.0, 322.0, 11.0, 120.9 / 150.0, A3, Some(1.0));
    c.text(gxr, gyr + 166.0, 9.5, &pre.f_mono, "SYNDROME WEIGHT 8 -> 0 / 48 CYCLES", 0.7, [0.76, 0.96, 0.84], 0.94, Align::Left);
    bar(c, gxr, gyr + 178.0, 322.0, 9.0, 1.0 - smoothstep(0.15, 0.75, tl) * 0.92, A3, None);
    c.text(gxr, gyr + 224.0, 9.5, &pre.f_mono, "BACKLOG 4 -> 0 / ENERGY DELTA 0", 0.7, [0.74, 0.90, 1.0], 0.92, Align::Left);
    c.text(gxr, gyr + 272.0, 9.5, &pre.f_mono, "LANDAUER FLOOR 0.000E0 J", 0.7, A3, 0.94, Align::Left);
    c.text(gxr, gyr + 304.0, 9.5, &pre.f_mono, "GARBAGE BITS 0 / 3-PLANE PARITY", 0.6, [0.74, 0.90, 1.0], 0.90, Align::Left);
    c.text(gxr, gyr + 348.0, 10.0, &pre.f_mono, "127,463 GATES / 32 FIELDS", 0.6, [0.82, 0.94, 1.0], 0.92, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "SUB-MICROSECOND SURFACE-CODE SYNDROME DECODING / ZERO-HEAT LOGIC", [0.78, 0.92, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "X STABILIZER", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A2, "Z STABILIZER", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "9 DATA QUBITS / 8 STABILIZERS / 8 DECODER CELLS / NO BIT ERASURE", [0.70, 0.88, 1.0], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "QEC DECODER", "DISTANCE-3 SURFACE CODE / LOCAL CELLULAR AUTOMATON / ANE E5RT", accent);
    let rows = [
        RowSpec { label: "CODE DISTANCE", value: "3 / 32 PACKED LANES", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "DATA / STABILIZERS", value: "9 / 4 X + 4 Z", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "DECODER CELLS", value: "8 / MW + BP", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "QEC CYCLES", value: "48 / WEIGHT 8 -> 0", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "ENERGY / LOGICAL DRIFT", value: "0 / 0", vcol: A3, vk: 0.98 },
        RowSpec { label: "ANE SINGLE TICK", value: "45.3 US", vcol: A1, vk: 0.98 },
        RowSpec { label: "P99 / 10,000 TICKS", value: "120.9 US", vcol: A3, vk: 0.98 },
        RowSpec { label: "GATES / GARBAGE", value: "127,463 / 0 BITS", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "DECODE LATENCY", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "45.3 / 150 US", 0.8, [0.82, 0.96, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 45.3 / 150.0, accent, Some(1.0));
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "ENERGY 132 / DELTA 0 / LOGICAL DRIFT 0 / BACKLOG 0", 0.5, [0.60, 0.82, 0.94], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "VERILOG == COYOTE VM == HWX ANE / CRYOGENIC THERMAL BUDGET", 0.5, [0.80, 0.93, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "DISTANCE-3 SURFACE CODE / 48 QEC CYCLES / ENERGY DELTA 0 / 45.3 US TICK / P99 120.9 US", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "MINIMUM-WEIGHT BELIEF PROPAGATION + SYNDROME CORRECTOR / 0.000E0 J LANDAUER FLOOR", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 2: cosmic-ray burst rewind

fn burst_signal(tick: f32) -> f32 {
    0.58 - 0.30 * (-tick * 0.075).exp() + 0.12 * (tick * 0.55).sin() * (-tick * 0.050).exp()
        + 0.22 * (-((tick - 13.0) * 0.30).powi(2)).exp()
}

pub fn draw_scene2(c: &mut Canvas, pre: &Pre, tl: f32) {
    let going_back = tl >= 2.6 && tl < 6.4;
    let recovered = tl >= 6.4;
    let accent = if recovered {
        A3
    } else if going_back {
        A2
    } else {
        A4
    };
    let tick = if tl < 2.6 {
        (tl / 2.6 * 24.0).clamp(0.0, 24.0)
    } else if tl < 5.0 {
        24.0 - (tl - 2.6) / 2.4 * 11.0
    } else if tl < 6.4 {
        13.0 - (tl - 5.0) / 1.4 * 13.0
    } else {
        0.0
    };
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + 330.0, 420.0, [0.16, 0.10, 0.28], 0.14);

    // 2x2x2 substrate: quasiparticle, phonon, T1 and burst cells.
    let cx = PX + 278.0;
    let cy = PY + 286.0;
    let s = 64.0f32;
    let rot = 0.46 + tl * 0.045;
    let mut cells: Vec<(f32, f32, f32, usize)> = Vec::new();
    for z in 0..2 {
        for y in 0..2 {
            for x in 0..2 {
                let id = x * 4 + y * 2 + z;
                let px = (x as f32 - 0.5) * 1.10;
                let py = (y as f32 - 0.5) * 1.10;
                let pz = z as f32 * 1.25 - 0.55;
                let (sx, sy, depth) = iso(px, py, pz, cx, cy, s, rot);
                cells.push((sx, sy, depth, id));
            }
        }
    }
    cells.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    let trigger_id = 4usize;
    for (sx, sy, _z, id) in cells {
        let trig = id == trigger_id;
        let wave = 0.42 + 0.40 * (tl * 3.6 + id as f32 * 0.7).sin().abs();
        if trig {
            let burst = 0.55 + 0.45 * (tl * 6.0).sin().abs();
            c.glow(sx, sy, 86.0, A4, 0.32 + 0.30 * burst);
            c.ring(sx, sy, 30.0 + 10.0 * burst, 2.0, A4, 0.85);
            c.rrect(sx - 22.0, sy - 22.0, 44.0, 44.0, 7.0, [0.30, 0.12, 0.08], 0.95);
            c.rrect_stroke(sx - 22.0, sy - 22.0, 44.0, 44.0, 7.0, 1.8, A4, 0.95);
            c.text(sx, sy + 6.0, 12.0, &pre.f_display, "P4", 0.4, [1.0, 0.92, 0.78], 0.98, Align::Center);
        } else {
            c.glow(sx, sy, 40.0, A1, 0.14 + 0.20 * wave);
            c.rrect(sx - 19.0, sy - 19.0, 38.0, 38.0, 6.0, [0.08, 0.15, 0.24], 0.92);
            c.rrect_stroke(sx - 19.0, sy - 19.0, 38.0, 38.0, 6.0, 1.0, A1, 0.30 + 0.45 * wave);
            c.add_rect(sx - 12.0, sy - 3.0, 24.0 * wave, 5.0, A1, 0.35 + 0.45 * wave);
            c.text(sx, sy + 6.0, 8.5, &pre.f_mono, &format!("C{id}"), 0.3, [0.70, 0.88, 1.0], 0.75, Align::Center);
        }
    }
    c.tag(PX + 76.0, PY + 126.0, 9.5, &pre.f_mono, "3D 2x2x2 SUBSTRATE / QUASIPARTICLE + PHONON + T1", [0.82, 0.94, 1.0], 0.92);
    c.tag(PX + 610.0, PY + 282.0, 9.0, &pre.f_mono, "TRIGGER CELL (1, 0, 0) / BURST", [1.0, 0.86, 0.72], 0.94);

    // Rewind graph.
    let gx0 = PX + 74.0;
    let gx1 = PX + PW - 74.0;
    let gy0 = PY + 484.0;
    let gy1 = PY + PH - 74.0;
    let gw = gx1 - gx0;
    let gh = gy1 - gy0;
    for i in 0..=4 {
        let yy = gy0 + gh * i as f32 / 4.0;
        c.add_rect(gx0, yy, gw, 0.7, [0.28, 0.40, 0.52], 0.18);
    }
    for i in 0..=24 {
        let xx = gx0 + gw * i as f32 / 24.0;
        c.add_rect(xx, gy0, 0.7, gh, [0.28, 0.40, 0.52], 0.10);
    }
    let val = |t: f32| -> f32 { burst_signal(t) };
    let mut prev_full: Option<(f32, f32)> = None;
    for i in 0..=280 {
        let t = i as f32 / 280.0 * 24.0;
        let x = gx0 + gw * t / 24.0;
        let y = gy1 - (val(t) / 1.05) * gh * 0.82 - gh * 0.08;
        if let Some((px, py)) = prev_full {
            c.line(px, py, x, y, accent, 0.16, 0.9);
        }
        prev_full = Some((x, y));
    }
    let tx13 = gx0 + gw * 13.0 / 24.0;
    c.add_rect(tx13, gy0, 1.2, gh, [0.80, 0.62, 1.0], 0.48);
    let ty13 = gy1 - (val(13.0) / 1.05) * gh * 0.82 - gh * 0.08;
    c.tag(tx13 - 54.0, (gy0 + 18.0).max(ty13 - 38.0), 8.5, &pre.f_mono, "ONSET TICK 13", [0.88, 0.76, 1.0], 0.92);
    let lo = (tick - 3.2).max(0.0);
    let hi = tick;
    let mut prev_t: Option<(f32, f32)> = None;
    for i in 0..=180 {
        let t = lo + (hi - lo) * i as f32 / 180.0;
        let x = gx0 + gw * t / 24.0;
        let y = gy1 - (val(t) / 1.05) * gh * 0.82 - gh * 0.08;
        if let Some((px, py)) = prev_t {
            c.line(px, py, x, y, accent, 0.80, 2.0);
        }
        prev_t = Some((x, y));
    }
    let mx = gx0 + gw * tick / 24.0;
    let my = gy1 - (val(tick) / 1.05) * gh * 0.82 - gh * 0.08;
    c.ring(mx, my, 16.0, 2.0, accent, 0.86);
    c.glow(mx, my, 44.0, accent, 0.30);
    c.dot(mx, my, 4.0, lerp3(accent, WHITE, 0.45), 1.0);
    c.text(gx0, gy0 - 10.0, 9.5, &pre.f_mono, "ZERO-CHECKPOINT REVERSIBLE TRACE / 24-TICK HORIZON", 0.65, MUTED, 0.88, Align::Left);
    c.text(gx1, gy0 - 10.0, 9.5, &pre.f_mono, &format!("TICK {:02} / 24", tick.round() as i32), 0.65, [0.80, 0.88, 1.0], 0.90, Align::Right);

    let bottom_tag = if tl < 2.6 {
        ("FORWARD TRACE / 24 TICKS / NO STORED SNAPSHOTS", [0.94, 0.90, 0.78])
    } else if tl < 6.4 {
        ("LIFO UNCALL REWIND / ONSET TICK 13 / NO CHECKPOINTS", [1.0, 0.72, 0.96])
    } else {
        ("TRIGGER CELL MATCH / ORIGIN RECOVERED / MAX DELTA 0", [0.72, 0.98, 0.78])
    };
    tag_line(c, pre, PX + 26.0, PY + PH - 26.0, bottom_tag.0, bottom_tag.1, 0.92);
    tag_line(c, pre, PX + 26.0, PY + 34.0, "COSMIC-RAY BURST / SPACE-TIME CORRELATED ERROR REWIND", [0.96, 0.90, 0.78], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, accent, "BIT-EXACT STATE", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BURST REWIND", "3D 2x2x2 SUBSTRATE / ZERO STORED SNAPSHOTS / EXACT UNCALL", accent);
    let rows = [
        RowSpec { label: "SUBSTRATE", value: "2 x 2 x 2 / 8 CELLS", vcol: [0.96, 0.90, 0.76], vk: 0.96 },
        RowSpec { label: "QUASIPARTICLE / PHONON", value: "8 / 8", vcol: [0.96, 0.90, 0.76], vk: 0.96 },
        RowSpec { label: "T1 / BURST CELLS", value: "8 / 8", vcol: [0.96, 0.90, 0.76], vk: 0.96 },
        RowSpec { label: "ONSET TICK", value: "13", vcol: A4, vk: 0.98 },
        RowSpec { label: "TRIGGER CELL", value: "(1, 0, 0)", vcol: A4, vk: 0.98 },
        RowSpec { label: "REWIND TRIGGER MATCH", value: "1", vcol: A3, vk: 0.98 },
        RowSpec { label: "STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "MAX DELTA", value: "0.000000", vcol: A4, vk: 0.98 },
        RowSpec { label: "GATES / LANDAUER", value: "179,070 / 0.000E0 J", vcol: A3, vk: 0.97 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 22.0, 20.0, &pre.f_display, "MAX DELTA = 0.000000", 1.0, A4, 0.98, Align::Left);
    bar(c, x, yy + 34.0, right - x, 10.0, if recovered { 1.0 } else { 1.0 - tick / 24.0 }, accent, Some(1.0 - 13.0 / 24.0));
    if recovered {
        let a = 0.75 + 0.25 * pulse(tl, 1.6);
        c.text(x, yy + 64.0, 9.5, &pre.f_mono, "TRIGGER CELL (1,0,0) MATCH / ORIGIN RECOVERED / LIFO UNCALL", 0.65, A3, a, Align::Left);
    } else if going_back {
        c.text(x, yy + 64.0, 9.5, &pre.f_mono, "UNCALL REWIND TO TICK 13 / NO CHECKPOINT RESTORE", 0.65, [1.0, 0.76, 0.96], 0.88, Align::Left);
    } else {
        c.text(x, yy + 64.0, 9.5, &pre.f_mono, "FORWARD 24 TICKS / ZERO STORED SNAPSHOTS / NO STATE LOSS", 0.65, [0.84, 0.82, 0.76], 0.88, Align::Left);
    }
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "VERILOG == COYOTE VM == HWX ANE / GARBAGE 0 / MAX DELTA 0", 0.5, [0.92, 0.84, 0.70], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "TRIGGER CELL (1,0,0) / ONSET TICK 13 / STORED SNAPSHOTS 0 / MAX DELTA 0.000000", 0.6, [0.90, 0.82, 0.66], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "3D 2x2x2 SUBSTRATE PHONON BURST ISOLATION / ZERO-CHECKPOINT LIFO UNCALL REWIND", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 3: constant-memory drift calibration

pub fn draw_scene3(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A3;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 300.0, PY + 330.0, 360.0, [0.08, 0.30, 0.24], 0.15);

    // Eight Pauli weight cells with drift bars.
    let px0 = PX + 84.0;
    let py0 = PY + 148.0;
    c.text(px0, py0, 10.0, &pre.f_mono, "PAULI ERROR-CHANNEL WEIGHTS / ONLINE DRIFT FIT", 0.7, [0.80, 1.0, 0.90], 0.92, Align::Left);
    let birth = [22.0f32, 18.0, 14.0, 12.0, 20.0, 16.0, 13.0, 11.0];
    let drift = [-24.0f32, -11.0, -18.0, -7.0, -15.0, -9.0, -21.0, -5.0];
    let prog = ease_in_out(clamp01((tl - 0.4) / 4.8));
    for i in 0..8 {
        let row = i / 4;
        let col = i % 4;
        let bx = px0 + col as f32 * 248.0;
        let by = py0 + 40.0 + row as f32 * 124.0;
        let v = birth[i] + (drift[i] - birth[i]) * prog;
        let frac = (v.abs() / 26.0).clamp(0.05, 1.0);
        let colr = if i < 3 { A1 } else if i < 6 { A2 } else { A4 };
        c.rrect(bx, by, 210.0, 96.0, 11.0, [0.014, 0.030, 0.040], 0.82);
        c.rrect_stroke(bx, by, 210.0, 96.0, 11.0, 1.0, colr, 0.34);
        c.text(bx + 16.0, by + 26.0, 11.0, &pre.f_mono, &format!("P{i}"), 0.6, colr, 0.94, Align::Left);
        c.text(bx + 194.0, by + 26.0, 11.0, &pre.f_mono, &format!("{:+.0}", v), 0.4, [0.86, 0.96, 0.92], 0.94, Align::Right);
        bar(c, bx + 16.0, by + 40.0, 178.0, 9.0, frac, colr, Some(0.5));
        c.text(bx + 16.0, by + 74.0, 8.5, &pre.f_mono, &format!("BIRTH {:+.0}", birth[i]), 0.4, MUTED, 0.86, Align::Left);
        c.text(bx + 194.0, by + 74.0, 8.5, &pre.f_mono, "LIVE", 0.5, colr, 0.86, Align::Right);
    }

    // 4 MiB constant-state memory wall.
    let mx = PX + 84.0;
    let my = PY + 440.0;
    c.text(mx, my - 12.0, 10.0, &pre.f_mono, "4 MiB CONSTANT LIVE STATE / WIRED E5RT", 0.7, [0.82, 1.0, 0.90], 0.92, Align::Left);
    for row in 0..4 {
        for col in 0..12 {
            let on = ((row * 12 + col) as f32 * 0.37 + tl * 2.2).sin() * 0.5 + 0.5;
            let xx = mx + col as f32 * 48.0;
            let yy = my + row as f32 * 22.0;
            c.rrect(xx, yy, 38.0, 16.0, 4.0, [0.07, 0.15, 0.13], 0.95);
            c.rrect_stroke(xx, yy, 38.0, 16.0, 4.0, 0.8, accent, 0.18 + 0.55 * on);
            c.add_rect(xx + 5.0, yy + 6.5, 28.0, 3.0, accent, 0.22 + 0.55 * on);
        }
    }
    c.text(mx, my + 102.0, 9.5, &pre.f_mono, "2,097,152 FP16 ENTRIES / 55,173 GATES", 0.6, [0.76, 0.96, 0.86], 0.90, Align::Left);

    // Cost and edge-sharpness curves.
    let cx0 = PX + 720.0;
    let cy0 = PY + 490.0;
    let cw = 316.0f32;
    c.text(cx0, cy0 - 44.0, 9.5, &pre.f_mono, "ADJOINT COST 180 -> 12 / SHARPNESS 2 -> 26", 0.6, [0.82, 1.0, 0.90], 0.90, Align::Left);
    c.text(cx0, cy0 + 40.0, 9.5, &pre.f_mono, "CYCLE SKIPS 4 -> 0 / REG NORM 192", 0.6, [0.76, 0.96, 0.86], 0.90, Align::Left);
    c.add_rect(cx0, cy0, cw, 0.8, accent, 0.30);
    let mut prev = (cx0, cy0);
    for k in 1..80 {
        let u = k as f32 / 79.0;
        let x = cx0 + u * cw;
        let y = cy0 - 34.0 * (1.0 - u).powf(1.5) * (0.35 + 0.65 * smoothstep(0.1, 0.9, tl / 6.5));
        c.line(prev.0, prev.1, x, y, A4, 0.80, 1.6);
        prev = (x, y);
    }
    let mut prev = (cx0, cy0);
    for k in 1..80 {
        let u = k as f32 / 79.0;
        let x = cx0 + u * cw;
        let y = cy0 - 34.0 * smoothstep(0.05, 0.95, u) * smoothstep(0.3, 0.95, tl / 6.5);
        c.line(prev.0, prev.1, x, y, accent, 0.80, 1.6);
        prev = (x, y);
    }

    tag_line(c, pre, PX + 26.0, PY + 34.0, "CONSTANT-MEMORY ON-CHIP DRIFT CALIBRATION / 4 MiB REVTRAIN", [0.78, 1.0, 0.88], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A3, "LIVE WEIGHT", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "ADJOINT COST", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "EXACT UNCALL / UNLEARN MAX DELTA 0 / BIRTH WEIGHTS RESTORED", [0.74, 0.98, 0.84], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "DRIFT CALIBRATION", "ONLINE PAULI WEIGHT FIT / 4 MiB CONSTANT STATE / EXACT UNLEARN", accent);
    let rows = [
        RowSpec { label: "PAULI / CROSSTALK CELLS", value: "8 / 8", vcol: [0.84, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "CONSTANT STATE", value: "4 MIB / 2,097,152 FP16", vcol: [0.84, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "REVTRAIN GATES", value: "55,173", vcol: [0.84, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "ADJOINT COST", value: "180 -> 12", vcol: A3, vk: 0.98 },
        RowSpec { label: "CYCLE SKIPS", value: "4 -> 0", vcol: A3, vk: 0.98 },
        RowSpec { label: "EDGE SHARPNESS", value: "2 -> 26", vcol: A3, vk: 0.98 },
        RowSpec { label: "PAULI WEIGHTS P0 / P4", value: "22 -> -24 / 20 -> -15", vcol: A4, vk: 0.97 },
        RowSpec { label: "UNLEARN MAX DELTA", value: "0 / BIRTH RESTORED", vcol: A3, vk: 0.98 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "CONSTANT MEMORY", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "4 MiB", 0.8, [0.86, 1.0, 0.92], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 1.0, accent, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "EXACT UNCALL / UNLEARN MAX DELTA 0 / NO CLOUD OFFLOAD", 0.5, [0.74, 0.98, 0.84], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "REVTRAIN 55,173 GATES / BIRTH NOISE PARAMS RESTORED / TAPE 0 BITS", 0.5, [0.86, 0.98, 0.90], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "4 MIB CONSTANT STATE / COST 180 -> 12 / UNLEARN MAX DELTA 0 / BIRTH NOISE PARAMS RESTORED", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "ONLINE PAULI ERROR-CHANNEL CALIBRATION / 64 SYNDROME OBSERVATIONS / EXACT UNCALL UNLEARNING", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 4: blind quantum cloud verification

pub fn draw_scene4(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A2;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 420.0, PY + 360.0, 430.0, [0.20, 0.12, 0.34], 0.14);

    // Encrypted circuit lattice.
    let gx0 = PX + 86.0;
    let gy0 = PY + 164.0;
    c.text(gx0, gy0 - 30.0, 10.0, &pre.f_mono, "YAO GARBLED CIRCUIT_VERIFY + BLIND_RELEASE / TRAP QUBITS", 0.7, [0.94, 0.80, 1.0], 0.92, Align::Left);
    for row in 0..8 {
        for col in 0..8 {
            let xx = gx0 + col as f32 * 86.0;
            let yy = gy0 + row as f32 * 34.0;
            let f = ((tl * 2.2 + row as f32 * 0.37 + col as f32 * 0.61).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let trap = (row + col) % 4 == 0;
            let colr = if trap { A4 } else { A2 };
            c.rrect(xx, yy, 68.0, 22.0, 5.0, [0.10, 0.12, 0.24], 0.95);
            c.rrect_stroke(xx, yy, 68.0, 22.0, 5.0, 0.8, colr, 0.28 + 0.48 * f);
            c.add_rect(xx + 7.0, yy + 7.0, 10.0, 8.0, colr, 0.25 + 0.55 * f);
            c.add_rect(xx + 24.0, yy + 9.5, 36.0, 3.0, colr, 0.20 + 0.50 * f);
        }
    }
    // Trap-qubit callouts.
    for (tx, ty, label) in [(gx0 + 26.0, gy0 + 18.0, "TRAP 0"), (gx0 + 538.0, gy0 + 222.0, "TRAP 1")] {
        let p = 0.55 + 0.45 * pulse(tl, 2.0);
        c.glow(tx, ty, 48.0, A4, 0.22 + 0.20 * p);
        c.ring(tx, ty, 22.0, 1.8, A4, 0.65 * p);
        c.tag(tx + 30.0, ty - 18.0, 8.5, &pre.f_mono, label, [1.0, 0.86, 0.78], 0.92);
    }
    c.text(gx0, gy0 + 330.0, 9.5, &pre.f_mono, "CIRCUIT_VERIFY: CLIFFORD TRAP FIDELITY + LOGICAL ERROR BOUND", 0.6, [0.86, 0.78, 0.98], 0.90, Align::Left);
    c.text(gx0, gy0 + 364.0, 9.5, &pre.f_mono, "TRAP PARITY X 32 / Z 40 / WITNESS ACC 48 / 72 / 40", 0.6, [0.86, 0.78, 0.98], 0.90, Align::Left);
    c.text(gx0, gy0 + 398.0, 9.5, &pre.f_mono, "WRONG-KEY COLLISIONS = 0 / MARGIN X -96 / Y -64 / SUM -260", 0.6, A3, 0.94, Align::Left);

    // DP budget gauge.
    let bx = PX + 860.0;
    let by = PY + 164.0;
    c.text(bx, by, 9.5, &pre.f_mono, "DIFFERENTIAL-PRIVACY BUDGET", 0.6, [0.94, 0.80, 1.0], 0.92, Align::Left);
    c.text(bx, by + 42.0, 9.0, &pre.f_mono, "RELEASE EPS 0.5 x 3 = 1.5", 0.5, [0.86, 0.78, 0.98], 0.90, Align::Left);
    bar(c, bx, by + 56.0, 246.0, 12.0, 0.75, A2, Some(1.0));
    c.text(bx, by + 104.0, 9.0, &pre.f_mono, "BUDGET EPS 2.0 / DELTA 1E-9", 0.5, [0.86, 0.78, 0.98], 0.90, Align::Left);
    c.text(bx, by + 148.0, 9.0, &pre.f_mono, "OVER-BUDGET EPS 1: FAIL-CLOSED", 0.5, A4, 0.94, Align::Left);
    c.text(bx, by + 192.0, 9.0, &pre.f_mono, "ENC_REV 40 FIELDS / 62,205 GATES", 0.5, [0.94, 0.80, 1.0], 0.90, Align::Left);
    c.text(bx, by + 232.0, 9.0, &pre.f_mono, "CIRCUIT + TRAPS + INPUT HIDDEN", 0.5, A3, 0.92, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "CRYPTOGRAPHICALLY BLIND QUANTUM CLOUD VERIFICATION / TRAP QUBITS", [0.94, 0.82, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A2, "GARBLED CIRCUIT", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "TRAP QUBIT", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "BLIND VERIFICATION / PRIVATE CIRCUIT / PRIVATE TRAPS / PRIVATE INPUT", [0.92, 0.80, 0.98], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BLIND QVERIFY", "40-FIELD YAO GARBLED CIRCUIT / TRAP PARITY / FAIL-CLOSED DP BUDGET", accent);
    let rows = [
        RowSpec { label: "ENC_REV FIELDS", value: "40", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "GARBLED GATES", value: "62,205", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "CIRCUIT_VERIFY / RELEASE", value: "2 / ENC_REV", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "TRAP PARITY X / Z", value: "32 / 40", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "WITNESS ACC X/Y/Z", value: "48 / 72 / 40", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "MARGIN X / Y / SUM", value: "-96 / -64 / -260", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "WRONG-KEY COLLISIONS", value: "0", vcol: A3, vk: 0.98 },
        RowSpec { label: "DP COMPOSED", value: "EPS 1.5 <= 2.0", vcol: A2, vk: 0.98 },
        RowSpec { label: "OVER-BUDGET EPS 1", value: "FAIL-CLOSED", vcol: A4, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "PRIVACY BUDGET", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "EPS 1.5 / 2.0", 0.8, [0.94, 0.84, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 0.75, accent, Some(1.0));
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "WRONG-KEY COLLISIONS 0 / WITNESS INSIDE 1 / FAIL-CLOSED", 0.5, [0.86, 0.78, 0.98], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "ENC_REV 40 FIELDS / 62,205 GATES / ZERO COLLISIONS / MAX DELTA 0", 0.5, [0.86, 0.80, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "ENC_REV 40 FIELDS / 0 WRONG-KEY COLLISIONS / WITNESS INSIDE / DP EPS 1.5 <= 2.0 / FAIL-CLOSED", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "CIRCUIT_VERIFY + BLIND_RELEASE GARBLED CIRCUIT / CIRCUIT AND TRAPS STAY HIDDEN", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ chrome

pub fn draw_chrome(c: &mut Canvas, pre: &Pre, t: f32, accent: Col) {
    c.glow(70.0, 40.0, 12.0, accent, 0.55);
    c.rrect(64.0, 34.0, 10.0, 10.0, 2.5, accent, 0.95);
    c.text(86.0, 47.0, 17.0, &pre.f_display, "QUANTUM-REV", 1.6, WHITE, 0.95, Align::Left);
    let xw = 86.0 + pre.f_display.width(17.0, "QUANTUM-REV", 1.6) + 18.0;
    c.add_rect(xw, 31.0, 1.0, 18.0, [0.30, 0.42, 0.54], 0.65);
    c.text(xw + 18.0, 46.0, 10.5, &pre.f_medium, "EXACT-REVERSIBLE SURFACE-CODE DECODING / BURST REWIND / BLIND QUANTUM VERIFY", 1.2, MUTED, 0.90, Align::Left);
    let secs = t.max(0.0) as u32;
    let cs = ((t.max(0.0) - secs as f32) * 100.0) as u32;
    let tc = format!("00:{:02}.{:02}", secs, cs.min(99));
    c.text(1856.0, 46.0, 11.0, &pre.f_mono, &tc, 1.0, [0.72, 0.86, 0.96], 0.90, Align::Right);
    let tw = pre.f_mono.width(11.0, &tc, 1.0);
    c.text(1856.0 - tw - 22.0, 46.0, 10.0, &pre.f_mono, "4K / 60 FPS", 1.0, DIM, 0.9, Align::Right);
    c.add_rect(64.0, 66.0, 1792.0, 0.8, [0.24, 0.36, 0.48], 0.55);

    let bounds = [(T_S1, T_S2), (T_S2, T_S3), (T_S3, T_S4), (T_S4, T_OUTRO)];
    let labels = [
        "01  QEC DECODER",
        "02  BURST REWIND",
        "03  DRIFT CALIBRATION",
        "04  BLIND QVERIFY",
    ];
    let seg_w = 436.0f32;
    let gap = 16.0f32;
    let y = 1024.0f32;
    for i in 0..4 {
        let sx = 64.0 + i as f32 * (seg_w + gap);
        let (t0, t1) = bounds[i];
        let active = t >= t0 && t < t1;
        let done = t >= t1;
        let col = if active { accent } else if done { lerp3(accent, MUTED, 0.55) } else { [0.20, 0.30, 0.40] };
        c.rrect(sx, y, seg_w, 3.0, 1.5, col, if active { 0.95 } else { 0.55 });
        if active {
            let f = clamp01((t - t0) / (t1 - t0));
            let w = (seg_w * f).max(3.0);
            c.glow(sx + w, y + 1.5, 14.0, accent, 0.65);
            c.rrect(sx, y, w, 3.0, 1.5, accent, 1.0);
            c.rrect(sx + w - 2.0, y - 4.5, 4.0, 3.0, 1.0, [1.0, 1.0, 1.0], 0.90);
        }
        let lc = if active { accent } else if done { [0.56, 0.68, 0.80] } else { [0.34, 0.44, 0.55] };
        c.text(sx + 1.0, 1052.0, 9.5, &pre.f_medium, labels[i], 1.4, lc, if active { 0.96 } else { 0.85 }, Align::Left);
    }
    c.text(1856.0, 1052.0, 9.0, &pre.f_mono, "PROOF FILM / 30 SEC", 1.2, DIM, 0.85, Align::Right);
}

// ------------------------------------------------------------ frame dispatch

pub fn render_frame(c: &mut Canvas, pre: &Pre, t: f32) {
    draw_stars(c, pre, t);
    let (scene, tl) = if t < T_S2 {
        (1usize, t - T_S1)
    } else if t < T_S3 {
        (2usize, t - T_S2)
    } else if t < T_S4 {
        (3usize, t - T_S3)
    } else {
        (4usize, t - T_S4)
    };
    let accent = match scene {
        1 => A1,
        2 => {
            if tl >= 6.6 {
                A3
            } else if tl >= 2.6 {
                A2
            } else {
                A4
            }
        }
        3 => A3,
        _ => A2,
    };
    match scene {
        1 => draw_scene1(c, pre, tl),
        2 => draw_scene2(c, pre, tl),
        3 => draw_scene3(c, pre, tl),
        _ => draw_scene4(c, pre, tl),
    }
    draw_chrome(c, pre, t, accent);
}
