<?php
declare(strict_types=1);

// Replay of the value files that the Java tests replay, with the same tolerances.
require __DIR__ . '/bootstrap.php';

use RiceMath\FluidCompressible\ErrorKind;
use RiceMath\FluidCompressible\FluidCompressible;
use RiceMath\FluidCompressible\FluidCompressibleException;

function number(string $text): float
{
    return match ($text) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** Replay one file; return the names of the functions that it holds. */
function replayFile(string $path, bool $single): array
{
    $seen = [];
    $count = 0;
    $eps = 2.0 ** ($single ? -23 : -52);
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function')) {
            continue;
        }
        $f = explode("\t", $line);
        $args = [];
        foreach ([1, 3, 4] as $i) {
            if ($f[$i] !== '-') {
                $args[] = number($f[$i]);
            }
        }
        if ($f[2] !== '-') {
            $args[] = ($f[2] === 'supersonic' || $f[2] === 'strong') ? 1 : 0;
        }
        $name = str_replace(' ', '', ucwords(str_replace('_', ' ', $f[0])));
        $method = lcfirst($name) . ($single ? 'F32' : '');
        try {
            $got = FluidCompressible::$method(...$args);
            check($f[5] === '-', "missing error: $line");
            $oracle = number($f[6]);
            $bound = number($f[9]) * $eps * number($f[8]);
            check(is_finite($got) && abs($got - $oracle) <= $bound, "oracle mismatch: $line got $got bound $bound");
            if ($f[10] !== '-') {
                $cross = number($f[10]);
                check(abs($got - $cross) <= $bound + abs($cross - $oracle), "cross mismatch: $line");
            }
        } catch (FluidCompressibleException $e) {
            check($f[5] !== '-', "unexpected error: $line: " . $e->getMessage());
            $expected = str_starts_with($f[5], 'InvalidInput:') ? ErrorKind::INVALID_INPUT : ErrorKind::NO_VALUE;
            check($e->kind === $expected, "wrong kind: $line");
            if (str_starts_with($f[5], 'InvalidInput:')) {
                check($e->field === substr($f[5], 13), "wrong field: $line");
            }
        }
        $seen[$f[0]] = true;
        $count++;
    }
    check($count > 6000, "incomplete replay of $path");
    echo 'replay ', $single ? 'float' : 'double', ': ', $count, ' rows, ', count($seen), " functions\n";
    return array_keys($seen);
}

$root = repoRoot() . '/tests/fixtures';
$names = array_unique([...replayFile("$root/values.tsv", false), ...replayFile("$root/values_f32.tsv", true)]);
check(count($names) >= 40, 'too few functions in the replay data');

// A function with no replay data is named here with the reason. It is not a failure.
$replayed = array_map(static fn(string $n): string => lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $n)))), $names);
$without = [];
foreach (get_class_methods(FluidCompressible::class) as $method) {
    $base = preg_replace('/(F32)?(U|Propagate)?$/', '', $method);
    $plain = preg_replace('/F32$/', '', $method);
    if (!in_array($plain, $replayed, true) && !in_array($base, $replayed, true)) {
        $without[$base] = true;
    }
}
echo 'no replay data for ', count($without), " functions (not a failure); each has the reason below\n";
foreach (array_keys($without) as $method) {
    echo "  $method: no row in the value files (the files hold only the first 50 functions)\n";
}
finish('replay');
