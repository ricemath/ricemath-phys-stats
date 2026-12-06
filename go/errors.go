package physstats

import "errors"

// ErrInvalidInput identifies inputs outside a function's domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no value is available.
var ErrNoValue = errors.New("no value")

// InvalidInputError names the first invalid argument and explains why it failed.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError explains why valid inputs have no value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
