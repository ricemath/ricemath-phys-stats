<?php

declare(strict_types=1);

// Replay the data of the Java tests: the uncertainty references, the on/off binomial and
// Gaussian Feldman-Cousins rows, the count ratio rows and the fraction and Cash rows.
// The tolerances are the tolerances of the Java tests.

require __DIR__ . '/support.php';

use RiceMath\PhysStats\Measured;
use RiceMath\PhysStats\MeasuredResult;
use RiceMath\PhysStats\PhysStatsException;
use RiceMath\PhysStats\Stats;

$rows = 0;
$used = [];

/** Record that a method of Stats was called with replay data. */
function mark(string ...$names): void
{
    global $used;
    foreach ($names as $name) {
        $used[$name] = true;
    }
}

/** Return the numbers of a plain result: a number, or a list of numbers. */
function components(mixed $plain): array
{
    return is_array($plain) ? array_values($plain) : [$plain];
}

/** Replay the uncertainty references in double and in float. */
function replayUncertain(int &$rows): void
{
    $covered = [];
    foreach (tsvRows('tests/data/uncertain_reference.tsv') as $row) {
        $name = $row[0];
        $isFloat = str_ends_with($name, '_f32');
        $base = $isFloat ? substr($name, 0, -4) : $name;
        $method = camel($base) . ($isFloat ? 'F32' : '');
        $reflection = new ReflectionMethod(Stats::class, $method . 'U');
        mark($method, $method . 'U', $method . 'Propagate');
        $parts = explode(':', $row[1]);
        $values = numbers($row[2], ';');
        $reals = count($values);
        $counts = $reflection->getNumberOfParameters() - $reals;
        $ints = array_map('intval', array_slice($parts, 0, $counts));
        $output = count($parts) > $counts ? (int) $parts[$counts] : 0;
        $devs = array_map(static fn (float $v): float => $v === 0.0 ? 0.0 : 0.01 * abs($v), $values);
        $expected = (float) $row[3];
        $grad = numbers($row[4], ';');
        $plain = components(Stats::{$method}(...$ints, ...$values))[$output];
        $measured = array_map(static fn (float $v, float $d): Measured => new Measured($v, $d), $values, $devs);
        $viaMeasured = Stats::{$method . 'U'}(...$ints, ...$measured);
        $viaArrays = Stats::{$method . 'Propagate'}(...$ints, ...[$values, $devs, null]);
        $list = is_array($viaMeasured) ? $viaMeasured : [$viaMeasured];
        $arrayList = is_array($viaArrays->result) ? $viaArrays->result : [$viaArrays->result];
        check(count($list) === count($arrayList), "$name: output count");
        $got = $list[$output];
        check($got instanceof MeasuredResult, "$name: result type");
        check($got == $arrayList[$output], "$name: both forms agree");
        if ($isFloat) {
            check(near((float) $plain, $expected, 1e-3), "$name: float value $plain vs $expected");
            check(near($got->value, $expected, 1e-3), "$name: float measured value");
        } else {
            check($plain === $got->value, "$name: nominal bits " . $row[1]);
            check(near($got->value, $expected, 1e-9), "$name: value");
        }
        $gradRel = $isFloat ? 1e-2 : 1e-6;
        $variance = 0.0;
        foreach ($grad as $index => $want) {
            $have = $viaArrays->gradient[$output * $reals + $index];
            check(near($have, $want, $gradRel), "$name: gradient $index $have vs $want");
            $variance += $want * $want * $devs[$index] * $devs[$index];
        }
        if ($got->note === 0 && !$isFloat) {
            check(near($got->stdDev, sqrt($variance), 1e-6, 1e-12 / max(sqrt($variance), 1e-300)),
                "$name: stdDev {$got->stdDev} vs " . sqrt($variance));
        }
        $covered[$name] = true;
        ++$rows;
    }
    check($rows > 50, "reference rows replayed: $rows");
    echo 'uncertainty references: ' . count($covered) . " functions\n";
}

/** Replay the on/off binomial and Gaussian Feldman-Cousins rows. */
function replayZBi(int &$rows): void
{
    foreach (tsvRows('tests/data/z_bi_fc_gauss.tsv') as $row) {
        if ($row[0] === 'fccov') {
            continue;
        }
        $a = numbers($row[1], '|');
        $v = numbers($row[2], ' ');
        mark('onoffPBi', 'onoffZBi', 'fcGaussAcceptance', 'fcGaussAcceptanceF32', 'fcGaussInterval', 'fcGaussIntervalF32', 'fcGaussIntervalSigma');
        if ($row[0] === 'zbi') {
            $p = Stats::onoffPBi((int) $a[0], (int) $a[1], $a[2]);
            check(abs($p - $v[0]) <= 1e-11 * abs($v[0]), "onoff_p_bi $row[1]");
            if ((int) $a[0] === 0) {
                $error = thrown(static fn () => Stats::onoffZBi(0, (int) $a[1], $a[2]), 'onoff_z_bi n_on 0');
                check($error->kind->name === 'NoValue', 'onoff_z_bi n_on 0 kind');
            } else {
                $z = Stats::onoffZBi((int) $a[0], (int) $a[1], $a[2]);
                check(near($z, $v[1], 1e-11), "onoff_z_bi $row[1]");
            }
        } elseif ($row[0] === 'fcacc') {
            $r = Stats::fcGaussAcceptance($a[0], $a[1]);
            check(near($r[0], $v[0], 1e-10) && near($r[1], $v[1], 1e-10), "fc_gauss_acceptance $row[1]");
            check(is_finite(Stats::fcGaussAcceptanceF32($a[0], $a[1])[1]), 'f32 acceptance');
        } elseif ($row[0] === 'fcint') {
            $r = Stats::fcGaussInterval($a[0], $a[1]);
            check(near($r[0], $v[0], 1e-10) && near($r[1], $v[1], 1e-10), "fc_gauss_interval $row[1]");
            $s = Stats::fcGaussIntervalSigma(2 * $a[0], 2.0, $a[1]);
            check(near($s[1], 2 * $r[1], 1e-10), "fc_gauss_interval_sigma $row[1]");
            check(is_finite(Stats::fcGaussIntervalF32($a[0], $a[1])[1]), 'f32 interval');
        } else {
            fail("unknown row $row[0]");
        }
        ++$rows;
    }
    $error = thrown(static fn () => Stats::fcGaussIntervalSigma(1.0, 0.0, 0.9), 'fc_gauss_interval_sigma sigma 0');
    check($error->kind->name === 'InvalidInput', 'fc_gauss_interval_sigma sigma 0 kind');
}

/** Replay the count ratio rows. */
function replayRatio(int &$rows): void
{
    $count = 0;
    $methods = ['exact' => 0, 'wilson' => 1];
    foreach (tsvRows('tests/data/count_ratio.tsv') as $row) {
        $a = explode('|', $row[1]);
        $want = explode(' ', $row[2]);
        $method = $methods[$a[5]] ?? 2;
        $p1 = isset($a[6]) ? (float) $a[6] : 0.5;
        $p2 = isset($a[7]) ? (float) $a[7] : 0.5;
        mark('countRatioInterval', 'hardnessRatioInterval');
        $call = $row[0] === 'ratio' ? 'countRatioInterval' : 'hardnessRatioInterval';
        $got = Stats::{$call}((int) $a[0], (int) $a[1], (float) $a[2], (float) $a[3], (float) $a[4], $method, $p1, $p2);
        $close = static fn (float $g, float $w): bool => abs($g - $w) <= 1e-9 * (1 + abs($w));
        check($close($got[0], (float) $want[0]), "$row[1] low $got[0]");
        if ($want[1] === 'none') {
            check(is_nan($got[1]), "$row[1] absent");
        } else {
            check($close($got[1], (float) $want[1]), "$row[1] high");
        }
        ++$count;
    }
    check($count > 10, "ratio rows $count");
    $error = thrown(static fn () => Stats::countRatioInterval(5, 2, 1.0, 1.0, 1.5, 0, 0.5, 0.5), 'cl 1.5');
    check($error->kind->name === 'InvalidInput', 'ratio kind');
    $rows += $count;
}

/** Replay the fraction and Cash rows. */
function replayFraction(int &$rows): void
{
    $cl = static fn (mixed $got, float $want, float $rel, string $what) => check(near($got, $want, $rel), "$what: $got vs $want");
    foreach (tsvRows('tests/data/fraction_cash.tsv') as $row) {
        $p = explode('|', $row[1]);
        $w = numbers($row[2], ' ');
        $what = "$row[0] $row[1]";
        mark(camel($row[0] === 'bayes' ? 'fraction_interval_bayes' : ($row[0] === 'median' ? 'fraction_median_bayes' : (in_array($row[0], ['exact', 'wilson'], true) ? 'fraction_interval_' . $row[0] : $row[0]))));
        $ints = static fn (string $t): array => array_map('intval', explode(' ', $t));
        $reals = static fn (string $t): array => array_map('floatval', explode(' ', $t));
        match ($row[0]) {
            'beta_cdf' => $cl(Stats::betaCdf((float) $p[0], (float) $p[1], (float) $p[2]), $w[0], 1e-9, $what),
            'beta_quantile' => $cl(Stats::betaQuantile((float) $p[0], (float) $p[1], (float) $p[2]), $w[0], 1e-12, $what),
            'bayes' => (static function () use ($p, $w, $cl, $what): void {
                $r = Stats::fractionIntervalBayes((int) $p[0], (int) $p[1], (float) $p[2], (float) $p[3], (float) $p[4]);
                $cl($r[0], $w[0], 1e-11, $what);
                $cl($r[1], $w[1], 1e-11, $what);
            })(),
            'median' => $cl(Stats::fractionMedianBayes((int) $p[0], (int) $p[1], (float) $p[2], (float) $p[3]), $w[0], 1e-11, $what),
            'exact', 'wilson' => (static function () use ($row, $p, $w, $cl, $what): void {
                $r = $row[0] === 'exact'
                    ? Stats::fractionIntervalExact((int) $p[0], (int) $p[1], (float) $p[2])
                    : Stats::fractionIntervalWilson((int) $p[0], (int) $p[1], (float) $p[2]);
                $cl($r[0], $w[0], 1e-10, $what);
                $cl($r[1], $w[1], 1e-10, $what);
            })(),
            'cash' => $cl(Stats::cash($ints($p[0]), $reals($p[1])), $w[0], 1e-13, $what),
            'cstat' => $cl(Stats::cstat($ints($p[0]), $reals($p[1])), $w[0], 1e-13, $what),
            'cstat_expected' => (static function () use ($row, $w, $cl, $what, $reals): void {
                $r = Stats::cstatExpected($reals($row[1]));
                $cl($r[0], $w[0], 1e-9, $what);
                $cl($r[1], $w[1], 1e-9, $what);
            })(),
            'wstat' => $cl(Stats::wstat($ints($p[0]), $ints($p[1]), $reals($p[3]), (float) $p[2]), $w[0], 1e-12, $what),
            default => fail("unknown row $row[0]"),
        };
        ++$rows;
    }
    thrown(static fn () => Stats::fractionIntervalExact(11, 10, 0.9), 'k above n');
    thrown(static fn () => Stats::cash([1, 2], [1.0, -1.0]), 'negative model');
    thrown(static fn () => Stats::cstat([1, 2], [1.0]), 'length mismatch');
}

replayUncertain($rows);
replayZBi($rows);
replayRatio($rows);
replayFraction($rows);
$missing = [];
foreach ((new ReflectionClass(Stats::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
    if (!isset($used[$method->getName()])) {
        $missing[] = $method->getName();
    }
}
echo 'no replay data (the data files hold no row for these functions; not a failure): '
    . implode(', ', $missing) . "\n";
echo "PHP replay passed: $rows rows\n";
