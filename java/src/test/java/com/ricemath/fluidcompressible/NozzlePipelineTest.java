package com.ricemath.fluidcompressible;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Nozzle, compressor work and pipeline functions: header coverage, replay of reference data, invalid input. */
public final class NozzlePipelineTest {
    private static final String[] HEADERS = {
        "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h",
        "capi/include/ricemath_fluid_compressible_pipe_flow.h",
    };

    private NozzlePipelineTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void near(double got, double want, double tolerance, String what) {
        check(Math.abs(got - want) <= tolerance * Math.max(Math.abs(want), 1e-300), what + ": got " + got + ", want " + want);
    }

    private static Object call(String name, Object... args) throws Exception {
        Class<?>[] types = new Class<?>[args.length];
        for (int i = 0; i < args.length; i++) {
            Object a = args[i];
            types[i] = a instanceof Float ? float.class : a instanceof Integer ? int.class : a instanceof Double ? double.class : a.getClass();
        }
        try {
            return FluidCompressible.class.getMethod(PipeFlowX28Test.camel(name), types).invoke(null, args);
        } catch (InvocationTargetException wrapped) {
            if (wrapped.getCause() instanceof RuntimeException error) throw error;
            throw wrapped;
        }
    }

    private static double one(String name, Object... args) throws Exception {
        return ((Number) call(name, args)).doubleValue();
    }

    private static double[] many(String name, Object... args) throws Exception {
        return (double[]) call(name, args);
    }

    private static Class<?> typeOf(String declaration, boolean single) {
        if (declaration.startsWith("const rm_comp_pipeline_input")) return single ? PipelineInputF32.class : PipelineInput.class;
        if (declaration.startsWith("int32_t")) return int.class;
        return single ? float.class : double.class;
    }

    /** Given the two C headers, when the class is read, then each function has a method; the names that are missing fail the test. */
    private static void coverage() throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        Pattern declaration = Pattern.compile("int32_t rm_comp_(\\w+)\\(([^;]*)\\);");
        List<String> missing = new ArrayList<>();
        int count = 0;
        for (String file : HEADERS) {
            Matcher m = declaration.matcher(Files.readString(Path.of(file)));
            while (m.find()) {
                String symbol = m.group(1);
                String[] args = m.group(2).split(", ");
                if (!args[args.length - 1].contains("detail") || args.length < 3) continue;
                boolean single = symbol.endsWith("_f32");
                String base = symbol.replaceFirst("_f32$", "");
                List<Class<?>> params = new ArrayList<>();
                for (int i = 0; i < args.length - 2; i++) params.add(typeOf(args[i].trim(), single));
                try {
                    FluidCompressible.class.getMethod(PipeFlowX28Test.camel(base), params.toArray(Class<?>[]::new));
                } catch (NoSuchMethodException absent) {
                    missing.add(symbol + (single ? " (float)" : ""));
                    continue;
                }
                if (!single && !page.contains("`" + PipeFlowX28Test.camel(base) + "(")) missing.add(symbol + " (page)");
                count++;
            }
        }
        check(missing.isEmpty(), "functions missing in Java: " + missing);
        check(count == 70, "header coverage: " + count);
    }

    private static List<double[]> tsv(String tag) throws Exception {
        List<double[]> rows = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of("tests/data/nozzle_reference.tsv"))) {
            String[] cells = line.split("\t");
            if (!cells[0].equals(tag)) continue;
            double[] row = new double[cells.length - 1];
            for (int i = 1; i < cells.length; i++) row[i - 1] = Double.parseDouble(cells[i]);
            rows.add(row);
        }
        check(!rows.isEmpty(), "no rows for " + tag);
        return rows;
    }

    /** Given the rows of tests/data/nozzle_reference.tsv, when each function runs, then it is inside the Rust test tolerance. */
    private static void nozzle() throws Exception {
        for (double[] r : tsv("critical")) near(one("nozzle_critical_pressure_ratio", r[0]), r[1], 1e-11, "critical");
        for (double[] r : tsv("choked_param")) near(one("nozzle_choked_flow_parameter", r[0]), r[1], 1e-11, "choked");
        for (double[] r : tsv("param")) near(one("nozzle_mass_flow_parameter", r[1], r[0]), r[2], 1e-11, "param");
        for (double[] r : tsv("ratios")) {
            double tol = r[1] < 1.01 ? 1e-8 : 1e-11;
            double[] got = many("nozzle_pressure_ratios", r[1], r[0]);
            for (int i = 0; i < 3; i++) near(got[i], r[2 + i], tol, "ratios " + i);
        }
        for (double[] r : tsv("cf")) near(one("nozzle_thrust_coefficient", r[1], r[2], r[0]), r[3], r[1] < 1.01 ? 1e-8 : 1e-11, "cf");
        for (double[] r : tsv("regime")) {
            check((int) call("nozzle_regime", r[1], r[2], r[0]) == (int) r[3], "regime " + r[1] + " " + r[2]);
        }
        for (double[] r : tsv("shock")) {
            double tol = r[1] < 1.01 ? 1e-7 : 1e-10;
            double[] got = many("nozzle_shock_location", r[1], r[2], r[0]);
            for (int i = 0; i < 4; i++) near(got[i], r[3 + i], tol, "shock " + i);
        }
        for (double[] r : tsv("choked_mdot")) {
            near(one("nozzle_choked_mass_flow", r[0], r[1], r[2], r[3], r[4]), r[5], 1e-11, "mdot");
            near(one("nozzle_throat_area_for_mass_flow", r[5], r[1], r[2], r[3], r[4]), r[0], 1e-11, "area");
            near(one("nozzle_mass_flow", r[0], 1.0, r[1], r[2], r[3], r[4]), r[5], 1e-11, "mass flow at Mach 1");
        }
        for (double[] r : tsv("discharge")) {
            double[] got = many("nozzle_discharge_mass_flow", r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
            near(got[0], r[7], 1e-11, "discharge");
            check(got[1] == r[8], "choked flag");
        }
        for (double[] r : tsv("cstar")) near(one("nozzle_characteristic_velocity", r[0], r[1], r[2]), r[3], 1e-11, "c*");
        for (double[] r : tsv("isp")) near(one("nozzle_specific_impulse", r[0], r[1]), r[2], 1e-11, "isp");
        near(one("nozzle_thrust", 0.001, 1e6, 1.5), 1500.0, 1e-15, "thrust");
        double[] ratios = many("nozzle_pressure_ratios", 2.0, 1.4);
        float[] single = (float[]) call("nozzle_pressure_ratios", 2.0f, 1.4f);
        for (int i = 0; i < 3; i++) near(single[i], ratios[i], 1e-5, "float ratios");
        near((float) call("nozzle_critical_pressure_ratio", 1.4f), one("nozzle_critical_pressure_ratio", 1.4), 1e-6, "float critical");
        check((int) call("nozzle_regime", 2.0f, 0.95f, 1.4f) == 0, "float regime");
    }

    private static List<double[]> block(List<String> lines, String tag) {
        List<double[]> rows = new ArrayList<>();
        boolean inside = false;
        for (String line : lines) {
            if (line.contains("const " + tag + ":")) { inside = true; continue; }
            if (!inside) continue;
            if (line.startsWith("];")) break;
            String list = line.trim().replaceAll("[\\[\\]_ ]", "").replaceAll(",$", "");
            rows.add(java.util.Arrays.stream(list.split(",")).mapToDouble(Double::parseDouble).toArray());
        }
        return rows;
    }

    private static double constant(List<String> lines, String name) {
        for (String line : lines) {
            if (line.contains("const " + name + ":")) {
                return Double.parseDouble(line.substring(line.indexOf('=') + 1).replace(";", "").replace("_", "").trim());
            }
        }
        throw new AssertionError("no constant " + name);
    }

    /** Given the rows of tests/pipeline/refs.rs, when each pipeline function runs, then it is inside the Rust test tolerance. */
    private static void pipeline() throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/pipeline/refs.rs"));
        List<double[]> cases = block(lines, "CASES");
        check(cases.size() == 60, "case rows");
        for (double[] r : cases) {
            int formula = (int) Math.round(r[0]);
            PipelineInput in = new PipelineInput(r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], 288.7, 101325.0);
            double q = r[10];
            near(one("pipeline_flow", formula, in), q, 1e-12, "pipeline_flow");
            near(one("pipeline_inlet_pressure", formula, in, q), in.p1(), 1e-10, "inlet");
            near(one("pipeline_outlet_pressure", formula, in, q), in.p2(), 1e-10, "outlet");
            near(one("pipeline_length", formula, in, q), in.length(), 1e-10, "length");
            near(one("pipeline_diameter", formula, in, q), in.diameter(), 1e-10, "diameter");
        }
        PipelineInput page = PipelineInput.of(0.693, 277.15, 160000.0, 0.340, 9.0e6, 2.0e6);
        double[] all = many("pipeline_flow_all", page);
        check(all.length == 8, "eight flows");
        for (int f = 0; f < 8; f++) check(all[f] == one("pipeline_flow", f, page), "flow_all order " + f);
        for (double[] r : block(lines, "PAGE")) {
            PipelineInput in = new PipelineInput(0.693, 277.15, 160000.0, 0.340, 9.0e6, 2.0e6, 1.0, r[1], 1.0e-5, 288.7, 101325.0);
            near(one("pipeline_flow", (int) r[0], in), r[3], 1e-12, "page example");
        }
        PipelineInputF32 small = PipelineInputF32.of(0.693f, 277.15f, 160000.0f, 0.340f, 9.0e6f, 2.0e6f);
        near((float) call("pipeline_flow", 0, small), all[0], 1e-4, "float pipeline_flow");
        float[] allSingle = (float[]) call("pipeline_flow_all", small);
        check(allSingle.length == 8, "eight float flows");
    }

    /** Given the constants of tests/pipeline/refs_compression.rs, when each compression function runs, then it is inside the Rust tolerance. */
    private static void compression() throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/pipeline/refs_compression.rs"));
        near(one("isothermal_work_compression", 1e5, 1e6, 300.0, 1.0), constant(lines, "ISO_WORK"), 1e-13, "iso");
        near(one("isentropic_work_compression", 300.0, 1.4, 1e5, 1e6, 1.0, 0.78), constant(lines, "ISEN_WORK"), 1e-13, "isen");
        near(one("isentropic_t_rise_compression", 286.8, 54050.0, 432400.0, 1.4, 1.0), constant(lines, "T_RISE_ETA1"), 1e-13, "rise 1");
        near(one("isentropic_t_rise_compression", 286.8, 54050.0, 432400.0, 1.4, 0.78), constant(lines, "T_RISE_ETA078"), 1e-13, "rise 0.78");
        double n = one("polytropic_exponent", 1.4, 0.78);
        near(n, constant(lines, "POLY_EXP"), 1e-13, "exponent");
        near(one("polytropic_efficiency_from_exponent", 1.4, n), 0.78, 1e-13, "efficiency from exponent");
        double s = one("isentropic_efficiency_from_polytropic", 10.0, 1.4, 0.78);
        near(s, constant(lines, "ETA_S"), 1e-13, "eta s");
        near(one("polytropic_efficiency_from_isentropic", 10.0, 1.4, s), 0.78, 1e-12, "eta p");
        check(one("compression_power", 5000.0, 3.0) == 15000.0, "power");
        near(one("compression_power_mass", 5000.0, 0.016, 2.0), 625000.0, 1e-15, "power mass");
        near((float) call("isothermal_work_compression", 1e5f, 1e6f, 300.0f, 1.0f), constant(lines, "ISO_WORK"), 1e-4, "float iso");
    }

    /** Given NaN inputs, when each function of the headers runs in both precisions, then it throws INVALID_INPUT. */
    private static void invalid() throws Exception {
        Pattern declaration = Pattern.compile("int32_t rm_comp_(\\w+)\\(([^;]*)\\);");
        String header = Files.readString(Path.of(HEADERS[0]));
        Matcher m = declaration.matcher(header);
        int count = 0;
        while (m.find()) {
            String symbol = m.group(1);
            boolean single = symbol.endsWith("_f32");
            String[] args = m.group(2).split(", ");
            Object[] values = new Object[args.length - 2];
            Class<?>[] types = new Class<?>[values.length];
            for (int i = 0; i < values.length; i++) {
                types[i] = typeOf(args[i].trim(), single);
                if (types[i] == int.class) values[i] = 0;
                else if (types[i] == PipelineInput.class) values[i] = new PipelineInput(Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN);
                else if (types[i] == PipelineInputF32.class) values[i] = new PipelineInputF32(Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN, Float.NaN);
                else values[i] = single ? (Object) Float.NaN : (Object) Double.NaN;
            }
            Method method = FluidCompressible.class.getMethod(PipeFlowX28Test.camel(symbol.replaceFirst("_f32$", "")), types);
            try {
                method.invoke(null, values);
                throw new AssertionError("no error for " + symbol);
            } catch (InvocationTargetException wrapped) {
                check(wrapped.getCause() instanceof FluidCompressibleException error
                        && error.kind() == FluidCompressibleException.Kind.INVALID_INPUT, "wrong error for " + symbol);
            }
            count++;
        }
        check(count == 58, "invalid input checks: " + count);
    }

    /**
     * Runs the tests.
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        String only = args.length > 0 ? args[0] : "all";
        if (only.equals("all") || only.equals("coverage")) coverage();
        if (only.equals("all") || only.equals("nozzle")) nozzle();
        if (only.equals("all") || only.equals("pipeline")) pipeline();
        if (only.equals("all") || only.equals("compression")) compression();
        if (only.equals("all") || only.equals("invalid")) invalid();
        System.out.println("NozzlePipelineTest passed");
    }
}
