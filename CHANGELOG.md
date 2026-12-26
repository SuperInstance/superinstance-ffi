# Changelog

## 0.2.0

Breaking:
- `si_is_rigid` is now `si_has_rigid_edge_count`: an edge count cannot show rigidity.
- `si_spline_interpolate`, which returned only x, is replaced by `si_polyline_point`.
- `si_constraint_check` returns `size_t`; it wrapped at 256. NaN now counts as a violation.
- Functions taking pointers are `unsafe` in Rust.
- `SplineWavetable` (new since 0.1.0) returns `Option` for impossible input instead of panicking.

Fixed: overflow in the norm, edge count, distance and product; zero and NaN directions
return 255; null pointers no longer report success. The header is valid C.
