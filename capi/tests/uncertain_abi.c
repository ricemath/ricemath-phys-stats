/* Given both headers (either order, C99 and C++), when layouts and note text are checked,
 * then the frozen layout and the note decoder match the documented ABI. */
#ifdef SECOND_FIRST
#include "second_measured.h"
#include "ricemath_phys_stats_uncertain.h"
#else
#include "ricemath_phys_stats_uncertain.h"
#include "second_measured.h"
#endif
#include <stddef.h>
#include <string.h>

typedef char sz_in[(sizeof(RmPhysStatsMeasured) == 16) ? 1 : -1];
typedef char sz_in32[(sizeof(RmPhysStatsMeasuredF32) == 8) ? 1 : -1];
typedef char sz_out[(sizeof(RmPhysStatsMeasuredOut) == 24) ? 1 : -1];
typedef char sz_out32[(sizeof(RmPhysStatsMeasuredOutF32) == 12) ? 1 : -1];
typedef char off_sd[(offsetof(RmPhysStatsMeasuredOut, std_dev) == 8) ? 1 : -1];
typedef char off_note[(offsetof(RmPhysStatsMeasuredOut, note) == 16) ? 1 : -1];
typedef char off_sd32[(offsetof(RmPhysStatsMeasuredOutF32, std_dev) == 4) ? 1 : -1];
typedef char off_note32[(offsetof(RmPhysStatsMeasuredOutF32, note) == 8) ? 1 : -1];

int main(void) {
  int pos;
  if (strcmp(rm_phys_stats_note_text(0), "no warning") != 0) { return 1; }
  for (pos = 0; pos < 5; pos++) {
    const char *n = rm_phys_stats_note_text(RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256 * (pos + 1));
    const char *u = rm_phys_stats_note_text(RM_PHYS_STATS_NOTE_UNAVAILABLE + 256 * (pos + 1));
    char digit[16];
    digit[0] = (char)('1' + pos);
    digit[1] = 0;
    if (strncmp(n, "near_limit", 10) != 0 || strstr(n, digit) == 0) { return 2; }
    if (strncmp(u, "unavailable", 11) != 0 || strstr(u, digit) == 0) { return 3; }
  }
  if (RM_PHYS_STATS_BAD_STD_DEV == RM_PHYS_STATS_BAD_CORRELATION) { return 4; }
  if (RM_PHYS_STATS_UNAVAILABLE <= RM_PHYSSTATS_UNKNOWN_ERROR) { return 5; }
  return 0;
}
