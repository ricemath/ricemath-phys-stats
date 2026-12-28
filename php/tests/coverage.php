<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the generated wrapper, or a line in
// php/not-in-this-package.tsv (function, tab, reason). The names come from the headers
// when the test runs. The test fails when it finds no name.

require __DIR__ . '/support.php';

/**
 * Return the function names that the headers declare.
 *
 * @return list<string>
 */
function headerNames(): array
{
    $names = [];
    foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $file) {
        preg_match_all('/^[\w ]+?[ *](rm_\w+)\(/m', (string) file_get_contents($file), $found);
        array_push($names, ...$found[1]);
    }

    return array_values(array_unique($names));
}

/**
 * Return the names that have neither a call in the source nor a line in the table.
 *
 * @param list<string> $names
 * @param array<string, string> $excluded
 * @return list<string>
 */
function uncovered(array $names, string $source, array $excluded): array
{
    return array_values(array_filter(
        $names,
        static fn (string $name): bool => !str_contains($source, "->$name(") && !isset($excluded[$name])
    ));
}

$names = headerNames();
check($names !== [], 'the C headers hold no function name');
$source = (string) file_get_contents(dirname(__DIR__) . '/src/Stats.php');
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "not-in-this-package.tsv: a line needs a reason: $line");
    check(in_array($parts[0], $names, true), "not-in-this-package.tsv names an unknown function: $parts[0]");
    $excluded[$parts[0]] = $parts[1];
}

// The check must catch a function that has no call and no line.
$probe = uncovered([...$names, 'rm_physstats_probe_without_wrapper'], $source, $excluded);
check($probe === ['rm_physstats_probe_without_wrapper'], 'the coverage check does not name a missing function');

$missing = uncovered($names, $source, $excluded);
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
printf("PHP coverage passed: %d functions, %d with a reason in not-in-this-package.tsv\n", count($names), count($excluded));
