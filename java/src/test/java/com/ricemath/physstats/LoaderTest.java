package com.ricemath.physstats;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Isolated process checks for native library selection. */
public final class LoaderTest {
    private LoaderTest() {}

    /** Exercise loader sources, or act as a child probe.
     * @param args the native library file, or --probe for a child
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("--probe")) {
            if (PhysStats.normalSf(0.0) != 0.5) throw new AssertionError("Native call");
            System.out.println("loaded " + PhysStats.version());
            return;
        }
        if (args.length == 1 && args[0].equals("--bundled")) {
            bundled();
            return;
        }
        Path library = Path.of(args[0]).toAbsolutePath();
        Path directory = Files.createTempDirectory(Path.of("target/java"), "loader-");
        Path absent = directory.resolve("absent-" + library.getFileName()).toAbsolutePath();
        run(library.toString(), absent.toString(), null, null, true);
        run(null, library.toString(), null, null, true);
        run(absent.toString(), library.toString(), null, null, false);
        run(null, absent.toString(), null, null, false);
        run(null, null, library.getParent().toString(), null, true);
        run(null, null, directory.toAbsolutePath().toString(), null, false);
        Path packed = directory.resolve("packed.jar");
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        pack(packed, "native/" + os + "-" + arch + "/" + library.getFileName(), library);
        run(null, null, directory.toAbsolutePath().toString(), packed.toString(), true);
        Path rootPacked = directory.resolve("root-packed.jar");
        pack(rootPacked, library.getFileName().toString(), library);
        run(null, null, directory.toAbsolutePath().toString(), rootPacked.toString(), true);
        Path broken = directory.resolve("broken.jar");
        try (var jar = new JarOutputStream(Files.newOutputStream(broken))) {
            jar.putNextEntry(new JarEntry(library.getFileName().toString()));
            jar.write(new byte[0]);
            jar.closeEntry();
        }
        run(null, null, library.getParent().toString(), broken.toString(), true);
        System.out.println("Java loader: property, environment, packed jar, system and failures passed");
    }

    private static void bundled() throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "bundled-").toAbsolutePath();
        for (boolean unsupported : new boolean[] {false, true}) {
            List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                "-Djava.io.tmpdir=" + temporary));
            if (unsupported) command.add("-Dos.arch=unsupported-test-cpu");
            command.addAll(List.of("-cp", System.getProperty("java.class.path"),
                LoaderTest.class.getName(), "--probe"));
            var builder = new ProcessBuilder(command).redirectErrorStream(true);
            for (String key : List.of("JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS",
                    "RICEMATH_PHYS_STATS_LIB", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
                builder.environment().remove(key);
            }
            var child = builder.start();
            if (!child.waitFor(5, TimeUnit.SECONDS)) {
                child.destroyForcibly();
                throw new AssertionError("Bundled loader timed out");
            }
            String output = new String(child.getInputStream().readAllBytes(),
                java.nio.charset.StandardCharsets.UTF_8);
            if (unsupported) {
                if (child.exitValue() == 0 || !output.contains("unsupported-test-cpu")
                        || !output.contains("ricemath.phys-stats.lib")) {
                    throw new AssertionError("Missing platform diagnostic: " + output);
                }
            } else if (child.exitValue() != 0 || !output.contains("loaded ")) {
                throw new AssertionError("Bundled jar failed: " + output);
            }
            try (var files = Files.list(temporary)) {
                if (files.findAny().isPresent()) throw new AssertionError("Native extraction was not removed");
            }
        }
        Files.delete(temporary);
        System.out.println("Java bundled jar: load, cleanup and unsupported platform passed");
    }

    private static void pack(Path jarPath, String resource, Path library) throws Exception {
        try (var jar = new JarOutputStream(Files.newOutputStream(jarPath))) {
            jar.putNextEntry(new JarEntry(resource));
            Files.copy(library, jar);
            jar.closeEntry();
        }
    }

    private static void run(String property, String environment, String system, String jar,
                            boolean success) throws Exception {
        List<String> command = new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        if (property != null) command.add("-Dricemath.phys-stats.lib=" + property);
        if (system != null) command.add("-Djava.library.path=" + system);
        command.add("-cp");
        command.add(System.getProperty("java.class.path")
            + (jar == null ? "" : java.io.File.pathSeparator + jar));
        command.add(LoaderTest.class.getName());
        command.add("--probe");
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("JAVA_TOOL_OPTIONS");
        builder.environment().remove("JDK_JAVA_OPTIONS");
        builder.environment().remove("_JAVA_OPTIONS");
        if (environment == null) builder.environment().remove("RICEMATH_PHYS_STATS_LIB");
        else builder.environment().put("RICEMATH_PHYS_STATS_LIB", environment);
        var process = builder.start();
        if (!process.waitFor(5, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("Loader child timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (success) {
            if (process.exitValue() != 0 || !output.contains("loaded ")) throw new AssertionError(output);
        } else if (process.exitValue() == 0 || !output.contains("ricemath.phys-stats.lib")
            || !output.contains(System.mapLibraryName("ricemath_phys_stats_capi"))) {
            throw new AssertionError("Missing useful loader error: " + output);
        }
    }
}
