<?php

declare(strict_types=1);

// Loader: the order RICEMATH_PHYS_STATS_LIB, php/lib/, system search; the error names what was tried.

require __DIR__ . '/support.php';

use RiceMath\PhysStats\Native;

/**
 * Run the child program with an environment.
 *
 * @param array<string, string> $env
 * @return array{0: int, 1: string}
 */
function runChild(array $env): array
{
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', __DIR__ . '/loader_child.php'];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env + ['PATH' => (string) getenv('PATH')]);
    check(is_resource($process), 'cannot start the child program');
    $output = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);

    return [proc_close($process), $output];
}

$good = getenv('RICEMATH_PHYS_STATS_LIB');
check(is_string($good) && is_file($good), 'RICEMATH_PHYS_STATS_LIB must name the built library');

// The order of the places.
putenv('RICEMATH_PHYS_STATS_LIB=/nonexistent/place/lib.so');
$places = Native::candidates();
check($places[0] === '/nonexistent/place/lib.so', 'first place is the environment variable');
check(str_ends_with(str_replace('\\', '/', $places[1]), '/php/lib/' . Native::libraryName()), 'second place is php/lib/');
check($places[2] === Native::libraryName(), 'third place is the system search');
check(count($places) === 3, 'three places');
putenv('RICEMATH_PHYS_STATS_LIB=' . $good);

// A good path loads.
[$code, $output] = runChild(['RICEMATH_PHYS_STATS_LIB' => $good]);
check($code === 0 && trim($output) !== '', "the library did not load from the variable: $output");

// A bad path fails, and the message names each place that was tried.
[$code, $output] = runChild(['RICEMATH_PHYS_STATS_LIB' => '/nonexistent/place/lib.so', 'LD_LIBRARY_PATH' => '']);
check($code === 3, "a missing library must fail: $output");
$first = strpos($output, '/nonexistent/place/lib.so');
$second = strpos($output, 'php/lib');
$third = strrpos($output, Native::libraryName());
check($first !== false && $second !== false && $third !== false, "the message must name each place: $output");
check($first < $second && $second < $third, 'the message names the places in the order of the search');
check(str_contains($output, 'RICEMATH_PHYS_STATS_LIB'), 'the message names the variable');
echo "PHP loader passed\n";
