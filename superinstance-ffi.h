/* C interface of superinstance-ffi. Link with the built library.
 * Every pointer must be null or point to at least the stated number of values. */
#ifndef SUPERINSTANCE_FFI_H
#define SUPERINSTANCE_FFI_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* a^2 - ab + b^2; -1 if it does not fit. */
int64_t si_eisenstein_norm(int32_t a, int32_t b);
/* 2v - 3 (0 below two vertices); -1 for negative v or overflow. */
int32_t si_laman_edges(int32_t v);
/* Enough edges to be rigid. Necessary, not sufficient. */
bool si_has_rigid_edge_count(int32_t v, int32_t e);
/* Product of the integers is exactly 1. */
bool si_holonomy_check(const int64_t *transforms, size_t len);
/* Nearest of 48 directions; 255 for a zero or non-finite vector. */
uint8_t si_pythagorean48_encode(double x, double y);
/* L1 distance, saturating; -1 for null. */
int64_t si_manhattan_distance(const int32_t *a, const int32_t *b, size_t len);
/* Equal bytes; -1 for null or len > INT32_MAX. */
int32_t si_cascade_match(const uint8_t *query, const uint8_t *codebook, size_t len);
/* Values not within their bound (NaN counts); SIZE_MAX for null. */
size_t si_constraint_check(const double *vals, const double *bounds, size_t n);
/* Point at t in [0, 1] on a polyline of n (x, y) pairs; false for bad input. */
bool si_polyline_point(const double *pts, size_t n, double t, double *x, double *y);
/* center if val is within band of it; NaN for NaN or negative band. */
double si_deadband_filter(double val, double center, double band);

typedef struct SplineWavetable SplineWavetable;
/* Null unless 4 <= table_size <= 65536 and 2 <= n_cp <= 128. */
SplineWavetable *si_spline_wavetable_init(size_t table_size, size_t n_cp);
SplineWavetable *si_spline_wavetable_preset_sine(size_t table_size, size_t n_cp);
SplineWavetable *si_spline_wavetable_preset_saw(size_t table_size, size_t n_cp);
SplineWavetable *si_spline_wavetable_preset_square(size_t table_size, size_t n_cp);
SplineWavetable *si_spline_wavetable_preset_triangle(size_t table_size, size_t n_cp);
void si_spline_wavetable_reconstruct(SplineWavetable *swt);
/* NaN for null or a non-finite phase. */
double si_spline_wavetable_sample(const SplineWavetable *swt, double phase);
void si_spline_wavetable_free(SplineWavetable *swt);

#ifdef __cplusplus
}
#endif
#endif
