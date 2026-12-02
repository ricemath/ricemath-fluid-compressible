package fluidcompressible

import "errors"

// Error sentinels identify the three failure kinds with errors.Is.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError identifies an argument outside its domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError reports that valid inputs have no finite result.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError reports that a solver reached its iteration limit.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (*NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
