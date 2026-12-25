package com.ricemath.fluidcompressible;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Uncertain forms of the X28 functions: header coverage, reference replay and an invalid input. */
public final class UncertainX28Test {
    private UncertainX28Test() {}

    private static final Map<String, String[]> RECORDS = Map.of(
            "conical_shock_flow_taylor_maccoll", new String[] {"cone_angle", "surface_mach", "surface_pressure_ratio"},
            "shock_polar_velocity", new String[] {"u", "v"},
            "shock_polar_pressure", new String[] {"deflection", "pressure_ratio"},
            "oblique_shock_regular_reflection", new String[] {"deflection", "intermediate_mach",
                "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"},
            "vibrational_normal_shock", new String[] {"pressure_ratio", "density_ratio", "temperature_ratio"});

    private static final java.util.Set<String> X28 = java.util.Set.of(
            "conical_shock_flow_taylor_maccoll", "conical_shock_max_cone_angle_taylor_maccoll",
            "conical_shock_wave_angle_taylor_maccoll", "shock_polar_velocity", "shock_polar_pressure",
            "oblique_shock_regular_reflection", "end_wall_reflected_shock_pressure_ratio",
            "vibrational_gamma", "vibrational_isentropic_mach", "vibrational_isentropic_pressure_ratio",
            "vibrational_normal_shock");

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-5 * Math.abs(b) + 1e-9;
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

    private static Method propagate(String name) {
        for (Method m : FluidCompressible.class.getMethods()) {
            if (m.getName().equals(camel(name) + "Propagate")) return m;
        }
        return null;
    }

    // Scenario: every uncertain X28 function of the C header has a Java Propagate method.
    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluid_compressible_uncertain_x28.h"));
        Matcher m = Pattern.compile("rm_comp_(\\w+?)_propagate\\(").matcher(header);
        int count = 0;
        while (m.find()) {
            if (m.group(1).endsWith("_f32")) continue;
            check(propagate(m.group(1)) != null, "no Java method for " + m.group(1));
            count++;
        }
        check(count == 11, "unexpected header coverage: " + count);
    }

    private static Object call(Method method, double[] in, double[] sd, int code) throws Exception {
        Object[] args = method.getParameterCount() == 4
                ? new Object[] {in, sd, null, code} : new Object[] {in, sd, null};
        try {
            return method.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) throw r;
            throw e;
        }
    }

    // Scenario: Java results match the uncertainty reference for the X28 functions.
    private static void replay() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.isEmpty()) continue;
            String[] c = line.split("\t", -1);
            String base = c[0].contains(":") ? c[0].substring(0, c[0].indexOf(':')) : c[0];
            Method method = propagate(base);
            if (method == null || c.length == 10 || !X28.contains(base)) continue;
            String[] outs = RECORDS.get(base);
            int index = 0;
            if (outs != null) {
                String want = c[0].substring(c[0].indexOf(':') + 1);
                if (base.equals("conical_shock_flow_taylor_maccoll")) want = c[1];
                index = java.util.Arrays.asList(outs).indexOf(want);
                check(index >= 0, "unknown output " + c[0] + " " + c[1]);
            }
            int first = 2;
            int valueAt = c.length == 7 ? 4 : c.length == 9 ? 5 : 6;
            java.util.List<Double> inputs = new java.util.ArrayList<>();
            for (int i = first; i < valueAt; i++) if (!c[i].isEmpty()) inputs.add(Double.parseDouble(c[i]));
            int n = inputs.size();
            double[] in = inputs.stream().mapToDouble(Double::doubleValue).toArray();
            double value = Double.parseDouble(c[valueAt]);
            int code = c[1].equals("strong") || c[1].equals("super") ? 1 : 0;
            Object result = call(method, in, new double[n], code);
            Uncertain r = outs == null ? (Uncertain) result : ((Uncertain[]) result)[index];
            check(close(r.value(), value), line);
            check(r.gradient().length == n, line);
            for (int i = 0; i < n; i++) check(close(r.gradient()[i], Double.parseDouble(c[valueAt + 1 + i])), line);
            rows++;
        }
        check(rows >= 20, "too few reference rows: " + rows);
    }

    // Scenario: an invalid input gives FluidCompressibleException.
    private static void invalid() throws Exception {
        String[] names = {"shock_polar_velocity", "end_wall_reflected_shock_pressure_ratio"};
        for (String name : names) {
            Method method = propagate(name);
            int n = name.startsWith("end_wall") ? 2 : 3;
            double[] in = new double[n];
            java.util.Arrays.fill(in, 2.0);
            in[0] = 0.5;
            boolean thrown = false;
            try {
                call(method, in, new double[n], 0);
            } catch (FluidCompressibleException e) {
                thrown = true;
            }
            check(thrown, name + " accepted gamma 0.5");
        }
    }

    public static void main(String[] args) throws Exception {
        coverage();
        replay();
        invalid();
        System.out.println("UncertainX28Test passed");
    }
}
