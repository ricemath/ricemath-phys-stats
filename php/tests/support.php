<?php

declare(strict_types=1);

// Helpers that the test programs share. A failed check ends the program with exit code 1.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP message at $file:$line: $message\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** Return the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** End the program with a failure message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Fail when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

/** Return true when got is within rel * max(floor, |want|) of want. */
function near(float $got, float $want, float $rel, float $floor = 1.0): bool
{
    if (is_nan($want)) {
        return is_nan($got);
    }

    return abs($got - $want) <= $rel * max($floor, abs($want));
}

/**
 * Read the rows of a tab separated data file; skip blank lines and lines that start with #.
 *
 * @return list<list<string>>
 */
function tsvRows(string $relative): array
{
    $lines = file(repoRoot() . '/' . $relative, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fail("cannot read $relative");
    }
    $rows = [];
    foreach ($lines as $line) {
        if ($line !== '' && $line[0] !== '#') {
            $rows[] = explode("\t", $line);
        }
    }

    return $rows;
}

/**
 * Split a list of numbers.
 *
 * @return list<float>
 */
function numbers(string $text, string $separator): array
{
    return array_map(
        static fn (string $item): float => $item === 'nan' ? NAN : (float) $item,
        explode($separator, $text)
    );
}

/** Return the exception that a call throws, or fail when it does not throw. */
function thrown(callable $call, string $what): RiceMath\PhysStats\PhysStatsException
{
    try {
        $call();
    } catch (RiceMath\PhysStats\PhysStatsException $error) {
        return $error;
    }
    fail("$what must throw");
}

/** Convert a snake_case name to lowerCamelCase. */
function camel(string $snake): string
{
    return lcfirst(str_replace('_', '', ucwords($snake, '_')));
}
