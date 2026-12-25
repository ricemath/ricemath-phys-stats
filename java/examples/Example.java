import com.ricemath.physstats.PhysStats;
import com.ricemath.physstats.PhysStatsException;

/** Example of probabilities and recoverable errors. */
public final class Example {
    private Example() {}

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.println("Normal upper tail at zero = " + PhysStats.normalSf(0.0));
        var result = PhysStats.discoveryPValue(10, 3.2);
        System.out.printf(java.util.Locale.ROOT, "p = %.6e%nZ = %.4f%n", result.p(), result.z());
        var wilson = PhysStats.fractionIntervalWilson(3, 10, 0.9);
        System.out.printf(java.util.Locale.ROOT, "Wilson interval = %.4f to %.4f%n", wilson.lower(), wilson.upper());
        double cash = PhysStats.cash(new int[] {3, 0, 12, 5}, new double[] {2.5, 1.25, 9.0, 6.5});
        System.out.printf(java.util.Locale.ROOT, "Cash = %.4f%n", cash);
        try {
            PhysStats.zFromP(-1.0);
        } catch (PhysStatsException error) {
            System.out.println(error.kind() + ": " + error.detail().field());
        }
    }
}
