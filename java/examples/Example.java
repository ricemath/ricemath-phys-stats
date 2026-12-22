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
        try {
            PhysStats.zFromP(-1.0);
        } catch (PhysStatsException error) {
            System.out.println(error.kind() + ": " + error.detail().field());
        }
    }
}
