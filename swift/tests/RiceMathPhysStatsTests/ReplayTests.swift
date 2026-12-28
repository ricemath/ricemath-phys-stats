import Foundation
import RiceMathPhysStats
import XCTest

/// Replay of the data that the Java tests replay, at the tolerances of the Java tests.
final class ReplayTests: XCTestCase {
    /// Names of the functions that a replay row used.
    nonisolated(unsafe) static var replayed = Set<String>()

    private func check(_ got: Double, _ want: Double, _ tolerance: Double, _ what: String) {
        XCTAssertLessThanOrEqual(
            abs(got - want), tolerance * abs(want) + 1e-14, "\(what): \(got) vs \(want)")
    }

    private func replayCases(_ file: String, single: Bool) throws {
        let eps = single ? 0x1p-23 : 0x1p-52
        var used = 0
        for c in try rows(of: file) where c.first != "function" {
            XCTAssertEqual(c.count, 9, "fixture columns of \(file)")
            let at = "\(file): \(c[0]) \(c[1])[\(c[3])]"
            let inputs = try c[2].split(separator: ",").map { try number(String($0)) }
            Self.replayed.insert(c[0])
            do {
                let found = try dispatchPlain(c[0], single: single, inputs)
                let result = try XCTUnwrap(found, "\(at): no Swift call")
                XCTAssertEqual(c[4], "-", "\(at): expected \(c[4])")
                let oracle = try number(c[5])
                let bound = try number(c[7]) * (eps * (try number(c[6])))
                let got = result[try XCTUnwrap(Int(c[3]))]
                XCTAssertLessThanOrEqual(abs(got - oracle), bound, "\(at) oracle \(oracle) got \(got)")
                if c[8] != "-" {
                    let independent = try number(c[8])
                    XCTAssertLessThanOrEqual(
                        abs(got - independent), bound + abs(independent - oracle), "\(at) independent")
                }
            } catch let error as PhysStatsError {
                try expectError(c[4], error.kind, error.detail, at)
            } catch let error as NotACount {
                XCTAssertEqual(c[4], "InvalidInput:" + error.field, "\(at): count")
            }
            used += 1
        }
        XCTAssertGreaterThan(used, 0, "no fixture rows in \(file)")
        print("Swift \(single ? "float" : "double") replay: \(used) rows")
    }

    private func expectError(
        _ want: String, _ kind: PhysStatsErrorKind, _ detail: PhysStatsErrorDetail, _ at: String
    ) throws {
        if want.hasPrefix("InvalidInput:") {
            XCTAssertEqual(kind, .invalidInput, "\(at) kind")
            XCTAssertEqual(detail.field, String(want.dropFirst("InvalidInput:".count)), "\(at) field")
        } else {
            XCTAssertEqual(want, "NoValue", "\(at) unexpected error")
            XCTAssertEqual(kind, .noValue, "\(at) kind")
        }
        XCTAssertNotEqual(detail.code, 0, "\(at) code")
        XCTAssertFalse(detail.reason.isEmpty, "\(at) reason")
    }

    func testReplayDouble() throws { try replayCases("tests/fixtures/cases.tsv", single: false) }

    func testReplayFloat() throws { try replayCases("tests/fixtures/cases_f32.tsv", single: true) }

    func testFractionAndCash() throws {
        var used = 0
        for f in try rows(of: "tests/data/fraction_cash.tsv") {
            let p = f[1].split(separator: "|", omittingEmptySubsequences: false).map(String.init)
            let want = try numbers(f[2], " ")
            let what = "\(f[0]) \(f[1])"
            let x = try p.map { $0.contains(" ") ? 0.0 : try number($0) }
            switch f[0] {
            case "beta_cdf":
                check(try PhysStats.betaCdf(x: x[0], a: x[1], b: x[2]), want[0], 1e-9, what)
            case "beta_quantile":
                check(try PhysStats.betaQuantile(p: x[0], a: x[1], b: x[2]), want[0], 1e-12, what)
            case "bayes":
                let r = try PhysStats.fractionIntervalBayes(
                    k: try count(x[0], "k"), n: try count(x[1], "n"), cl: x[2], priorA: x[3], priorB: x[4])
                check(r.lower, want[0], 1e-11, what)
                check(r.upper, want[1], 1e-11, what)
            case "median":
                let r = try PhysStats.fractionMedianBayes(
                    k: try count(x[0], "k"), n: try count(x[1], "n"), priorA: x[2], priorB: x[3])
                check(r, want[0], 1e-11, what)
            case "exact", "wilson":
                let k = try count(x[0], "k"), n = try count(x[1], "n")
                let r = f[0] == "exact"
                    ? try PhysStats.fractionIntervalExact(k: k, n: n, cl: x[2])
                    : try PhysStats.fractionIntervalWilson(k: k, n: n, cl: x[2])
                check(r.lower, want[0], 1e-10, what)
                check(r.upper, want[1], 1e-10, what)
            case "cash", "cstat":
                let counts = try p[0].split(separator: " ").map { try count(try number(String($0)), "counts") }
                let model = try numbers(p[1], " ")
                let r = f[0] == "cash"
                    ? try PhysStats.cash(counts: counts, model: model)
                    : try PhysStats.cstat(counts: counts, model: model)
                check(r, want[0], 1e-13, what)
            case "cstat_expected":
                let r = try PhysStats.cstatExpected(model: try numbers(f[1], " "))
                check(r.lower, want[0], 1e-9, what)
                check(r.upper, want[1], 1e-9, what)
            case "wstat":
                let on = try p[0].split(separator: " ").map { try count(try number(String($0)), "on") }
                let off = try p[1].split(separator: " ").map { try count(try number(String($0)), "off") }
                let r = try PhysStats.wstat(
                    onCounts: on, offCounts: off, modelSignal: try numbers(p[3], " "), tau: try number(p[2]))
                check(r, want[0], 1e-12, what)
            default:
                XCTFail("unknown row \(f[0])")
            }
            let names = [
                "bayes": "fraction_interval_bayes", "median": "fraction_median_bayes",
                "exact": "fraction_interval_exact", "wilson": "fraction_interval_wilson",
            ]
            Self.replayed.insert(names[f[0]] ?? f[0])
            used += 1
        }
        XCTAssertGreaterThan(used, 0)
        print("Swift fraction and cash: \(used) rows")
    }

    func testCountRatio() throws {
        var used = 0
        for f in try rows(of: "tests/data/count_ratio.tsv") {
            let a = f[1].split(separator: "|").map(String.init)
            let want = f[2].split(separator: " ").map(String.init)
            let method: UInt32 = a[5] == "exact" ? 0 : (a[5] == "wilson" ? 1 : 2)
            let p1 = a.count > 6 ? try number(a[6]) : 0.5
            let p2 = a.count > 7 ? try number(a[7]) : 0.5
            let first = try count(try number(a[0]), "a"), second = try count(try number(a[1]), "b")
            let ea = try number(a[2]), eb = try number(a[3]), cl = try number(a[4])
            let got = f[0] == "ratio"
                ? try PhysStats.countRatioInterval(
                    a: first, b: second, exposureA: ea, exposureB: eb, cl: cl, method: method,
                    priorA: p1, priorB: p2)
                : try PhysStats.hardnessRatioInterval(
                    hard: first, soft: second, exposureHard: ea, exposureSoft: eb, cl: cl,
                    method: method, priorA: p1, priorB: p2)
            check(got.lower, try number(want[0]), 1e-9, f[1])
            if want[1] == "none" {
                XCTAssertNil(got.upper, "\(f[1]) absent upper limit")
            } else {
                check(try XCTUnwrap(got.upper), try number(want[1]), 1e-9, f[1])
            }
            used += 1
        }
        XCTAssertGreaterThan(used, 10)
        Self.replayed.insert("count_ratio_interval")
        Self.replayed.insert("hardness_ratio_interval")
        print("Swift ratio rows: \(used)")
    }

    func testZBiAndFcGauss() throws {
        var used = 0
        for f in try rows(of: "tests/data/z_bi_fc_gauss.tsv") where f[0] != "fccov" {
            let a = try numbers(f[1], "|")
            let v = try numbers(f[2], " ")
            func near(_ got: Double, _ want: Double) {
                XCTAssertLessThanOrEqual(abs(got - want), 1e-10 * max(1.0, abs(want)), f[1])
            }
            switch f[0] {
            case "zbi":
                let nOn = try count(a[0], "n_on"), nOff = try count(a[1], "n_off")
                let p = try PhysStats.onoffPBi(nOn: nOn, nOff: nOff, tau: a[2])
                XCTAssertLessThanOrEqual(abs(p - v[0]), 1e-11 * abs(v[0]), "onoff_p_bi \(f[1])")
                if nOn == 0 {
                    let error = try XCTUnwrap(thrown("z_bi n_on 0") {
                        try PhysStats.onoffZBi(nOn: nOn, nOff: nOff, tau: a[2])
                    })
                    XCTAssertEqual(error.kind, .noValue)
                } else {
                    let z = try PhysStats.onoffZBi(nOn: nOn, nOff: nOff, tau: a[2])
                    XCTAssertLessThanOrEqual(abs(z - v[1]), 1e-11 * max(1.0, abs(v[1])), "onoff_z_bi \(f[1])")
                }
            case "fcacc":
                let r = try PhysStats.fcGaussAcceptance(m: a[0], cl: a[1])
                near(r.lower, v[0])
                near(r.upper, v[1])
                XCTAssertTrue(try PhysStats.fcGaussAcceptance(m: Float(a[0]), cl: Float(a[1])).upper.isFinite)
            case "fcint":
                let r = try PhysStats.fcGaussInterval(x: a[0], cl: a[1])
                near(r.lower, v[0])
                near(r.upper, v[1])
                near(try PhysStats.fcGaussIntervalSigma(x: 2 * a[0], sigma: 2.0, cl: a[1]).upper, 2 * r.upper)
                XCTAssertTrue(try PhysStats.fcGaussInterval(x: Float(a[0]), cl: Float(a[1])).upper.isFinite)
            default:
                XCTFail("unknown row \(f[0])")
            }
            used += 1
        }
        XCTAssertGreaterThan(used, 100)
        for name in ["onoff_p_bi", "onoff_z_bi", "fc_gauss_acceptance", "fc_gauss_interval",
                     "fc_gauss_interval_sigma"] { Self.replayed.insert(name) }
        XCTAssertEqual(thrown("tau 0") { try PhysStats.onoffPBi(nOn: 3, nOff: 3, tau: 0.0) }?.kind, .invalidInput)
        XCTAssertEqual(thrown("cl 2") { try PhysStats.fcGaussInterval(x: 1.0, cl: 2.0) }?.kind, .invalidInput)
        XCTAssertEqual(
            thrown("sigma 0") { try PhysStats.fcGaussIntervalSigma(x: 1.0, sigma: 0.0, cl: 0.9) }?.kind,
            .invalidInput)
        print("Swift z_bi and fc_gauss rows: \(used)")
    }

    func testUncertainReference() throws {
        var used = 0
        for f in try rows(of: "tests/data/uncertain_reference.tsv") where !f[0].hasSuffix("_f32") {
            let parts = try f[1].split(separator: ":").map { try count(try number(String($0)), "count") }
            let values = try numbers(f[2], ";")
            let devs = values.map { $0 == 0.0 ? 0.0 : 0.01 * abs($0) }
            let found = try dispatchUncertain(f[0], parts, values, devs)
            let item = try XCTUnwrap(found, "no Swift call for \(f[0])")
            let plain = try dispatchPlain(
                f[0], single: false, parts.prefix(item.counts).map { Double($0) } + values)
            let nominal = try XCTUnwrap(plain)
            let got = item.measured[item.output]
            XCTAssertEqual(got.value.bitPattern, nominal[item.output].bitPattern, "\(f[0]): nominal bits \(f[1])")
            XCTAssertEqual(got, item.propagated.outputs[item.output], "\(f[0]): both forms agree")
            check(got.value, try number(f[3]), 1e-9, "\(f[0]) value")
            var variance = 0.0
            let gradient = try numbers(f[4], ";")
            for (i, g) in gradient.enumerated() {
                let have = item.propagated.gradient[item.output * values.count + i]
                XCTAssertLessThanOrEqual(abs(have - g), 1e-6 * max(1.0, abs(g)), "\(f[0]): gradient \(i)")
                variance += g * g * devs[i] * devs[i]
            }
            if got.note == nil {
                XCTAssertLessThanOrEqual(
                    abs(got.stdDev - variance.squareRoot()), 1e-6 * max(1e-12, variance.squareRoot()),
                    "\(f[0]): stdDev")
            }
            Self.replayed.insert(f[0])
            used += 1
        }
        XCTAssertGreaterThan(used, 50)
        print("Swift uncertain reference rows: \(used)")
    }

    func testZZNamesOfFunctionsWithNoReplayData() throws {
        let all = try lines(of: "capi/include/ricemath_physstats.h").compactMap { line -> String? in
            guard line.hasPrefix("int32_t rm_physstats_"), !line.contains("_f32(") else { return nil }
            let name = line.dropFirst("int32_t rm_physstats_".count).prefix { $0 != "(" }
            return String(name)
        }
        XCTAssertFalse(all.isEmpty)
        for name in all where !Self.replayed.contains(name) && !name.hasPrefix("error_kind") && name != "version" {
            print("Swift replay: no replay data for \(name): the Java tests have no row for it")
        }
    }
}
