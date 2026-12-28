<?php

declare(strict_types=1);

// Child of loader.php: load the library and print the version, or the error message.

require dirname(__DIR__) . '/src/autoload.php';

try {
    echo RiceMath\PhysStats\Stats::version(), "\n";
} catch (RiceMath\PhysStats\PhysStatsException $error) {
    echo 'ERROR: ', $error->getMessage(), "\n";
    exit(3);
}
