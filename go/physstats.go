package physstats

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float accepts floating-point types with 32-bit or 64-bit representations.
type Float interface{ ~float32 | ~float64 }
