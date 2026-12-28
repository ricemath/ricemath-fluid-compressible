/* C99 tests of the uncertain calls: reference replay, linked inputs, limits, errors and four threads.
 * Usage: uncertain_calls <path of tests/data/uncertain_reference.tsv>. Exit code 0 when all checks pass. */
/* The POSIX feature macro is required by pthread.h under -std=c99. The NOLINT stays: the macro name is reserved by C and cannot be renamed, and the build flags of the gate are outside this row. */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <stdint.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_fluid_compressible_uncertain_calls.h"
#include "table.h"

#define NROWS (sizeof(rows) / sizeof(rows[0]))
#define MAXF 24

static int close_to(double a, double b, double tol)
{
    double scale = fabs(a) > fabs(b) ? fabs(a) : fabs(b);
    if (scale < 1e-300) {
        return 1;
    }
    return fabs(a - b) <= tol * scale;
}

static int same_f64(double a, double b)
{
    uint64_t x;
    uint64_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_f32(float a, float b)
{
    uint32_t x;
    uint32_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_out(const rm_measured_out *a, const rm_measured_out *b)
{
    return same_f64(a->value, b->value) && same_f64(a->std_dev, b->std_dev) && a->note == b->note;
}

static int same_arr(const double *a, const double *b, int n)
{
    int i;
    for (i = 0; i < n; i++) {
        if (!same_f64(a[i], b[i])) {
            return 0;
        }
    }
    return 1;
}

static const call_row *find(const char *name)
{
    size_t i;
    for (i = 0; i < NROWS; i++) {
        if (strcmp(rows[i].name, name) == 0) {
            return &rows[i];
        }
    }
    return NULL;
}

typedef struct {
    long failures;
    long checked;
    double checksum;
} tally;

static void check(tally *t, int ok, const char *what, const char *fn)
{
    t->checked++;
    if (!ok) {
        t->failures++;
        if (t->failures < 10) {
            (void)fprintf(stderr, "FAIL %s: %s\n", fn, what);
        }
    }
}

/* Splits a line at tabs; returns the number of fields. */
static int split_tabs(char *line, char **field, int max)
{
    int n = 0;
    char *p = line;
    field[n++] = p;
    while (*p != '\0' && *p != '\n') {
        if (*p == '\t' && n < max) {
            *p = '\0';
            field[n++] = p + 1;
        }
        p++;
    }
    *p = '\0';
    return n;
}

static int code_of(const char *branch)
{
    return (strcmp(branch, "super") == 0 || strcmp(branch, "sup") == 0 || strcmp(branch, "strong") == 0) ? 1 : 0;
}

typedef struct {
    const call_row *row;
    int code;
    int n;
    double v[3];
    double s[3];
    double ref_g[3];
    double expect_sd;
} ref_case;

/* Parses one reference line; returns 1 when the line is an applicable row. */
static int parse_case(char *line, ref_case *rc)
{
    char *field[MAXF + 3] = {NULL};
    double nums[MAXF] = {0.0};
    int nf;
    int k = 0;
    int i;
    int n;
    int full;
    if (line[0] == '#') {
        return 0;
    }
    nf = split_tabs(line, field, MAXF + 2);
    rc->row = find(field[0]);
    if (rc->row == NULL || nf < 4) {
        return 0;
    }
    for (i = 2; i < nf; i++) {
        if (field[i][0] != '\0' && k < MAXF) {
            nums[k++] = strtod(field[i], NULL);
        }
    }
    n = rc->row->n;
    if (n < 1 || n > 3) {
        return 0;
    }
    full = (k == 3 * n + 2);
    if (!full && k != 2 * n + 1) {
        return 0;
    }
    rc->n = n;
    rc->code = code_of(field[1]);
    rc->expect_sd = 0.0;
    for (i = 0; i < n; i++) {
        rc->v[i] = nums[i];
        rc->s[i] = full ? nums[n + i] : 0.01 * fabs(nums[i]) + 0.001;
        rc->ref_g[i] = nums[(full ? 2 * n : n) + 1 + i];
    }
    if (full) {
        rc->expect_sd = nums[3 * n + 1];
    } else {
        for (i = 0; i < n; i++) {
            rc->expect_sd += rc->ref_g[i] * rc->ref_g[i] * rc->s[i] * rc->s[i];
        }
        rc->expect_sd = sqrt(rc->expect_sd);
    }
    return 1;
}

static void replay_f64(const ref_case *rc, tally *t)
{
    const call_row *row = rc->row;
    double g[3] = {0.0};
    double plain = 0.0;
    rm_measured_out o = {0.0, 0.0, 0};
    rm_measured_out p = {0.0, 0.0, 0};
    int i;
    check(t, row->plain(rc->v, rc->code, &plain) == 0, "plain status", row->name);
    check(t, row->u(rc->v, rc->s, rc->code, &o) == 0, "u status", row->name);
    check(t, row->p(rc->v, rc->s, NULL, rc->code, &p, g) == 0, "propagate status", row->name);
    check(t, same_f64(plain, o.value), "u value bits", row->name);
    check(t, same_f64(plain, p.value), "propagate value bits", row->name);
    check(t, close_to(o.std_dev, rc->expect_sd, 1e-9), "u std_dev", row->name);
    check(t, close_to(p.std_dev, rc->expect_sd, 1e-9), "propagate std_dev", row->name);
    for (i = 0; i < rc->n; i++) {
        check(t, close_to(g[i], rc->ref_g[i], 1e-9), "gradient", row->name);
    }
    t->checksum += o.std_dev + p.value;
}

static void replay_f32(const ref_case *rc, tally *t)
{
    const call_row *row = rc->row;
    double g[3] = {0.0};
    float plain32 = 0.0F;
    rm_measured_out_f32 o32 = {0.0F, 0.0F, 0};
    rm_measured_out_f32 p32 = {0.0F, 0.0F, 0};
    if (row->plain32(rc->v, rc->code, &plain32) != 0) {
        return;
    }
    check(t, row->u32(rc->v, rc->s, rc->code, &o32) == 0, "u32 status", row->name);
    check(t, row->p32(rc->v, rc->s, NULL, rc->code, &p32, g) == 0, "propagate32 status", row->name);
    check(t, same_f32(plain32, o32.value), "u32 value bits", row->name);
    check(t, same_f32(plain32, p32.value), "propagate32 value bits", row->name);
    check(t, close_to((double)o32.std_dev, rc->expect_sd, 2e-2), "u32 std_dev", row->name);
    check(t, close_to((double)p32.std_dev, (double)o32.std_dev, 1e-5), "propagate32 std_dev", row->name);
}

/* Given the rows of the reference, when the measured and propagation forms run in both precisions,
 * then the nominal values have the bits of the plain calls and deviations and gradients agree. */
static void replay(const char *path, tally *t)
{
    char line[4096];
    ref_case rc;
    FILE *f = fopen(path, "r");
    if (f == NULL) {
        t->failures++;
        return;
    }
    memset(&rc, 0, sizeof rc);
    while (fgets(line, (int)sizeof line, f) != NULL) {
        if (parse_case(line, &rc)) {
            replay_f64(&rc, t);
            replay_f32(&rc, t);
        }
    }
    (void)fclose(f);
}

static int kind(int status)
{
    return status & 255;
}

/* Given linked, partly exact and exact inputs, when propagate runs, then the variance is the full sum. */
static void linked(tally *t)
{
    const call_row *row = find("isentropic_pressure_ratio");
    double v[2] = {1.4, 2.0};
    double s[2] = {0.02, 0.1};
    double r[4] = {1.0, 0.5, 0.5, 1.0};
    double eye[4] = {1.0, 0.0, 0.0, 1.0};
    double g[2] = {0.0, 0.0};
    double g2[2] = {0.0, 0.0};
    double var = 0.0;
    rm_measured_out a = {0.0, 0.0, 0};
    rm_measured_out b = {0.0, 0.0, 0};
    rm_measured_out c = {0.0, 0.0, 0};
    int i;
    int j;
    t->checked++;
    if (row == NULL) {
        t->failures++;
        return;
    }
    check(t, row->p(v, s, r, 0, &a, g) == 0, "linked status", row->name);
    for (i = 0; i < 2; i++) {
        for (j = 0; j < 2; j++) {
            var += g[i] * g[j] * s[i] * s[j] * r[i * 2 + j];
        }
    }
    check(t, close_to(a.std_dev, sqrt(var), 1e-9), "linked variance", row->name);
    check(t, row->p(v, s, NULL, 0, &b, g2) == 0 && row->p(v, s, eye, 0, &c, g2) == 0, "identity status", row->name);
    check(t, same_out(&b, &c), "NULL correlation is identity", row->name);
    check(t, close_to(b.std_dev, sqrt(g[0] * g[0] * s[0] * s[0] + g[1] * g[1] * s[1] * s[1]), 1e-9), "independent", row->name);
    s[0] = 0.0;
    check(t, row->p(v, s, NULL, 0, &b, g2) == 0, "partly exact status", row->name);
    check(t, close_to(b.std_dev, fabs(g[1]) * s[1], 1e-9) && close_to(g2[0], g[0], 1e-12), "partly exact", row->name);
    s[1] = 0.0;
    check(t, row->p(v, s, NULL, 0, &b, g2) == 0 && b.std_dev == 0.0 && g2[0] != 0.0 && g2[1] != 0.0, "all exact", row->name);
    check(t, row->p(v, s, NULL, 0, &b, NULL) == 0, "NULL out_grad", row->name);
}

/* Given an input within two deviations of its limit, when a call runs, then status is 0 and a note names it. */
static void limits(tally *t)
{
    const call_row *row = find("normal_shock_mach");
    double v[2] = {1.4, 1.01};
    double s[2] = {0.0, 0.02};
    rm_measured_out o = {0.0, 0.0, 0};
    rm_measured_out p = {0.0, 0.0, 0};
    double g[2] = {0.0, 0.0};
    t->checked++;
    if (row == NULL) {
        t->failures++;
        return;
    }
    check(t, row->u(v, s, 0, &o) == 0 && row->p(v, s, NULL, 0, &p, g) == 0, "near limit status", row->name);
    check(t, o.note == RM_NOTE_NEAR_LIMIT + 256 * 2 && p.note == o.note, "near_limit note names mach", row->name);
    check(t, o.std_dev > 0.0 && isfinite(o.value), "complete result", row->name);
    s[1] = 0.001;
    check(t, row->u(v, s, 0, &o) == 0 && o.note == 0, "no note inside the range", row->name);
}

/* Given invalid calls, when they run, then each reports its error and keeps every output byte. */
static void errors_input(tally *t, const call_row *row)
{
    double v[2] = {1.4, 2.0};
    double s[2] = {0.01, 0.01};
    const double bad[3] = {-1.0, (double)INFINITY, (double)NAN};
    double g[2] = {0.0, 0.0};
    double g0[2];
    double r[4] = {2.0, 0.0, 0.0, 1.0};
    rm_measured_out o = {0.0, 0.0, 0};
    rm_measured_out o0;
    rm_comp_error_detail d;
    rm_measured m1 = {1.4, 0.0};
    rm_measured m2 = {2.0, -1.0};
    int i;
    int st;
    memset(&o0, 0xAB, sizeof o0);
    memset(g0, 0xCD, sizeof g0);
    for (i = 0; i < 3; i++) {
        s[1] = bad[i];
        o = o0;
        memcpy(g, g0, sizeof g);
        check(t, kind(row->u(v, s, 0, &o)) == RM_COMP_BAD_STD_DEV, "u bad std_dev", row->name);
        check(t, kind(row->p(v, s, NULL, 0, &o, g)) == RM_COMP_BAD_STD_DEV, "propagate bad std_dev", row->name);
        check(t, same_out(&o, &o0) && same_arr(g, g0, 2), "bad std_dev keeps buffers", row->name);
    }
    memset(&d, 0x55, sizeof d);
    st = rm_comp_normal_shock_mach_u(m1, m2, &o, &d);
    check(t, kind(st) == RM_COMP_BAD_STD_DEV && (st >> 8) - 1 == 1 && st == d.code, "bad std_dev code and position", row->name);
    check(t, strcmp(d.field, "std_dev") == 0, "bad std_dev field", row->name);
    s[1] = 0.01;
    v[1] = 0.5;
    o = o0;
    check(t, kind(row->u(v, s, 0, &o)) == RM_COMP_INVALID_INPUT && same_out(&o, &o0), "out of range nominal", row->name);
    check(t, kind(row->p(v, s, NULL, 0, &o, g)) == RM_COMP_INVALID_INPUT && same_arr(g, g0, 2), "propagate out of range", row->name);
    v[1] = 2.0;
    memcpy(g, g0, sizeof g);
    check(t, kind(row->p(v, s, r, 0, &o, g)) == RM_COMP_BAD_CORRELATION && same_arr(g, g0, 2), "bad correlation", row->name);
}

static void errors_null(tally *t, const call_row *row)
{
    const double v[2] = {1.4, 2.0};
    const double s[2] = {0.01, 0.01};
    double g[2] = {0.0, 0.0};
    rm_measured_out o = {0.0, 0.0, 0};
    rm_comp_error_detail d;
    rm_measured m1 = {1.4, 0.0};
    memset(&d, 0x55, sizeof d);
    check(t, kind(rm_comp_normal_shock_mach_u(m1, m1, NULL, &d)) == RM_COMP_NULL_POINTER, "NULL out", row->name);
    check(t, kind(rm_comp_normal_shock_mach_propagate(NULL, s, NULL, &o, g, &d)) == RM_COMP_NULL_POINTER, "NULL values", row->name);
    check(t, strcmp(d.field, "values") == 0, "NULL values field", row->name);
    check(t, kind(rm_comp_normal_shock_mach_propagate(v, NULL, NULL, &o, g, NULL)) == RM_COMP_NULL_POINTER, "NULL std_devs", row->name);
    check(t, kind(rm_comp_normal_shock_mach_propagate(v, s, NULL, NULL, g, NULL)) == RM_COMP_NULL_POINTER, "NULL out propagate", row->name);
}

/* The slope of the area ratio is not finite at ratio 1: no output is available. */
static void errors_unavailable(tally *t, const call_row *area)
{
    double v[2] = {1.4, 1.0};
    double s[2] = {0.0, 0.01};
    double g[2];
    double g0[2];
    rm_measured_out o0;
    rm_measured_out o;
    int st;
    memset(&o0, 0xAB, sizeof o0);
    memset(g0, 0xCD, sizeof g0);
    o = o0;
    memcpy(g, g0, sizeof g);
    st = area->u(v, s, 0, &o);
    check(t, kind(st) == RM_COMP_UNAVAILABLE && same_out(&o, &o0), "no available output", area->name);
    check(t, kind(area->p(v, s, NULL, 0, &o, g)) == RM_COMP_UNAVAILABLE && same_arr(g, g0, 2), "propagate no output", area->name);
    check(t, strcmp(rm_fluid_compressible_u_status_name(st), "unavailable") == 0, "status name", area->name);
}

static void errors(tally *t)
{
    const call_row *row = find("normal_shock_mach");
    const call_row *area = find("isentropic_mach_from_area_ratio");
    t->checked++;
    if (row == NULL || area == NULL) {
        t->failures++;
        return;
    }
    errors_input(t, row);
    errors_null(t, row);
    errors_unavailable(t, area);
}

typedef struct {
    const char *path;
    tally result;
} job;

static void *worker(void *arg)
{
    job *j = (job *)arg;
    replay(j->path, &j->result);
    linked(&j->result);
    limits(&j->result);
    errors(&j->result);
    return NULL;
}

int main(int argc, char **argv)
{
    job jobs[4];
    pthread_t th[4];
    tally main_tally;
    int i;
    int bad = 0;
    if (argc != 2) {
        (void)fprintf(stderr, "usage: uncertain_calls <uncertain_reference.tsv>\n");
        return 2;
    }
    memset(&main_tally, 0, sizeof main_tally);
    replay(argv[1], &main_tally);
    linked(&main_tally);
    limits(&main_tally);
    errors(&main_tally);
    (void)printf("checks %ld failures %ld\n", main_tally.checked, main_tally.failures);
    if (main_tally.failures != 0 || main_tally.checked < 1000) {
        return 1;
    }
    for (i = 0; i < 4; i++) {
        memset(&jobs[i], 0, sizeof jobs[i]);
        jobs[i].path = argv[1];
        if (pthread_create(&th[i], NULL, worker, &jobs[i]) != 0) {
            return 3;
        }
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(th[i], NULL);
        if (jobs[i].result.failures != 0 || jobs[i].result.checked != main_tally.checked
            || jobs[i].result.checksum != main_tally.checksum) {
            bad = 1;
        }
    }
    (void)printf("threads %s\n", bad ? "differ" : "agree");
    return bad;
}
