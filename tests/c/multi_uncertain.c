/* Given the multi-output uncertainty exports, when a C99 program replays the reference rows and
 * the edge cases (also on four threads), then values, deviations, row-major gradients, notes and
 * error details match. Usage: multi_uncertain <path of tests/data/uncertain_reference.tsv> */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_physstats.h"
#include "ricemath_phys_stats_uncertain.h"

typedef RmPhysstatsErrorDetail detail_t;
static int fails = 0;
#define CHECK(c, what) do { if (!(c)) { fprintf(stderr, "FAIL %s (line %d)\n", what, __LINE__); fails++; } } while (0)

static rm_measured mk64(double v, double s) { rm_measured m; m.value = v; m.std_dev = s; return m; }
static rm_measured_f32 mk32(float v, float s) { rm_measured_f32 m; m.value = v; m.std_dev = s; return m; }
static int near_to(double a, double b, double tol) { return fabs(a - b) <= tol * fabs(b) + 1e-15; }
static int same64(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
static int same32(float a, float b) { return memcmp(&a, &b, sizeof a) == 0; }
static int kind(int code) { return code & 255; }
static int position(int code) { return code >> 8; }

typedef struct {
  const char *name;
  int nc, nr, no;
  int (*p64)(const uint32_t *, const double *, const double *, const double *, rm_measured_out *, double *, detail_t *);
  int (*p32)(const uint32_t *, const float *, const float *, const float *, rm_measured_out_f32 *, float *, detail_t *);
  int (*u64)(const uint32_t *, const double *, const double *, rm_measured_out *, detail_t *);
  int (*u32)(const uint32_t *, const float *, const float *, rm_measured_out_f32 *, detail_t *);
  int (*q64)(const uint32_t *, const double *, double *, detail_t *);
  int (*q32)(const uint32_t *, const float *, float *, detail_t *);
} fn_t;

#define CA0
#define CA1 c[0],
#define RA1 x[0]
#define RA2 x[0], x[1]
#define RA4 x[0], x[1], x[2], x[3]
#define MA1(M) M(x[0], s[0])
#define MA2(M) M(x[0], s[0]), M(x[1], s[1])
#define MA4(M) M(x[0], s[0]), M(x[1], s[1]), M(x[2], s[2]), M(x[3], s[3])

/* One wrapper set per function; token pasting maps the arity to the argument lists. */
#define WRAP(NAME, CA, RA, MA, NO) \
  static int NAME##_p64(const uint32_t *c, const double *x, const double *s, const double *r, rm_measured_out *o, double *g, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_propagate(CA x, s, r, o, g, d); } \
  static int NAME##_p32(const uint32_t *c, const float *x, const float *s, const float *r, rm_measured_out_f32 *o, float *g, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_f32_propagate(CA x, s, r, o, g, d); } \
  static int NAME##_u64(const uint32_t *c, const double *x, const double *s, rm_measured_out *o, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_u(CA MA(mk64), o, d); } \
  static int NAME##_u32(const uint32_t *c, const float *x, const float *s, rm_measured_out_f32 *o, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_f32_u(CA MA(mk32), o, d); } \
  static int NAME##_q64(const uint32_t *c, const double *x, double *o, detail_t *d) { (void)c; return rm_physstats_##NAME(CA RA, (double (*)[NO])o, d); } \
  static int NAME##_q32(const uint32_t *c, const float *x, float *o, detail_t *d) { (void)c; return rm_physstats_##NAME##_f32(CA RA, (float (*)[NO])o, d); }
#define ROW(NAME, NC, NR, NO) {#NAME, NC, NR, NO, NAME##_p64, NAME##_p32, NAME##_u64, NAME##_u32, NAME##_q64, NAME##_q32}

WRAP(p_value_from_q, CA0, RA1, MA1, 2)
WRAP(p_value_q_tilde, CA0, RA2, MA2, 2)
WRAP(discovery_p_value, CA1, RA1, MA1, 2)
WRAP(fc_interval, CA1, RA4, MA4, 2)
WRAP(central_interval, CA1, RA1, MA1, 2)
WRAP(cls_values, CA1, RA2, MA2, 3)
WRAP(cls_expected_limits, CA0, RA2, MA2, 5)

static const fn_t FNS[] = {
  ROW(p_value_from_q, 0, 1, 2), ROW(p_value_q_tilde, 0, 2, 2), ROW(discovery_p_value, 1, 1, 2),
  ROW(fc_interval, 1, 4, 2), ROW(central_interval, 1, 1, 2), ROW(cls_values, 1, 2, 3),
  ROW(cls_expected_limits, 0, 2, 5)};
#define NFNS (sizeof FNS / sizeof FNS[0])

static int split(char *text, char sep, double *out, int max) {
  int n = 0;
  char *p = text;
  while (n < max) {
    char *end;
    out[n++] = strtod(p, &end);
    if (*end != sep) break;
    p = end + 1;
  }
  return n;
}

/* Reference column 1 is "out" or "n:out"; the plain result and the measured result agree bitwise. */
static void replay_row(const fn_t *f, char **col) {
  uint32_t c[1] = {0};
  double x[4], s[4], sd[4], ref_g[4], tmp[2], out_g[20], want, plain[5];
  float x32[4], s32[4], plain32[5], g32[20];
  rm_measured_out o[5], o2[5];
  rm_measured_out_f32 q[5], q2[5];
  detail_t d;
  int i, which;
  split(col[1], ':', tmp, 2);
  if (f->nc) { c[0] = (uint32_t)tmp[0]; which = (int)tmp[1]; } else which = (int)tmp[0];
  CHECK(split(col[2], ';', x, 4) == f->nr, f->name);
  want = strtod(col[3], 0);
  CHECK(split(col[4], ';', ref_g, 4) == f->nr, f->name);
  memset(s, 0, sizeof s);
  CHECK(f->p64(c, x, s, 0, o, out_g, &d) == 0, f->name);
  CHECK(near_to(o[which].value, want, 1e-9), f->name);
  CHECK(o[which].std_dev == 0.0 && o[which].note == 0, f->name);
  for (i = 0; i < f->nr; i++) CHECK(near_to(out_g[which * f->nr + i], ref_g[i], 1e-9), f->name);
  CHECK(f->q64(c, x, plain, &d) == 0, f->name);
  for (i = 0; i < f->no; i++) CHECK(same64(plain[i], o[i].value), f->name);
  CHECK(f->u64(c, x, s, o2, &d) == 0, f->name);
  for (i = 0; i < f->no; i++) CHECK(same64(o2[i].value, o[i].value) && o2[i].std_dev == 0.0, f->name);
  for (i = 0; i < f->nr; i++) sd[i] = 0.01 * fabs(x[i]);
  if (f->p64(c, x, sd, 0, o, out_g, &d) == 0) {
    double var = 0.0;
    for (i = 0; i < f->nr; i++) var += ref_g[i] * ref_g[i] * sd[i] * sd[i];
    CHECK(o[which].note != 0 || near_to(o[which].std_dev, sqrt(var), 1e-8), f->name);
    CHECK(f->u64(c, x, sd, o2, &d) == 0, f->name);
    for (i = 0; i < f->no; i++) CHECK(same64(o2[i].std_dev, o[i].std_dev) && o2[i].note == o[i].note, f->name);
  }
  for (i = 0; i < f->nr; i++) { x32[i] = (float)x[i]; s32[i] = 0.0f; }
  if (f->q32(c, x32, plain32, &d) == 0) {
    CHECK(f->p32(c, x32, s32, 0, q, g32, &d) == 0, f->name);
    CHECK(f->u32(c, x32, s32, q2, &d) == 0, f->name);
    for (i = 0; i < f->no; i++) CHECK(same32(q[i].value, plain32[i]) && same32(q2[i].value, plain32[i]), f->name);
    for (i = 0; i < f->nr; i++) CHECK(near_to((double)g32[which * f->nr + i], ref_g[i], 1e-3) || fabs((double)g32[which * f->nr + i] - ref_g[i]) < 1e-5, f->name);
  } else {
    CHECK(f->p32(c, x32, s32, 0, q, g32, &d) != 0, f->name);
  }
}

static int replay(const char *path) {
  char line[4096], *col[6];
  int rows = 0;
  FILE *fp = fopen(path, "r");
  if (!fp) { fprintf(stderr, "cannot open %s\n", path); return -1; }
  while (fgets(line, sizeof line, fp)) {
    size_t i, n = 0;
    char *p = line;
    if (line[0] == '#') continue;
    line[strcspn(line, "\r\n")] = 0;
    while (n < 6) { col[n++] = p; p = strchr(p, '\t'); if (!p) break; *p++ = 0; }
    if (n < 5) continue;
    for (i = 0; i < NFNS; i++) if (strcmp(FNS[i].name, col[0]) == 0) { replay_row(&FNS[i], col); rows++; }
  }
  fclose(fp);
  return rows;
}

static void edges(void) {
  detail_t d;
  rm_measured_out o[5], keep[5], oc[5];
  rm_measured_out_f32 q[5];
  double grad[10], sentinel[10], v[1] = {0.9}, sv[1] = {0.0}, bad[1] = {-1.0}, corr[1] = {1.0};
  double fv[4] = {2.0, 0.9, 0.05, 12.0}, fs[4] = {0.05, 0.0, 0.0, 0.0};
  int code, i;
  memset(o, 0x5a, sizeof o);
  memcpy(keep, o, sizeof o);
  for (i = 0; i < 10; i++) sentinel[i] = 7.0;
  /* invalid deviation, invalid nominal and NULL pointers leave every output untouched */
  code = rm_phys_stats_central_interval_u(3, mk64(0.9, -1.0), o, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_STD_DEV && position(code) == 2 && d.code == code && memcmp(o, keep, sizeof o) == 0, "bad std_dev");
  CHECK(strcmp(d.field, "std_dev") == 0, "bad std_dev field");
  code = rm_phys_stats_central_interval_propagate(3, v, bad, 0, o, sentinel, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_STD_DEV && sentinel[0] == 7.0 && memcmp(o, keep, sizeof o) == 0, "propagate bad std_dev");
  code = rm_phys_stats_central_interval_u(3, mk64(2.0, 0.0), o, &d);
  CHECK(kind(code) == RM_PHYSSTATS_INVALID_INPUT && position(code) == 2 && memcmp(o, keep, sizeof o) == 0, "invalid nominal");
  code = rm_phys_stats_central_interval_u(3, mk64(0.9, 0.0), 0, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 3, "null out");
  code = rm_phys_stats_central_interval_propagate(3, 0, sv, 0, o, sentinel, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 2 && sentinel[0] == 7.0, "null value");
  code = rm_phys_stats_central_interval_propagate(3, v, 0, 0, o, sentinel, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 3, "null std_dev");
  /* optional NULL corr and NULL out_grad; the gradient is outputs by inputs, row-major */
  CHECK(rm_phys_stats_central_interval_propagate(3, v, sv, 0, o, 0, 0) == 0, "null corr and grad");
  CHECK(rm_phys_stats_central_interval_propagate(3, v, sv, corr, o, grad, &d) == 0, "identity corr");
  CHECK(grad[0] < 0.0 && grad[1] > 0.0, "gradient rows");
  corr[0] = 2.0;
  code = rm_phys_stats_central_interval_propagate(3, v, sv, corr, o, sentinel, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_CORRELATION && sentinel[0] == 7.0, "bad correlation");
  /* a jump of one output: status zero, only that output unavailable, the other normal */
  code = rm_phys_stats_fc_interval_u(3, mk64(2.0, 0.05), mk64(0.9, 0.0), mk64(0.05, 0.0), mk64(12.0, 0.0), o, &d);
  CHECK(code == 0 && o[0].note == 0 && isfinite(o[0].value) && isfinite(o[0].std_dev), "partial: normal field");
  CHECK(kind(o[1].note) == RM_PHYS_STATS_NOTE_UNAVAILABLE && isnan(o[1].value) && isnan(o[1].std_dev), "partial: lost field");
  CHECK(strlen(rm_phys_stats_note_text(o[1].note)) > 0, "unavailable note text");
  memset(sentinel, 0, sizeof sentinel);
  code = rm_phys_stats_fc_interval_propagate(3, fv, fs, 0, oc, grad, &d);
  CHECK(code == 0 && oc[0].note == 0 && kind(oc[1].note) == RM_PHYS_STATS_NOTE_UNAVAILABLE, "partial propagate");
  CHECK(same64(oc[0].value, o[0].value) && same64(oc[0].std_dev, o[0].std_dev), "partial forms agree");
  CHECK(isnan(grad[4]) && isnan(grad[7]) && !isnan(grad[0]), "lost gradient row is NaN");
  /* a jump of every output fails and writes nothing */
  memset(o, 0x5a, sizeof o);
  memset(grad, 0, sizeof grad);
  code = rm_phys_stats_fc_interval_u(3, mk64(2.0, 0.5), mk64(0.9, 0.0), mk64(0.05, 0.0), mk64(12.0, 0.0), o, &d);
  CHECK(kind(code) == RM_PHYS_STATS_UNAVAILABLE && memcmp(o, keep, 2 * sizeof o[0]) == 0, "all lost");
  fs[0] = 0.5;
  code = rm_phys_stats_fc_interval_propagate(3, fv, fs, 0, o, grad, &d);
  CHECK(kind(code) == RM_PHYS_STATS_UNAVAILABLE && memcmp(o, keep, 2 * sizeof o[0]) == 0 && grad[0] == 0.0, "all lost propagate");
  /* near_limit names the input and returns status zero */
  code = rm_phys_stats_central_interval_u(3, mk64(0.9, 0.05), o, &d);
  CHECK(code == 0 && o[0].note == RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256 && o[1].note == o[0].note, "near_limit");
  code = rm_phys_stats_central_interval_f32_u(3, mk32(0.9f, 0.06f), q, &d);
  CHECK(code == 0 && q[0].note == RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256, "near_limit f32");
}

typedef struct { int id, ok; } job_t;
static void *work(void *arg) {
  job_t *j = (job_t *)arg;
  int it;
  rm_measured_out want[2], got[2];
  detail_t d;
  double cl = 0.80 + 0.04 * j->id;
  j->ok = 1;
  if (rm_phys_stats_central_interval_u((uint32_t)(j->id + 2), mk64(cl, 0.001), want, &d) != 0) { j->ok = 0; return 0; }
  for (it = 0; it < 2000; it++) {
    int code = rm_phys_stats_central_interval_u((uint32_t)(j->id + 2), mk64(cl, 0.001), got, &d);
    if (code != 0 || memcmp(got, want, sizeof got) != 0) j->ok = 0;
    code = rm_phys_stats_central_interval_u((uint32_t)(j->id + 2), mk64(cl, -0.001 * (j->id + 1)), got, &d);
    if (kind(code) != RM_PHYS_STATS_BAD_STD_DEV || d.code != code) j->ok = 0;
  }
  return 0;
}

int main(int argc, char **argv) {
  pthread_t t[4];
  job_t jobs[4];
  int i, rows;
  if (argc < 2) return 2;
  rows = replay(argv[1]);
  CHECK(rows >= 30, "replayed rows");
  edges();
  for (i = 0; i < 4; i++) { jobs[i].id = i; pthread_create(&t[i], 0, work, &jobs[i]); }
  for (i = 0; i < 4; i++) { pthread_join(t[i], 0); CHECK(jobs[i].ok, "thread"); }
  printf("rows=%d fails=%d\n", rows, fails);
  return fails ? 1 : 0;
}
