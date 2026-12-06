// Package physstats provides statistics of counting experiments in physics.
// It ports this repository's Rust crate ricemath-phys-stats for float32 and float64.
// Quantities are dimensionless; means are expected counts. P-values and
// significances are one-sided, p = 1 - Phi(Z); confidence levels lie in (0, 1).
package physstats

// Version is the version of the corresponding Rust crate.
const Version = "0.1.0"

// Float accepts floating-point types with 32-bit or 64-bit representations.
type Float interface{ ~float32 | ~float64 }
