<?php
declare(strict_types=1);

// Shared set-up of the plain test programs: strict errors, the autoloader and a check helper.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

$failures = 0;

/** Record a failure and print it; the program ends with exit code 1 when one exists. */
function check(bool $condition, string $message): void
{
    global $failures;
    if (!$condition) {
        $failures++;
        fwrite(STDERR, "FAIL: $message\n");
    }
}

/** End the program: exit code 1 after a failure. */
function finish(string $name): never
{
    global $failures;
    if ($failures > 0) {
        fwrite(STDERR, "$name: $failures failure(s)\n");
        exit(1);
    }
    echo "$name: ok\n";
    exit(0);
}

/** Return the root folder of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Return the method name of a C symbol (same rule as the generator). */
function methodOf(string $symbol): string
{
    $base = preg_replace('/^(rm_comp_|rm_fluid_compressible_)/', '', $symbol);
    $parts = explode('_', (string) $base);
    $first = array_shift($parts);
    return $first . implode('', array_map('ucfirst', $parts));
}

/**
 * Return every function name that the C headers declare.
 *
 * @return list<string>
 */
function headerFunctions(): array
{
    $names = [];
    foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $file) {
        $text = (string) file_get_contents($file);
        $text = preg_replace('~/\*.*?\*/~s', '', $text);
        $text = preg_replace('~^.*(\\\\|##).*$~m', '', (string) $text);
        preg_match_all('/(?:const char \*|int32_t )\s*(rm_\w+)\(/', (string) $text, $found);
        foreach ($found[1] as $name) {
            $names[$name] = true;
        }
    }
    return array_keys($names);
}
