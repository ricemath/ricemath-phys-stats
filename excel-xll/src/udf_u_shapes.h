/* Shared macros of the uncertain UDFs (included once, after udf_list.h so count_arg exists).
 * UDFU_REF builds ref_<fn>_u(inputs, std_devs, out): the C call of one row. Inputs are in the
 * order of the plain function, counts first; each count must have std_dev 0. */
#ifndef RICEMATH_UDFU_SHAPES
#define RICEMATH_UDFU_SHAPES
#include "ricemath_phys_stats_uncertain.h"
#define CALLU_0_1 meas[0]
#define CALLU_0_2 meas[0], meas[1]
#define CALLU_0_3 meas[0], meas[1], meas[2]
#define CALLU_1_1 u[0], meas[0]
#define CALLU_1_2 u[0], meas[0], meas[1]
#define CALLU_1_4 u[0], meas[0], meas[1], meas[2], meas[3]
#define CALLU_2_1 u[0], u[1], meas[0]
#define CALLU_2_2 u[0], u[1], meas[0], meas[1]
#define PARAMSU_1 double a, double sa
#define PARAMSU_2 double a, double b, double sa, double sb
#define PARAMSU_3 double a, double b, double c, double sa, double sb, double sc
#define PARAMSU_4 double a, double b, double c, double d, double sa, double sb, double sc, double sd
#define PARAMSU_5 double a, double b, double c, double d, double e, double sa, double sb, double sc, double sd, double se
#define INITSU_1 a, sa
#define INITSU_2 a, b, sa, sb
#define INITSU_3 a, b, c, sa, sb, sc
#define INITSU_4 a, b, c, d, sa, sb, sc, sd
#define INITSU_5 a, b, c, d, e, sa, sb, sc, sd, se
#define TYPEU_1 "QBB$"
#define TYPEU_2 "QBBBB$"
#define TYPEU_3 "QBBBBBB$"
#define TYPEU_4 "QBBBBBBBB$"
#define TYPEU_5 "QBBBBBBBBBB$"
#define ARGSU_1 "a,sd_a"
#define ARGSU_2 "a,b,sd_a,sd_b"
#define ARGSU_3 "a,b,c,sd_a,sd_b,sd_c"
#define ARGSU_4 "a,b,c,d,sd_a,sd_b,sd_c,sd_d"
#define ARGSU_5 "a,b,c,d,e,sd_a,sd_b,sd_c,sd_d,sd_e"
#define UDFU_REF(fn, nc, nr, out) \
    static int32_t refu_##fn(const double *a, const double *s, rm_measured_out *res) { \
        const size_t cn = (size_t)(nc); const size_t rn = (size_t)(nr); uint32_t u[2] = {0}; rm_measured meas[4] = {{0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}}; \
        for (size_t i = 0; i != cn; ++i) { \
            if (count_arg(a[i], &u[i]) == 0) { return RM_PHYSSTATS_INVALID_INPUT; } \
            if (s[i] != 0.0) { return RM_PHYS_STATS_BAD_STD_DEV; } \
        } \
        for (size_t i = 0; i < rn; ++i) { meas[i].value = a[cn + i]; meas[i].std_dev = s[cn + i]; } \
        return rm_phys_stats_##fn##_u(CAT(CALLU_, CAT(nc, CAT(_, nr))), res, NULL); \
    }
#endif
