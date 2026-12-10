// Package physstats calculates statistics of counting experiments in physics.
//
// It is a port of the Rust crate ricemath-phys-stats of the same repository,
// for float32 and float64. The package is pure Go and uses the standard
// library only. It needs no cgo, no Rust library and no other module.
//
// The package holds these groups of functions:
//   - Normal tails and Z values: [NormalSf], [NormalCdf], [ZFromP].
//   - Poisson probabilities and limits: [PoissonPmf], [PoissonCdf], [PoissonSf], [UpperLimit], [LowerLimit], [CentralInterval].
//   - Asimov and likelihood-ratio significances: [AsimovDiscoveryZ], [AsimovExclusionZ], [LrDiscoveryZ], [DiscoveryCount].
//   - CLs values and limits: [ClsValues], [ClsUpperLimit], [ClsExpectedLimits].
//   - Feldman-Cousins intervals: [FcAcceptance], [FcInterval].
//   - On/off statistics: [LiMaZ], [OnoffProfileB], [OnoffQ].
//   - Look-elsewhere corrections: [GrossVitellsPGlobal], [TrialsFactor], [SidakPGlobal].
//
// Quantities are dimensionless event numbers or ratios. Means are expected
// counts. P-values and significances are one-sided, with p = 1 - Phi(Z).
// Confidence levels lie in (0, 1).
//
// # Types
//
// [Float] is the constraint ~float32 | ~float64. Choose the precision with the
// argument type, for example NormalSf(float32(3)) or NormalSf[float64](3).
// Counts use uint32. Fixed-size results are arrays, for example [3]T.
//
// # Errors
//
// Each function returns (value, error). Check the error before you use the
// value. There are two error kinds. [InvalidInputError] names the first
// invalid argument and the reason. [NoValueError] says that valid input gives
// no usable result. Use errors.Is with [ErrInvalidInput] or [ErrNoValue] to
// find the kind. Use errors.As to read the fields.
//
// # Examples
//
// See the examples in this documentation, for example [ExampleAsimovDiscoveryZ]
// and the error example. The full list of functions is in docs/go.md of the
// repository.
package physstats
