<?php
declare(strict_types=1);

// Each function of the C headers has a call in the wrapper, or a line in not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

$names = headerFunctions();
check(count($names) > 0, 'the headers have no function: nothing was read');

$skipped = [];
$tsv = file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [];
foreach ($tsv as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $cells = explode("\t", $line);
    check(count($cells) === 2 && $cells[1] !== '', "bad line in not-in-this-package.tsv: $line");
    $skipped[$cells[0]] = true;
}

$source = (string) file_get_contents(dirname(__DIR__) . '/src/FluidCompressible.php');
$class = 'RiceMath\\FluidCompressible\\FluidCompressible';
$covered = 0;
foreach ($names as $name) {
    if (isset($skipped[$name])) {
        continue;
    }
    $method = methodOf($name);
    $has = method_exists($class, $method) && str_contains($source, "->$name(");
    check($has, "no wrapper call for the C function $name (method $method)");
    $covered += $has ? 1 : 0;
}
foreach (array_keys($skipped) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: $name");
}
echo 'coverage: ', $covered, ' wrapped, ', count($skipped), " listed as not in this package\n";
finish('coverage');
