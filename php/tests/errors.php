<?php
declare(strict_types=1);

// Errors: the kind and the fields of the C detail, decoding, recovery and argument checks.
require __DIR__ . '/bootstrap.php';

use RiceMath\FluidCompressible\ErrorKind;
use RiceMath\FluidCompressible\FluidCompressible as F;
use RiceMath\FluidCompressible\FluidCompressibleException;
use RiceMath\FluidCompressible\Measured;

try {
    F::isentropicTemperatureRatio(1.0, 2.0);
    check(false, 'invalid gamma accepted');
} catch (FluidCompressibleException $e) {
    check($e->kind === ErrorKind::INVALID_INPUT, 'kind');
    check($e->position === 0 && $e->field === 'gamma', 'argument detail');
    check($e->reason !== '' && str_contains($e->getMessage(), 'INVALID_INPUT'), 'message');
    check(str_contains($e->getMessage(), $e->reason) && str_contains($e->getMessage(), 'gamma'), 'message fields');
}
try {
    F::isentropicMachFromAreaRatio(1.4, 2.0, -1);
    check(false, 'invalid regime accepted');
} catch (FluidCompressibleException $e) {
    check($e->position === 2 && $e->field === 'regime', 'regime detail');
}
check(F::isentropicTemperatureRatio(1.4, 0.0) === 1.0, 'recovery after an error');
check(F::errorKind(257) === ErrorKind::INVALID_INPUT, 'decoder');
check(F::errorKindName(257) !== '' && F::statusName(257) !== '' && F::version() !== '', 'strings');
check(ErrorKind::fromNumber(99) === ErrorKind::UNKNOWN_ERROR, 'unknown kind');

// A vector of a wrong length must not reach the library.
try {
    F::isentropicTemperatureRatioPropagate([1.4], [0.01, 0.05]);
    check(false, 'short vector accepted');
} catch (FluidCompressibleException $e) {
    check($e->field === 'values', 'vector field');
}
try {
    F::isentropicTemperatureRatioPropagate([1.4, 2.0], [0.01, 0.05], [1.0, 0.0]);
    check(false, 'short correlation accepted');
} catch (FluidCompressibleException $e) {
    check($e->field === 'correlation', 'correlation field');
}

// A negative standard deviation is an error of the library.
try {
    F::isentropicTemperatureRatioU(new Measured(1.4, -1.0), new Measured(2.0, 0.1));
    check(false, 'negative standard deviation accepted');
} catch (FluidCompressibleException $e) {
    check($e->kind === ErrorKind::BAD_STD_DEV, 'bad std dev kind');
}

// A result with a standard deviation has the same value as the plain call.
$plain = F::isentropicTemperatureRatio(1.4, 2.0);
$measured = F::isentropicTemperatureRatioU(new Measured(1.4, 0.01), new Measured(2.0, 0.05));
check($measured->value === $plain && $measured->stdDev > 0.0 && $measured->note === 0, 'measured result');
$both = F::isentropicTemperatureRatioPropagate([1.4, 2.0], [0.01, 0.05], [1.0, 0.0, 0.0, 1.0]);
check(abs($both->outputs[0]->stdDev - $measured->stdDev) < 1e-12, 'identity correlation');
check(count($both->gradient) === 2 && $both->covariance === null, 'gradient');
finish('errors');
