/* C99 tests of the uncertain calls: reference replay, linked inputs, limits, errors and four threads.
 * Usage: uncertain_calls <path of tests/data/uncertain_reference.tsv>. Exit code 0 when all checks pass. */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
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

/* Given the rows of the reference, when the measured and propagation forms run in both precisions,
 * then the nominal values have the bits of the plain calls and deviations and gradients agree. */
static void replay(const char *path, tally *t)
{
    char line[4096];
    char *field[MAXF + 3];
    FILE *f = fopen(path, "r");
    if (f == NULL) {
        t->failures++;
        return;
    }
    while (fgets(line, (int)sizeof line, f) != NULL) {
        const call_row *row;
        double nums[MAXF];
        double v[3], s[3], ref_g[3], plain, expect_sd = 0.0;
        double g[3];
        rm_measured_out o, p;
        rm_measured_out_f32 o32, p32;
        float plain32;
        int nf, k = 0, i, n, code, full;
        if (line[0] == '#') {
            continue;
        }
        nf = split_tabs(line, field, MAXF + 2);
        row = find(field[0]);
        if (row == NULL || nf < 4) {
            continue;
        }
        for (i = 2; i < nf; i++) {
            if (field[i][0] != '\0' && k < MAXF) {
                nums[k++] = strtod(field[i], NULL);
            }
        }
        n = row->n;
        full = (k == 3 * n + 2);
        if (!full && k != 2 * n + 1) {
            continue;
        }
        code = code_of(field[1]);
        for (i = 0; i < n; i++) {
            v[i] = nums[i];
            if (full) {
                s[i] = nums[n + i];
                ref_g[i] = nums[2 * n + 1 + i];
            } else {
                s[i] = 0.01 * fabs(v[i]) + 0.001;
                ref_g[i] = nums[n + 1 + i];
            }
        }
        if (full) {
            expect_sd = nums[3 * n + 1];
        } else {
            for (i = 0; i < n; i++) {
                expect_sd += ref_g[i] * ref_g[i] * s[i] * s[i];
            }
            expect_sd = sqrt(expect_sd);
        }
        check(t, row->plain(v, code, &plain) == 0, "plain status", row->name);
        check(t, row->u(v, s, code, &o) == 0, "u status", row->name);
        check(t, row->p(v, s, NULL, code, &p, g) == 0, "propagate status", row->name);
        check(t, memcmp(&plain, &o.value, sizeof plain) == 0, "u value bits", row->name);
        check(t, memcmp(&plain, &p.value, sizeof plain) == 0, "propagate value bits", row->name);
        check(t, close_to(o.std_dev, expect_sd, 1e-9), "u std_dev", row->name);
        check(t, close_to(p.std_dev, expect_sd, 1e-9), "propagate std_dev", row->name);
        for (i = 0; i < n; i++) {
            check(t, close_to(g[i], ref_g[i], 1e-9), "gradient", row->name);
        }
        t->checksum += o.std_dev + p.value;
        if (row->plain32(v, code, &plain32) == 0) {
            check(t, row->u32(v, s, code, &o32) == 0, "u32 status", row->name);
            check(t, row->p32(v, s, NULL, code, &p32, g) == 0, "propagate32 status", row->name);
            check(t, memcmp(&plain32, &o32.value, sizeof plain32) == 0, "u32 value bits", row->name);
            check(t, memcmp(&plain32, &p32.value, sizeof plain32) == 0, "propagate32 value bits", row->name);
            check(t, close_to((double)o32.std_dev, expect_sd, 2e-2), "u32 std_dev", row->name);
            check(t, close_to((double)p32.std_dev, (double)o32.std_dev, 1e-5), "propagate32 std_dev", row->name);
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
    double v[2] = {1.4, 2.0}, s[2] = {0.02, 0.1};
    double r[4] = {1.0, 0.5, 0.5, 1.0}, eye[4] = {1.0, 0.0, 0.0, 1.0};
    double g[2], g2[2], var = 0.0;
    rm_measured_out a, b, c;
    int i, j;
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
    check(t, memcmp(&b, &c, sizeof b) == 0, "NULL correlation is identity", row->name);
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
    double v[2] = {1.4, 1.01}, s[2] = {0.0, 0.02};
    rm_measured_out o, p;
    double g[2];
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
static void errors(tally *t)
{
    const call_row *row = find("normal_shock_mach");
    const call_row *area = find("isentropic_mach_from_area_ratio");
    double v[2] = {1.4, 2.0}, s[2] = {0.01, 0.01}, bad[3] = {-1.0, (double)INFINITY, (double)NAN};
    double g[2], g0[2];
    double r[4] = {2.0, 0.0, 0.0, 1.0};
    rm_measured_out o, o0;
    rm_comp_error_detail d;
    rm_measured m1, m2;
    int i, st;
    t->checked++;
    if (row == NULL || area == NULL) {
        t->failures++;
        return;
    }
    memset(&o0, 0xAB, sizeof o0);
    memset(g0, 0xCD, sizeof g0);
    for (i = 0; i < 3; i++) {
        s[1] = bad[i];
        memcpy(&o, &o0, sizeof o);
        memcpy(g, g0, sizeof g);
        check(t, kind(row->u(v, s, 0, &o)) == RM_COMP_BAD_STD_DEV, "u bad std_dev", row->name);
        check(t, kind(row->p(v, s, NULL, 0, &o, g)) == RM_COMP_BAD_STD_DEV, "propagate bad std_dev", row->name);
        check(t, memcmp(&o, &o0, sizeof o) == 0 && memcmp(g, g0, sizeof g) == 0, "bad std_dev keeps buffers", row->name);
    }
    m1.value = 1.4;
    m1.std_dev = 0.0;
    m2.value = 2.0;
    m2.std_dev = bad[0];
    memset(&d, 0x55, sizeof d);
    st = rm_comp_normal_shock_mach_u(m1, m2, &o, &d);
    check(t, kind(st) == RM_COMP_BAD_STD_DEV && (st >> 8) - 1 == 1 && st == d.code, "bad std_dev code and position", row->name);
    check(t, strcmp(d.field, "std_dev") == 0, "bad std_dev field", row->name);
    s[1] = 0.01;
    v[1] = 0.5;
    memcpy(&o, &o0, sizeof o);
    check(t, kind(row->u(v, s, 0, &o)) == RM_COMP_INVALID_INPUT && memcmp(&o, &o0, sizeof o) == 0, "out of range nominal", row->name);
    check(t, kind(row->p(v, s, NULL, 0, &o, g)) == RM_COMP_INVALID_INPUT && memcmp(g, g0, sizeof g) == 0, "propagate out of range", row->name);
    v[1] = 2.0;
    memcpy(g, g0, sizeof g);
    check(t, kind(row->p(v, s, r, 0, &o, g)) == RM_COMP_BAD_CORRELATION && memcmp(g, g0, sizeof g) == 0, "bad correlation", row->name);
    check(t, kind(rm_comp_normal_shock_mach_u(m1, m1, NULL, &d)) == RM_COMP_NULL_POINTER, "NULL out", row->name);
    check(t, kind(rm_comp_normal_shock_mach_propagate(NULL, s, NULL, &o, g, &d)) == RM_COMP_NULL_POINTER, "NULL values", row->name);
    check(t, strcmp(d.field, "values") == 0, "NULL values field", row->name);
    check(t, kind(rm_comp_normal_shock_mach_propagate(v, NULL, NULL, &o, g, NULL)) == RM_COMP_NULL_POINTER, "NULL std_devs", row->name);
    check(t, kind(rm_comp_normal_shock_mach_propagate(v, s, NULL, NULL, g, NULL)) == RM_COMP_NULL_POINTER, "NULL out propagate", row->name);
    /* The slope of the area ratio is not finite at ratio 1: no output is available. */
    v[0] = 1.4;
    v[1] = 1.0;
    s[0] = 0.0;
    s[1] = 0.01;
    memcpy(&o, &o0, sizeof o);
    memcpy(g, g0, sizeof g);
    st = area->u(v, s, 0, &o);
    check(t, kind(st) == RM_COMP_UNAVAILABLE && memcmp(&o, &o0, sizeof o) == 0, "no available output", area->name);
    check(t, kind(area->p(v, s, NULL, 0, &o, g)) == RM_COMP_UNAVAILABLE && memcmp(g, g0, sizeof g) == 0, "propagate no output", area->name);
    check(t, strcmp(rm_fluid_compressible_u_status_name(st), "unavailable") == 0, "status name", area->name);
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
