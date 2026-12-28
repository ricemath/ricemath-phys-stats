<?php

declare(strict_types=1);

namespace RiceMath\PhysStats;

/** A number with its standard deviation (an input of the measured forms). */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
    }

    /** Return an exact number: its standard deviation is 0. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
