package com.ricemath.physstats;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Header coverage, numerical replay, error and concurrency checks without dependencies. */
public final class BindingTest {
    private BindingTest() {}

    /** Run all checks.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        coverage();
        replay(false);
        replay(true);
        errors();
        threads();
        fractionCash();
        page();
        System.out.println("Java binding tests passed");
    }

    // The forms of this language come with its own task; unknown names still require coverage.
    private static boolean deferredNumberForm(String name, List<String> names) {
        for (String suffix : List.of("_ratio", "_i64")) {
            if (name.endsWith(suffix)
                    && names.contains(name.substring(0, name.length() - suffix.length()))) return true;
        }
        return false;
    }

    private static void coverage() throws Exception {
        var functions = Pattern.compile("(rm_physstats_\\w+)\\(([^;]+)\\);")
            .matcher(Files.readString(Path.of("capi/include/ricemath_physstats.h")));
        var names = functions.results().map(match -> match.group(1)).toList();
        require(deferredNumberForm("rm_physstats_normal_sf_ratio", names), "Defer ratio form");
        require(deferredNumberForm("rm_physstats_normal_sf_i64", names), "Defer integer form");
        require(!deferredNumberForm("rm_physstats_unknown_ratio", names), "Unknown ratio needs coverage");
        require(!deferredNumberForm("rm_physstats_unknown_i64", names), "Unknown integer needs coverage");
        require(!deferredNumberForm("rm_physstats_count_ratio_interval", names), "Plain ratio function");
        require(!deferredNumberForm("rm_physstats_normal_sf_f32", names), "Float form needs coverage");
        functions.reset();
        int count = 0;
        while (functions.find()) {
            if (deferredNumberForm(functions.group(1), names)) continue;
            String name = camel(functions.group(1).substring("rm_physstats_".length())
                .replaceFirst("_f32$", ""));
            List<Class<?>> parameters = new ArrayList<>();
            for (String p : functions.group(2).split(", ")) {
                // A const pointer is an input array; its length is the size_t parameter.
                if (p.startsWith("const uint32_t *")) parameters.add(int[].class);
                else if (p.startsWith("const double *")) parameters.add(double[].class);
                else if (p.startsWith("const float *")) parameters.add(float[].class);
                if (p.equals("void") || p.contains("*") || p.startsWith("size_t ")) continue;
                if (p.startsWith("double ")) parameters.add(double.class);
                else if (p.startsWith("float ")) parameters.add(float.class);
                else if (p.startsWith("uint32_t ") || p.startsWith("int32_t "))
                    parameters.add(int.class);
                else throw new AssertionError("Unhandled header input: " + p);
            }
            Method method = PhysStats.class.getMethod(name, parameters.toArray(Class<?>[]::new));
            require(java.lang.reflect.Modifier.isStatic(method.getModifiers()), "Static method " + name);
            count++;
        }
        require(count > 0, "No header functions checked");
        System.out.println("Java coverage: " + count + " C signatures");
        require(!PhysStats.version().isBlank(), "Version");
        for (int i = 0; i <= PhysStatsException.Kind.UNKNOWN_ERROR.ordinal(); i++) {
            var kind = PhysStatsException.Kind.values()[i];
            require(PhysStats.errorKind(768 + i) == kind, "Utility kind " + i);
            require(PhysStats.errorKindName(768 + i).equals(kind.name().toLowerCase(java.util.Locale.ROOT)),
                "Utility name " + i);
        }
        require(PhysStats.errorKind(255) == PhysStatsException.Kind.UNKNOWN_ERROR, "Unknown kind");
        require(PhysStats.errorKindName(255).equals("unknown"), "Unknown name");
    }

    private static Method numericalMethod(String name, boolean f32) {
        return java.util.Arrays.stream(PhysStats.class.getMethods())
            .filter(m -> m.getName().equals(camel(name)))
            .filter(m -> java.util.Arrays.stream(m.getParameterTypes())
                .anyMatch(t -> t == (f32 ? float.class : double.class)))
            .findFirst().orElseThrow(() -> new AssertionError("Missing method " + name));
    }

    private static double number(String text) {
        return switch (text) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    private static void replay(boolean f32) throws Exception {
        Path path = Path.of("tests/fixtures/" + (f32 ? "cases_f32.tsv" : "cases.tsv"));
        int rows = 0;
        for (String line : Files.readAllLines(path)) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue;
            String[] c = line.split("\t", -1);
            require(c.length == 9, "Fixture columns");
            Method method = numericalMethod(c[0], f32);
            String[] values = c[2].split(",");
            Class<?>[] types = method.getParameterTypes();
            require(values.length == types.length, "Argument count " + c[0]);
            Object[] inputs = new Object[values.length];
            for (int i = 0; i < values.length; i++) {
                if (types[i] == int.class) inputs[i] = Integer.valueOf(values[i]);
                else if (f32) inputs[i] = Float.valueOf((float) number(values[i]));
                else inputs[i] = Double.valueOf(number(values[i]));
            }
            String at = path + ": " + c[0] + " " + c[1] + "[" + c[3] + "]";
            try {
                Object result = method.invoke(null, inputs);
                require(c[4].equals("-"), at + " expected " + c[4]);
                int index = Integer.parseInt(c[3]);
                Number value;
                if (result instanceof Number scalar) {
                    require(index == 0, at + " scalar index");
                    value = scalar;
                } else {
                    var component = result.getClass().getRecordComponents()[index];
                    value = (Number) component.getAccessor().invoke(result);
                }
                double got = value.doubleValue();
                double oracle = number(c[5]);
                double bound = number(c[7]) * ((f32 ? 0x1p-23 : 0x1p-52) * number(c[6]));
                require(Math.abs(got - oracle) <= bound,
                    at + " oracle=" + oracle + " got=" + got + " tolerance=" + bound);
                if (!c[8].equals("-")) {
                    double independent = number(c[8]);
                    require(Math.abs(got - independent) <= bound + Math.abs(independent - oracle),
                        at + " independent route");
                }
            } catch (InvocationTargetException failure) {
                if (!(failure.getCause() instanceof PhysStatsException error)) throw failure;
                String want = c[4];
                if (want.startsWith("InvalidInput:")) {
                    require(error.kind() == PhysStatsException.Kind.INVALID_INPUT, at + " kind");
                    require(error.detail().field().equals(want.substring("InvalidInput:".length())), at + " field");
                } else require(want.equals("NoValue") && error.kind() == PhysStatsException.Kind.NO_VALUE,
                    at + " unexpected error " + error);
                require(error.detail().code() != 0 && !error.detail().reason().isBlank(), at + " detail");
                require(error.getMessage().contains(error.kind().name()), at + " message");
            }
            rows++;
        }
        require(rows > 0, "No fixture rows");
        System.out.println("Java " + (f32 ? "f32" : "f64") + " replay: " + rows + " rows (O and X)");
    }

    private static void errors() {
        PhysStatsException saved;
        try {
            PhysStats.asimovDiscoveryZ(1.0, Double.NaN);
            throw new AssertionError("Expected error");
        } catch (PhysStatsException error) {
            saved = error;
        }
        require(saved.kind() == PhysStatsException.Kind.INVALID_INPUT, "Error kind");
        var d = saved.detail();
        require(d.code() == 513 && d.field().equals("b"), "Error position and field");
        require(!d.reason().isBlank() && d.set() == 0, "Error reason and set mask");
        require(d.expected() == 0 && d.found() == 0 && d.index() == 0,
            "Absent integer fields");
        require(d.expectedValue() == 0.0 && d.foundValue() == 0.0, "Absent real fields");
        require(saved.getMessage().contains("expectedValue") && saved.getMessage().contains("reason"),
            "Message contains fields");
        require(PhysStats.normalSf(0.0) == 0.5, "Recover after failure");
        require(saved.detail().equals(d), "Error survives arena and later calls");
        // Java counts are int; negative values reach C as unsigned out-of-range counts.
        try {
            PhysStats.poissonPmf(-1, 1.0);
            throw new AssertionError("Expected invalid count");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.INVALID_INPUT, "Count kind");
        }
        try {
            PhysStats.asimovDiscoveryZ(Float.MAX_VALUE, Float.MIN_NORMAL);
            throw new AssertionError("Expected float overflow");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.NO_VALUE, "Float overflow kind");
        }
    }

    private static void threads() throws Exception {
        double expected = PhysStats.poissonPmf(12, 4.0);
        float expectedFloat = PhysStats.asimovDiscoveryZ(10.0f, 100.0f);
        var barrier = new java.util.concurrent.CyclicBarrier(4);
        var executor = Executors.newFixedThreadPool(4);
        try {
            List<Callable<Void>> jobs = new ArrayList<>();
            for (int t = 0; t < 4; t++) jobs.add(() -> {
                barrier.await(5, TimeUnit.SECONDS);
                for (int i = 0; i < 100; i++) {
                    require(Double.doubleToRawLongBits(PhysStats.poissonPmf(12, 4.0))
                        == Double.doubleToRawLongBits(expected), "Thread f64 bits");
                    require(Float.floatToRawIntBits(PhysStats.asimovDiscoveryZ(10.0f, 100.0f))
                        == Float.floatToRawIntBits(expectedFloat), "Thread f32 bits");
                    try {
                        PhysStats.zFromP(-1.0);
                        throw new AssertionError("Thread expected error");
                    } catch (PhysStatsException error) {
                        require(error.detail().field().equals("p"), "Thread error isolation");
                    }
                }
                return null;
            });
            for (var result : executor.invokeAll(jobs, 10, TimeUnit.SECONDS)) result.get();
        } finally {
            executor.shutdownNow();
            require(executor.awaitTermination(5, TimeUnit.SECONDS), "Thread shutdown");
        }
        System.out.println("Java concurrency: 4 threads passed");
    }

    private static void close(String what, double got, double want, double tolerance) {
        require(Math.abs(got - want) <= tolerance * Math.abs(want) + 1e-14, what + ": " + got + " vs " + want);
    }

    private static double[] reals(String text) {
        return java.util.Arrays.stream(text.split(" ")).mapToDouble(Double::parseDouble).toArray();
    }

    private static int[] counts(String text) {
        return java.util.Arrays.stream(text.split(" ")).mapToInt(Integer::parseInt).toArray();
    }

    private static void expectFailure(Runnable call, Class<? extends RuntimeException> type, String what) {
        try {
            call.run();
        } catch (RuntimeException error) {
            require(type.isInstance(error), what + ": " + error);
            return;
        }
        throw new AssertionError("No error for " + what);
    }

    private static void fractionCash() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/fraction_cash.tsv"))) {
            if (line.isEmpty() || line.startsWith("#")) continue;
            String[] f = line.split("\t");
            String[] p = f[1].split("\\|");
            double[] want = reals(f[2]);
            String what = f[0] + " " + f[1];
            switch (f[0]) {
                case "beta_cdf" -> close(what, PhysStats.betaCdf(Double.parseDouble(p[0]),
                    Double.parseDouble(p[1]), Double.parseDouble(p[2])), want[0], 1e-9);
                case "beta_quantile" -> close(what, PhysStats.betaQuantile(Double.parseDouble(p[0]),
                    Double.parseDouble(p[1]), Double.parseDouble(p[2])), want[0], 1e-12);
                case "bayes" -> {
                    var r = PhysStats.fractionIntervalBayes(Integer.parseInt(p[0]), Integer.parseInt(p[1]),
                        Double.parseDouble(p[2]), Double.parseDouble(p[3]), Double.parseDouble(p[4]));
                    close(what, r.lower(), want[0], 1e-11);
                    close(what, r.upper(), want[1], 1e-11);
                }
                case "median" -> close(what, PhysStats.fractionMedianBayes(Integer.parseInt(p[0]),
                    Integer.parseInt(p[1]), Double.parseDouble(p[2]), Double.parseDouble(p[3])), want[0], 1e-11);
                case "exact", "wilson" -> {
                    int k = Integer.parseInt(p[0]);
                    int n = Integer.parseInt(p[1]);
                    double cl = Double.parseDouble(p[2]);
                    var r = f[0].equals("exact") ? PhysStats.fractionIntervalExact(k, n, cl)
                        : PhysStats.fractionIntervalWilson(k, n, cl);
                    close(what, r.lower(), want[0], 1e-10);
                    close(what, r.upper(), want[1], 1e-10);
                }
                case "cash" -> close(what, PhysStats.cash(counts(p[0]), reals(p[1])), want[0], 1e-13);
                case "cstat" -> close(what, PhysStats.cstat(counts(p[0]), reals(p[1])), want[0], 1e-13);
                case "cstat_expected" -> {
                    var r = PhysStats.cstatExpected(reals(f[1]));
                    close(what, r.lower(), want[0], 1e-9);
                    close(what, r.upper(), want[1], 1e-9);
                }
                case "wstat" -> close(what, PhysStats.wstat(counts(p[0]), counts(p[1]), reals(p[3]),
                    Double.parseDouble(p[2])), want[0], 1e-12);
                default -> throw new AssertionError("Unknown row " + f[0]);
            }
            rows++;
        }
        expectFailure(() -> PhysStats.fractionIntervalExact(11, 10, 0.9), PhysStatsException.class, "k above n");
        expectFailure(() -> PhysStats.cash(new int[] {1, 2}, new double[] {1.0, -1.0}),
            PhysStatsException.class, "negative model");
        expectFailure(() -> PhysStats.cstat(new int[] {1, 2}, new double[] {1.0}),
            IllegalArgumentException.class, "length mismatch");
        System.out.println("Java fraction and cash: " + rows + " rows");
    }

    private static void page() throws Exception {
        String text = Files.readString(Path.of("java/README.md"));
        require(text.contains("<!-- user-page -->") && text.contains("## Release notes"), "User page");
        for (Method method : PhysStats.class.getDeclaredMethods()) {
            require(text.contains("### " + method.getName()), "Documented " + method.getName());
        }
        require(text.contains("## Errors") && text.contains("```output"), "Error and example output");
        require(text.contains("No C functions are excluded"), "Exception list");
    }

    private static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else {
                result.append(upper ? Character.toUpperCase(c) : c);
                upper = false;
            }
        }
        return result.toString();
    }

    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
}
