package com.ricemath.fluidcompressible;

import java.util.ArrayList;
import java.util.List;
import java.util.ResourceBundle;
import java.util.function.Supplier;

/** Measured inputs, uncertain results and shared note handling; scenarios in tests/features/java_measured.feature. */
public final class MeasuredTest {
    private MeasuredTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static FluidCompressibleException thrown(Runnable action) {
        try { action.run(); } catch (FluidCompressibleException error) { return error; }
        throw new AssertionError("no exception");
    }

    private static void preserved() {
        Measured m = new Measured(1.4, 0.0125);
        check(m.value() == 1.4 && m.stdDev() == 0.0125, "values kept");
        Measured e = Measured.exact(2.5);
        check(e.value() == 2.5 && e.stdDev() == 0.0, "exact");
        check(new Measured(Double.MIN_VALUE, Double.MAX_VALUE).stdDev() == Double.MAX_VALUE, "extreme");
    }

    private static void invalid() {
        for (double bad : new double[] {-1e-300, -0.5, Double.POSITIVE_INFINITY, Double.NaN}) {
            FluidCompressibleException error = thrown(() -> new Measured(1.0, bad));
            check(error.kind() == FluidCompressibleException.Kind.BAD_STD_DEV, "kind");
            check(error.field().equals("std_dev"), "field");
        }
        check(new Measured(1.0, -0.0).stdDev() == 0.0, "negative zero is zero");
    }

    private static void complete() {
        double[] g = {0.1 + 0.2, -1.0 / 3.0, 1e-300};
        Uncertain u = Uncertain.available("out", Math.PI, 1.0 / 7.0, g, List.of());
        g[0] = 99;
        check(u.isAvailable() && u.value() == Math.PI && u.stdDev() == 1.0 / 7.0, "scalars");
        double[] r = u.gradient();
        check(r.length == 3 && r[0] == 0.1 + 0.2 && r[1] == -1.0 / 3.0 && r[2] == 1e-300, "gradient order");
        r[1] = 0;
        check(u.gradient()[1] == -1.0 / 3.0, "copy");
    }

    private static void unavailable() {
        Uncertain u = Uncertain.unavailable("mach", "slope is infinite", List.of());
        check(!u.isAvailable(), "flag");
        for (Supplier<Object> read : List.<Supplier<Object>>of(u::value, u::stdDev, u::gradient)) {
            FluidCompressibleException error = thrown(read::get);
            check(error.kind() == FluidCompressibleException.Kind.UNAVAILABLE, "kind");
            check(error.field().equals("mach") && error.reason().equals("slope is infinite"), "reason");
        }
    }

    /** Logger that records records of a call. */
    private static final class Recorder implements System.Logger {
        final List<String> lines = new ArrayList<>();
        @Override public String getName() { return "recorder"; }
        @Override public boolean isLoggable(Level level) { return true; }
        @Override public void log(Level level, ResourceBundle bundle, String format, Object... params) {
            lines.add(level + " " + java.text.MessageFormat.format(format, params));
        }
        @Override public void log(Level level, ResourceBundle bundle, String text, Throwable thrown) {
            lines.add(level + " " + text);
        }
    }

    private static void warnings() {
        Recorder log = new Recorder();
        int note = 1 + 256 * 2;
        Uncertain u = UncertainSupport.decode("ratio", 1.0, 0.1, note, new String[] {"gamma", "mach"},
                new double[] {0, 1}, log);
        check(u.warnings().size() == 1, "one warning");
        check(u.warnings().get(0).kind().equals("near_limit") && u.warnings().get(0).input().equals("mach"), "input");
        check(u.toString().contains("near_limit: mach"), "toString");
        check(log.lines.size() == 1 && log.lines.get(0).startsWith("WARNING "), "one WARNING");
        Recorder quiet = new Recorder();
        check(UncertainSupport.decode("r", 1, 0, 0, new String[] {"g"}, new double[] {1}, quiet)
                .warnings().isEmpty() && quiet.lines.isEmpty(), "no note, no log");
        Uncertain gone = UncertainSupport.decode("r", Double.NaN, Double.NaN, 2, new String[0], new double[0], quiet);
        check(!gone.isAvailable(), "note 2 is unavailable");
    }

    /** Run all scenarios.
     * @param args unused */
    public static void main(String[] args) {
        long start = System.nanoTime();
        preserved();
        invalid();
        complete();
        unavailable();
        warnings();
        check(System.nanoTime() - start < 60_000_000_000L, "under one minute");
        System.out.println("MeasuredTest ok");
    }
}
