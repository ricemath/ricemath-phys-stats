#include "ricemath_physstats.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    double value = 0.0;
    double pair[2] = {0.0, 0.0};
    float small = 0.0f;
    RmPhysstatsErrorDetail detail;
    int32_t code;

    if (rm_physstats_normal_sf(3.0, &value, &detail) != RM_PHYSSTATS_OK) {
        return EXIT_FAILURE;
    }
    printf("normal_sf(3) = %.15g\n", value);
    if (rm_physstats_asimov_discovery_z(10.0, 100.0, &value, NULL) != RM_PHYSSTATS_OK) {
        return EXIT_FAILURE;
    }
    printf("asimov_discovery_z(10, 100) = %.15g\n", value);
    if (rm_physstats_poisson_pmf(10, 3.2, &value, NULL) != RM_PHYSSTATS_OK) {
        return EXIT_FAILURE;
    }
    printf("poisson_pmf(10, 3.2) = %.15g\n", value);
    if (rm_physstats_discovery_p_value(10, 3.2, &pair, NULL) != RM_PHYSSTATS_OK) {
        return EXIT_FAILURE;
    }
    printf("discovery_p_value(10, 3.2) = [%.15g, %.15g]\n", pair[0], pair[1]);
    if (rm_physstats_sidak_p_global_f32(0.01f, 5.0f, &small, NULL) != RM_PHYSSTATS_OK) {
        return EXIT_FAILURE;
    }
    printf("sidak_p_global_f32(0.01, 5) = %.6g\n", (double)small);
    code = rm_physstats_asimov_discovery_z(10.0, 0.0, &value, &detail);
    if (rm_physstats_error_kind(code) != RM_PHYSSTATS_INVALID_INPUT) {
        return EXIT_FAILURE;
    }
    printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
           " field=%s reason=%s\n", code, rm_physstats_error_kind(code),
           rm_physstats_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return EXIT_SUCCESS;
}
