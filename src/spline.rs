/// The point at parameter `t` in [0, 1] on the polyline through `n` points,
/// stored as `x0, y0, x1, y1, ...`. Each segment gets an equal share of `t`
/// (not of arc length). Returns false and writes nothing for a null pointer,
/// `n < 2`, or `t` outside [0, 1].
///
/// # Safety
/// `pts` must point to `2 * n` doubles; `x` and `y` must be writable.
#[no_mangle]
pub unsafe extern "C" fn si_polyline_point(
    pts: *const f64,
    n: usize,
    t: f64,
    x: *mut f64,
    y: *mut f64,
) -> bool {
    if x.is_null() || y.is_null() || n < 2 || !(0.0..=1.0).contains(&t) {
        return false;
    }
    let Some(s) = n.checked_mul(2).and_then(|len| crate::slice(pts, len)) else {
        return false;
    };
    let at = t * (n - 1) as f64;
    let i = (at as usize).min(n - 2);
    let u = at - i as f64;
    *x = s[2 * i] * (1.0 - u) + s[2 * i + 2] * u;
    *y = s[2 * i + 1] * (1.0 - u) + s[2 * i + 3] * u;
    true
}

/// `center` when `val` is within `band` of it, otherwise `val`. Returns NaN if
/// any argument is NaN or `band` is negative.
#[no_mangle]
pub extern "C" fn si_deadband_filter(val: f64, center: f64, band: f64) -> f64 {
    if val.is_nan() || center.is_nan() || band.is_nan() || band < 0.0 {
        f64::NAN
    } else if (val - center).abs() <= band {
        center
    } else {
        val
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(pts: &[f64], t: f64) -> Option<(f64, f64)> {
        let (mut x, mut y) = (0.0, 0.0);
        let ok = unsafe { si_polyline_point(pts.as_ptr(), pts.len() / 2, t, &mut x, &mut y) };
        ok.then_some((x, y))
    }

    #[test]
    fn both_coordinates() {
        let p = [0.0, 1.0, 10.0, 3.0, 20.0, -1.0];
        assert_eq!(point(&p, 0.0), Some((0.0, 1.0)));
        assert_eq!(point(&p, 0.25), Some((5.0, 2.0)));
        assert_eq!(point(&p, 0.75), Some((15.0, 1.0)));
        assert_eq!(point(&p, 1.0), Some((20.0, -1.0)));
    }

    #[test]
    fn bad_input() {
        let p = [0.0, 0.0, 1.0, 1.0];
        for t in [-0.1, 1.1, f64::NAN] {
            assert_eq!(point(&p, t), None);
        }
        assert_eq!(point(&p[..2], 0.5), None);
    }

    #[test]
    fn deadband() {
        assert_eq!(si_deadband_filter(5.1, 5.0, 0.2), 5.0);
        assert_eq!(si_deadband_filter(5.5, 5.0, 0.2), 5.5);
        assert!(si_deadband_filter(5.0, 5.0, -1.0).is_nan());
        assert!(si_deadband_filter(5.0, f64::NAN, 1.0).is_nan());
    }
}
