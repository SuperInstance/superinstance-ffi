use wasm_bindgen::prelude::*;

// The same answers as the C functions of superinstance-ffi.

#[wasm_bindgen]
pub fn si_eisenstein_norm(a: i32, b: i32) -> i64 {
    let (a, b) = (i128::from(a), i128::from(b));
    i64::try_from(a * a - a * b + b * b).unwrap_or(-1)
}

#[wasm_bindgen]
pub fn si_laman_edges(v: i32) -> i32 {
    match v {
        ..=-1 => -1,
        0 | 1 => 0,
        _ => i32::try_from(2 * i64::from(v) - 3).unwrap_or(-1),
    }
}

#[wasm_bindgen]
pub fn si_has_rigid_edge_count(v: i32, e: i32) -> bool {
    v >= 0 && e >= 0 && i64::from(e) >= (2 * i64::from(v) - 3).max(0)
}

#[wasm_bindgen]
pub fn si_deadband_filter(val: f64, center: f64, band: f64) -> f64 {
    if val.is_nan() || center.is_nan() || band.is_nan() || band < 0.0 {
        f64::NAN
    } else if (val - center).abs() <= band {
        center
    } else {
        val
    }
}

#[wasm_bindgen]
pub fn si_manhattan_distance(a: &[i32], b: &[i32]) -> i64 {
    if a.len() != b.len() {
        return -1;
    }
    a.iter().zip(b).fold(0i64, |sum, (&x, &y)| {
        sum.saturating_add((i64::from(x) - i64::from(y)).abs())
    })
}

#[wasm_bindgen]
pub fn si_pythagorean48_encode(x: f64, y: f64) -> u8 {
    if !x.is_finite() || !y.is_finite() || (x == 0.0 && y == 0.0) {
        return 255;
    }
    let turns = y.atan2(x).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    (turns * 48.0).round() as u8 % 48
}
