# Methods of src/uncertain.rs

## Measured::new

What it does: builds a value with a standard deviation.

Steps: the standard deviation must be finite and at least 0, otherwise the error `BadStdDev`. The value is
not checked here; each function checks its own inputs.

Definition: a pair `(value, std_dev)`; no formula.

## Measured::exact

What it does: builds a value with `std_dev = 0`. No check; no error.

Definition: as `Measured::new` with the standard deviation 0.

## Measured accessors

`Measured::value` and `Measured::std_dev` return the stored fields, unchanged.

Definition: reading a stored field; no formula.
