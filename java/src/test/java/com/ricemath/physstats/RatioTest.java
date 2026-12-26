package com.ricemath.physstats;

import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/count_ratio.tsv through RatioLimits. */
public final class RatioTest {
    private RatioTest() {}

    private static boolean close(double got, double want) {
        return Math.abs(got - want) <= 1e-9 * (1 + Math.abs(want));
    }

    private static void require(boolean ok, String text) {
        if (!ok) throw new AssertionError(text);
    }

    /** Runs the replay.
     * @param args none
     * @throws Exception if the file cannot be read
     */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/count_ratio.tsv"))) {
            if (line.isEmpty() || line.startsWith("#")) continue;
            String[] f = line.split("\t");
            String[] a = f[1].split("\\|");
            String[] want = f[2].split(" ");
            int method = a[5].equals("exact") ? 0 : a[5].equals("wilson") ? 1 : 2;
            double p1 = a.length > 6 ? Double.parseDouble(a[6]) : 0.5;
            double p2 = a.length > 7 ? Double.parseDouble(a[7]) : 0.5;
            double ea = Double.parseDouble(a[2]);
            double eb = Double.parseDouble(a[3]);
            double cl = Double.parseDouble(a[4]);
            int n1 = Integer.parseInt(a[0]);
            int n2 = Integer.parseInt(a[1]);
            var got = f[0].equals("ratio")
                ? RatioLimits.count(n1, n2, ea, eb, cl, method, p1, p2)
                : RatioLimits.hardness(n1, n2, ea, eb, cl, method, p1, p2);
            require(close(got.low(), Double.parseDouble(want[0])), line + " low " + got.low());
            if (want[1].equals("none")) {
                require(got.high().isEmpty() && got.kind().equals("absent_limit"), line + " absent");
            } else {
                require(got.high().isPresent() && got.kind().equals("ok")
                    && close(got.high().getAsDouble(), Double.parseDouble(want[1])), line + " high");
            }
            rows++;
        }
        require(rows > 10, "rows " + rows);
        try {
            RatioLimits.count(5, 2, 1.0, 1.0, 1.5, 0, 0.5, 0.5);
            throw new AssertionError("cl 1.5 must throw");
        } catch (PhysStatsException expected) {
            require(expected.kind() == PhysStatsException.Kind.INVALID_INPUT, "kind");
        }
        System.out.println("Java ratio rows: " + rows);
    }
}
