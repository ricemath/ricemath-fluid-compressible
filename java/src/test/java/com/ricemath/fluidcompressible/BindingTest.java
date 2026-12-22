package com.ricemath.fluidcompressible;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Header coverage, fixture replay, errors, documentation and concurrent calls. */
public final class BindingTest {
    private BindingTest() {}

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

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluid_compressible.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var matcher = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_comp_\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (matcher.find()) {
            String symbol = matcher.group(1);
            String base = symbol.substring(8).replaceFirst("_f32$", "");
            boolean single = symbol.endsWith("_f32");
            List<Class<?>> params = new ArrayList<>();
            for (String arg : matcher.group(2).split(",")) {
                arg = arg.trim();
                if (arg.contains("*") || arg.equals("void")) continue;
                params.add(arg.startsWith("int32_t") ? int.class : single ? float.class : double.class);
            }
            Method method = FluidCompressible.class.getMethod(camel(base), params.toArray(Class<?>[]::new));
            if (symbol.startsWith("rm_comp_error_kind") && !symbol.endsWith("name")) {
                check(method.getReturnType() == FluidCompressibleException.Kind.class, symbol);
            } else if (!matcher.group(2).contains("*")) {
                check(method.getReturnType() == String.class, symbol);
            } else {
                check(method.getReturnType() == (single ? float.class : double.class), symbol);
            }
            check(page.contains("`" + camel(base) + "("), "undocumented: " + symbol);
            count++;
        }
        check(count == 104, "unexpected header coverage: " + count);
        System.out.println("coverage: " + count + " C functions");
    }

    private static double number(String text) {
        return switch (text) { case "nan" -> Double.NaN; case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY; default -> Double.parseDouble(text); };
    }

    private static void replay(boolean single) throws Exception {
        Path path = Path.of("tests/fixtures/values" + (single ? "_f32" : "") + ".tsv");
        Set<String> seen = new HashSet<>();
        int count = 0;
        for (String line : Files.readAllLines(path)) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] f = line.split("\t");
            List<Class<?>> types = new ArrayList<>();
            List<Object> args = new ArrayList<>();
            for (int i : new int[] {1, 3, 4}) {
                if (f[i].equals("-")) continue;
                types.add(single ? float.class : double.class);
                if (single) args.add((float) number(f[i])); else args.add(number(f[i]));
            }
            if (!f[2].equals("-")) {
                types.add(int.class);
                args.add(f[2].equals("supersonic") || f[2].equals("strong") ? 1 : 0);
            }
            Method method = FluidCompressible.class.getMethod(camel(f[0]), types.toArray(Class<?>[]::new));
            try {
                double got = ((Number) method.invoke(null, args.toArray())).doubleValue();
                check(f[5].equals("-"), "missing error: " + line);
                double oracle = number(f[6]);
                double bound = number(f[9]) * Math.scalb(1.0, single ? -23 : -52) * number(f[8]);
                check(Double.isFinite(got) && Math.abs(got - oracle) <= bound,
                        "oracle mismatch: " + line + " got " + got + " bound " + bound);
                if (!f[10].equals("-")) {
                    double cross = number(f[10]);
                    check(Math.abs(got - cross) <= bound + Math.abs(cross - oracle), "cross mismatch: " + line);
                }
            } catch (InvocationTargetException wrapped) {
                if (!(wrapped.getCause() instanceof FluidCompressibleException error)) throw wrapped;
                check(!f[5].equals("-"), "unexpected error: " + line + ": " + error);
                var expected = f[5].startsWith("InvalidInput:") ? FluidCompressibleException.Kind.INVALID_INPUT
                        : FluidCompressibleException.Kind.NO_VALUE;
                check(error.kind() == expected, "wrong kind: " + line);
                if (f[5].startsWith("InvalidInput:")) {
                    check(error.field().equals(f[5].substring(13)), "wrong field: " + line);
                }
            }
            seen.add(f[0]); count++;
        }
        check(seen.size() == 50 && count > 6000, "incomplete replay");
        System.out.println("replay " + (single ? "f32" : "f64") + ": " + count + " rows, 50 functions");
    }

    private static void errors() {
        try {
            FluidCompressible.isentropicTemperatureRatio(1.0, 2.0);
            throw new AssertionError("invalid gamma accepted");
        } catch (FluidCompressibleException error) {
            check(error.kind() == FluidCompressibleException.Kind.INVALID_INPUT, "kind");
            check(error.position() == 0 && error.field().equals("gamma"), "argument detail");
            check(!error.reason().isEmpty() && error.getMessage().contains("INVALID_INPUT"), "error message");
            check(error.getMessage().contains(error.reason()) && error.getMessage().contains("gamma"), "message fields");
        }
        try {
            FluidCompressible.isentropicMachFromAreaRatio(1.4, 2.0, -1);
            throw new AssertionError("invalid regime accepted");
        } catch (FluidCompressibleException error) {
            check(error.position() == 2 && error.field().equals("regime"), "regime detail");
        }
        check(FluidCompressible.isentropicTemperatureRatio(1.4, 0.0) == 1.0, "recovery");
        check(FluidCompressible.errorKind(257) == FluidCompressibleException.Kind.INVALID_INPUT, "decoder");
        check(!FluidCompressible.errorKindName(257).isEmpty(), "kind name");
        check(!FluidCompressible.statusName(257).isEmpty() && !FluidCompressible.version().isEmpty(), "strings");
        System.out.println("errors: typed details, decoding and recovery passed");
    }

    private static void threads() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Void>> jobs = new ArrayList<>();
            for (int thread = 0; thread < 4; thread++) jobs.add(() -> {
                for (int i = 0; i < 500; i++) {
                    check(FluidCompressible.isentropicTemperatureRatio(1.4, 0.0) == 1.0, "thread f64");
                    check(FluidCompressible.isentropicTemperatureRatio(1.4f, 0.0f) == 1.0f, "thread f32");
                    errorsSilently();
                }
                return null;
            });
            for (var result : pool.invokeAll(jobs)) result.get();
        }
        System.out.println("threads: 4 threads, independent success and error details passed");
    }

    private static void errorsSilently() {
        try { FluidCompressible.machAngle(0.0); throw new AssertionError("invalid mach accepted"); }
        catch (FluidCompressibleException error) {
            check(error.field().equals("mach") && error.position() == 0, "thread error detail");
        }
    }

    private static void page() throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        check(page.contains("<!-- user-page -->") && page.contains("## Release notes"), "page layout");
        check(page.contains("```java") && page.contains("```text\n1.0\nINVALID_INPUT: gamma\n```"), "page examples");
        check(page.contains("https://github.com/ricemath/ricemath-fluid-compressible/tree/main/java"), "source link");
        int first = page.indexOf("```java\n") + "```java\n".length();
        String source = page.substring(first, page.indexOf("```", first));
        Path folder = Path.of("target/java/example");
        Files.createDirectories(folder);
        Path file = folder.resolve("Example.java");
        Files.writeString(file, source);
        var compiler = javax.tools.ToolProvider.getSystemJavaCompiler();
        check(compiler != null, "a JDK is required");
        check(compiler.run(null, null, null, "--release", "22", "-Xlint:all", "-Werror",
                "-cp", System.getProperty("java.class.path"), "-d", folder.toString(), file.toString()) == 0,
                "README example compile");
        var loader = new java.net.URLClassLoader(new java.net.URL[] {folder.toUri().toURL()},
                BindingTest.class.getClassLoader());
        var output = new java.io.ByteArrayOutputStream();
        var original = System.out;
        try (loader; var capture = new java.io.PrintStream(output, true, java.nio.charset.StandardCharsets.UTF_8)) {
            System.setOut(capture);
            loader.loadClass("Example").getMethod("main", String[].class).invoke(null, (Object) new String[0]);
        } finally { System.setOut(original); }
        check(output.toString(java.nio.charset.StandardCharsets.UTF_8).replace("\r\n", "\n")
                .equals("1.0\nINVALID_INPUT: gamma\n"), "README example output");
        System.out.println("page: compiled example output, errors, release notes and source link passed");
    }

    /** Run all scenarios.
     * @param args unused
     * @throws Exception on a failed scenario */
    public static void main(String[] args) throws Exception {
        coverage(); replay(false); replay(true); errors(); threads(); page();
    }
}
