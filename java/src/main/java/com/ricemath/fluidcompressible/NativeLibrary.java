package com.ricemath.fluidcompressible;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Library loading and FFM plumbing, kept out of the public API. */
final class NativeLibrary {
    private static final String PROPERTY = "ricemath.fluid-compressible.lib";
    private static final String ENVIRONMENT = "RICEMATH_FLUID_COMPRESSIBLE_LIB";
    private static final String NAME = System.mapLibraryName("ricemath_fluid_compressible_capi");
    private static final SymbolLookup LIBRARY = load();

    private NativeLibrary() {}

    // The path names a native library; lifetime is intentionally the JVM lifetime.
    @SuppressWarnings("restricted")
    private static SymbolLookup open(String path) {
        // The library stays loaded for the JVM lifetime; call buffers use confined arenas.
        return SymbolLookup.libraryLookup(path, Arena.global());
    }

    private static SymbolLookup load() {
        List<Throwable> failures = new ArrayList<>();
        for (String candidate : new String[] {System.getProperty(PROPERTY), System.getenv(ENVIRONMENT)}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return open(Path.of(candidate).toAbsolutePath().toString()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        }
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch");
        for (String resource : new String[] {
                "/com/ricemath/fluidcompressible/native/" + os + "-" + arch + "/" + NAME,
                "/native/" + NAME}) {
            try (InputStream input = NativeLibrary.class.getResourceAsStream(resource)) {
                if (input == null) continue;
                Path folder = Files.createTempDirectory("ricemath-fluid-compressible-");
                folder.toFile().deleteOnExit();
                Path file = folder.resolve(NAME);
                file.toFile().deleteOnExit();
                Files.copy(input, file, StandardCopyOption.REPLACE_EXISTING);
                return open(file.toAbsolutePath().toString());
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
                failures.add(error);
            }
        }
        for (String folder : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            if (folder.isBlank()) continue;
            try { return open(Path.of(folder, NAME).toAbsolutePath().toString()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        }
        try { return open(NAME); }
        catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + NAME + "; set -D" + PROPERTY
                + "=/absolute/path/" + NAME + " or " + ENVIRONMENT + ".");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    // Descriptors mirror the checked C header and pointers remain scoped to each call.
    @SuppressWarnings("restricted")
    static MethodHandle bind(String symbol, FunctionDescriptor descriptor) {
        MemorySegment address = LIBRARY.find(symbol).orElseThrow(
                () -> new UnsatisfiedLinkError("Missing C symbol " + symbol + " in " + NAME));
        return Linker.nativeLinker().downcallHandle(address, descriptor);
    }

    // Compute functions take scalar inputs, an optional branch, then output and error pointers.
    static MethodHandle bindCompute(String symbol, boolean single, int scalarCount, boolean branch) {
        MemoryLayout[] inputs = new MemoryLayout[scalarCount + (branch ? 1 : 0) + 2];
        java.util.Arrays.fill(inputs, 0, scalarCount,
                single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE);
        if (branch) inputs[scalarCount] = ValueLayout.JAVA_INT;
        inputs[inputs.length - 2] = ValueLayout.ADDRESS;
        inputs[inputs.length - 1] = ValueLayout.ADDRESS;
        return bind(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, inputs));
    }

    static Object invoke(MethodHandle handle, Object... args) {
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error error) { throw error; }
        catch (Throwable error) { throw new IllegalStateException("Native invocation failed", error); }
    }

    // Only static strings returned by this C library enter this bounded copy.
    @SuppressWarnings("restricted")
    static String string(MemorySegment address) {
        // The header guarantees static NUL-terminated strings. Copy, never expose their pointers.
        return address.reinterpret(1024).getString(0);
    }
}
