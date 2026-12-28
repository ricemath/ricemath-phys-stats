import RiceMathPhysStats
import XCTest

final class ErrorTests: XCTestCase {
    func testKindsOfCodes() {
        let kinds: [PhysStatsErrorKind] = [
            .ok, .invalidInput, .noValue, .nullPointer, .panic, .unknownError,
        ]
        for (i, kind) in kinds.enumerated() {
            XCTAssertEqual(PhysStats.errorKind(Int32(768 + i)), kind)
        }
        XCTAssertEqual(PhysStats.errorKind(255), .unknownError)
        XCTAssertEqual(PhysStats.errorKindName(255), "unknown")
        XCTAssertEqual(PhysStats.errorKindName(257), "invalid_input")
        XCTAssertFalse(PhysStats.version().isEmpty)
    }

    func testErrorDetail() throws {
        let error = try XCTUnwrap(thrown("nan input") { try PhysStats.asimovDiscoveryZ(s: 1.0, b: Double.nan) })
        XCTAssertEqual(error.kind, .invalidInput)
        XCTAssertEqual(error.detail.code, 513)
        XCTAssertEqual(error.detail.field, "b")
        XCTAssertFalse(error.detail.reason.isEmpty)
        XCTAssertEqual(error.detail.set, 0)
        XCTAssertEqual(error.detail.expectedValue, 0.0)
        XCTAssertTrue(error.description.contains("invalidInput"))
        XCTAssertEqual(try PhysStats.normalSf(z: 0.0), 0.5, "a call works after an error")
    }

    func testFloatOverflowHasNoValue() throws {
        let error = try XCTUnwrap(thrown("overflow") {
            try PhysStats.asimovDiscoveryZ(s: Float.greatestFiniteMagnitude, b: Float.leastNormalMagnitude)
        })
        XCTAssertEqual(error.kind, .noValue)
    }

    func testLengthMismatchAndWrongCounts() throws {
        let mismatch = try XCTUnwrap(thrown("length") {
            try PhysStats.cstat(counts: [1, 2], model: [1.0])
        })
        XCTAssertEqual(mismatch.kind, .invalidInput)
        XCTAssertEqual(mismatch.detail.field, "model")
        let negative = try XCTUnwrap(thrown("negative model") {
            try PhysStats.cash(counts: [1, 2], model: [1.0, -1.0])
        })
        XCTAssertEqual(negative.kind, .invalidInput)
        let above = try XCTUnwrap(thrown("k above n") {
            try PhysStats.fractionIntervalExact(k: 11, n: 10, cl: 0.9)
        })
        XCTAssertEqual(above.kind, .invalidInput)
    }

    func testMeasuredErrors() throws {
        let bad = try XCTUnwrap(thrown("bad std dev") {
            try PhysStats.normalSf(z: Measured(value: 0.5, stdDev: -1.0))
        })
        XCTAssertEqual(bad.kind, .badStdDev)
        let wrong = try XCTUnwrap(thrown("wrong array") {
            try PhysStats.normalSfPropagate(values: [0.5, 1.0], stdDevs: [0.1])
        })
        XCTAssertEqual(wrong.kind, .invalidInput)
        let correlation = try XCTUnwrap(thrown("bad correlation") {
            try PhysStats.asimovDiscoveryZPropagate(
                values: [10.0, 100.0], stdDevs: [1.0, 1.0], correlation: [1.0, 2.0, 2.0, 1.0])
        })
        XCTAssertEqual(correlation.kind, .badCorrelation)
    }

    func testNoteAndGradient() throws {
        let edge = try PhysStats.pValueFromQ(q: 1.0)
        XCTAssertEqual(edge.p, try PhysStats.pValueFromQ(q: 1.0).p)
        let near = try PhysStats.normalSf(z: Measured(value: Double.infinity, stdDev: 1.0))
        XCTAssertTrue(near.value >= 0)
        let both = try PhysStats.normalSfPropagate(values: [0.5], stdDevs: [0.1])
        XCTAssertEqual(both.outputs.count, 1)
        XCTAssertEqual(both.gradient.count, 1)
        XCTAssertNil(PhysStats.noteText(0))
        XCTAssertNotNil(PhysStats.noteText(1 + 256))
    }

    func testRatioWithAbsentUpperLimit() throws {
        let ok = try PhysStats.countRatioInterval(
            a: 5, b: 2, exposureA: 1, exposureB: 1, cl: 0.9, method: 0, priorA: 0.5, priorB: 0.5)
        XCTAssertNotNil(ok.upper)
        let error = try XCTUnwrap(thrown("cl 1.5") {
            try PhysStats.countRatioInterval(
                a: 5, b: 2, exposureA: 1, exposureB: 1, cl: 1.5, method: 0, priorA: 0.5, priorB: 0.5)
        })
        XCTAssertEqual(error.kind, .invalidInput)
    }
}
