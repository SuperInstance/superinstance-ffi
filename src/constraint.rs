/// Count the values that are not within their bound (`vals[i] <= bounds[i]`).
/// A NaN value or bound counts as a violation. Returns `SIZE_MAX` for a null
/// pointer with `n > 0`.
///
/// # Safety
/// Non-null pointers must point to at least `n` doubles.
#[no_mangle]
pub unsafe extern "C" fn si_constraint_check(
    vals: *const f64,
    bounds: *const f64,
    n: usize,
) -> usize {
    match (crate::slice(vals, n), crate::slice(bounds, n)) {
        (Some(v), Some(b)) => v
            .iter()
            .zip(b)
            .filter(|(v, b)| !matches!(v.partial_cmp(b), Some(o) if o.is_le()))
            .count(),
        _ => usize::MAX,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(v: &[f64], b: &[f64]) -> usize {
        unsafe { si_constraint_check(v.as_ptr(), b.as_ptr(), v.len()) }
    }

    #[test]
    fn counts() {
        assert_eq!(check(&[1.0, 5.0, 2.0], &[2.0, 3.0, 2.0]), 1);
        assert_eq!(check(&[], &[]), 0);
    }

    #[test]
    fn many_violations_do_not_wrap() {
        assert_eq!(check(&[1.0; 256], &[0.0; 256]), 256);
    }

    #[test]
    fn nan_and_null_never_pass() {
        assert_eq!(check(&[f64::NAN, 0.0], &[1.0, f64::NAN]), 2);
        let p = std::ptr::null();
        assert_eq!(unsafe { si_constraint_check(p, p, 3) }, usize::MAX);
    }
}
