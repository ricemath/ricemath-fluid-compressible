/* Included by harness.c so the gate checks the document in the same executable. */
static int doc_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t length = strlen(line);
    while (length > 0 && (line[length - 1] == '\n' || line[length - 1] == '\r')) {
        line[--length] = '\0';
    }
    return 1;
}
static void example_line(HMODULE module, const char *symbol, const char *formula,
                         double gamma, double mach, int error, char *line, size_t capacity) {
    Udf call;
    FARPROC address = GetProcAddress(module, symbol);
    memcpy((void *)&call, (const void *)&address, sizeof call);
    check(call != NULL, symbol);
    if (call == NULL) { line[0] = '\0'; return; }
    const XLOPER12 *value = call(gamma, mach);
    check(value != NULL, "example result pointer");
    if (value == NULL) { line[0] = '\0'; return; }
    if (error) {
        check(value->xltype == xltypeErr && value->val.err == xlerrNum, "example #NUM!");
        (void)snprintf(line, capacity, "%s = #NUM!", formula);
    } else {
        check(value->xltype == xltypeNum, "example numeric result");
        if (value->xltype != xltypeNum) { line[0] = '\0'; return; }
        (void)snprintf(line, capacity, "%s = %.12g", formula, value->val.num);
    }
    (void)puts(line);
}
static void compare_doc_line(FILE *file, const char *expected, unsigned number) {
    char actual[512];
    int present = doc_line(file, actual, sizeof actual);
    if (!present || strcmp(actual, expected) != 0) {
        (void)fprintf(stderr, "FAIL: XLL example line %u\n  document: %s\n  harness:  %s\n",
                      number, present ? actual : "<end of file>", expected);
        ++failures;
    }
}
static void document_id(const char *line, unsigned *documented) {
if (strncmp(line, "| `COMPRESSIBLE.", strlen("| `COMPRESSIBLE.")) == 0) {
            size_t i = 0;
            for (; i < sizeof rows / sizeof rows[0]; ++i) {
                size_t length = strlen(rows[i].id);
                if (strncmp(line + 3, rows[i].id, length) == 0 &&
                    strncmp(line + 3 + length, "` |", 3) == 0) {
                    ++documented[i]; break;
                }
            }
            check(i < sizeof rows / sizeof rows[0], "unknown documented Excel ID");
        }
}
static void test_docs(HMODULE module) {
    char example[4][512];
    example_line(module, "xll_isentropic_pressure_ratio",
                 "COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)", 1.4, 2, 0, example[0], sizeof example[0]);
    example_line(module, "xll_normal_shock_mach",
                 "COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2)", 1.4, 2, 0, example[1], sizeof example[1]);
    example_line(module, "xll_fanno_friction_parameter",
                 "COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2)", 1.4, 2, 0, example[2], sizeof example[2]);
    example_line(module, "xll_isentropic_pressure_ratio",
                 "COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2)", 1, 2, 1, example[3], sizeof example[3]);
    FILE *file = fopen("docs/excel-xll.md", "r");
    check(file != NULL, "open docs/excel-xll.md (run from repository root)");
    if (file == NULL) { return; }
    unsigned documented[sizeof rows / sizeof rows[0]] = {0};
    unsigned markers = 0;
    char line[2048];
    while (doc_line(file, line, sizeof line)) {
        document_id(line, documented);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers;
            compare_doc_line(file, "```text", 0);
            unsigned before = failures;
            for (unsigned i = 0; i < 4; ++i) {
                compare_doc_line(file, example[i], i + 1);
                if (failures != before) { break; }
            }
            if (failures == before) { compare_doc_line(file, "```", 5); }
        }
    }
    check(!ferror(file), "read XLL document");
    check(fclose(file) == 0, "close XLL document");
    check(markers == 1, "exactly one XLL example marker");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (documented[i] != 1 || rows[i].seen != 1) {
            (void)fprintf(stderr, "FAIL: document must name registered ID once: %s\n", rows[i].id);
            ++failures;
        }
    }
}
