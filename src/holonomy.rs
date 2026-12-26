/// Whether the product of the integers is exactly 1: every one is ±1 and the
/// number of -1s is even. An empty loop is true; null with `len > 0` is false.
///
/// # Safety
/// A non-null pointer must point to at least `len` values.
#[no_mangle]
pub unsafe extern "C" fn si_holonomy_check(transforms: *const i64, len: usize) -> bool {
    crate::slice(transforms, len).is_some_and(|s| {
        s.iter().all(|&t| t == 1 || t == -1) && s.iter().filter(|&&t| t == -1).count() % 2 == 0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(t: &[i64]) -> bool {
        unsafe { si_holonomy_check(t.as_ptr(), t.len()) }
    }

    #[test]
    fn products() {
        assert!(check(&[]));
        assert!(check(&[-1, -1, 1]));
        assert!(!check(&[2, 3]));
        assert!(!check(&[-1]));
    }

    #[test]
    fn wrapping_is_not_identity() {
        // 3 * inverse of 3 modulo 2^64 wraps to 1.
        assert!(!check(&[3, -6_148_914_691_236_517_205]));
        assert!(!check(&[i64::MAX, i64::MAX]));
        assert!(!unsafe { si_holonomy_check(std::ptr::null(), 2) });
    }
}
