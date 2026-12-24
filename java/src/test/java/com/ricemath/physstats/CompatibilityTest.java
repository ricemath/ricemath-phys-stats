package com.ricemath.physstats;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;

/** Checks that plain double and float calls of the scoped Java methods are unchanged; needs the native library. */
public final class CompatibilityTest {
    private static final Set<String> SEEN = new TreeSet<>();

    private CompatibilityTest() {}

    /** Run all checks.
     * @param args unused
     */
    public static void main(String[] args) {
        compilePlainCalls();
        preservePlainContract();
        System.out.println("Java compatibility tests passed");
    }

    private static double nominal(Object result) {
        if (result instanceof UncertainResult r) return r.value();
        if (result instanceof List<?> list) return ((UncertainOutput) list.get(0)).get().value();
        throw new AssertionError("Unexpected measured result " + result);
    }

    private static double first(Object plain) {
        try {
            if (plain instanceof Number n) return n.doubleValue();
            return ((Number) plain.getClass().getRecordComponents()[0].getAccessor().invoke(plain)).doubleValue();
        } catch (ReflectiveOperationException error) {
            throw new AssertionError(error);
        }
    }

    private static void same(String name, Object plainDouble, Object plainFloat, Object measured) {
        SEEN.add(name);
        double d = first(plainDouble);
        double f = first(plainFloat);
        if (Double.doubleToLongBits(d) != Double.doubleToLongBits(nominal(measured))) {
            throw new AssertionError(name + ": plain double bits differ from the exact Measured value");
        }
        if (Math.abs(f - d) > 1e-3 * Math.max(1.0, Math.abs(d))) {
            throw new AssertionError(name + ": float result " + f + " is far from the double result " + d);
        }
    }

    private static Measured m(double x) { return Measured.exact(x); }

    /** Scenario: Compile and run plain numeric calls. */
    private static void compilePlainCalls() {
        same("normalSf", PhysStats.normalSf(0.5), PhysStats.normalSf(0.5f), PhysStats.normalSf(m(0.5)));
        same("normalCdf", PhysStats.normalCdf(0.5), PhysStats.normalCdf(0.5f), PhysStats.normalCdf(m(0.5)));
        same("zFromP", PhysStats.zFromP(0.25), PhysStats.zFromP(0.25f), PhysStats.zFromP(m(0.25)));
        same("asimovDiscoveryZ", PhysStats.asimovDiscoveryZ(5.0, 2.0), PhysStats.asimovDiscoveryZ(5.0f, 2.0f),
            PhysStats.asimovDiscoveryZ(m(5.0), m(2.0)));
        same("asimovDiscoveryZUnc", PhysStats.asimovDiscoveryZUnc(5.0, 2.0, 0.5), PhysStats.asimovDiscoveryZUnc(5.0f, 2.0f, 0.5f),
            PhysStats.asimovDiscoveryZUnc(m(5.0), m(2.0), m(0.5)));
        same("asimovExclusionZ", PhysStats.asimovExclusionZ(5.0, 2.0), PhysStats.asimovExclusionZ(5.0f, 2.0f),
            PhysStats.asimovExclusionZ(m(5.0), m(2.0)));
        same("clsFromQ", PhysStats.clsFromQ(2.0, 3.0), PhysStats.clsFromQ(2.0f, 3.0f), PhysStats.clsFromQ(m(2.0), m(3.0)));
        same("expectedClsLimit", PhysStats.expectedClsLimit(1.0, 0.95, 1.0), PhysStats.expectedClsLimit(1.0f, 0.95f, 1.0f),
            PhysStats.expectedClsLimit(m(1.0), m(0.95), m(1.0)));
        same("grossVitellsPGlobal", PhysStats.grossVitellsPGlobal(9.0, 1.0, 4.0), PhysStats.grossVitellsPGlobal(9.0f, 1.0f, 4.0f),
            PhysStats.grossVitellsPGlobal(m(9.0), m(1.0), m(4.0)));
        same("trialsFactor", PhysStats.trialsFactor(9.0, 1.0, 4.0), PhysStats.trialsFactor(9.0f, 1.0f, 4.0f),
            PhysStats.trialsFactor(m(9.0), m(1.0), m(4.0)));
        same("sidakPGlobal", PhysStats.sidakPGlobal(0.01, 5.0), PhysStats.sidakPGlobal(0.01f, 5.0f),
            PhysStats.sidakPGlobal(m(0.01), m(5.0)));
        same("liMaZ", PhysStats.liMaZ(20, 30, 0.5), PhysStats.liMaZ(20, 30, 0.5f), PhysStats.liMaZ(20, 30, m(0.5)));
        same("onoffProfileB", PhysStats.onoffProfileB(20, 30, 2.0, 3.0), PhysStats.onoffProfileB(20, 30, 2.0f, 3.0f),
            PhysStats.onoffProfileB(20, 30, m(2.0), m(3.0)));
        same("onoffQ", PhysStats.onoffQ(20, 30, 2.0, 3.0), PhysStats.onoffQ(20, 30, 2.0f, 3.0f),
            PhysStats.onoffQ(20, 30, m(2.0), m(3.0)));
        same("poissonPmf", PhysStats.poissonPmf(4, 3.5), PhysStats.poissonPmf(4, 3.5f), PhysStats.poissonPmf(4, m(3.5)));
        same("poissonCdf", PhysStats.poissonCdf(4, 3.5), PhysStats.poissonCdf(4, 3.5f), PhysStats.poissonCdf(4, m(3.5)));
        same("poissonSf", PhysStats.poissonSf(4, 3.5), PhysStats.poissonSf(4, 3.5f), PhysStats.poissonSf(4, m(3.5)));
        same("clsUpperLimit", PhysStats.clsUpperLimit(5, 2.0, 0.95), PhysStats.clsUpperLimit(5, 2.0f, 0.95f),
            PhysStats.clsUpperLimit(5, m(2.0), m(0.95)));
        same("lrDiscoveryZ", PhysStats.lrDiscoveryZ(8, 3.0), PhysStats.lrDiscoveryZ(8, 3.0f), PhysStats.lrDiscoveryZ(8, m(3.0)));
        same("upperLimit", PhysStats.upperLimit(4, 0.9), PhysStats.upperLimit(4, 0.9f), PhysStats.upperLimit(4, m(0.9)));
        same("lowerLimit", PhysStats.lowerLimit(4, 0.9), PhysStats.lowerLimit(4, 0.9f), PhysStats.lowerLimit(4, m(0.9)));
        same("pValueFromQ", PhysStats.pValueFromQ(4.0), PhysStats.pValueFromQ(4.0f), PhysStats.pValueFromQ(m(4.0)));
        same("pValueQTilde", PhysStats.pValueQTilde(4.0, 1.0), PhysStats.pValueQTilde(4.0f, 1.0f), PhysStats.pValueQTilde(m(4.0), m(1.0)));
        same("discoveryPValue", PhysStats.discoveryPValue(10, 3.2), PhysStats.discoveryPValue(10, 3.2f), PhysStats.discoveryPValue(10, m(3.2)));
        same("fcInterval", PhysStats.fcInterval(3, 1.0, 0.9, 0.05, 15.0), PhysStats.fcInterval(3, 1.0f, 0.9f, 0.05f, 15.0f),
            PhysStats.fcInterval(3, m(1.0), m(0.9), m(0.05), m(15.0)));
        same("centralInterval", PhysStats.centralInterval(4, 0.9), PhysStats.centralInterval(4, 0.9f), PhysStats.centralInterval(4, m(0.9)));
        same("clsValues", PhysStats.clsValues(5, 3.0, 2.0), PhysStats.clsValues(5, 3.0f, 2.0f), PhysStats.clsValues(5, m(3.0), m(2.0)));
        same("clsExpectedLimits", PhysStats.clsExpectedLimits(2.0, 0.95), PhysStats.clsExpectedLimits(2.0f, 0.95f),
            PhysStats.clsExpectedLimits(m(2.0), m(0.95)));
        if (SEEN.size() != 28) throw new AssertionError("Expected 28 scoped methods, ran " + SEEN.size());
    }

    private static PhysStatsException thrown(Runnable call) {
        try {
            call.run();
        } catch (PhysStatsException error) {
            return error;
        }
        throw new AssertionError("The invalid call did not throw");
    }

    /** Scenario: Preserve the plain Java contract. */
    private static void preservePlainContract() {
        for (String name : SEEN) {
            boolean plainDouble = false;
            boolean plainFloat = false;
            for (Method method : PhysStats.class.getMethods()) {
                if (!method.getName().equals(name) || !Modifier.isStatic(method.getModifiers())) continue;
                Class<?>[] types = method.getParameterTypes();
                Class<?> last = types[types.length - 1];
                if (last == double.class) plainDouble = true;
                if (last == float.class) plainFloat = true;
                for (Class<?> type : types) {
                    if (type != int.class && type != double.class && type != float.class && type != Measured.class) {
                        throw new AssertionError(name + " has an unexpected parameter type " + type);
                    }
                }
            }
            if (!plainDouble || !plainFloat) throw new AssertionError(name + " lost a plain overload");
        }
        if (PhysStats.normalSf(0.5) != PhysStats.normalSf(0.5)) throw new AssertionError("Plain call is not repeatable");
        var nan = thrown(() -> PhysStats.normalSf(Double.NaN));
        expect(nan, "z");
        var pValue = thrown(() -> PhysStats.zFromP(-1.0));
        expect(pValue, "p");
        var pFloat = thrown(() -> PhysStats.zFromP(-1.0f));
        expect(pFloat, "p");
        var limit = thrown(() -> PhysStats.upperLimit(4, 1.5));
        expect(limit, "cl");
    }

    private static void expect(PhysStatsException error, String field) {
        if (error.kind() != PhysStatsException.Kind.INVALID_INPUT) throw new AssertionError("Wrong kind " + error.kind());
        if (!field.equals(error.detail().field())) throw new AssertionError("Wrong field " + error.detail().field());
        if (!error.getMessage().contains("INVALID_INPUT") || !error.getMessage().contains(field)) {
            throw new AssertionError("Message lost the kind or field: " + error.getMessage());
        }
    }
}
