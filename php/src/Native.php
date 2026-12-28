<?php

declare(strict_types=1);

namespace RiceMath\PhysStats;

/** Load the C library and move values between PHP and C memory. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** Return the file name of the library on this system. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_phys_stats_capi.dylib',
            'Windows' => 'ricemath_phys_stats_capi.dll',
            default => 'libricemath_phys_stats_capi.so',
        };
    }

    /**
     * Return the places that the loader tries, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $found = [];
        $env = getenv('RICEMATH_PHYS_STATS_LIB');
        if (is_string($env) && $env !== '') {
            $found[] = $env;
        }
        $found[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR
            . self::libraryName();
        $found[] = self::libraryName();

        return $found;
    }

    /** Return the FFI object. The first call loads the library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Forget the loaded library, so that the next call loads it again. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Load the library from the first place that works. */
    public static function load(): \FFI
    {
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw PhysStatsException::package('cannot read declarations.h');
        }
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw PhysStatsException::package(
            'cannot load the C library; tried, in order: ' . implode('; ', $tried)
            . '. Set RICEMATH_PHYS_STATS_LIB to the full path of the library file.'
        );
    }

    /** Return a new error detail record. */
    public static function detail(): \FFI\CData
    {
        return self::ffi()->new('RmPhysstatsErrorDetail');
    }

    /** Throw when a return code is not 0. */
    public static function check(int $code, \FFI\CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $kind = ErrorKind::fromCode($code);
        $info = self::detailFields($detail);
        $text = sprintf('%s (code %d)', $kind->name, $code);
        if (($info['field'] ?? '') !== '') {
            $text .= ', field ' . $info['field'];
        }
        if (($info['reason'] ?? '') !== '') {
            $text .= ': ' . $info['reason'];
        }
        throw new PhysStatsException($kind, $text, intdiv($code, 256), $info);
    }

    /** Like check, but a return code of 6 (no upper limit) is not an error: the value is NAN. */
    public static function checkAbsent(int $code, \FFI\CData $detail): void
    {
        if ($code % 256 !== 6) {
            self::check($code, $detail);
        }
    }

    /**
     * Copy the fields of an error detail record.
     *
     * @return array{set: int, expected?: int, found?: int, index?: int,
     *     expectedValue?: float, foundValue?: float, field: string, reason: string}
     */
    private static function detailFields(\FFI\CData $detail): array
    {
        $set = (int) $detail->set;
        $info = ['set' => $set, 'field' => \FFI::string($detail->field),
            'reason' => \FFI::string($detail->reason)];
        $bits = [1 => 'expected', 2 => 'found', 4 => 'index'];
        foreach ($bits as $bit => $name) {
            if (($set & $bit) !== 0) {
                $info[$name] = (int) $detail->$name;
            }
        }
        if (($set & 8) !== 0) {
            $info['expectedValue'] = (float) $detail->expected_value;
        }
        if (($set & 16) !== 0) {
            $info['foundValue'] = (float) $detail->found_value;
        }

        return $info;
    }

    /** Return a count after a check that it fits in 32 bits without a sign. */
    public static function u32(int $value, string $name): int
    {
        if ($value < 0 || $value > 4294967295) {
            throw PhysStatsException::package("$name must be from 0 to 4294967295");
        }

        return $value;
    }

    /**
     * Copy a PHP list into C memory.
     *
     * @param array<int|float> $values
     */
    public static function vec(\FFI $f, string $type, array $values, int $len, string $name): \FFI\CData
    {
        if (count($values) !== $len) {
            throw PhysStatsException::package("$name must hold $len numbers");
        }
        $data = $f->new($type . '[' . max($len, 1) . ']');
        $index = 0;
        foreach ($values as $item) {
            $data[$index++] = $type === 'uint32_t' ? self::u32((int) $item, $name) : (float) $item;
        }

        return $data;
    }

    /**
     * Copy a correlation matrix (a list of rows) into C memory, or return null.
     *
     * @param list<list<float|int>>|null $rows
     */
    public static function matrix(\FFI $f, string $type, ?array $rows, int $size): ?\FFI\CData
    {
        if ($rows === null) {
            return null;
        }
        if (count($rows) !== $size) {
            throw PhysStatsException::package("corr must have $size rows");
        }
        $flat = [];
        foreach ($rows as $row) {
            if (!is_array($row) || count($row) !== $size) {
                throw PhysStatsException::package("each row of corr must hold $size numbers");
            }
            array_push($flat, ...array_values($row));
        }

        return self::vec($f, $type, $flat, $size * $size, 'corr');
    }

    /** Return a measured input as a C record that is passed by value. */
    public static function measured(\FFI $f, string $type, Measured $input): \FFI\CData
    {
        $record = $f->new($type);
        $record->value = $input->value;
        $record->std_dev = $input->stdDev;

        return $record;
    }

    /**
     * Read the first values of a C array.
     *
     * @return list<int|float>
     */
    public static function list(\FFI\CData $data, int $count): array
    {
        $values = [];
        for ($index = 0; $index < $count; ++$index) {
            $values[] = $data[$index];
        }

        return $values;
    }

    /** Read one measured output record. */
    public static function result(\FFI\CData $record): MeasuredResult
    {
        return new MeasuredResult((float) $record->value, (float) $record->std_dev, (int) $record->note);
    }

    /**
     * Read the first measured output records of a C array.
     *
     * @return list<MeasuredResult>
     */
    public static function results(\FFI\CData $data, int $count): array
    {
        $found = [];
        for ($index = 0; $index < $count; ++$index) {
            $found[] = self::result($data[$index]);
        }

        return $found;
    }
}
