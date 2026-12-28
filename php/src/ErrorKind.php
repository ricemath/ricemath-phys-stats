<?php

declare(strict_types=1);

namespace RiceMath\PhysStats;

/** The kind of an error. The first nine values are the kinds of the C library. */
enum ErrorKind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case BadStdDev = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
    /** The package itself found the fault: a bad argument or a library that did not load. */
    case Package = 100;

    /** Return the kind that a C return code holds (code = kind + 256 * position). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code % 256) ?? self::UnknownError;
    }
}
