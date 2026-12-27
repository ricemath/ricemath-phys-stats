import com.ricemath.physstats.kotlin.PhysStats
import com.ricemath.physstats.kotlin.PhysStatsException
import com.ricemath.physstats.kotlin.measured

fun main() {
    println("Normal upper tail at zero = ${PhysStats.normalSf(0.0)}")
    val result = PhysStats.discoveryPValue(n = 10, b = 3.2)
    println("p = %.6e".format(java.util.Locale.ROOT, result.p))
    println("Z = %.4f".format(java.util.Locale.ROOT, result.z))
    val wilson = PhysStats.fractionIntervalWilson(k = 3, n = 10, cl = 0.9)
    println("Wilson interval = %.4f to %.4f".format(java.util.Locale.ROOT, wilson.lower, wilson.upper))
    val cash = PhysStats.cash(intArrayOf(3, 0, 12, 5), doubleArrayOf(2.5, 1.25, 9.0, 6.5))
    println("Cash = %.4f".format(java.util.Locale.ROOT, cash))
    val tail = PhysStats.normalSf(measured(0.5, 0.1))
    println("Tail with deviation = %.4f +/- %.4f".format(java.util.Locale.ROOT, tail.value, tail.stdDev))
    try {
        PhysStats.zFromP(-1.0)
    } catch (error: PhysStatsException) {
        println("${error.kind()}: ${error.detail().field}")
    }
}
