// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Run `python3 tools/gen_swift.py` after a change of the C headers.

/// Result `ClsValues` of a call with several outputs.
public struct ClsValues: Sendable, Equatable {
    public let clsb: Double
    public let clb: Double
    public let cls: Double

    public init(clsb: Double, clb: Double, cls: Double) {
        self.clsb = clsb
        self.clb = clb
        self.cls = cls
    }
}

/// Result `ClsValuesF32` of a call with several outputs.
public struct ClsValuesF32: Sendable, Equatable {
    public let clsb: Float
    public let clb: Float
    public let cls: Float

    public init(clsb: Float, clb: Float, cls: Float) {
        self.clsb = clsb
        self.clb = clb
        self.cls = cls
    }
}

/// Result `CountInterval` of a call with several outputs.
public struct CountInterval: Sendable, Equatable {
    public let lower: UInt32
    public let upper: UInt32

    public init(lower: UInt32, upper: UInt32) {
        self.lower = lower
        self.upper = upper
    }
}

/// Result `CountIntervalF32` of a call with several outputs.
public struct CountIntervalF32: Sendable, Equatable {
    public let lower: UInt32
    public let upper: UInt32

    public init(lower: UInt32, upper: UInt32) {
        self.lower = lower
        self.upper = upper
    }
}

/// Result `ExpectedLimits` of a call with several outputs.
public struct ExpectedLimits: Sendable, Equatable {
    public let minusTwoSigma: Double
    public let minusOneSigma: Double
    public let median: Double
    public let plusOneSigma: Double
    public let plusTwoSigma: Double

    public init(minusTwoSigma: Double, minusOneSigma: Double, median: Double, plusOneSigma: Double, plusTwoSigma: Double) {
        self.minusTwoSigma = minusTwoSigma
        self.minusOneSigma = minusOneSigma
        self.median = median
        self.plusOneSigma = plusOneSigma
        self.plusTwoSigma = plusTwoSigma
    }
}

/// Result `ExpectedLimitsF32` of a call with several outputs.
public struct ExpectedLimitsF32: Sendable, Equatable {
    public let minusTwoSigma: Float
    public let minusOneSigma: Float
    public let median: Float
    public let plusOneSigma: Float
    public let plusTwoSigma: Float

    public init(minusTwoSigma: Float, minusOneSigma: Float, median: Float, plusOneSigma: Float, plusTwoSigma: Float) {
        self.minusTwoSigma = minusTwoSigma
        self.minusOneSigma = minusOneSigma
        self.median = median
        self.plusOneSigma = plusOneSigma
        self.plusTwoSigma = plusTwoSigma
    }
}

/// Result `Interval` of a call with several outputs.
public struct Interval: Sendable, Equatable {
    public let lower: Double
    public let upper: Double

    public init(lower: Double, upper: Double) {
        self.lower = lower
        self.upper = upper
    }
}

/// Result `IntervalF32` of a call with several outputs.
public struct IntervalF32: Sendable, Equatable {
    public let lower: Float
    public let upper: Float

    public init(lower: Float, upper: Float) {
        self.lower = lower
        self.upper = upper
    }
}

/// Result `PValueZ` of a call with several outputs.
public struct PValueZ: Sendable, Equatable {
    public let p: Double
    public let z: Double

    public init(p: Double, z: Double) {
        self.p = p
        self.z = z
    }
}

/// Result `PValueZF32` of a call with several outputs.
public struct PValueZF32: Sendable, Equatable {
    public let p: Float
    public let z: Float

    public init(p: Float, z: Float) {
        self.p = p
        self.z = z
    }
}

/// Result `RatioInterval` of a call with several outputs.
public struct RatioInterval: Sendable, Equatable {
    public let lower: Double
    public let upper: Double?

    public init(lower: Double, upper: Double?) {
        self.lower = lower
        self.upper = upper
    }
}

/// Result `RatioIntervalF32` of a call with several outputs.
public struct RatioIntervalF32: Sendable, Equatable {
    public let lower: Float
    public let upper: Float?

    public init(lower: Float, upper: Float?) {
        self.lower = lower
        self.upper = upper
    }
}
