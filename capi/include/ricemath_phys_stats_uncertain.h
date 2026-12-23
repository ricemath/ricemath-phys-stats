/* Optional uncertainty ABI. It includes the unchanged plain header and adds only
 * the measured types, the note decoder and the new error numbers.
 */
#ifndef RICEMATH_PHYS_STATS_UNCERTAIN_H
#define RICEMATH_PHYS_STATS_UNCERTAIN_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_physstats.h"
#ifdef __cplusplus
extern "C" {
#endif
/* New error kinds; the return code is kind + 256 * parameter position (one-based). */
#define RM_PHYS_STATS_BAD_STD_DEV 6
#define RM_PHYS_STATS_BAD_CORRELATION 7
#define RM_PHYS_STATS_UNAVAILABLE 8
/* Note = kind + 256 * (input position + 1); zero means no warning. */
#define RM_PHYS_STATS_NOTE_NONE 0
#define RM_PHYS_STATS_NOTE_NEAR_LIMIT 1
#define RM_PHYS_STATS_NOTE_UNAVAILABLE 2
/* Frozen measured types, each in its own guard; the guard name is defined inside it.
 * Layout (double): input value 0, std_dev 8, size 16; output value 0, std_dev 8,
 * note 16, size 24. Layout (float): input value 0, std_dev 4, size 8; output
 * value 0, std_dev 4, note 8, size 12.
 */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Scalar functions with one real output and only real measured inputs (counts stay plain).
 * <name>_u / <name>_f32_u: counts first, then one rm_measured (value, std_dev) per real input
 *   in plain order, then out and the optional detail.
 * <name>_propagate / <name>_f32_propagate: counts first, then value[], std_dev[] (one entry per
 *   real input), an optional row-major correlation matrix (NULL means independent), out, an
 *   optional out_grad (the full gradient, also for exact inputs) and the optional detail.
 * Success writes out (and out_grad), then zeroes detail. Failure writes no caller memory except
 * detail. A bad std_dev gives BAD_STD_DEV with field "std_dev"; a bad correlation gives
 * BAD_CORRELATION; a lost output gives UNAVAILABLE; a range error gives INVALID_INPUT.
 * Notes: status 0 with out.note = NOTE_NEAR_LIMIT + 256 * k means the two-standard-deviation
 * interval of real input k (one-based among the real inputs) leaves its range or lies near a
 * corner; the result is complete and valid. Decode with rm_phys_stats_note_text.
 */
/* BEGIN GENERATED: tools/gen_capi_uncertain.py */
/* asimov_discovery_z: measured form; reals s, b. */
int32_t rm_phys_stats_asimov_discovery_z_u(rm_measured s, rm_measured b, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_asimov_discovery_z_propagate(const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* asimov_discovery_z_f32: measured form; reals s, b. */
int32_t rm_phys_stats_asimov_discovery_z_f32_u(rm_measured_f32 s, rm_measured_f32 b, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_asimov_discovery_z_f32_propagate(const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* asimov_discovery_z_unc: measured form; reals s, b, sigma_b. */
int32_t rm_phys_stats_asimov_discovery_z_unc_u(rm_measured s, rm_measured b, rm_measured sigma_b, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_asimov_discovery_z_unc_propagate(const double value[3], const double std_dev[3], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* asimov_discovery_z_unc_f32: measured form; reals s, b, sigma_b. */
int32_t rm_phys_stats_asimov_discovery_z_unc_f32_u(rm_measured_f32 s, rm_measured_f32 b, rm_measured_f32 sigma_b, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_asimov_discovery_z_unc_f32_propagate(const float value[3], const float std_dev[3], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* asimov_exclusion_z: measured form; reals s, b. */
int32_t rm_phys_stats_asimov_exclusion_z_u(rm_measured s, rm_measured b, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_asimov_exclusion_z_propagate(const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* asimov_exclusion_z_f32: measured form; reals s, b. */
int32_t rm_phys_stats_asimov_exclusion_z_f32_u(rm_measured_f32 s, rm_measured_f32 b, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_asimov_exclusion_z_f32_propagate(const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* normal_sf: measured form; reals z. */
int32_t rm_phys_stats_normal_sf_u(rm_measured z, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_normal_sf_propagate(const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* normal_sf_f32: measured form; reals z. */
int32_t rm_phys_stats_normal_sf_f32_u(rm_measured_f32 z, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_normal_sf_f32_propagate(const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* normal_cdf: measured form; reals z. */
int32_t rm_phys_stats_normal_cdf_u(rm_measured z, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_normal_cdf_propagate(const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* normal_cdf_f32: measured form; reals z. */
int32_t rm_phys_stats_normal_cdf_f32_u(rm_measured_f32 z, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_normal_cdf_f32_propagate(const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* z_from_p: measured form; reals p. */
int32_t rm_phys_stats_z_from_p_u(rm_measured p, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_z_from_p_propagate(const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* z_from_p_f32: measured form; reals p. */
int32_t rm_phys_stats_z_from_p_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_z_from_p_f32_propagate(const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* cls_from_q: measured form; reals q, q_asimov. */
int32_t rm_phys_stats_cls_from_q_u(rm_measured q, rm_measured q_asimov, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_cls_from_q_propagate(const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* cls_from_q_f32: measured form; reals q, q_asimov. */
int32_t rm_phys_stats_cls_from_q_f32_u(rm_measured_f32 q, rm_measured_f32 q_asimov, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_cls_from_q_f32_propagate(const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* expected_cls_limit: measured form; reals sigma, cl, n_sigma. */
int32_t rm_phys_stats_expected_cls_limit_u(rm_measured sigma, rm_measured cl, rm_measured n_sigma, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_expected_cls_limit_propagate(const double value[3], const double std_dev[3], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* expected_cls_limit_f32: measured form; reals sigma, cl, n_sigma. */
int32_t rm_phys_stats_expected_cls_limit_f32_u(rm_measured_f32 sigma, rm_measured_f32 cl, rm_measured_f32 n_sigma, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_expected_cls_limit_f32_propagate(const float value[3], const float std_dev[3], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* gross_vitells_p_global: measured form; reals q, n_ref, q_ref. */
int32_t rm_phys_stats_gross_vitells_p_global_u(rm_measured q, rm_measured n_ref, rm_measured q_ref, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_gross_vitells_p_global_propagate(const double value[3], const double std_dev[3], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* gross_vitells_p_global_f32: measured form; reals q, n_ref, q_ref. */
int32_t rm_phys_stats_gross_vitells_p_global_f32_u(rm_measured_f32 q, rm_measured_f32 n_ref, rm_measured_f32 q_ref, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_gross_vitells_p_global_f32_propagate(const float value[3], const float std_dev[3], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* trials_factor: measured form; reals q, n_ref, q_ref. */
int32_t rm_phys_stats_trials_factor_u(rm_measured q, rm_measured n_ref, rm_measured q_ref, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_trials_factor_propagate(const double value[3], const double std_dev[3], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* trials_factor_f32: measured form; reals q, n_ref, q_ref. */
int32_t rm_phys_stats_trials_factor_f32_u(rm_measured_f32 q, rm_measured_f32 n_ref, rm_measured_f32 q_ref, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_trials_factor_f32_propagate(const float value[3], const float std_dev[3], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* sidak_p_global: measured form; reals p_local, trials. */
int32_t rm_phys_stats_sidak_p_global_u(rm_measured p_local, rm_measured trials, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_sidak_p_global_propagate(const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* sidak_p_global_f32: measured form; reals p_local, trials. */
int32_t rm_phys_stats_sidak_p_global_f32_u(rm_measured_f32 p_local, rm_measured_f32 trials, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_sidak_p_global_f32_propagate(const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* li_ma_z: measured form; reals alpha. */
int32_t rm_phys_stats_li_ma_z_u(uint32_t n_on, uint32_t n_off, rm_measured alpha, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_li_ma_z_propagate(uint32_t n_on, uint32_t n_off, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* li_ma_z_f32: measured form; reals alpha. */
int32_t rm_phys_stats_li_ma_z_f32_u(uint32_t n_on, uint32_t n_off, rm_measured_f32 alpha, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_li_ma_z_f32_propagate(uint32_t n_on, uint32_t n_off, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* onoff_profile_b: measured form; reals tau, s. */
int32_t rm_phys_stats_onoff_profile_b_u(uint32_t n_on, uint32_t n_off, rm_measured tau, rm_measured s, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_onoff_profile_b_propagate(uint32_t n_on, uint32_t n_off, const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* onoff_profile_b_f32: measured form; reals tau, s. */
int32_t rm_phys_stats_onoff_profile_b_f32_u(uint32_t n_on, uint32_t n_off, rm_measured_f32 tau, rm_measured_f32 s, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_onoff_profile_b_f32_propagate(uint32_t n_on, uint32_t n_off, const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* onoff_q: measured form; reals tau, s. */
int32_t rm_phys_stats_onoff_q_u(uint32_t n_on, uint32_t n_off, rm_measured tau, rm_measured s, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_onoff_q_propagate(uint32_t n_on, uint32_t n_off, const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* onoff_q_f32: measured form; reals tau, s. */
int32_t rm_phys_stats_onoff_q_f32_u(uint32_t n_on, uint32_t n_off, rm_measured_f32 tau, rm_measured_f32 s, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_onoff_q_f32_propagate(uint32_t n_on, uint32_t n_off, const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* poisson_pmf: measured form; reals mu. */
int32_t rm_phys_stats_poisson_pmf_u(uint32_t n, rm_measured mu, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_poisson_pmf_propagate(uint32_t n, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* poisson_pmf_f32: measured form; reals mu. */
int32_t rm_phys_stats_poisson_pmf_f32_u(uint32_t n, rm_measured_f32 mu, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_poisson_pmf_f32_propagate(uint32_t n, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* poisson_cdf: measured form; reals mu. */
int32_t rm_phys_stats_poisson_cdf_u(uint32_t n, rm_measured mu, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_poisson_cdf_propagate(uint32_t n, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* poisson_cdf_f32: measured form; reals mu. */
int32_t rm_phys_stats_poisson_cdf_f32_u(uint32_t n, rm_measured_f32 mu, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_poisson_cdf_f32_propagate(uint32_t n, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* poisson_sf: measured form; reals mu. */
int32_t rm_phys_stats_poisson_sf_u(uint32_t n, rm_measured mu, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_poisson_sf_propagate(uint32_t n, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* poisson_sf_f32: measured form; reals mu. */
int32_t rm_phys_stats_poisson_sf_f32_u(uint32_t n, rm_measured_f32 mu, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_poisson_sf_f32_propagate(uint32_t n, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* cls_upper_limit: measured form; reals b, cl. */
int32_t rm_phys_stats_cls_upper_limit_u(uint32_t n, rm_measured b, rm_measured cl, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_cls_upper_limit_propagate(uint32_t n, const double value[2], const double std_dev[2], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* cls_upper_limit_f32: measured form; reals b, cl. */
int32_t rm_phys_stats_cls_upper_limit_f32_u(uint32_t n, rm_measured_f32 b, rm_measured_f32 cl, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_cls_upper_limit_f32_propagate(uint32_t n, const float value[2], const float std_dev[2], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* lr_discovery_z: measured form; reals b. */
int32_t rm_phys_stats_lr_discovery_z_u(uint32_t n, rm_measured b, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_lr_discovery_z_propagate(uint32_t n, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* lr_discovery_z_f32: measured form; reals b. */
int32_t rm_phys_stats_lr_discovery_z_f32_u(uint32_t n, rm_measured_f32 b, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_lr_discovery_z_f32_propagate(uint32_t n, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* upper_limit: measured form; reals cl. */
int32_t rm_phys_stats_upper_limit_u(uint32_t n, rm_measured cl, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_upper_limit_propagate(uint32_t n, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* upper_limit_f32: measured form; reals cl. */
int32_t rm_phys_stats_upper_limit_f32_u(uint32_t n, rm_measured_f32 cl, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_upper_limit_f32_propagate(uint32_t n, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* lower_limit: measured form; reals cl. */
int32_t rm_phys_stats_lower_limit_u(uint32_t n, rm_measured cl, rm_measured_out *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_lower_limit_propagate(uint32_t n, const double value[1], const double std_dev[1], const double *corr, rm_measured_out *out, double *out_grad, RmPhysstatsErrorDetail *detail);
/* lower_limit_f32: measured form; reals cl. */
int32_t rm_phys_stats_lower_limit_f32_u(uint32_t n, rm_measured_f32 cl, rm_measured_out_f32 *out, RmPhysstatsErrorDetail *detail);
int32_t rm_phys_stats_lower_limit_f32_propagate(uint32_t n, const float value[1], const float std_dev[1], const float *corr, rm_measured_out_f32 *out, float *out_grad, RmPhysstatsErrorDetail *detail);
/* END GENERATED */
/* Static zero-terminated text for a note; never null. */
const char *rm_phys_stats_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
