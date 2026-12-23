package com.ricemath.fluidcompressible;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Exercises each loader route in a fresh JVM, before static library initialization. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void probe(String mode) {
        if (mode.equals("failure")) {
            try {
                FluidCompressible.version();
                throw new AssertionError("missing library accepted");
            } catch (UnsatisfiedLinkError error) {
                check(error.getMessage().contains("ricemath.fluid-compressible.lib"), "missing property hint");
                check(error.getMessage().contains("-unsupported-test"), "missing platform hint");
                check(error.getMessage().contains(System.mapLibraryName("ricemath_fluid_compressible_capi")),
                        "missing filename hint");
            }
        } else {
            check(!FluidCompressible.version().isBlank(), "version missing");
            check(FluidCompressible.isentropicTemperatureRatio(1.4, 0.0) == 1.0, "native result");
        }
        System.out.println("probe passed");
    }

    private static void child(String property, String environment, String libraryPath,
            String extraClassPath, String mode) throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "loader-process-").toAbsolutePath();
        temporary.toFile().deleteOnExit();
        List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
                "-Djava.library.path=" + libraryPath, "-Djava.io.tmpdir=" + temporary));
        if (mode.equals("failure")) command.add("-Dos.arch=unsupported-test");
        if (property != null) command.add("-Dricemath.fluid-compressible.lib=" + property);
        command.addAll(List.of("-cp", System.getProperty("java.class.path") + extraClassPath,
                LoaderTest.class.getName(), mode));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_FLUID_COMPRESSIBLE_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        builder.environment().remove("DYLD_LIBRARY_PATH");
        for (String key : List.of("JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS")) {
            builder.environment().remove(key);
        }
        if (environment != null) builder.environment().put("RICEMATH_FLUID_COMPRESSIBLE_LIB", environment);
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("loader probe timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        check(process.exitValue() == 0 && output.contains("probe passed"), mode + ": " + output);
        try (var paths = Files.list(temporary)) {
            check(paths.findAny().isEmpty(), "extracted native file or directory survived JVM shutdown");
        }
        Files.delete(temporary);
    }

    private static Path packed(Path library) throws IOException {
        Path jar = Files.createTempFile(Path.of("target/java"), "native-test-", ".jar");
        jar.toFile().deleteOnExit();
        try (var stream = new JarOutputStream(Files.newOutputStream(jar))) {
            String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
            os = os.contains("mac") ? "macos" : os.contains("win") ? "windows" : os;
            for (String arch : List.of("x86_64", "aarch64")) {
                stream.putNextEntry(new JarEntry("native/" + os + "-" + arch + "/" + library.getFileName()));
                Files.copy(library, stream);
                stream.closeEntry();
            }
        }
        return jar;
    }

    /** Run the loader scenarios, or a child probe.
     * @param args a child probe mode, or empty for the parent
     * @throws Exception on a failed scenario */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) { probe(args[0]); return; }
        Path library = Path.of(System.getProperty("ricemath.fluid-compressible.lib")).toAbsolutePath();
        String good = library.toString();
        String bad = Path.of("target/java/no-such-library").toAbsolutePath().toString();
        child(good, bad, "", "", "success");
        child(null, good, "", "", "success");
        child(bad, good, "", "", "success");
        child("", "", library.getParent().toString(), "", "success");
        child(bad, bad, library.getParent().toString(), "", "success");
        Path jar = packed(library);
        child(null, null, "", java.io.File.pathSeparator + jar, "success");
        child(bad, bad, "", java.io.File.pathSeparator + jar, "success");
        for (String os : List.of("Linux", "Mac OS X", "Darwin", "Windows 11")) {
            String prefix = os.equals("Linux") ? "linux" : os.equals("Windows 11") ? "windows" : "macos";
            for (String arch : List.of("amd64", "x86_64", "arm64", "aarch64")) {
                String suffix = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64";
                check(NativeLibrary.Platform.name(os, arch).equals(prefix + "-" + suffix), "platform alias");
            }
        }
        child(bad, bad, "", "", "failure");
        System.out.println("loader: property, environment, packed jar, system path, fallbacks and failure passed");
    }
}
