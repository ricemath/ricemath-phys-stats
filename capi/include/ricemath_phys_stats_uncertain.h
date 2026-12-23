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
/* Frozen measured types. Another header may define the same types under the
 * same guard; the first definition wins. Layout (double): input value 0, std_dev 8,
 * size 16; output value 0, std_dev 8, note 16, reserved 20, size 24.
 * Layout (float): input value 0, std_dev 4, size 8; output value 0, std_dev 4,
 * note 8, size 12. reserved is always zero.
 */
#ifndef RM_PHYS_STATS_MEASURED_TYPES
#define RM_PHYS_STATS_MEASURED_TYPES
typedef struct RmPhysStatsMeasured { double value; double std_dev; } RmPhysStatsMeasured;
typedef struct RmPhysStatsMeasuredF32 { float value; float std_dev; } RmPhysStatsMeasuredF32;
typedef struct RmPhysStatsMeasuredOut { double value; double std_dev; int32_t note; int32_t reserved; } RmPhysStatsMeasuredOut;
typedef struct RmPhysStatsMeasuredOutF32 { float value; float std_dev; int32_t note; } RmPhysStatsMeasuredOutF32;
#endif
/* Static zero-terminated text for a note; never null. */
const char *rm_phys_stats_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
