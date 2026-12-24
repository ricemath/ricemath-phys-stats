package com.ricemath.physstats;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Checks of the Java uncertainty propagation bindings; needs the native library. */
public final class UncertainTest {
    private static final String[] COUNT_NAMES = {"n", "nOn", "nOff"};

    private UncertainTest() {}

    /** Run all checks.
     * @param args optional path of the reference table
     * @throws Exception when a check cannot run
     */
    public static void main(String[] args) throws Exception {
        Path table = Path.of(args.length > 0 ? args[0] : "tests/data/uncertain_reference.tsv");
        replayUncertaintyReferences(table);
        propagateCorrelatedAndExactInputs();
        warnNearAnInputLimit();
        translateNativePropagationErrors();
        preserveFullGradientsAtCorners();
        exposeJumpsWithoutMisleadingUncertainty();
        System.out.println("Java uncertainty tests passed");
    }

    private static String camel(String snake) {
        var text = new StringBuilder();
        boolean up = false;
        for (char ch : snake.toCharArray()) {
            if (ch == '_') up = true;
            else { text.append(up ? Character.toUpperCase(ch) : ch); up = false; }
        }
        return text.toString();
    }

    private static Method find(String name, Class<?> real, int counts, int reals, String suffix) {
        for (Method m : PhysStats.class.getMethods()) {
            if (m.getName().equals(name + suffix) && m.getParameterCount() == counts + 3) return m;
        }
        throw new AssertionError("Missing method " + name + suffix);
    }

    private static Method findPlain(String name, int counts, int reals) {
        for (Method m : PhysStats.class.getMethods()) {
            if (!m.getName().equals(name) || m.getParameterCount() != counts + reals) continue;
            Class<?>[] p = m.getParameterTypes();
            if (p[p.length - 1] == double.class) return m;
        }
        throw new AssertionError("Missing plain " + name);
    }

    private static Method findMeasured(String name, int counts, int reals) {
        for (Method m : PhysStats.class.getMethods()) {
            if (!m.getName().equals(name) || m.getParameterCount() != counts + reals) continue;
            Class<?>[] p = m.getParameterTypes();
            if (p[p.length - 1] == Measured.class) return m;
        }
        throw new AssertionError("Missing Measured overload " + name);
    }

    private static double[] components(Object plain) throws ReflectiveOperationException {
        if (plain instanceof Double d) return new double[] {d};
        var record = plain.getClass().getRecordComponents();
        double[] result = new double[record.length];
        for (int i = 0; i < record.length; i++) {
            result[i] = ((Number) record[i].getAccessor().invoke(plain)).doubleValue();
        }
        return result;
    }

    private static List<UncertainOutput> outputs(Object result) {
        if (result instanceof UncertainResult r) return List.of(UncertainOutput.available("r", r));
        @SuppressWarnings("unchecked") List<UncertainOutput> list = (List<UncertainOutput>) result;
        return list;
    }

    private static Object call(Method m, Object... args) throws ReflectiveOperationException {
        try {
            return m.invoke(null, args);
        } catch (InvocationTargetException error) {
            if (error.getCause() instanceof RuntimeException r) throw r;
            throw error;
        }
    }

    /** Scenario: Replay uncertainty references. */
    private static void replayUncertaintyReferences(Path table) throws Exception {
        int rows = 0;
        var covered = new java.util.TreeSet<String>();
        for (String line : Files.readAllLines(table)) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] f = line.split("\t");
            String name = f[0];
            if (name.endsWith("_f32")) continue;
            String[] parts = f[1].split(":");
            String[] inputText = f[2].split(";");
            int reals = inputText.length;
            double[] values = new double[reals];
            double[] devs = new double[reals];
            Measured[] measured = new Measured[reals];
            for (int i = 0; i < reals; i++) {
                values[i] = Double.parseDouble(inputText[i]);
                devs[i] = values[i] == 0.0 ? 0.0 : 0.01 * Math.abs(values[i]);
                measured[i] = new Measured(values[i], devs[i]);
            }
            int counts = 0;
            for (Method m : PhysStats.class.getMethods()) {
                if (m.getName().equals(camel(name)) && m.getParameterTypes()[m.getParameterCount() - 1] == Measured.class) {
                    counts = m.getParameterCount() - reals;
                }
            }
            Object[] plainArgs = new Object[counts + reals];
            Object[] measuredArgs = new Object[counts + reals];
            Object[] arrayArgs = new Object[counts + 3];
            for (int i = 0; i < counts; i++) {
                plainArgs[i] = measuredArgs[i] = arrayArgs[i] = Integer.parseInt(parts[i]);
            }
            int output = parts.length > counts ? Integer.parseInt(parts[counts]) : 0;
            for (int i = 0; i < reals; i++) {
                plainArgs[counts + i] = values[i];
                measuredArgs[counts + i] = measured[i];
            }
            arrayArgs[counts] = values;
            arrayArgs[counts + 1] = devs;
            arrayArgs[counts + 2] = null;
            double expected = Double.parseDouble(f[3]);
            String[] gradText = f[4].split(";");
            Method plain = findPlain(camel(name), counts, reals);
            Method overload = findMeasured(camel(name), counts, reals);
            Method propagate = find(camel(name), double.class, counts, reals, "Propagate");
            double[] plainValues = components(call(plain, plainArgs));
            var viaMeasured = outputs(call(overload, measuredArgs));
            var viaArrays = outputs(call(propagate, arrayArgs));
            require(viaMeasured.size() == viaArrays.size(), name + ": output count");
            UncertainResult got = viaMeasured.get(output).get();
            require(Double.doubleToLongBits(got.value()) == Double.doubleToLongBits(plainValues[output]),
                name + ": nominal bits " + f[1]);
            require(got.equals(viaArrays.get(output).get()), name + ": both forms agree");
            require(Math.abs(got.value() - expected) <= 1e-9 * Math.max(1.0, Math.abs(expected)), name + ": value");
            double variance = 0.0;
            for (int i = 0; i < reals; i++) {
                double g = Double.parseDouble(gradText[i]);
                require(Math.abs(got.gradient()[i] - g) <= 1e-6 * Math.max(1.0, Math.abs(g)),
                    name + ": gradient " + i + " " + got.gradient()[i] + " vs " + g);
                variance += g * g * devs[i] * devs[i];
            }
            if (got.warnings().isEmpty()) {
                require(Math.abs(got.stdDev() - Math.sqrt(variance)) <= 1e-6 * Math.max(1e-12, Math.sqrt(variance)),
                    name + ": stdDev " + got.stdDev() + " vs " + Math.sqrt(variance));
            }
            covered.add(name);
            rows++;
        }
        require(rows > 50, "reference rows replayed: " + rows);
        String[] scoped = {"asimovDiscoveryZ", "asimovDiscoveryZUnc", "asimovExclusionZ", "normalSf", "normalCdf",
            "zFromP", "clsFromQ", "expectedClsLimit", "grossVitellsPGlobal", "trialsFactor", "sidakPGlobal", "liMaZ",
            "onoffProfileB", "onoffQ", "poissonPmf", "poissonCdf", "poissonSf", "clsUpperLimit", "lrDiscoveryZ",
            "upperLimit", "lowerLimit", "pValueFromQ", "pValueQTilde", "discoveryPValue", "fcInterval",
            "centralInterval", "clsValues", "clsExpectedLimits"};
        for (String name : scoped) {
            int overloads = 0;
            int propagates = 0;
            for (Method m : PhysStats.class.getMethods()) {
                if (m.getName().equals(name) && m.getParameterTypes()[m.getParameterCount() - 1] == Measured.class) overloads++;
                if (m.getName().equals(name + "Propagate") && m.getParameterTypes()[m.getParameterCount() - 1] == double[][].class) propagates++;
            }
            require(overloads == 1 && propagates == 1, "scoped method bound: " + name);
        }
        System.out.println("covered " + covered.size() + " functions, " + rows + " rows");
    }

    /** Scenario: Propagate correlated and exact inputs. */
    private static void propagateCorrelatedAndExactInputs() {
        double[] v = {10.0, 100.0};
        double[] u = {2.0, 5.0};
        for (double r : new double[] {0.0, 0.6, -0.4}) {
            double[][] corr = {{1.0, r}, {r, 1.0}};
            var got = PhysStats.asimovDiscoveryZPropagate(v, u, r == 0.0 ? null : corr);
            double[] g = got.gradient();
            double variance = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] + 2 * g[0] * g[1] * u[0] * u[1] * r;
            require(Math.abs(got.stdDev() - Math.sqrt(variance)) <= 1e-12 * Math.sqrt(variance), "variance for r=" + r);
        }
        var identity = PhysStats.asimovDiscoveryZPropagate(v, u, new double[][] {{1, 0}, {0, 1}});
        require(identity.equals(PhysStats.asimovDiscoveryZPropagate(v, u, null)), "identity is the default");
        var mixed = PhysStats.asimovDiscoveryZ(new Measured(10.0, 2.0), Measured.exact(100.0));
        require(Math.abs(mixed.stdDev() - Math.abs(mixed.gradient()[0]) * 2.0) <= 1e-12, "exact input adds zero");
        var exact = PhysStats.asimovDiscoveryZ(Measured.exact(10.0), Measured.exact(100.0));
        require(exact.stdDev() == 0.0 && exact.warnings().isEmpty(), "all exact gives zero stdDev");
        var count = PhysStats.poissonCdf(4, Measured.exact(3.0));
        require(count.stdDev() == 0.0, "count function with exact mean");
        try {
            PhysStats.asimovDiscoveryZPropagate(v, new double[] {1.0}, null);
            throw new AssertionError("length mismatch accepted");
        } catch (IllegalArgumentException expected) {
            require(expected.getMessage().contains("asimov_discovery_z"), "mismatch names the function");
        }
    }

    private static final class Capture extends Handler {
        private final List<LogRecord> records = new ArrayList<>();

        @Override public void publish(LogRecord record) { records.add(record); }

        @Override public void flush() {}

        @Override public void close() {}
    }

    /** Scenario: Warn near an input limit. */
    private static void warnNearAnInputLimit() {
        var logger = java.util.logging.Logger.getLogger("com.ricemath.physstats");
        var capture = new Capture();
        logger.addHandler(capture);
        try {
            var got = PhysStats.poissonPmf(5, new Measured(1.0, 0.9));
            require(Double.isFinite(got.stdDev()) && got.stdDev() > 0.0, "full result");
            require(got.warnings().size() == 1 && got.warnings().get(0).kind() == UncertainResult.Warning.Kind.NEAR_LIMIT,
                "near_limit warning");
            require(got.warnings().get(0).input().equals("mu"), "warning names the input");
            String text = got.toString().toLowerCase(Locale.ROOT);
            require(text.contains("near_limit") && text.contains("mu"), "toString names warning and input");
            long warned = capture.records.stream().filter(r -> r.getLevel().intValue() >= Level.WARNING.intValue()).count();
            require(warned == 1, "exactly one WARNING, got " + warned);
            capture.records.clear();
            PhysStats.poissonPmf(5, new Measured(50.0, 0.9));
            require(capture.records.isEmpty(), "no log without near_limit");
        } finally {
            logger.removeHandler(capture);
        }
    }

    /** Scenario: Translate native propagation errors. */
    private static void translateNativePropagationErrors() {
        try {
            PhysStats.poissonPmf(5, new Measured(-1.0, 0.1));
            throw new AssertionError("negative mean accepted");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.INVALID_INPUT, "invalid input kind");
            require("mu".equals(error.detail().field()) && !error.detail().reason().isEmpty(), "names mu and reason");
        }
        try {
            PhysStats.asimovDiscoveryZPropagate(new double[] {1, 2}, new double[] {0.1, 0.1},
                new double[][] {{1, 2}, {2, 1}});
            throw new AssertionError("bad correlation accepted");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.BAD_CORRELATION, "bad correlation kind");
            require("correlation".equals(error.detail().field()), "names the correlation");
        }
    }

    /** Scenario: Preserve full gradients at corners. */
    private static void preserveFullGradientsAtCorners() {
        var logger = java.util.logging.Logger.getLogger("com.ricemath.physstats");
        var capture = new Capture();
        logger.addHandler(capture);
        try {
            var both = PhysStats.centralInterval(3, new Measured(0.9, 0.05));
            require(both.size() == 2 && both.get(0).isAvailable() && both.get(1).isAvailable(), "both outputs");
            for (UncertainOutput o : both) {
                var r = o.get();
                require(r.warnings().size() == 1 && r.warnings().get(0).input().equals("cl"), "near_limit on cl");
                require(r.gradient().length == 1 && Double.isFinite(r.gradient()[0]) && r.stdDev() > 0.0, "full result");
            }
            require(capture.records.size() == 1, "one WARNING for one input, got " + capture.records.size());
            var arrays = PhysStats.centralIntervalPropagate(3, new double[] {0.9}, new double[] {0.05}, null);
            require(arrays.get(0).get().equals(both.get(0).get()), "array form agrees");
            var exact = PhysStats.centralInterval(3, Measured.exact(0.9));
            require(exact.get(0).get().stdDev() == 0.0 && exact.get(0).get().warnings().isEmpty(), "zero uncertainty");
        } finally {
            logger.removeHandler(capture);
        }
    }

    /** Scenario: Expose jumps without misleading uncertainty. */
    private static void exposeJumpsWithoutMisleadingUncertainty() {
        var partial = PhysStats.fcInterval(3, new Measured(2.0, 0.05), Measured.exact(0.9),
            Measured.exact(0.05), Measured.exact(12.0));
        require(partial.get(0).isAvailable() && !partial.get(1).isAvailable(), "one output unavailable");
        require(partial.get(1).reason() != null && !partial.get(1).reason().isEmpty(), "reason given");
        require(Double.isFinite(partial.get(0).get().stdDev()), "unaffected output usable");
        try {
            partial.get(1).get();
            throw new AssertionError("unavailable output read");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.UNAVAILABLE, "unavailable kind");
        }
        try {
            PhysStats.fcInterval(3, new Measured(2.0, 0.5), Measured.exact(0.9),
                Measured.exact(0.05), Measured.exact(12.0));
            throw new AssertionError("all outputs lost");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.UNAVAILABLE, "no output available raises");
        }
        try {
            PhysStats.pValueFromQ(new Measured(0.0, 1.0));
            throw new AssertionError("jump accepted");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.UNAVAILABLE, "jump raises");
        }
    }

    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
}
