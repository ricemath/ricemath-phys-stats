import com.ricemath.physstats.kotlin.ErrorKind
import com.ricemath.physstats.kotlin.Measured
import com.ricemath.physstats.kotlin.PhysStats
import com.ricemath.physstats.kotlin.PhysStatsException
import com.ricemath.physstats.kotlin.RatioLimits
import com.ricemath.physstats.kotlin.UncertainOutput
import com.ricemath.physstats.kotlin.UncertainResult
import com.ricemath.physstats.kotlin.measured
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.sqrt

/** Names of the Kotlin calls that the replay used. */
private val used = sortedSetOf<String>()

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun lines(path: String): List<String> =
    Files.readAllLines(Path.of(path)).filter { it.isNotEmpty() && !it.startsWith("#") }

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun calls(): List<Method> =
    PhysStats::class.java.declaredMethods.filter { !it.isSynthetic }

// ---- coverage ----

private val declaration = Regex("""^[A-Za-z_][\w *]*?\b(rm_\w+)\s*\(""")

private fun headerNames(): List<String> {
    val names = sortedSetOf<String>()
    for (file in listOf("ricemath_physstats.h", "ricemath_phys_stats_uncertain.h")) {
        for (line in Files.readAllLines(Path.of("capi/include/$file"))) {
            declaration.find(line)?.let { names.add(it.groupValues[1]) }
        }
    }
    return names.toList()
}

/** Split a C name into its base name and its form: plain, f32, u or propagate. */
private fun splitName(cname: String): Pair<String, String> {
    val base = cname.replace(Regex("^rm_phys_?stats_"), "")
    for ((suffix, form) in listOf("_f32_propagate" to "f32_propagate", "_f32_u" to "f32_u")) {
        if (base.endsWith(suffix)) return base.removeSuffix(suffix) to form
    }
    for ((suffix, form) in listOf("_propagate" to "propagate", "_u" to "u", "_f32" to "f32")) {
        if (base.endsWith(suffix) && cname.startsWith("rm_phys_stats_") == (form != "f32")) {
            return base.removeSuffix(suffix) to form
        }
    }
    return base to "plain"
}

private fun isFloat(type: Class<*>) = type.name == "float" || type.name == "[F"

private fun wrapped(cname: String): Boolean {
    val (base, form) = splitName(cname)
    val name = camel(base)
    return calls().any { m ->
        val types = m.parameterTypes.toList()
        val hasFloat = types.any(::isFloat)
        val hasMeasured = types.contains(Measured::class.java)
        when {
            form == "propagate" && m.name == name + "Propagate" -> true
            m.name != name -> false
            form == "u" -> hasMeasured
            form == "f32" -> hasFloat
            form == "plain" -> !hasFloat && !hasMeasured
            else -> false
        }
    }
}

/** Return the C names with no wrapper call and no line in the table of absent functions. */
private fun missing(names: List<String>, listed: Set<String>): List<String> =
    names.filter { !wrapped(it) && it !in listed }

private fun coverage() {
    val names = headerNames()
    require(names.isNotEmpty(), "no function name was found in the C headers")
    val listed = lines("kotlin/not-in-this-package.tsv").map { it.substringBefore('\t') }.toSet()
    for (line in lines("kotlin/not-in-this-package.tsv")) {
        require(line.contains('\t') && line.substringAfter('\t').isNotBlank(), "no reason: $line")
    }
    val gone = missing(names, listed)
    require(gone.isEmpty(), "C functions with no Kotlin call and no line in the table: $gone")
    val stale = listed.filter { it !in names || wrapped(it) }
    require(stale.isEmpty(), "lines of the table that are wrong or not needed: $stale")
    val probe = missing(names + "rm_physstats_probe_with_no_call", listed)
    require(probe == listOf("rm_physstats_probe_with_no_call"), "an unwrapped function was not named")
    println("Kotlin coverage: ${names.size - listed.size} C functions have a call, ${listed.size} are listed")
}

// ---- replay ----

private fun close(what: String, got: Double, want: Double, tolerance: Double) =
    require(abs(got - want) <= tolerance * abs(want) + 1e-14, "$what: $got vs $want")

private fun near(what: String, got: Double, want: Double, tolerance: Double) =
    require(abs(got - want) <= tolerance * max(1.0, abs(want)), "$what: $got vs $want")

private fun floatNear(what: String, got: () -> Float, want: Double) {
    val value = try {
        got()
    } catch (error: PhysStatsException) {
        return
    }
    require(value.isFinite(), "$what: float result is not finite")
    near("$what float", value.toDouble(), want, 5e-3)
}

private fun reals(text: String) = text.split(" ").map { it.toDouble() }.toDoubleArray()
private fun counts(text: String) = text.split(" ").map { it.toInt() }.toIntArray()
private fun floats(text: String) = text.split(" ").map { it.toFloat() }.toFloatArray()

private fun replayFractionCash(): Int {
    var rows = 0
    for (line in lines("tests/data/fraction_cash.tsv")) {
        val f = line.split("\t")
        val p = f[1].split("|")
        val want = reals(f[2])
        val what = "${f[0]} ${f[1]}"
        used.add(camel(f[0]))
        when (f[0]) {
            "beta_cdf" -> {
                close(what, PhysStats.betaCdf(p[0].toDouble(), p[1].toDouble(), p[2].toDouble()), want[0], 1e-9)
                floatNear(what, { PhysStats.betaCdf(p[0].toFloat(), p[1].toFloat(), p[2].toFloat()) }, want[0])
            }
            "beta_quantile" -> {
                close(what, PhysStats.betaQuantile(p[0].toDouble(), p[1].toDouble(), p[2].toDouble()), want[0], 1e-12)
                floatNear(what, { PhysStats.betaQuantile(p[0].toFloat(), p[1].toFloat(), p[2].toFloat()) }, want[0])
            }
            "bayes" -> {
                val r = PhysStats.fractionIntervalBayes(p[0].toInt(), p[1].toInt(), p[2].toDouble(), p[3].toDouble(), p[4].toDouble())
                close(what, r.lower, want[0], 1e-11)
                close(what, r.upper, want[1], 1e-11)
                used.add("fractionIntervalBayes")
            }
            "median" -> {
                close(what, PhysStats.fractionMedianBayes(p[0].toInt(), p[1].toInt(), p[2].toDouble(), p[3].toDouble()), want[0], 1e-11)
                used.add("fractionMedianBayes")
            }
            "exact", "wilson" -> {
                val k = p[0].toInt()
                val n = p[1].toInt()
                val cl = p[2].toDouble()
                val r = if (f[0] == "exact") PhysStats.fractionIntervalExact(k, n, cl) else PhysStats.fractionIntervalWilson(k, n, cl)
                close(what, r.lower, want[0], 1e-10)
                close(what, r.upper, want[1], 1e-10)
                used.add(if (f[0] == "exact") "fractionIntervalExact" else "fractionIntervalWilson")
                val g = if (f[0] == "exact") PhysStats.fractionIntervalExact(k, n, cl.toFloat()) else PhysStats.fractionIntervalWilson(k, n, cl.toFloat())
                near("$what float", g.lower.toDouble(), want[0], 5e-3)
                near("$what float", g.upper.toDouble(), want[1], 5e-3)
            }
            "cash" -> {
                close(what, PhysStats.cash(counts(p[0]), reals(p[1])), want[0], 1e-13)
                floatNear(what, { PhysStats.cash(counts(p[0]), floats(p[1])) }, want[0])
            }
            "cstat" -> {
                close(what, PhysStats.cstat(counts(p[0]), reals(p[1])), want[0], 1e-13)
                floatNear(what, { PhysStats.cstat(counts(p[0]), floats(p[1])) }, want[0])
            }
            "cstat_expected" -> {
                val r = PhysStats.cstatExpected(reals(f[1]))
                close(what, r.lower, want[0], 1e-9)
                close(what, r.upper, want[1], 1e-9)
                val g = PhysStats.cstatExpected(floats(f[1]))
                near("$what float", g.lower.toDouble(), want[0], 5e-3)
            }
            "wstat" -> {
                close(what, PhysStats.wstat(counts(p[0]), counts(p[1]), reals(p[3]), p[2].toDouble()), want[0], 1e-12)
                floatNear(what, { PhysStats.wstat(counts(p[0]), counts(p[1]), floats(p[3]), p[2].toFloat()) }, want[0])
            }
            else -> throw AssertionError("Unknown row ${f[0]}")
        }
        rows++
    }
    require(rows > 10, "fraction and cash rows: $rows")
    return rows
}

private fun replayZbiFcGauss(): Int {
    var rows = 0
    for (line in lines("tests/data/z_bi_fc_gauss.tsv")) {
        val f = line.split("\t")
        if (f[0] == "fccov") continue
        val a = f[1].split("|").map { if (it == "nan") Double.NaN else it.toDouble() }
        val v = f[2].split(" ").map { if (it == "nan") Double.NaN else it.toDouble() }
        when (f[0]) {
            "zbi" -> {
                val nOn = a[0].toInt()
                val nOff = a[1].toInt()
                val p = PhysStats.onoffPBi(nOn, nOff, a[2])
                require(abs(p - v[0]) <= 1e-11 * abs(v[0]), "onoff_p_bi $nOn $nOff")
                if (nOn == 0) {
                    try {
                        PhysStats.onoffZBi(nOn, nOff, a[2])
                        throw AssertionError("onoff_z_bi n_on 0 must throw")
                    } catch (error: PhysStatsException) {
                        require(error.kind() == ErrorKind.NO_VALUE, "onoff_z_bi n_on 0 kind")
                    }
                } else {
                    val z = PhysStats.onoffZBi(nOn, nOff, a[2])
                    require(abs(z - v[1]) <= 1e-11 * max(1.0, abs(v[1])), "onoff_z_bi $nOn $nOff")
                    floatNear("onoff_z_bi $nOn $nOff", { PhysStats.onoffZBi(nOn, nOff, a[2].toFloat()) }, v[1])
                }
                used.addAll(listOf("onoffPBi", "onoffZBi"))
            }
            "fcacc" -> {
                val r = PhysStats.fcGaussAcceptance(a[0], a[1])
                near("fc_gauss_acceptance ${f[1]}", r.lower, v[0], 1e-10)
                near("fc_gauss_acceptance ${f[1]}", r.upper, v[1], 1e-10)
                require(PhysStats.fcGaussAcceptance(a[0].toFloat(), a[1].toFloat()).upper.isFinite(), "f32 acceptance")
                used.add("fcGaussAcceptance")
            }
            "fcint" -> {
                val r = PhysStats.fcGaussInterval(a[0], a[1])
                near("fc_gauss_interval ${f[1]}", r.lower, v[0], 1e-10)
                near("fc_gauss_interval ${f[1]}", r.upper, v[1], 1e-10)
                val s = PhysStats.fcGaussIntervalSigma(2 * a[0], 2.0, a[1])
                near("fc_gauss_interval_sigma ${f[1]}", s.upper, 2 * r.upper, 1e-10)
                require(PhysStats.fcGaussInterval(a[0].toFloat(), a[1].toFloat()).upper.isFinite(), "f32 interval")
                used.addAll(listOf("fcGaussInterval", "fcGaussIntervalSigma"))
            }
            else -> throw AssertionError("unknown row ${f[0]}")
        }
        rows++
    }
    require(rows > 100, "z_bi rows: $rows")
    return rows
}

private fun replayRatio(): Int {
    var rows = 0
    for (line in lines("tests/data/count_ratio.tsv")) {
        val f = line.split("\t")
        val a = f[1].split("|")
        val want = f[2].split(" ")
        val method = when (a[5]) { "exact" -> 0; "wilson" -> 1; else -> 2 }
        val p1 = if (a.size > 6) a[6].toDouble() else 0.5
        val p2 = if (a.size > 7) a[7].toDouble() else 0.5
        val n1 = a[0].toInt()
        val n2 = a[1].toInt()
        val ea = a[2].toDouble()
        val eb = a[3].toDouble()
        val cl = a[4].toDouble()
        val got = if (f[0] == "ratio") {
            RatioLimits.count(n1, n2, ea, eb, cl, method, p1, p2)
        } else {
            RatioLimits.hardness(n1, n2, ea, eb, cl, method, p1, p2)
        }
        fun ok(x: Double, y: Double) = abs(x - y) <= 1e-9 * (1 + abs(y))
        require(ok(got.low, want[0].toDouble()), "$line low ${got.low}")
        if (want[1] == "none") {
            require(!got.high.isPresent && got.kind == "absent_limit", "$line absent")
        } else {
            require(got.high.isPresent && got.kind == "ok" && ok(got.high.asDouble, want[1].toDouble()), "$line high")
        }
        rows++
    }
    require(rows > 10, "ratio rows: $rows")
    used.addAll(listOf("countRatioInterval", "hardnessRatioInterval"))
    return rows
}

private fun call(m: Method, vararg args: Any?): Any? =
    try {
        m.invoke(PhysStats, *args)
    } catch (error: InvocationTargetException) {
        throw error.cause ?: error
    }

private fun pick(result: Any?, index: Int): UncertainResult =
    if (result is UncertainResult) result else ((result as List<*>)[index] as UncertainOutput).get()

private fun size(result: Any?): Int = if (result is UncertainResult) 1 else (result as List<*>).size

private fun components(plain: Any?): DoubleArray {
    if (plain is Double) return doubleArrayOf(plain)
    val parts = plain!!.javaClass.recordComponents
    return DoubleArray(parts.size) { (parts[it].accessor.invoke(plain) as Number).toDouble() }
}

private fun replayUncertain(): Int {
    var rows = 0
    val all = PhysStats::class.java.methods.filter { !it.isSynthetic }
    for (line in lines("tests/data/uncertain_reference.tsv")) {
        val f = line.split("\t")
        if (f[0].endsWith("_f32")) continue
        val name = camel(f[0])
        val parts = f[1].split(":")
        val inputs = f[2].split(";")
        val n = inputs.size
        val values = DoubleArray(n) { inputs[it].toDouble() }
        val devs = DoubleArray(n) { if (values[it] == 0.0) 0.0 else 0.01 * abs(values[it]) }
        val overload = all.first { it.name == name && it.parameterTypes.last() == Measured::class.java }
        val nCounts = overload.parameterCount - n
        val plain = all.first { it.name == name && it.parameterCount == nCounts + n && it.parameterTypes.last() == Double::class.javaPrimitiveType }
        val propagate = all.first { it.name == name + "Propagate" && it.parameterCount == nCounts + 3 }
        val ints = (0 until nCounts).map { parts[it].toInt() }
        val output = if (parts.size > nCounts) parts[nCounts].toInt() else 0
        val plainValues = components(call(plain, *arrayOf<Any?>(*ints.toTypedArray(), *values.toTypedArray())))
        val viaMeasured = call(overload, *arrayOf<Any?>(*ints.toTypedArray(), *Array(n) { Measured(values[it], devs[it]) }))
        val viaArrays = call(propagate, *arrayOf<Any?>(*ints.toTypedArray(), values, devs, null))
        require(size(viaMeasured) == size(viaArrays), "$name: output count")
        val got = pick(viaMeasured, output)
        require(got.value.toRawBits() == plainValues[output].toRawBits(), "$name: nominal bits ${f[1]}")
        require(got == pick(viaArrays, output), "$name: both forms agree")
        val expected = f[3].toDouble()
        require(abs(got.value - expected) <= 1e-9 * max(1.0, abs(expected)), "$name: value")
        val gradient = f[4].split(";").map { it.toDouble() }
        var variance = 0.0
        for (i in 0 until n) {
            require(abs(got.gradient()[i] - gradient[i]) <= 1e-6 * max(1.0, abs(gradient[i])), "$name: gradient $i")
            variance += gradient[i] * gradient[i] * devs[i] * devs[i]
        }
        if (got.warnings().isEmpty()) {
            require(abs(got.stdDev - sqrt(variance)) <= 1e-6 * max(1e-12, sqrt(variance)), "$name: stdDev")
        }
        used.addAll(listOf(name, name + "Propagate"))
        rows++
    }
    require(rows > 50, "uncertainty rows: $rows")
    return rows
}

private fun replay() {
    val total = replayFractionCash() + replayZbiFcGauss() + replayRatio() + replayUncertain()
    for (name in calls().map { it.name }.toSortedSet() - used) {
        println("no replay data: $name (the reference tables of the Java tests have no row for it)")
    }
    println("Kotlin replay: $total rows agree at the tolerance of the Java tests")
}

// ---- errors ----

private fun failsWith(kind: ErrorKind, what: String, call: () -> Unit): PhysStatsException {
    try {
        call()
    } catch (error: PhysStatsException) {
        require(error.kind() == kind, "$what: kind ${error.kind()}")
        return error
    }
    throw AssertionError("$what must throw")
}

private fun errors() {
    val bad = failsWith(ErrorKind.INVALID_INPUT, "zFromP") { PhysStats.zFromP(-1.0) }
    require(bad.detail().field == "p", "field of the error is p: ${bad.detail().field}")
    failsWith(ErrorKind.INVALID_INPUT, "onoffPBi tau 0") { PhysStats.onoffPBi(3, 3, 0.0) }
    failsWith(ErrorKind.INVALID_INPUT, "fcGaussInterval cl 2") { PhysStats.fcGaussInterval(1.0, 2.0) }
    failsWith(ErrorKind.INVALID_INPUT, "ratio cl 1.5") { RatioLimits.count(5, 2, 1.0, 1.0, 1.5) }
    failsWith(ErrorKind.BAD_STD_DEV, "negative deviation") { measured(1.0, -1.0) }
    try {
        PhysStats.cstat(intArrayOf(1, 2), doubleArrayOf(1.0))
        throw AssertionError("length mismatch must throw")
    } catch (error: IllegalArgumentException) {
        require(error.message != null, "mismatch has a message")
    }
    try {
        PhysStats.asimovDiscoveryZPropagate(doubleArrayOf(10.0, 100.0), doubleArrayOf(1.0))
        throw AssertionError("array mismatch must throw")
    } catch (error: IllegalArgumentException) {
        require(error.message!!.contains("asimov_discovery_z"), "mismatch names the function")
    }
    val exact = PhysStats.asimovDiscoveryZ(measured(10.0), measured(100.0))
    require(exact.stdDev == 0.0 && exact.warnings().isEmpty(), "exact inputs give no deviation")
    require(PhysStats.version().isNotEmpty(), "version")
    require(PhysStats.errorKindName(1).isNotEmpty(), "kind name")
    println("Kotlin errors: all error cases were reported")
}

// ---- page ----

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    require(text.contains("<!-- user-page -->") && text.contains("## Release notes"), "user page")
    require(!text.contains("<!-- package: in preparation -->"), "page still says in preparation")
    require(text.contains("## Errors") && text.contains("```output"), "error text and example output")
    for (name in calls().map { it.name.removeSuffix("Propagate") }.toSortedSet()) {
        require(text.contains("### $name"), "documented $name")
    }
    println("Kotlin page: every function has a section")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name needed: coverage, replay, errors or page")
    }
}
