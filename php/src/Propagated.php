<?php

declare(strict_types=1);

namespace RiceMath\PhysStats;

/** The result of a propagate call: the measured result and the gradient. */
final readonly class Propagated
{
    /**
     * @param MeasuredResult|list<MeasuredResult> $result one result, or one for each output
     * @param list<float> $gradient the partial derivatives, one row of inputs for each output
     */
    public function __construct(public MeasuredResult|array $result, public array $gradient)
    {
    }
}
