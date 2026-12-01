//! 2026-12-01: default ducking (14/20 dB) plus 150 Hz / 6 kHz lane filters buried
//! the echoes ~26 dB under a busy track. Defaults are now duck off, filters open.
use throw_back::*;
include!("common/preset_list.rs");
const SR: f32 = 48000.0;
fn noise(s: &mut u32) -> f32 { *s = s.wrapping_mul(1664525).wrapping_add(1013904223); (*s >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0 }
fn rms(v: &[f32]) -> f32 { (v.iter().map(|x| x * x).sum::<f32>() / v.len().max(1) as f32).sqrt() }
fn db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }
fn render(mix: f32, input: &[f32]) -> Vec<f32> {
    let mut tb = ThrowBack::for_test(SR, 120.0);
    tb.params_arc().mix.smoothed.reset(mix);
    let mut out = Vec::new(); let mut i = 0;
    while i < input.len() { let m = 512.min(input.len() - i);
        let mut l = input[i..i + m].to_vec(); let mut r = l.clone();
        tb.run(&mut l, &mut r, None); out.extend_from_slice(&l); i += m; }
    out
}
#[test]
fn defaults_are_clearly_audible_on_a_busy_loop() {
    // a hit every 1/8 at 120 BPM, 80 ms decay, never silent long enough for a ducker to let go
    let mut s = 11u32; let n = (6.0 * SR) as usize;
    let input: Vec<f32> = (0..n).map(|i| noise(&mut s) * 0.9 * (-((i % 12000) as f32 / SR) / 0.08).exp()).collect();
    let (full, dry) = (render(1.0, &input), render(0.0, &input));
    let wet: Vec<f32> = full.iter().zip(&dry).map(|(x, y)| x - y).collect();
    let a = 2 * SR as usize;
    let rel = db(rms(&wet[a..])) - db(rms(&input[a..]));
    println!("default echoes vs dry: {rel:.1} dB");
    assert!(rel > -14.0, "echoes {rel:.1} dB under the dry: buried");
}
#[test]
fn no_preset_turns_ducking_on() {
    for (name, over) in PRESETS {
        for (id, v) in over.iter() {
            assert!(!(id.ends_with("_damt") && *v > 0.0), "{name} ducks ({id}={v})");
        }
    }
}
#[test]
fn defaults_leave_filters_open() {
    let p = TbParams::default();
    for l in [&p.a, &p.b] {
        assert!(l.lc.value() <= 20.5 && l.hc.value() >= 19900.0 && l.damt.value() == 0.0);
    }
    assert!(p.o_lc.value() <= 20.5 && p.o_hc.value() >= 19900.0);
}
