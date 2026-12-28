<?php

declare(strict_types=1);

namespace RiceMath\PhysStats;

/** A result with its standard deviation and its note (0 means no warning). */
final readonly class MeasuredResult
{
    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }

    /** Return the kind of the note: 0 none, 1 near a limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note % 256;
    }

    /** Return the one-based position of the real input that the note names, or 0. */
    public function noteInput(): int
    {
        return intdiv($this->note, 256);
    }

    /** Return the note as text. */
    public function noteText(): string
    {
        return Stats::noteText($this->note);
    }
}
