import CRiceMathPhysStats

/// The category of an error of a call.
public enum PhysStatsErrorKind: Int, Sendable, CaseIterable {
    case ok = 0
    case invalidInput
    case noValue
    case nullPointer
    case panic
    case unknownError
    case badStdDev
    case badCorrelation
    case unavailable
}

/// The details that the C library gives for an error.
public struct PhysStatsErrorDetail: Sendable, Equatable {
    public let code: Int32
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double
    public let field: String
    public let reason: String
}

/// The error of a call: its kind and its details.
public struct PhysStatsError: Error, Sendable, Equatable, CustomStringConvertible {
    public let kind: PhysStatsErrorKind
    public let detail: PhysStatsErrorDetail

    public var description: String {
        "\(kind): field \(detail.field): \(detail.reason)"
    }

    static func lengthMismatch(_ field: String) -> PhysStatsError {
        let detail = PhysStatsErrorDetail(
            code: 1, set: 0, expected: 0, found: 0, index: 0, expectedValue: 0,
            foundValue: 0, field: field, reason: "the array has the wrong length")
        return PhysStatsError(kind: .invalidInput, detail: detail)
    }
}

/// A value with its standard deviation. A standard deviation of zero means an exact value.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A `Float` value with its standard deviation.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A result with its standard deviation and an optional note.
public struct UncertainResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: String?
}

/// A `Float` result with its standard deviation and an optional note.
public struct UncertainResultF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: String?
}

/// The results of a call with arrays of values, with the gradient (row by row: outputs by inputs).
public struct PropagationResult: Sendable, Equatable {
    public let outputs: [UncertainResult]
    public let gradient: [Double]
}

/// The `Float` form of `PropagationResult`.
public struct PropagationResultF32: Sendable, Equatable {
    public let outputs: [UncertainResultF32]
    public let gradient: [Float]
}

/// The functions of the library.
public enum PhysStats {
    /// Return the kind of an error code.
    public static func errorKind(_ code: Int32) -> PhysStatsErrorKind {
        PhysStatsErrorKind(rawValue: Int(rm_physstats_error_kind(code))) ?? .unknownError
    }

    /// Return the name of the kind of an error code.
    public static func errorKindName(_ code: Int32) -> String {
        guard let text = rm_physstats_error_kind_name(code) else { return "unknown" }
        return String(cString: text)
    }

    /// Return the version text of the C library.
    public static func version() -> String {
        guard let text = rm_physstats_version() else { return "" }
        return String(cString: text)
    }

    /// Return the text of a note code, or nil when there is no note.
    public static func noteText(_ note: Int32) -> String? {
        if note == 0 { return nil }
        guard let text = rm_phys_stats_note_text(note) else { return nil }
        return String(cString: text)
    }

    static func check(_ code: Int32, _ detail: RmPhysstatsErrorDetail) throws {
        if code == 0 { return }
        throw PhysStatsError(kind: errorKind(code), detail: convert(code, detail))
    }

    private static func convert(_ code: Int32, _ d: RmPhysstatsErrorDetail) -> PhysStatsErrorDetail {
        PhysStatsErrorDetail(
            code: d.code != 0 ? d.code : code, set: d.set, expected: d.expected,
            found: d.found, index: d.index, expectedValue: d.expected_value,
            foundValue: d.found_value, field: text(d.field), reason: text(d.reason))
    }

    private static func text<T>(_ field: T) -> String {
        withUnsafeBytes(of: field) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
    }
}

func withOptionalPointer<T, R>(_ array: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {
    guard let array else { return body(nil) }
    return array.withUnsafeBufferPointer { body($0.baseAddress) }
}
