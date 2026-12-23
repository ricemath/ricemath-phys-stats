/* Given the scalar uncertainty exports, when a C99 program replays the reference rows and the
 * edge cases (also on four threads), then values, deviations, gradients, notes and error details
 * match. Usage: scalar_uncertain <path of tests/data/uncertain_reference.tsv> */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_phys_stats_uncertain.h"

typedef RmPhysstatsErrorDetail detail_t;
typedef struct {
  const char *name;
  int nc, nr;
  int (*p64)(const uint32_t *, const double *, const double *, const double *, rm_measured_out *, double *, detail_t *);
  int (*p32)(const uint32_t *, const float *, const float *, const float *, rm_measured_out_f32 *, float *, detail_t *);
  int (*u64)(const uint32_t *, const double *, const double *, rm_measured_out *, detail_t *);
  int (*u32)(const uint32_t *, const float *, const float *, rm_measured_out_f32 *, detail_t *);
  int (*q64)(const uint32_t *, const double *, double *, detail_t *);
  int (*q32)(const uint32_t *, const float *, float *, detail_t *);
} fn_t;

static rm_measured mk64(double v, double s) { rm_measured m; m.value = v; m.std_dev = s; return m; }
static rm_measured_f32 mk32(float v, float s) { rm_measured_f32 m; m.value = v; m.std_dev = s; return m; }
#define CA0
#define CA1 c[0],
#define CA2 c[0], c[1],
#define RA1 x[0]
#define RA2 x[0], x[1]
#define RA3 x[0], x[1], x[2]
#define MA1(M) M(x[0], s[0])
#define MA2(M) M(x[0], s[0]), M(x[1], s[1])
#define MA3(M) M(x[0], s[0]), M(x[1], s[1]), M(x[2], s[2])

/* One wrapper set per function: NAME, count arity, real arity (token pasting by the macro). */
#define WRAP(NAME, CA, RA, MA) \
  static int NAME##_p64(const uint32_t *c, const double *x, const double *s, const double *r, rm_measured_out *o, double *g, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_propagate(CA x, s, r, o, g, d); } \
  static int NAME##_p32(const uint32_t *c, const float *x, const float *s, const float *r, rm_measured_out_f32 *o, float *g, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_f32_propagate(CA x, s, r, o, g, d); } \
  static int NAME##_u64(const uint32_t *c, const double *x, const double *s, rm_measured_out *o, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_u(CA MA(mk64), o, d); } \
  static int NAME##_u32(const uint32_t *c, const float *x, const float *s, rm_measured_out_f32 *o, detail_t *d) { (void)c; return rm_phys_stats_##NAME##_f32_u(CA MA(mk32), o, d); } \
  static int NAME##_q64(const uint32_t *c, const double *x, double *o, detail_t *d) { (void)c; return rm_physstats_##NAME(CA RA, o, d); } \
  static int NAME##_q32(const uint32_t *c, const float *x, float *o, detail_t *d) { (void)c; return rm_physstats_##NAME##_f32(CA RA, o, d); }
#define ROW(NAME, NC, NR) {#NAME, NC, NR, NAME##_p64, NAME##_p32, NAME##_u64, NAME##_u32, NAME##_q64, NAME##_q32}
#define MAPPED(NAME, CA, N) WRAP(NAME, CA, RA##N, MA##N)

MAPPED(asimov_discovery_z, CA0, 2)
MAPPED(asimov_discovery_z_unc, CA0, 3)
MAPPED(asimov_exclusion_z, CA0, 2)
MAPPED(normal_sf, CA0, 1)
MAPPED(normal_cdf, CA0, 1)
MAPPED(z_from_p, CA0, 1)
MAPPED(cls_from_q, CA0, 2)
MAPPED(expected_cls_limit, CA0, 3)
MAPPED(gross_vitells_p_global, CA0, 3)
MAPPED(trials_factor, CA0, 3)
MAPPED(sidak_p_global, CA0, 2)
MAPPED(li_ma_z, CA2, 1)
MAPPED(onoff_profile_b, CA2, 2)
MAPPED(onoff_q, CA2, 2)
MAPPED(poisson_pmf, CA1, 1)
MAPPED(poisson_cdf, CA1, 1)
MAPPED(poisson_sf, CA1, 1)
MAPPED(cls_upper_limit, CA1, 2)
MAPPED(lr_discovery_z, CA1, 1)
MAPPED(upper_limit, CA1, 1)
MAPPED(lower_limit, CA1, 1)

static const fn_t FNS[] = {
  ROW(asimov_discovery_z, 0, 2), ROW(asimov_discovery_z_unc, 0, 3), ROW(asimov_exclusion_z, 0, 2),
  ROW(normal_sf, 0, 1), ROW(normal_cdf, 0, 1), ROW(z_from_p, 0, 1), ROW(cls_from_q, 0, 2),
  ROW(expected_cls_limit, 0, 3), ROW(gross_vitells_p_global, 0, 3), ROW(trials_factor, 0, 3),
  ROW(sidak_p_global, 0, 2), ROW(li_ma_z, 2, 1), ROW(onoff_profile_b, 2, 2), ROW(onoff_q, 2, 2),
  ROW(poisson_pmf, 1, 1), ROW(poisson_cdf, 1, 1), ROW(poisson_sf, 1, 1), ROW(cls_upper_limit, 1, 2),
  ROW(lr_discovery_z, 1, 1), ROW(upper_limit, 1, 1), ROW(lower_limit, 1, 1)};
#define NFNS (sizeof FNS / sizeof FNS[0])

static int fails = 0;
#define CHECK(cond, what) do { if (!(cond)) { fprintf(stderr, "FAIL %s: %s (line %d)\n", what, #cond, __LINE__); fails++; } } while (0)
static int near_to(double a, double b, double tol) { return fabs(a - b) <= tol * fabs(b) + 1e-15; }
static int same_bits64(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
static int same_bits32(float a, float b) { return memcmp(&a, &b, sizeof a) == 0; }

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

static void replay_row(const fn_t *f, char **col) {
  uint32_t c[2] = {0, 0};
  double x[3], s[3], sd[3], ref_g[3], tmp[3], out_g[3], want, v;
  float x32[3], s32[3], z32[3] = {0, 0, 0}, g32[3], v32;
  rm_measured_out o, o2;
  rm_measured_out_f32 q, q2;
  detail_t d;
  int i, k;
  if (f->nc) {
    split(col[1], ':', tmp, 2);
    c[0] = (uint32_t)tmp[0];
    c[1] = (uint32_t)tmp[1];
  }
  CHECK(split(col[2], ';', x, 3) == f->nr, f->name);
  want = strtod(col[3], 0);
  CHECK(split(col[4], ';', ref_g, 3) == f->nr, f->name);
  memset(s, 0, sizeof s);
  CHECK(f->p64(c, x, s, 0, &o, out_g, &d) == 0, f->name);
  CHECK(near_to(o.value, want, 1e-9), f->name);
  CHECK(o.std_dev == 0.0 && o.note == 0, f->name);
  for (i = 0; i < f->nr; i++) CHECK(near_to(out_g[i], ref_g[i], 1e-9), f->name);
  CHECK(f->q64(c, x, &v, &d) == 0 && same_bits64(v, o.value), f->name);
  CHECK(f->u64(c, x, s, &o2, &d) == 0 && same_bits64(o2.value, o.value) && o2.std_dev == 0.0, f->name);
  for (i = 0; i < f->nr; i++) sd[i] = 0.01 * fabs(x[i]);
  k = f->p64(c, x, sd, 0, &o, out_g, &d);
  if (k == 0) {
    double var = 0.0;
    for (i = 0; i < f->nr; i++) var += ref_g[i] * ref_g[i] * sd[i] * sd[i];
    CHECK(o.note != 0 || near_to(o.std_dev, sqrt(var), 1e-8), f->name);
    CHECK(f->u64(c, x, sd, &o2, &d) == 0 && same_bits64(o2.std_dev, o.std_dev) && o2.note == o.note, f->name);
  }
  for (i = 0; i < f->nr; i++) { x32[i] = (float)x[i]; s32[i] = 0.0f; }
  k = f->q32(c, x32, &v32, &d);
  if (k == 0) {
    CHECK(f->p32(c, x32, s32, 0, &q, g32, &d) == 0 && same_bits32(q.value, v32), f->name);
    CHECK(f->u32(c, x32, s32, &q2, &d) == 0 && same_bits32(q2.value, v32) && q2.std_dev == 0.0f, f->name);
    for (i = 0; i < f->nr; i++) CHECK(near_to((double)g32[i], ref_g[i], 1e-3) || fabs((double)g32[i] - ref_g[i]) < 1e-5, f->name);
  } else {
    CHECK(f->p32(c, x32, s32, 0, &q, g32, &d) != 0, f->name);
  }
  (void)z32;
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
    for (i = 0; i < NFNS; i++) {
      if (strcmp(FNS[i].name, col[0]) == 0) { replay_row(&FNS[i], col); rows++; }
    }
  }
  fclose(fp);
  return rows;
}

static int kind(int code) { return code & 255; }
static int position(int code) { return code >> 8; }

static void edges(void) {
  detail_t d;
  rm_measured_out o, keep;
  rm_measured_out_f32 q;
  double x[2] = {5.0, 2.0}, s[2] = {0.5, 0.25}, sd0[2] = {0.0, 0.0}, g[2], gref[2], corr_a[4] = {1, 0.5, 0.5, 1}, corr_i[4] = {1, 0, 0, 1};
  double v[2] = {5.0, 2.0}, bad[2] = {0.5, -1.0};
  double oa_value, grad_sentinel[2] = {7.0, 7.0};
  rm_measured_out o_ind, o_cor;
  int code;
  memset(&o, 0x5a, sizeof o);
  keep = o;
  /* invalid deviations name std_dev and leave every output memory unchanged */
  code = rm_phys_stats_asimov_discovery_z_u(mk64(5.0, 0.5), mk64(2.0, -1.0), &o, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_STD_DEV && position(code) == 2 && memcmp(&o, &keep, sizeof o) == 0, "bad std_dev");
  CHECK(strcmp(d.field, "std_dev") == 0 && strstr(d.reason, "std_dev") != 0 && d.code == code, "bad std_dev detail");
  code = rm_phys_stats_asimov_discovery_z_u(mk64(5.0, INFINITY), mk64(2.0, 0.0), &o, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_STD_DEV && position(code) == 1 && memcmp(&o, &keep, sizeof o) == 0, "infinite std_dev");
  code = rm_phys_stats_asimov_discovery_z_u(mk64(5.0, 0.0), mk64(2.0, NAN), &o, 0);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_STD_DEV && position(code) == 2, "NaN std_dev without detail");
  code = rm_phys_stats_asimov_discovery_z_propagate(v, bad, 0, &o, grad_sentinel, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_STD_DEV && position(code) == 2 && grad_sentinel[0] == 7.0 && memcmp(&o, &keep, sizeof o) == 0, "propagate bad std_dev");
  /* an out-of-range nominal value is an invalid input at its position */
  code = rm_phys_stats_z_from_p_u(mk64(2.0, 0.0), &o, &d);
  CHECK(kind(code) == RM_PHYSSTATS_INVALID_INPUT && position(code) == 1 && memcmp(&o, &keep, sizeof o) == 0, "range");
  CHECK(strcmp(d.field, "p") == 0, "range field");
  code = rm_phys_stats_poisson_pmf_u(3, mk64(-1.0, 0.0), &o, &d);
  CHECK(kind(code) == RM_PHYSSTATS_INVALID_INPUT && position(code) == 2, "poisson range");
  /* missing required pointers */
  code = rm_phys_stats_asimov_discovery_z_u(mk64(5.0, 0.5), mk64(2.0, 0.5), 0, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 3, "null out");
  code = rm_phys_stats_asimov_discovery_z_propagate(0, s, 0, &o, g, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 1 && memcmp(&o, &keep, sizeof o) == 0, "null value");
  code = rm_phys_stats_asimov_discovery_z_propagate(x, 0, 0, &o, g, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 2, "null std_dev");
  code = rm_phys_stats_asimov_discovery_z_propagate(x, s, 0, 0, g, &d);
  CHECK(kind(code) == RM_PHYSSTATS_NULL_POINTER && position(code) == 4, "null propagate out");
  /* NULL corr and NULL out_grad are accepted; exact inputs keep the full gradient */
  CHECK(rm_phys_stats_asimov_discovery_z_propagate(x, s, 0, &o_ind, 0, 0) == 0, "null corr and grad");
  CHECK(rm_phys_stats_asimov_discovery_z_propagate(x, sd0, 0, &o, gref, &d) == 0 && o.std_dev == 0.0, "all exact");
  CHECK(gref[0] != 0.0 && gref[1] != 0.0, "exact gradient");
  oa_value = o.value;
  CHECK(rm_phys_stats_asimov_discovery_z_propagate(x, s, corr_i, &o, g, &d) == 0 && same_bits64(o.std_dev, o_ind.std_dev), "identity corr");
  CHECK(same_bits64(o.value, oa_value) && g[0] == gref[0] && g[1] == gref[1], "gradient independent of std_dev");
  CHECK(rm_phys_stats_asimov_discovery_z_propagate(x, s, corr_a, &o_cor, g, &d) == 0, "linked");
  {
    double var = 0.0;
    int i, j;
    for (i = 0; i < 2; i++) for (j = 0; j < 2; j++) var += gref[i] * s[i] * gref[j] * s[j] * corr_a[2 * i + j];
    CHECK(near_to(o_cor.std_dev, sqrt(var), 1e-12) && !same_bits64(o_cor.std_dev, o_ind.std_dev), "linked deviation");
  }
  corr_a[0] = 2.0;
  code = rm_phys_stats_asimov_discovery_z_propagate(x, s, corr_a, &o, grad_sentinel, &d);
  CHECK(kind(code) == RM_PHYS_STATS_BAD_CORRELATION && position(code) == 3 && grad_sentinel[0] == 7.0, "bad correlation");
  /* near_limit names the input; the full valid result is returned */
  CHECK(rm_phys_stats_poisson_pmf_u(5, mk64(1.0, 0.8), &o, &d) == 0 && o.note == RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256 * 1 && o.std_dev > 0.0, "near_limit");
  CHECK(strstr(rm_phys_stats_note_text(o.note), "input 1") != 0, "note text");
  CHECK(rm_phys_stats_poisson_pmf_f32_u(5, mk32(1.0f, 0.8f), &q, &d) == 0 && q.note == RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256 * 1, "near_limit f32");
  CHECK(rm_phys_stats_poisson_pmf_u(5, mk64(1.0, 0.01), &o, &d) == 0 && o.note == 0, "no note");
}

typedef struct { int id, ok; } job_t;
static void *work(void *arg) {
  job_t *j = (job_t *)arg;
  int it;
  double sv = 3.0 + j->id, bv = 10.0 + 5.0 * j->id, su = 0.1 * (j->id + 1);
  rm_measured_out want, got;
  detail_t d;
  j->ok = 1;
  if (rm_phys_stats_asimov_discovery_z_u(mk64(sv, su), mk64(bv, 0.0), &want, &d) != 0) { j->ok = 0; return 0; }
  for (it = 0; it < 2000; it++) {
    int code = rm_phys_stats_asimov_discovery_z_u(mk64(sv, su), mk64(bv, 0.0), &got, &d);
    if (code != 0 || memcmp(&got, &want, sizeof got) != 0) j->ok = 0;
    code = rm_phys_stats_asimov_discovery_z_u(mk64(sv, -su), mk64(bv, 0.0), &got, &d);
    if (kind(code) != RM_PHYS_STATS_BAD_STD_DEV || position(code) != 1 || d.code != code) j->ok = 0;
    code = rm_phys_stats_poisson_pmf_u((uint32_t)(j->id + 2), mk64(0.5 * (j->id + 1), 1.0), &got, &d);
    if (code != 0 || got.note != RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256) j->ok = 0;
  }
  return 0;
}

int main(int argc, char **argv) {
  pthread_t t[4];
  job_t jobs[4];
  int i, rows;
  if (argc < 2) return 2;
  rows = replay(argv[1]);
  CHECK(rows >= 40, "replayed rows");
  edges();
  for (i = 0; i < 4; i++) { jobs[i].id = i; pthread_create(&t[i], 0, work, &jobs[i]); }
  for (i = 0; i < 4; i++) { pthread_join(t[i], 0); CHECK(jobs[i].ok, "thread"); }
  printf("rows=%d fails=%d\n", rows, fails);
  return fails ? 1 : 0;
}
