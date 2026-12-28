<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\PhysStats\Measured;
use RiceMath\PhysStats\PhysStatsException;
use RiceMath\PhysStats\Stats;

echo 'Normal upper tail at zero = ', Stats::normalSf(0.0), "\n";
[$p, $z] = Stats::discoveryPValue(10, 3.2);
printf("p = %.6e\nZ = %.4f\n", $p, $z);
[$low, $high] = Stats::fractionIntervalWilson(3, 10, 0.9);
printf("Wilson interval = %.4f to %.4f\n", $low, $high);
printf("Cash = %.4f\n", Stats::cash([3, 0, 12, 5], [2.5, 1.25, 9.0, 6.5]));
$result = Stats::asimovDiscoveryZU(new Measured(10.0, 1.0), new Measured(100.0, 5.0));
printf("Z = %.4f +- %.4f, note %d\n", $result->value, $result->stdDev, $result->note);
try {
    Stats::zFromP(-1.0);
} catch (PhysStatsException $error) {
    echo $error->kind->name, ': ', $error->field(), "\n";
}
