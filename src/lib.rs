//! Small C-callable math functions.
//!
//! Every pointer argument must be null or point to at least the stated number of
//! elements. Impossible input gives the error value each function documents.
mod constraint;
mod eisenstein;
mod encoding;
mod holonomy;
mod laman;
mod spline;
mod spline_synth;

/// A slice from C, or `None` for null or an impossible length. Empty is `Some`.
///
/// # Safety
/// A non-null `p` must point to at least `len` readable values.
pub(crate) unsafe fn slice<'a, T>(p: *const T, len: usize) -> Option<&'a [T]> {
    if len == 0 {
        return Some(&[]);
    }
    if p.is_null() || len > isize::MAX as usize / std::mem::size_of::<T>().max(1) {
        return None;
    }
    Some(std::slice::from_raw_parts(p, len))
}

// Re-export all FFI functions at crate root
pub use constraint::si_constraint_check;
pub use eisenstein::si_eisenstein_norm;
pub use encoding::{si_cascade_match, si_manhattan_distance, si_pythagorean48_encode};
pub use holonomy::si_holonomy_check;
pub use laman::{si_has_rigid_edge_count, si_laman_edges};
pub use spline::{si_deadband_filter, si_polyline_point};
pub use spline_synth::{
    si_spline_wavetable_free, si_spline_wavetable_init, si_spline_wavetable_preset_saw,
    si_spline_wavetable_preset_sine, si_spline_wavetable_preset_square,
    si_spline_wavetable_preset_triangle, si_spline_wavetable_reconstruct,
    si_spline_wavetable_sample,
};

// Re-export Rust-native API
pub use spline_synth::{ControlPoint, SplineWavetable};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
