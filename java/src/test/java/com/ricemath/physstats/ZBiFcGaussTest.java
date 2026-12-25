package com.ricemath.physstats;

import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/z_bi_fc_gauss.tsv through the on/off binomial and Gaussian Feldman-Cousins methods. */
public final class ZBiFcGaussTest {
    private static int rows;

    private ZBiFcGaussTest() {}

    /** Run all checks from the repository root.
     * @param args unused
     * @throws Exception when the reference file cannot be read
     */
    public static void main(String[] args) throws Exception {
        for (String line : Files.readAllLines(Path.of("tests/data/z_bi_fc_gauss.tsv"))) {
            if (line.isEmpty() || line.startsWith("#")) continue;
            String[] f = line.split("\t");
            if (f[0].equals("fccov")) continue; // coverage rows are checked by the Rust test only
            double[] a = numbers(f[1], "\\|");
            double[] v = numbers(f[2], " ");
            rows++;
            switch (f[0]) {
                case "zbi" -> zbi((int) a[0], (int) a[1], a[2], v);
                case "fcacc" -> {
                    var r = PhysStats.fcGaussAcceptance(a[0], a[1]);
                    require(near(r.lower(), v[0]) && near(r.upper(), v[1]), "fc_gauss_acceptance " + f[1]);
                    require(Float.isFinite(PhysStats.fcGaussAcceptance((float) a[0], (float) a[1]).upper()), "f32 acceptance");
                }
                case "fcint" -> {
                    var r = PhysStats.fcGaussInterval(a[0], a[1]);
                    require(near(r.lower(), v[0]) && near(r.upper(), v[1]), "fc_gauss_interval " + f[1]);
                    var s = PhysStats.fcGaussIntervalSigma(2 * a[0], 2.0, a[1]);
                    require(near(s.upper(), 2 * r.upper()), "fc_gauss_interval_sigma " + f[1]);
                    require(Float.isFinite(PhysStats.fcGaussInterval((float) a[0], (float) a[1]).upper()), "f32 interval");
                }
                default -> throw new AssertionError("unknown row " + f[0]);
            }
        }
        require(rows > 100, "rows read");
        invalid(() -> PhysStats.onoffPBi(3, 3, 0.0), "onoff_p_bi tau 0");
        invalid(() -> PhysStats.fcGaussInterval(1.0, 2.0), "fc_gauss_interval cl 2");
        invalid(() -> PhysStats.fcGaussIntervalSigma(1.0, 0.0, 0.9), "fc_gauss_interval_sigma sigma 0");
        System.out.println("Java z_bi and fc_gauss tests passed");
    }

    private static void zbi(int nOn, int nOff, double tau, double[] v) {
        double p = PhysStats.onoffPBi(nOn, nOff, tau);
        require(Math.abs(p - v[0]) <= 1e-11 * Math.abs(v[0]), "onoff_p_bi " + nOn + " " + nOff);
        if (nOn == 0) {
            try {
                PhysStats.onoffZBi(nOn, nOff, tau);
                throw new AssertionError("onoff_z_bi n_on 0 must throw");
            } catch (PhysStatsException error) {
                require(error.kind() == PhysStatsException.Kind.NO_VALUE, "onoff_z_bi n_on 0 kind");
            }
        } else {
            double z = PhysStats.onoffZBi(nOn, nOff, tau);
            require(Math.abs(z - v[1]) <= 1e-11 * Math.max(1.0, Math.abs(v[1])), "onoff_z_bi " + nOn + " " + nOff);
        }
    }

    private static void invalid(Runnable call, String message) {
        try {
            call.run();
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.INVALID_INPUT, message + " kind");
            return;
        }
        throw new AssertionError(message + " must throw");
    }

    private static double[] numbers(String text, String separator) {
        return java.util.Arrays.stream(text.split(separator)).mapToDouble(t -> t.equals("nan") ? Double.NaN : Double.parseDouble(t)).toArray();
    }

    private static boolean near(double got, double want) {
        return Math.abs(got - want) <= 1e-10 * Math.max(1.0, Math.abs(want));
    }

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
}
