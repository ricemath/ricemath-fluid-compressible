<?php
declare(strict_types=1);

// The page: layout, no preparation line, the example runs and its output matches the page.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(str_contains($page, '<!-- user-page -->') && str_contains($page, '## Release notes'), 'page layout');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the preparation line is still there');
check(str_contains($page, '## Install') && str_contains($page, '## Read an error'), 'sections');
check(str_contains($page, '## Numbers with a standard deviation'), 'standard deviation section');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    check(!str_contains($page, "on $word"), "the page says that a package is on $word");
}
check(str_contains($page, 'ffi.enable') && str_contains($page, 'preload'), 'ffi.enable and preload');

// Every wrapper method has a row in the table.
$class = 'RiceMath\\FluidCompressible\\FluidCompressible';
foreach (get_class_methods($class) as $method) {
    check(str_contains($page, "`$method`"), "method $method is not on the page");
}

check(preg_match('/```php\n(.*?)```/s', $page, $code) === 1, 'no php example');
check(preg_match('/Output:\n\n```text\n(.*?)```/s', $page, $want) === 1, 'no output block');
$dir = repoRoot() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = "$dir/example.php";
file_put_contents($file, $code[1]);
$cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file];
$proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, repoRoot());
$out = stream_get_contents($pipes[1]);
$err = stream_get_contents($pipes[2]);
$status = proc_close($proc);
check($status === 0 && $err === '', "the example failed: $err");
check(str_replace("\r\n", "\n", $out) === $want[1], "the example output differs: $out");
finish('page');
