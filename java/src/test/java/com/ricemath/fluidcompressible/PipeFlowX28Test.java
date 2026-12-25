package com.ricemath.fluidcompressible;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The pipe flow and X28 functions: header coverage, replay of the reference data, invalid input. */
public final class PipeFlowX28Test {
    private PipeFlowX28Test() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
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

    private static Object call(String name, Object... args) throws Exception {
        Class<?>[] types = new Class<?>[args.length];
        for (int i = 0; i < args.length; i++) {
            types[i] = args[i] instanceof Float ? float.class : args[i] instanceof Integer ? int.class : double.class;
        }
        try {
            return FluidCompressible.class.getMethod(camel(name), types).invoke(null, args);
        } catch (InvocationTargetException wrapped) {
            if (wrapped.getCause() instanceof RuntimeException error) throw error;
            throw wrapped;
        }
    }

    private static double[] numbers(Object result) {
        if (result instanceof double[] many) return many;
        if (result instanceof float[] many) {
            double[] wide = new double[many.length];
            for (int i = 0; i < wide.length; i++) wide[i] = many[i];
            return wide;
        }
        return new double[] {((Number) result).doubleValue()};
    }

    private static void near(double got, double want, double tolerance, String what) {
        check(Math.abs(got - want) <= tolerance * Math.abs(want), what + ": got " + got + ", want " + want);
    }

    /** Given the C headers, when the class is read, then each function has a method for double and float. */
    private static void coverage() throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        int count = 0;
        for (String file : new String[] {"ricemath_fluid_compressible_x28.h", "ricemath_fluid_compressible_pipe_flow.h"}) {
            String header = Files.readString(Path.of("capi/include/" + file));
            Matcher m = Pattern.compile("int32_t (rm_comp_\\w+)\\(([^;]*), (?:double|float) \\*out, rm_comp_error_detail \\*detail\\);").matcher(header);
            while (m.find()) {
                String symbol = m.group(1);
                if (symbol.endsWith("_propagate") || symbol.endsWith("_u") || symbol.contains("_u_")) continue;
                boolean single = symbol.endsWith("_f32");
                String base = symbol.substring(8).replaceFirst("_f32$", "");
                List<Class<?>> params = new ArrayList<>();
                for (String arg : m.group(2).split(",")) {
                    params.add(arg.trim().startsWith("int32_t") ? int.class : single ? float.class : double.class);
                }
                Method method;
                try {
                    method = FluidCompressible.class.getMethod(camel(base), params.toArray(Class<?>[]::new));
                } catch (NoSuchMethodException missing) {
                    throw new AssertionError("no Java method for " + symbol);
                }
                check(method.getReturnType().getComponentType() != null
                        || method.getReturnType() == (single ? float.class : double.class), symbol);
                check(page.contains("`" + camel(base) + "("), "undocumented: " + symbol);
                count++;
            }
        }
        check(count == 34, "unexpected header coverage: " + count);
        System.out.println("coverage: " + count + " pipe flow and X28 C functions");
    }

    private static List<double[]> block(List<String> lines, String tag) {
        List<double[]> rows = new ArrayList<>();
        boolean inside = false;
        for (String line : lines) {
            if (line.contains("const " + tag + ":")) { inside = true; continue; }
            if (!inside) continue;
            if (line.startsWith("];")) break;
            String list = line.trim().replaceAll("[\\[\\]_ ]", "").replaceAll(",$", "");
            String[] parts = list.split(",");
            double[] row = new double[parts.length];
            for (int i = 0; i < row.length; i++) row[i] = Double.parseDouble(parts[i]);
            rows.add(row);
        }
        return rows;
    }

    /** Given the reference rows of tests/pipe_flow/refs.rs, when each function runs, then it is inside the Rust test tolerance. */
    private static void pipeFlow() throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/pipe_flow/refs.rs"));
        List<double[]> iso = block(lines, "ISO");
        List<double[]> adi = block(lines, "ADI");
        check(iso.size() == 5 && adi.size() == 6, "reference rows");
        for (double[] r : iso) {
            double[] flow = numbers(call("isothermal_mass_flux", r[0], r[7], r[2], r[3], r[4], r[5], r[6]));
            check(flow.length == 3 && flow[2] == 0.0, "isothermal flow is not choked");
            near(flow[0], r[1], 1e-9, "isothermal_mass_flux");
            near(numbers(call("isothermal_outlet_pressure", r[0], r[1], r[2], r[3], r[4], r[5], r[6]))[0], r[7], 1e-9, "outlet");
            near(numbers(call("isothermal_inlet_pressure", r[7], r[1], r[2], r[3], r[4], r[5], r[6]))[0], r[0], 1e-9, "inlet");
            float[] single = (float[]) call("isothermal_mass_flux", (float) r[0], (float) r[7], (float) r[2],
                    (float) r[3], (float) r[4], (float) r[5], (float) r[6]);
            near(single[0], r[1], 1e-3, "isothermal_mass_flux f32");
        }
        double ratio = (double) call("isothermal_choke_pressure_ratio", 40.0);
        check((double) call("isothermal_choke_pressure_ratio", 0.0) == 1.0, "no loss gives 1");
        near(ratio * ratio - 1 - 2 * Math.log(ratio), 40.0, 1e-9, "choke ratio equation");
        double[] choked = numbers(call("isothermal_mass_flux", 5e5, 1e3, 300.0, 287.05, 0.02, 100.0, 0.05));
        check(choked[2] == 1.0, "a low outlet pressure chokes the flow");
        near(choked[1], 5e5 / ratio, 1e-9 * 100, "choked outlet pressure");
        double gasConstant = 287.05, t1 = 300, p1 = 3e5;
        for (double[] r : adi) {
            double[] flow = numbers(call("adiabatic_mass_flux", r[0], p1, t1, p1 * r[4], gasConstant, r[2]));
            check(flow.length == 6 && flow[5] == 0.0, "adiabatic flow is not choked");
            near(flow[1], r[1], 1e-8, "mach 1");
            near(flow[2], r[3], 1e-8, "mach 2");
            near(flow[3], t1 * r[5], 1e-9, "outlet temperature");
            near(flow[0], p1 * r[1] * Math.sqrt(r[0] / (gasConstant * t1)), 1e-8, "adiabatic mass flux");
        }
        double[] stop = numbers(call("adiabatic_mass_flux", 1.4, 3e5, 300.0, 1e3, 287.05, 32.0));
        check(stop[2] == 1.0 && stop[5] == 1.0, "the adiabatic flow chokes at Mach 1");
        near(numbers(call("volumetric_flow_at_reference", 2.0, 287.05, 101325.0, 273.15))[0],
                2 * 287.05 * 273.15 / 101325.0, 1e-14, "volumetric flow");
        System.out.println("pipe flow: reference rows passed");
    }

    private static Object[] point(double[] values, String branch, boolean single) {
        List<Object> args = new ArrayList<>();
        for (double v : values) args.add(single ? (Object) (float) v : (Object) v);
        if (branch != null) args.add(branch.equals("strong") ? 1 : 0);
        return args.toArray();
    }

    /** Given tests/data/plain_api.txt, when each X28 function runs at the pinned points, then the result bits are equal. */
    private static void x28() throws Exception {
        Map<String, String[]> bits = new HashMap<>();
        for (String line : Files.readAllLines(Path.of("tests/data/plain_api.txt"))) {
            if (line.startsWith("#") || !line.startsWith("bits:")) continue;
            String[] f = line.split("\t");
            bits.put(f[0], f[1].split(","));
        }
        double[] three = {1.3, 2.0, 0.7}, threeB = {1.4, 2.5, 0.8}, threeC = {1.6, 3.0, 0.9};
        Map<String, double[][]> points = new HashMap<>();
        Map<String, String[]> branches = new HashMap<>();
        points.put("conical_shock_flow_taylor_maccoll", new double[][] {three, threeB, threeC});
        points.put("shock_polar_velocity", new double[][] {three, threeB, threeC});
        points.put("shock_polar_pressure", new double[][] {three, threeB, threeC});
        double[][] two = {{1.3, 2.0}, {1.4, 2.5}, {1.6, 3.0}};
        points.put("end_wall_reflected_shock_pressure_ratio", two);
        points.put("conical_shock_max_cone_angle_taylor_maccoll", two);
        points.put("conical_shock_wave_angle_taylor_maccoll", new double[][] {{1.3, 2.0, 0.15}, {1.4, 2.5, 0.2}, {1.6, 3.0, 0.25}});
        branches.put("conical_shock_wave_angle_taylor_maccoll", new String[] {"weak", "strong", "weak"});
        points.put("oblique_shock_regular_reflection", new double[][] {{1.3, 2.0, 0.6}, {1.4, 2.5, 0.55}, {1.6, 3.0, 0.5}});
        branches.put("oblique_shock_regular_reflection", new String[] {"weak", "strong", "weak"});
        points.put("vibrational_gamma", new double[][] {{1.3, 3055, 500}, {1.4, 3055, 800}, {1.6, 3055, 1000}});
        double[][] four = {{1.3, 3055, 2000, 500}, {1.4, 3055, 2000, 800}, {1.6, 3055, 2000, 1000}};
        points.put("vibrational_isentropic_mach", four);
        points.put("vibrational_isentropic_pressure_ratio", four);
        points.put("vibrational_normal_shock", new double[][] {{1.3, 3055, 2.0, 500}, {1.4, 3055, 2.5, 800}, {1.6, 3055, 3.0, 1000}});
        check(points.size() == 11, "eleven X28 functions");
        for (var entry : points.entrySet()) {
            for (int i = 0; i < 3; i++) {
                String branch = branches.containsKey(entry.getKey()) ? branches.get(entry.getKey())[i] : null;
                for (boolean single : new boolean[] {false, true}) {
                    String[] want = bits.get("bits:" + entry.getKey() + ":" + (single ? "f32" : "f64") + ":" + i);
                    check(want != null, "no reference bits for " + entry.getKey());
                    Object result = call(entry.getKey(), point(entry.getValue()[i], branch, single));
                    check(numbers(result).length == want.length, entry.getKey() + " result count");
                    for (int k = 0; k < want.length; k++) {
                        boolean same = single
                                ? Float.floatToRawIntBits(single(result, k)) == (int) Long.parseLong(want[k])
                                : Double.doubleToRawLongBits(((result instanceof double[] d) ? d[k] : (double) result))
                                        == Long.parseUnsignedLong(want[k]);
                        check(same, entry.getKey() + " point " + i + (single ? " f32" : " f64") + " bits");
                    }
                }
            }
        }
        System.out.println("x28: bit replay of 11 functions passed");
    }

    private static float single(Object result, int k) {
        return result instanceof float[] f ? f[k] : (float) result;
    }

    /** Given an invalid input, when a new function runs, then it throws FluidCompressibleException with the input name. */
    private static void errors() throws Exception {
        Object[][] cases = {
            {"isothermal_mass_flux", "p1", 0.0, 4e5, 300.0, 287.05, 0.02, 100.0, 0.05},
            {"isothermal_mass_flux", "p2", 5e5, 6e5, 300.0, 287.05, 0.02, 100.0, 0.05},
            {"isothermal_choke_pressure_ratio", "loss", -1.0},
            {"isothermal_outlet_pressure", "diameter", 5e5, 100.0, 300.0, 287.05, 0.02, 100.0, 0.0},
            {"isothermal_inlet_pressure", "length", 4e5, 100.0, 300.0, 287.05, 0.02, -1.0, 0.05},
            {"adiabatic_mass_flux", "gamma", 0.5, 3e5, 300.0, 2e5, 287.05, 5.0},
            {"volumetric_flow_at_reference", "reference_pressure", 1.0, 287.05, 0.0, 300.0},
            {"shock_polar_pressure", "gamma", 0.5, 2.0, 0.7},
            {"end_wall_reflected_shock_pressure_ratio", "mach", 1.4, 0.5},
            {"vibrational_normal_shock", "theta_v", 1.4, -1.0, 2.0, 500.0},
        };
        for (Object[] c : cases) {
            try {
                call((String) c[0], java.util.Arrays.copyOfRange(c, 2, c.length));
                throw new AssertionError(c[0] + " accepted an invalid input");
            } catch (FluidCompressibleException error) {
                check(error.kind() == FluidCompressibleException.Kind.INVALID_INPUT, c[0] + " kind");
                check(error.field().equals(c[1]), c[0] + " field " + error.field());
            }
        }
        System.out.println("errors: invalid input of the new functions passed");
    }

    /** Run all scenarios.
     * @param args unused
     * @throws Exception on a failed scenario */
    public static void main(String[] args) throws Exception {
        coverage(); pipeFlow(); x28(); errors();
    }
}
