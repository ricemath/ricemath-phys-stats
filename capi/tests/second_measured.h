/* A second header that defines the same guarded measured types. */
#ifndef RM_PHYS_STATS_MEASURED_TYPES
#define RM_PHYS_STATS_MEASURED_TYPES
#include <stdint.h>
typedef struct RmPhysStatsMeasured { double value; double std_dev; } RmPhysStatsMeasured;
typedef struct RmPhysStatsMeasuredF32 { float value; float std_dev; } RmPhysStatsMeasuredF32;
typedef struct RmPhysStatsMeasuredOut { double value; double std_dev; int32_t note; int32_t reserved; } RmPhysStatsMeasuredOut;
typedef struct RmPhysStatsMeasuredOutF32 { float value; float std_dev; int32_t note; } RmPhysStatsMeasuredOutF32;
#endif
