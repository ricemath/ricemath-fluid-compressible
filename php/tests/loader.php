<?php
declare(strict_types=1);

// The loader tries RICEMATH_FLUID_COMPRESSIBLE_LIB, then php/lib/, then the system search.
require __DIR__ . '/bootstrap.php';

use RiceMath\FluidCompressible\Native;

$places = Native::candidates();
$env = getenv(Native::ENV);
check(count($places) >= 2, 'candidates');
check(str_contains($places[count($places) - 2], '/php/lib/') || str_contains($places[count($places) - 2], '/lib/'), 'php/lib second');
check($places[count($places) - 1] === Native::fileName(), 'system search last');
if (is_string($env) && $env !== '') {
    check($places[0] === $env, 'the variable comes first');
}

/** Run a child program with a changed environment; return its output and exit code. */
function child(string $code, array $env): array
{
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-r', $code];
    $spec = [1 => ['pipe', 'w'], 2 => ['pipe', 'w']];
    $proc = proc_open($cmd, $spec, $pipes, null, $env + ['PATH' => (string) getenv('PATH')]);
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [$out, proc_close($proc)];
}

$load = 'require "' . dirname(__DIR__) . '/src/autoload.php";'
    . 'try { echo RiceMath\\FluidCompressible\\FluidCompressible::version(); }'
    . 'catch (RiceMath\\FluidCompressible\\FluidCompressibleException $e) { echo $e->getMessage(); exit(3); }';

// A wrong path is named in the error, and the next places are tried.
[$text, $code] = child($load, [Native::ENV => '/no/such/place/libx.so', 'LD_LIBRARY_PATH' => '/nonexistent']);
if ($code === 3) {
    check(str_contains($text, '/no/such/place/libx.so'), 'the error names the first place');
    check(str_contains($text, Native::fileName()), 'the error names the system search');
    check(str_contains($text, Native::ENV), 'the error names the variable');
} else {
    check(is_string($env) && $text !== '', 'a library was found in php/lib/ or the system');
}

// The good path loads.
if (is_string($env) && is_file($env)) {
    [$text, $code] = child($load, [Native::ENV => $env]);
    check($code === 0 && $text !== '', 'load with the variable: ' . $text);
}
finish('loader');
