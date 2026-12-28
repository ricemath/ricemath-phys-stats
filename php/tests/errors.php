<?php

declare(strict_types=1);

// Errors: the kind, the position, the detail fields and the message.

require __DIR__ . '/support.php';

use RiceMath\PhysStats\ErrorKind;
use RiceMath\PhysStats\Measured;
use RiceMath\PhysStats\Stats;

$error = thrown(static fn () => Stats::zFromP(-1.0), 'z_from_p(-1)');
check($error->kind === ErrorKind::InvalidInput, 'kind of z_from_p(-1)');
check($error->field() === 'p', 'field of z_from_p(-1)');
check($error->position === 1 && $error->getCode() === ErrorKind::InvalidInput->value, 'position and code');
check(str_contains($error->getMessage(), 'InvalidInput') && str_contains($error->getMessage(), 'field p'), 'message');
check($error->reason() !== '', 'reason text');

$error = thrown(static fn () => Stats::fractionIntervalExact(11, 10, 0.9), 'k above n');
check($error->field() === 'k' && $error->position === 1, 'k above n: field and position');

$error = thrown(static fn () => Stats::asimovDiscoveryZU(new Measured(10.0, -1.0), new Measured(100.0, 5.0)), 'negative std dev');
check($error->kind === ErrorKind::BadStdDev && $error->field() === 'std_dev' && $error->position === 1, 'bad std dev');

$error = thrown(static fn () => Stats::asimovDiscoveryZPropagate([10.0, 100.0], [1.0, 1.0], [[1, 2], [2, 1]]), 'bad correlation');
check($error->kind === ErrorKind::BadCorrelation, 'bad correlation kind');

$error = thrown(static fn () => Stats::poissonPmf(-1, 1.0), 'negative count');
check($error->kind === ErrorKind::Package, 'a negative count is a package error');
$error = thrown(static fn () => Stats::cash([1, 2], [1.0]), 'length mismatch');
check($error->kind === ErrorKind::Package, 'length mismatch is a package error');
$error = thrown(static fn () => Stats::asimovDiscoveryZPropagate([1.0], [1.0], null), 'short value list');
check($error->kind === ErrorKind::Package, 'short value list is a package error');

check(Stats::errorKind(257) === 1 && Stats::errorKindName(257) === 'invalid_input', 'error kind functions');
check(Stats::version() !== '', 'version text');

$near = Stats::upperLimitU(4, new Measured(0.99, 0.05));
check($near->noteKind() === 1 && $near->noteInput() === 1, 'note of a result near a limit');
check($near->noteText() === Stats::noteText($near->note) && $near->noteText() !== '', 'note text');
$clean = Stats::normalSfU(new Measured(0.5, 0.1));
check($clean->note === 0 && $clean->noteText() === '', 'no note for a clean result');

// A failed call leaves the next call in a good state.
check(Stats::normalSf(0.0) === 0.5, 'the library works after an error');
echo "PHP errors passed\n";
