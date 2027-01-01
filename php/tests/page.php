<?php

declare(strict_types=1);

// Page: the page has no preparation marker, one table line for each function of the C headers,
// and an example whose output is the output that the page shows.

require __DIR__ . '/support.php';

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');
foreach (['## Install', '## Complete example', '## Errors', '## Functions', '## Release notes'] as $heading) {
    check(str_contains($page, "\n$heading\n"), "the page has no section $heading");
}

// One table line for each function. The names come from the headers.
$names = [];
foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $file) {
    $header = (string) file_get_contents($file);
    preg_match_all('/^[\w ]+?[ *]rm_(?:physstats|phys_stats)_(\w+)\(/m', $header, $found);
    foreach ($found[1] as $name) {
        // The forms of this language come with its own task; retain unrelated names.
        $plain = preg_replace('/_(ratio|i64)$/', '', $name);
        if ($plain !== $name && str_contains($header, 'rm_physstats_' . $plain . '(')) {
            continue;
        }
        $base = preg_replace('/(_propagate|_u|_f32)+$/', '', $name);
        $names[camel((string) $base)] = true;
    }
}
check($names !== [], 'no function name in the headers');
foreach (array_keys($names) as $name) {
    check(preg_match('/^\| `' . $name . '` \|/m', $page) === 1, "no table line for $name");
}

// The example source and output on the page are the source and output of the example.
$source = trim((string) file_get_contents(repoRoot() . '/php/examples/example.php'));
check(str_contains($page, $source), 'the example source on the page differs from php/examples/example.php');
check(preg_match('/```output\n(.*?)\n```/s', $page, $match) === 1, 'the page shows no example output');
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg(repoRoot() . '/php/examples/example.php');
$actual = shell_exec($command);
check(is_string($actual) && $actual === $match[1] . "\n", 'the example output differs from the page');
echo "PHP page passed\n";
