package Math::RiceMath::PhysStats::FFI;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Record qw(record_layout_1);
use Math::RiceMath::PhysStats::Error;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(ffi library_path check);

# This package is also the record class of the C error detail.
record_layout_1(
    int32         => 'code',
    uint32        => 'set',
    uint64        => 'expected',
    uint64        => 'found',
    uint64        => 'index',
    double        => 'expected_value',
    double        => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

my $ERROR = 'Math::RiceMath::PhysStats::Error';
my %CLASS = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NullPointer',
    4 => 'Panic',
);
my %NUMBER = (
    1  => 'expected',
    2  => 'found',
    4  => 'index',
    8  => 'expected_value',
    16 => 'found_value',
);
my $FFI;

sub library_path {
    my $root    = File::Spec->catdir( dirname(__FILE__), ('..') x 5 );
    my $suffix  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_phys_stats_capi.$suffix" );
    my $env  = $ENV{RICEMATH_PHYS_STATS_LIB};
    my $path = defined $env && length $env ? $env : $default;
    return $path if -f $path;
    my $given = defined $env ? $env : '(unset)';
    return "${ERROR}::LibraryNotFound"->throw(
        reason => "library not found: RICEMATH_PHYS_STATS_LIB=$given; default $default" );
}

sub ffi {
    return $FFI ||= FFI::Platypus->new( api => 2, lib => library_path() );
}

sub check {
    my ( $status, $detail ) = @_;
    return 1 if $status == 0;
    my $kind  = $status & 255;
    my $class = "${ERROR}::" . ( $CLASS{$kind} || 'UnknownError' );
    my $namer = ffi()->function( rm_physstats_error_kind_name => ['sint32'] => 'string' );
    my %extra;
    for my $bit ( grep { $detail->set & $_ } keys %NUMBER ) {
        my $accessor = $NUMBER{$bit};
        $extra{$accessor} = $detail->$accessor;
    }
    my $name = $namer->call($status);
    my $slot = $status >> 8;
    return $class->throw(
        status    => $status,
        kind      => $kind,
        kind_name => $name,
        field     => $detail->field,
        reason    => $detail->reason,
        position  => $slot ? $slot - 1 : undef,
        %extra,
    );
}

1;

__END__

=head1 NAME

Math::RiceMath::PhysStats::FFI - Internal FFI::Platypus plumbing of Math::RiceMath::PhysStats

=head1 SYNOPSIS

    use Math::RiceMath::PhysStats::FFI qw(ffi);

=head1 DESCRIPTION

Internal. This package finds the C library, holds the FFI::Platypus object and
is the record class of the C error detail structure.

=head1 FUNCTIONS

=head2 library_path

Return the path of the C library. It is the value of C<RICEMATH_PHYS_STATS_LIB>,
or else C<target/release/libricemath_phys_stats_capi.so> (C<.dylib> on macOS)
under the repository root. It throws C<Math::RiceMath::PhysStats::Error::LibraryNotFound>
and names both places when the file is missing.

=head2 ffi

Return the shared FFI::Platypus object, with the library loaded.

=head2 check

Take a status code and a detail record. Return true for zero; otherwise throw
the error class of the kind.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
