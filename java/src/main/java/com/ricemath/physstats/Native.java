package com.ricemath.physstats;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

final class Native {
    static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final String PROPERTY = "ricemath.phys-stats.lib";
    private static final SymbolLookup SYMBOLS = load();
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    private static SymbolLookup load() {
        String platform = platform();
        String filename = System.mapLibraryName("ricemath_phys_stats_capi");
        String property = System.getProperty(PROPERTY);
        String environment = System.getenv("RICEMATH_PHYS_STATS_LIB");
        String explicit = property != null && !property.isBlank() ? property : environment;
        if (explicit != null && !explicit.isBlank()) {
            try {
                System.load(Path.of(explicit).toAbsolutePath().toString());
                return SymbolLookup.loaderLookup();
            } catch (UnsatisfiedLinkError | RuntimeException error) {
                throw missing(platform, filename, error);
            }
        }
        String[] resources = {"/native/" + platform + "/" + filename, "/" + filename};
        for (String resource : resources) {
            try (InputStream input = Native.class.getResourceAsStream(resource)) {
                if (input == null) continue;
                Path directory = Files.createTempDirectory("ricemath-physstats-");
                Path library = directory.resolve(filename);
                Arena arena = Arena.ofShared();
                try {
                    Files.copy(input, library);
                    SymbolLookup lookup = bundledLookup(library, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        arena.close();
                        cleanup(library, directory);
                    }, "ricemath-native-cleanup"));
                    return lookup;
                } catch (IOException | RuntimeException | UnsatisfiedLinkError error) {
                    arena.close();
                    cleanup(library, directory);
                    throw error;
                }
            } catch (IOException | UnsatisfiedLinkError | RuntimeException error) {
                // A packed library may be for a different platform; try the system path next.
            }
        }
        try {
            System.loadLibrary("ricemath_phys_stats_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError | RuntimeException error) {
            throw missing(platform, filename, error);
        }
    }

    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.contains("mac") || os.contains("darwin") ? "macos"
            : os.contains("win") ? "windows" : os.contains("linux") ? "linux" : os;
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    // A shared arena keeps downcalls valid across threads and allows unloading at shutdown.
    @SuppressWarnings("restricted")
    private static SymbolLookup bundledLookup(Path library, Arena arena) {
        return SymbolLookup.libraryLookup(library, arena);
    }

    private static void cleanup(Path library, Path directory) {
        try {
            Files.deleteIfExists(library);
            Files.deleteIfExists(directory);
        } catch (IOException error) {
            directory.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
        }
    }

    private static UnsatisfiedLinkError missing(String platform, String filename, Throwable cause) {
        var error = new UnsatisfiedLinkError("Cannot load native library for " + platform
            + " (" + filename + "); set -D" + PROPERTY
            + "=/absolute/path/" + filename + " or RICEMATH_PHYS_STATS_LIB");
        error.initCause(cause);
        return error;
    }

    // FFM downcalls are the required native boundary; descriptors match the C header.
    @SuppressWarnings("restricted")
    static Object invoke(String name, FunctionDescriptor descriptor, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            SYMBOLS.find(key.startsWith("rm_") ? key : "rm_physstats_" + key).orElseThrow(
                () -> new UnsatisfiedLinkError("Missing C function " + (key.startsWith("rm_") ? key : "rm_physstats_" + key))), descriptor));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Cannot invoke " + name, error);
        }
    }

    static PhysStatsException.Kind kind(int code) {
        int kind = code & 255;
        var kinds = PhysStatsException.Kind.values();
        return kind < kinds.length ? kinds[kind] : PhysStatsException.Kind.UNKNOWN_ERROR;
    }

    static void check(int code, MemorySegment detail) {
        if (code == 0) return;
        throw new PhysStatsException(kind(code), new PhysStatsException.Detail(
            detail.get(I, 0), detail.get(I, 4), detail.get(ValueLayout.JAVA_LONG, 8),
            detail.get(ValueLayout.JAVA_LONG, 16), detail.get(ValueLayout.JAVA_LONG, 24),
            detail.get(D, 32), detail.get(D, 40), detail.asSlice(48, 32).getString(0),
            detail.asSlice(80, 128).getString(0)));
    }

    static MemorySegment call(Arena arena, String name, ValueLayout result, int length,
                              Object... inputs) {
        return callWith(null, arena, name, result, length, inputs);
    }

    /** Like call; an absent-limit status (6) is stored in status[0] and does not throw. */
    static MemorySegment callWith(int[] status, Arena arena, String name, ValueLayout result,
                                  int length, Object... inputs) {
        MemorySegment out = arena.allocate(result, length);
        MemorySegment detail = arena.allocate(208, 8);
        var layouts = new java.lang.foreign.MemoryLayout[inputs.length + 2];
        Object[] args = new Object[inputs.length + 2];
        for (int i = 0; i < inputs.length; i++) {
            Object value = inputs[i];
            // Arrays go by address as copied C arrays; a Long is a size_t length.
            if (value instanceof int[] ints) {
                layouts[i] = ValueLayout.ADDRESS;
                args[i] = arena.allocateFrom(I, ints);
            } else if (value instanceof float[] floats) {
                layouts[i] = ValueLayout.ADDRESS;
                args[i] = arena.allocateFrom(F, floats);
            } else if (value instanceof double[] doubles) {
                layouts[i] = ValueLayout.ADDRESS;
                args[i] = arena.allocateFrom(D, doubles);
            } else {
                layouts[i] = value instanceof Integer ? I : value instanceof Float ? F
                    : value instanceof Long ? ValueLayout.JAVA_LONG : D;
                args[i] = value;
            }
        }
        layouts[inputs.length] = ValueLayout.ADDRESS;
        layouts[inputs.length + 1] = ValueLayout.ADDRESS;
        args[inputs.length] = out;
        args[inputs.length + 1] = detail;
        int code = (int) invoke(name, FunctionDescriptor.of(I, layouts), args);
        if (status != null && (code & 255) == 6) {
            status[0] = code;
            return out;
        }
        check(code, detail);
        return out;
    }

    // Only the ABI utilities' static NUL-terminated strings are reinterpreted.
    @SuppressWarnings("restricted")
    static String string(String name, Object... args) {
        var descriptor = args.length == 0 ? FunctionDescriptor.of(ValueLayout.ADDRESS)
            : FunctionDescriptor.of(ValueLayout.ADDRESS, I);
        MemorySegment pointer = (MemorySegment) invoke(name, descriptor, args);
        // These two ABI utilities return process-lifetime, zero-terminated static text.
        return pointer.reinterpret(256).getString(0);
    }
}
