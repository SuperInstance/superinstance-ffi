/// The number of edges in a minimally rigid (Laman) graph in the plane:
/// `2v - 3`, or 0 for fewer than two vertices. Returns -1 for a negative `v`
/// or a result that does not fit.
#[no_mangle]
pub extern "C" fn si_laman_edges(v: i32) -> i32 {
    match v {
        ..=-1 => -1,
        0 | 1 => 0,
        _ => i32::try_from(2 * i64::from(v) - 3).unwrap_or(-1),
    }
}

/// Whether `e` edges are enough for a graph on `v` vertices to be rigid.
/// This is necessary, **not sufficient**: rigidity depends on which vertices the
/// edges join. False for negative input.
#[no_mangle]
pub extern "C" fn si_has_rigid_edge_count(v: i32, e: i32) -> bool {
    let need = (2 * i64::from(v) - 3).max(0);
    v >= 0 && e >= 0 && i64::from(e) >= need
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(si_laman_edges(2), 1);
        assert_eq!(si_laman_edges(3), 3);
        assert!(si_has_rigid_edge_count(4, 5));
        assert!(!si_has_rigid_edge_count(4, 4));
        assert!(si_has_rigid_edge_count(1, 0));
    }

    #[test]
    fn impossible_input() {
        assert_eq!(si_laman_edges(i32::MAX), -1);
        assert_eq!(si_laman_edges(-4), -1);
        assert!(!si_has_rigid_edge_count(i32::MAX, i32::MAX));
        assert!(!si_has_rigid_edge_count(-1, 0));
    }
}
