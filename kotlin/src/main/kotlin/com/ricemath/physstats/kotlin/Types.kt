// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run `python3 tools/gen_kotlin.py` after a change of the Java package.
package com.ricemath.physstats.kotlin

import com.ricemath.physstats.PhysStats as JavaPhysStats
import com.ricemath.physstats.RatioLimits as JavaRatioLimits

/** A value with its standard deviation. */
typealias Measured = com.ricemath.physstats.Measured

/** A result with `value`, `stdDev`, `gradient` and `warnings`. */
typealias UncertainResult = com.ricemath.physstats.UncertainResult

/** One named output that is available or has a reason. */
typealias UncertainOutput = com.ricemath.physstats.UncertainOutput

/** A note with `kind` and `input`. */
typealias Warning = com.ricemath.physstats.UncertainResult.Warning

/** The error of a call, with `kind` and `detail`. */
typealias PhysStatsException = com.ricemath.physstats.PhysStatsException

/** The category of an error. */
typealias ErrorKind = com.ricemath.physstats.PhysStatsException.Kind

/** A ratio interval with `low`, `high` and `kind`. */
typealias Limits = JavaRatioLimits.Limits

/** Result record `PValueZ` with the field names of the Java record. */
typealias PValueZ = JavaPhysStats.PValueZ

/** Result record `PValueZF32` with the field names of the Java record. */
typealias PValueZF32 = JavaPhysStats.PValueZF32

/** Result record `Interval` with the field names of the Java record. */
typealias Interval = JavaPhysStats.Interval

/** Result record `IntervalF32` with the field names of the Java record. */
typealias IntervalF32 = JavaPhysStats.IntervalF32

/** Result record `CountInterval` with the field names of the Java record. */
typealias CountInterval = JavaPhysStats.CountInterval

/** Result record `ClsValues` with the field names of the Java record. */
typealias ClsValues = JavaPhysStats.ClsValues

/** Result record `ClsValuesF32` with the field names of the Java record. */
typealias ClsValuesF32 = JavaPhysStats.ClsValuesF32

/** Result record `ExpectedLimits` with the field names of the Java record. */
typealias ExpectedLimits = JavaPhysStats.ExpectedLimits

/** Result record `ExpectedLimitsF32` with the field names of the Java record. */
typealias ExpectedLimitsF32 = JavaPhysStats.ExpectedLimitsF32

/**
 * Make a [Measured] value.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; zero means an exact value
 * @return the measured value
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
