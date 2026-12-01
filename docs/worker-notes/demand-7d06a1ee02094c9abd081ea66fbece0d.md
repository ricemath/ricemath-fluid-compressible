I will reproduce the retained normal-shock inverse replay failures and inspect the numerical path.
I will preserve the inverse acceptance criteria and limit source changes to the inverse and the authorized total-pressure forward function.
I will run focused tests, then the declared gate, and record the results here.
Reproduced both replay failures: only the total-pressure inverse fails, for gamma near one; the four closed forms and route P tests pass.
Added an independent isothermal-limit regression; it fails on the retained forward formula. Replaced the near-gamma-one exponent with algebraically combined logarithms, keeping the original path elsewhere.
Focused forward and inverse suites pass (12 tests). The first gate stopped at formatting because direct rustfmt used the default edition; restored the project edition formatting and rerun the gate.
