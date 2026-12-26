package com.ricemath.fluidcompressible;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Java uncertainty overloads and Propagate methods; scenarios in tests/features/java_compressible_uncertainty.feature. */
public final class UncertainTest {
    private UncertainTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static final String X28_HEADER = x28Header();

    private static String x28Header() {
        try {
            return Files.readString(Path.of("capi/include/ricemath_fluid_compressible_uncertain_x28.h"));
        } catch (java.io.IOException e) {
            throw new java.io.UncheckedIOException(e);
        }
    }

    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.abs(b) + 1e-13;
    }

    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { out.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return out.toString();
    }

    private static List<String> scoped() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluid_compressible_uncertain_calls.h"));
        Matcher m = Pattern.compile("rm_comp_(\\w+?)_propagate\\(").matcher(header);
        List<String> names = new ArrayList<>();
        while (m.find()) if (!m.group(1).endsWith("_f32")) names.add(m.group(1));
        return names;
    }

    private static Method find(String name, int count, Class<?> element, boolean propagate) {
        for (Method method : FluidCompressible.class.getMethods()) {
            if (!method.getName().equals(name)) continue;
            Class<?>[] types = method.getParameterTypes();
            if (propagate && types.length >= 3 && types[0] == double[].class) return method;
            if (!propagate && types.length >= count && types[0] == element) return method;
        }
        return null;
    }

    // Scenario: Every scoped method supports measured inputs.
    private static void everyMethod() throws Exception {
        List<String> names = scoped();
        check(names.size() == 50, "scoped count " + names.size());
        for (String c : names) {
            String name = camel(c);
            Method p = find(name + "Propagate", 3, double[].class, true);
            Method u = find(name, 1, Measured.class, false);
            check(p != null && u != null, "missing overload of " + name);
            check(p.getReturnType() == Uncertain.class && u.getReturnType() == Uncertain.class, name);
            check(p.getParameterCount() == u.getParameterCount() - u.getParameterCount() + 3
                    + (u.getParameterTypes()[u.getParameterCount() - 1] == int.class ? 1 : 0), name);
        }
    }

    private static Object call(String name, double[] v, double[] s, Integer code, boolean measured) throws Exception {
        if (measured) {
            Method u = find(name, 1, Measured.class, false);
            Object[] args = new Object[v.length + (code == null ? 0 : 1)];
            for (int i = 0; i < v.length; i++) args[i] = new Measured(v[i], s[i]);
            if (code != null) args[v.length] = code;
            return u.invoke(null, args);
        }
        Method p = find(name + "Propagate", 3, double[].class, true);
        return code == null ? p.invoke(null, v, s, null) : p.invoke(null, v, s, null, code);
    }

    private static double plain(String name, double[] v, Integer code) throws Exception {
        for (Method method : FluidCompressible.class.getMethods()) {
            Class<?>[] t = method.getParameterTypes();
            if (!method.getName().equals(name) || t.length != v.length + (code == null ? 0 : 1)
                    || t[0] != double.class) continue;
            Object[] args = new Object[t.length];
            for (int i = 0; i < v.length; i++) args[i] = v[i];
            if (code != null) args[v.length] = code;
            return (double) method.invoke(null, args);
        }
        throw new AssertionError("no plain method " + name);
    }

    private static Integer codeOf(String branch) {
        return switch (branch) {
            case "sub", "weak" -> 0;
            case "sup", "super", "strong" -> 1;
            default -> null;
        };
    }

    // Scenario: Java results match the uncertainty reference.
    private static void replay() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.isEmpty()) continue;
            String[] c = line.split("\t", -1);
            if (c.length == 11 || c[0].contains(":")) continue;
            String name = camel(c[0]);
            if (find(name + "Propagate", 3, double[].class, true) == null) continue;
            // The X28 functions have finite-difference gradients: UncertainX28Test replays them.
            if (X28_HEADER.contains("rm_comp_" + c[0] + "_propagate(")) continue;
            List<Double> v = new ArrayList<>();
            double[] u;
            double value;
            int first;
            Double std = null;
            if (c.length == 7) {
                v.add(Double.parseDouble(c[2])); v.add(Double.parseDouble(c[3]));
                value = Double.parseDouble(c[4]); first = 5; u = null;
            } else if (c.length == 10) {
                v.add(Double.parseDouble(c[2])); v.add(Double.parseDouble(c[3]));
                u = new double[] {Double.parseDouble(c[4]), Double.parseDouble(c[5])};
                value = Double.parseDouble(c[6]); first = 7; std = Double.parseDouble(c[9]);
            } else {
                for (int i = 2; i < 5; i++) if (!c[i].isEmpty()) v.add(Double.parseDouble(c[i]));
                value = Double.parseDouble(c[5]); first = 6; u = null;
            }
            double[] in = v.stream().mapToDouble(Double::doubleValue).toArray();
            double[] sd = u != null ? u : new double[in.length];
            Integer code = codeOf(c[1]);
            for (boolean measured : new boolean[] {false, true}) {
                Uncertain r = (Uncertain) call(name, in, sd, code, measured);
                check(close(r.value(), value), line);
                check(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(plain(name, in, code)),
                        "nominal bits " + line);
                double[] g = r.gradient();
                check(g.length == in.length, line);
                for (int i = 0; i < in.length; i++) check(close(g[i], Double.parseDouble(c[first + i])), line);
                if (std != null) check(close(r.stdDev(), std), "std " + line);
            }
            rows++;
        }
        check(rows >= 300, "replayed rows " + rows);
    }

    // Scenario: Correlations and exact inputs preserve uncertainty semantics.
    private static void semantics() {
        double[] v = {1.4, 2.0};
        double[] s = {0.01, 0.05};
        Uncertain r0 = FluidCompressible.isentropicTemperatureRatioPropagate(v, s, null);
        double[] g = r0.gradient();
        double ind = Math.sqrt(g[0] * g[0] * s[0] * s[0] + g[1] * g[1] * s[1] * s[1]);
        check(Math.abs(r0.stdDev() - ind) <= 1e-15 * ind, "independent");
        double[][] id = {{1, 0}, {0, 1}};
        check(FluidCompressible.isentropicTemperatureRatioPropagate(v, s, id).stdDev() == r0.stdDev(), "identity");
        double[][] cor = {{1, 0.6}, {0.6, 1}};
        double var = 0;
        for (int i = 0; i < 2; i++) for (int j = 0; j < 2; j++) var += g[i] * g[j] * s[i] * s[j] * cor[i][j];
        double got = FluidCompressible.isentropicTemperatureRatioPropagate(v, s, cor).stdDev();
        check(Math.abs(got - Math.sqrt(var)) <= 1e-14 * got, "correlated");
        Uncertain half = FluidCompressible.isentropicTemperatureRatio(Measured.exact(1.4), new Measured(2.0, 0.05));
        check(Math.abs(half.stdDev() - Math.abs(g[1]) * 0.05) <= 1e-15, "partly exact");
        Uncertain exact = FluidCompressible.isentropicTemperatureRatio(Measured.exact(1.4), Measured.exact(2.0));
        check(exact.stdDev() == 0.0 && exact.value() == FluidCompressible.isentropicTemperatureRatio(1.4, 2.0), "exact");
    }

    private static FluidCompressibleException thrown(Runnable action) {
        try { action.run(); } catch (FluidCompressibleException error) { return error; }
        throw new AssertionError("no exception");
    }

    // Scenario: Native failures identify their cause.
    private static void failures() {
        FluidCompressibleException e = thrown(() ->
                FluidCompressible.isentropicTemperatureRatio(new Measured(1.4, 0.0), new Measured(-1.0, 0.1)));
        check(e.kind() == FluidCompressibleException.Kind.INVALID_INPUT && e.position() == 1, "range " + e);
        double[][] asym = {{1, 0.5}, {0.4, 1}};
        e = thrown(() -> FluidCompressible.isentropicTemperatureRatioPropagate(
                new double[] {1.4, 2.0}, new double[] {0.1, 0.1}, asym));
        check(e.kind() == FluidCompressibleException.Kind.BAD_CORRELATION, "correlation " + e);
        e = thrown(() -> FluidCompressible.isentropicTemperatureRatioPropagate(
                new double[] {1.4}, new double[] {0.1}, null));
        check(e.kind() == FluidCompressibleException.Kind.INVALID_INPUT && e.field().equals("values"), "length");
        e = thrown(() -> FluidCompressible.isentropicTemperatureRatioPropagate(
                new double[] {1.4, 2.0}, new double[] {0.1, -0.1}, null));
        check(e.kind() == FluidCompressibleException.Kind.BAD_STD_DEV, "std_dev " + e);
        check(e.getMessage() != null && !e.getMessage().isEmpty(), "message");
    }

    // Scenario: Input limits warn without losing results.
    private static void limits() {
        Uncertain r = FluidCompressible.isentropicTemperatureRatio(new Measured(1.4, 0.0), new Measured(0.01, 0.01));
        check(r.isAvailable() && r.warnings().size() == 1, "warnings " + r);
        check(r.warnings().get(0).kind().equals(Warning.NEAR_LIMIT) && r.warnings().get(0).input().equals("mach"), "name");
        check(r.toString().contains("near_limit: mach"), r.toString());
        check(r.value() == FluidCompressible.isentropicTemperatureRatio(1.4, 0.01), "value kept");
    }

    // Scenario: Jumps isolate unavailable outputs; corners use the conservative gradient.
    private static void seams() {
        // At ratio 1 the two regimes join with infinite slope: the single output is unavailable or the call fails.
        FluidCompressibleException e = thrown(() ->
                FluidCompressible.isentropicMachFromAreaRatio(new Measured(1.4, 0.0), new Measured(1.0, 0.01), 0));
        check(e.kind() == FluidCompressibleException.Kind.UNAVAILABLE
                || e.kind() == FluidCompressibleException.Kind.INVALID_INPUT, "seam " + e);
        // M = 1 minimum of the area ratio: slope zero, nominal value kept, standard deviation finite.
        Uncertain a = FluidCompressible.isentropicAreaRatio(new Measured(1.4, 0.0), new Measured(1.0, 0.001));
        check(Double.isFinite(a.stdDev()) && a.stdDev() >= 0 && a.value() == 1.0, "extremum");
    }

    /** Run every scenario and check the time limit. */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        everyMethod(); replay(); semantics(); failures(); limits(); seams();
        long seconds = (System.nanoTime() - start) / 1_000_000_000L;
        check(seconds < 60, "too slow: " + seconds + " s");
        System.out.println("uncertain: ok in " + seconds + " s");
    }
}
