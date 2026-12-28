<?php

declare(strict_types=1);

namespace RiceMath\PhysStats;

/** The one exception of the package. It holds the kind and the fields of the C error detail. */
final class PhysStatsException extends \RuntimeException
{
    /**
     * Build an exception from its parts.
     *
     * @param array{set?: int, expected?: int, found?: int, index?: int,
     *     expectedValue?: float, foundValue?: float, field?: string, reason?: string} $detail
     */
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $position = 0,
        public readonly array $detail = [],
    ) {
        parent::__construct($message, $kind->value);
    }

    /** Build an exception for a fault that the package found. */
    public static function package(string $message): self
    {
        return new self(ErrorKind::Package, $message);
    }

    /** Return the name of the input that the C library blamed, or an empty text. */
    public function field(): string
    {
        return $this->detail['field'] ?? '';
    }

    /** Return the reason text of the C library, or an empty text. */
    public function reason(): string
    {
        return $this->detail['reason'] ?? '';
    }
}
