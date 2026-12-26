/// The nearest of 48 directions (7.5° apart, counted anticlockwise from +x),
/// 0 to 47. Returns 255 for a zero or non-finite vector.
#[no_mangle]
pub extern "C" fn si_pythagorean48_encode(x: f64, y: f64) -> u8 {
    if !x.is_finite() || !y.is_finite() || (x == 0.0 && y == 0.0) {
        return 255;
    }
    let turns = y.atan2(x).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    (turns * 48.0).round() as u8 % 48
}

/// Sum of `|a[i] - b[i]|`, saturating at `INT64_MAX`. Returns -1 for a null
/// pointer with `len > 0`.
///
/// # Safety
/// Non-null pointers must point to at least `len` values.
#[no_mangle]
pub unsafe extern "C" fn si_manhattan_distance(a: *const i32, b: *const i32, len: usize) -> i64 {
    match (crate::slice(a, len), crate::slice(b, len)) {
        (Some(a), Some(b)) => a.iter().zip(b).fold(0i64, |sum, (&x, &y)| {
            sum.saturating_add((i64::from(x) - i64::from(y)).abs())
        }),
        _ => -1,
    }
}

/// Number of positions where the bytes are equal. Returns -1 for a null
/// pointer with `len > 0`, or a length above `INT32_MAX`.
///
/// # Safety
/// Non-null pointers must point to at least `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn si_cascade_match(
    query: *const u8,
    codebook: *const u8,
    len: usize,
) -> i32 {
    if i32::try_from(len).is_err() {
        return -1;
    }
    match (crate::slice(query, len), crate::slice(codebook, len)) {
        (Some(q), Some(c)) => q.iter().zip(c).filter(|(a, b)| a == b).count() as i32,
        _ => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pythagorean48_zero() {
        assert_eq!(si_pythagorean48_encode(1.0, 0.0), 0);
    }

    #[test]
    fn test_pythagorean48_up() {
        let idx = si_pythagorean48_encode(0.0, 1.0);
        assert_eq!(idx, 12); // 90° = 12 * 7.5°
    }

    #[test]
    fn manhattan_full_range() {
        let (a, b) = ([i32::MIN], [i32::MAX]);
        let d = unsafe { si_manhattan_distance(a.as_ptr(), b.as_ptr(), 1) };
        assert_eq!(d, i64::from(u32::MAX));
    }

    #[test]
    fn no_direction() {
        assert_eq!(si_pythagorean48_encode(0.0, 0.0), 255);
        assert_eq!(si_pythagorean48_encode(f64::NAN, 1.0), 255);
    }

    #[test]
    fn test_manhattan_basic() {
        let a = [1, 2, 3];
        let b = [4, 0, 3];
        assert_eq!(
            unsafe { si_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) },
            (3 + 2)
        );
    }

    #[test]
    fn test_manhattan_null() {
        let p = std::ptr::null();
        assert_eq!(unsafe { si_manhattan_distance(p, p, 0) }, 0);
        assert_eq!(unsafe { si_manhattan_distance(p, p, 3) }, -1);
    }

    #[test]
    fn test_cascade_match_all() {
        let q = [1u8, 2, 3, 4];
        let c = [1u8, 2, 3, 4];
        assert_eq!(unsafe { si_cascade_match(q.as_ptr(), c.as_ptr(), 4) }, 4);
    }

    #[test]
    fn test_cascade_match_none() {
        let q = [1u8, 2, 3, 4];
        let c = [5u8, 6, 7, 8];
        assert_eq!(unsafe { si_cascade_match(q.as_ptr(), c.as_ptr(), 4) }, 0);
    }

    #[test]
    fn test_cascade_match_partial() {
        let q = [1u8, 2, 3, 4];
        let c = [1u8, 9, 3, 9];
        assert_eq!(unsafe { si_cascade_match(q.as_ptr(), c.as_ptr(), 4) }, 2);
    }
}
