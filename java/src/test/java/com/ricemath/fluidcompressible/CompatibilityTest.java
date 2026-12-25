package com.ricemath.fluidcompressible;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.TreeSet;
import java.util.stream.Collectors;

/** Plain-call compatibility; scenarios in tests/features/java_compressible_compatibility.feature. */
public final class CompatibilityTest {
    private CompatibilityTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    // Scenario: Plain double and float calls remain compatible. Each call below compiles with no cast.
    private static void plainCalls() {
        double d = FluidCompressible.isentropicTemperatureRatio(1.4, 2.0);
        float f = FluidCompressible.isentropicTemperatureRatio(1.4f, 2.0f);
        double p = FluidCompressible.normalShockPressureRatio(1.4, 2.0);
        float pf = FluidCompressible.normalShockPressureRatio(1.4f, 2.0f);
        double a = FluidCompressible.isentropicMachFromAreaRatio(1.4, 2.0, FluidCompressible.SUPERSONIC);
        float af = FluidCompressible.isentropicMachFromAreaRatio(1.4f, 2.0f, FluidCompressible.SUPERSONIC);
        check(Double.doubleToLongBits(d) == Double.doubleToLongBits(1.0 + 0.2 * 4.0), "double bits " + d);
        check(Math.abs(f - d) <= 1e-6 * d && Math.abs(pf - p) <= 1e-5 * p && Math.abs(af - a) <= 1e-5 * a, "float close");
        // The measured call keeps the plain nominal value bit for bit.
        Uncertain u = FluidCompressible.isentropicTemperatureRatio(Measured.exact(1.4), Measured.exact(2.0));
        check(Double.doubleToLongBits(u.value()) == Double.doubleToLongBits(d), "nominal bits");
        check(((Object) d) instanceof Double && ((Object) f) instanceof Float, "types");
    }

    private static boolean plainMethod(Method m) {
        if (!Modifier.isPublic(m.getModifiers()) || !Modifier.isStatic(m.getModifiers())) return false;
        if (m.getReturnType() == Uncertain.class) return false;
        for (Class<?> t : m.getParameterTypes()) if (t == Measured.class || t == double[].class) return false;
        return true;
    }

    private static String shape(Method m) {
        String params = Arrays.stream(m.getParameterTypes()).map(Class::getSimpleName).collect(Collectors.joining(","));
        return m.getReturnType().getSimpleName() + " " + m.getName() + "(" + params + ")";
    }

    // Scenario: Plain calls retain their original behavior and cost.
    private static void signaturesAndErrors() throws Exception {
        List<String> before = Files.readAllLines(Path.of("tests/data/java_plain_api.txt"));
        TreeSet<String> now = new TreeSet<>();
        for (Method m : FluidCompressible.class.getDeclaredMethods()) if (plainMethod(m)) now.add(shape(m));
        TreeSet<String> old = new TreeSet<>(before);
        check(old.size() > 90, "snapshot size " + old.size());
        check(now.equals(old), "plain signatures changed: added " + diff(now, old) + " removed " + diff(old, now));
        try {
            FluidCompressible.isentropicTemperatureRatio(1.0, 2.0);
            throw new AssertionError("no exception");
        } catch (FluidCompressibleException e) {
            check(e.kind() == FluidCompressibleException.Kind.INVALID_INPUT && e.field().equals("gamma")
                    && e.position() == 0 && e.getMessage().contains("gamma"), "error " + e);
        }
        try {
            FluidCompressible.isentropicTemperatureRatio(1.4f, -1.0f);
            throw new AssertionError("no exception");
        } catch (FluidCompressibleException e) {
            check(e.kind() == FluidCompressibleException.Kind.INVALID_INPUT && e.field().equals("mach"), "float error " + e);
        }
        // Plain calls return no Uncertain object and run no uncertainty code: a loose time bound.
        long start = System.nanoTime();
        double sum = 0;
        for (int i = 0; i < 20000; i++) sum += FluidCompressible.isentropicTemperatureRatio(1.4, 0.5 + i * 1e-4);
        check(sum > 0 && (System.nanoTime() - start) / 1_000_000_000L < 20, "plain loop too slow");
    }

    private static TreeSet<String> diff(TreeSet<String> a, TreeSet<String> b) {
        TreeSet<String> r = new TreeSet<>(a);
        r.removeAll(b);
        return r;
    }

    // Scenario: Documentation introduces plain calls first.
    private static void documentation() throws Exception {
        String text = Files.readString(Path.of("java/README.md"));
        int plain = text.indexOf("## Complete example");
        int measured = text.indexOf("## Measured inputs and uncertainty");
        check(plain >= 0 && measured > plain, "section order");
        String first = text.substring(plain, text.indexOf("## Read an error"));
        for (String word : new String[] {"uncertain", "Measured", "stdDev", "standard deviation"})
            check(!first.toLowerCase().contains(word.toLowerCase()), "first example mentions " + word);
        String section = text.substring(measured);
        check(section.contains("Plain calls do not change"), "no statement");
        check(section.contains("FluidCompressible.isentropicTemperatureRatio(1.4, 2.0)")
                && section.contains("new Measured(1.4, 0.0)"), "side-by-side example");
    }

    /** Run every scenario and check the time limit. */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        plainCalls(); signaturesAndErrors(); documentation();
        long seconds = (System.nanoTime() - start) / 1_000_000_000L;
        check(seconds < 60, "too slow: " + seconds + " s");
        System.out.println("compatibility: ok in " + seconds + " s");
    }
}
