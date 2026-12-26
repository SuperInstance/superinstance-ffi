#![allow(clippy::not_unsafe_ptr_arg_deref)]
mod constraint;
mod eisenstein;
mod encoding;
mod holonomy;
mod laman;
mod spline;
mod spline_synth;

// Re-export all FFI functions at crate root
pub use constraint::si_constraint_check;
pub use eisenstein::si_eisenstein_norm;
pub use encoding::{si_cascade_match, si_manhattan_distance, si_pythagorean48_encode};
pub use holonomy::si_holonomy_check;
pub use laman::{si_is_rigid, si_laman_edges};
pub use spline::{si_deadband_filter, si_spline_interpolate};
pub use spline_synth::{
    si_spline_wavetable_free, si_spline_wavetable_init, si_spline_wavetable_preset_saw,
    si_spline_wavetable_preset_sine, si_spline_wavetable_preset_square,
    si_spline_wavetable_preset_triangle, si_spline_wavetable_reconstruct,
    si_spline_wavetable_sample,
};

// Re-export Rust-native API
pub use spline_synth::{ControlPoint, SplineWavetable};
