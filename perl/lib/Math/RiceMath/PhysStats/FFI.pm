package Math::RiceMath::PhysStats::FFI;
use 5.020;
use strict;
use warnings;

use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::PhysStats::Error;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(ffi library_path check);

# This package is also the record class of the C error detail, initialized on use.
sub _layout {
    FFI::Platypus::Record::record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
    return;
}

my $ERROR = 'Math::RiceMath::PhysStats::Error';
my %CLASS = ( 1 => 'InvalidInput', 2 => 'NoValue', 3 => 'NullPointer', 4 => 'Panic' );
my %NUMBER
    = ( 1 => 'expected', 2 => 'found', 4 => 'index', 8 => 'expected_value', 16 => 'found_value' );
my $FFI;

sub library_path {
    my $root   = File::Spec->catdir( dirname(__FILE__), ('..') x 5 );
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_phys_stats_capi.$suffix" );
    my $env  = $ENV{RICEMATH_PHYS_STATS_LIB};
    my $path = defined $env && length $env ? $env : $default;
    return $path if -f $path;
    my $given = defined $env ? $env : '(unset)';
    return
        "${ERROR}::LibraryNotFound"
        ->throw( reason => "library not found: RICEMATH_PHYS_STATS_LIB=$given; default $default" );
}

sub ffi {
    return $FFI if $FFI;
    my $path = library_path();
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    require FFI::Platypus::Record;
    _layout();
    return $FFI = FFI::Platypus->new( api => 2, lib => $path );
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
        field     => $detail->field  =~ s/\0.*\z//xmsr,
        reason    => $detail->reason =~ s/\0.*\z//xmsr,
        position  => $slot ? $slot - 1 : undef,
        %extra,
    );
}

1;

__END__

=head1 NAME

Math::RiceMath::PhysStats::FFI - Internal FFI::Platypus plumbing of Math::RiceMath::PhysStats

=head1 DESCRIPTION

C<library_path> uses C<RICEMATH_PHYS_STATS_LIB>, else the repository's
C<target/release/libricemath_phys_stats_capi.so> (C<.dylib> on macOS).
Missing libraries throw C<Math::RiceMath::PhysStats::Error::LibraryNotFound> naming both places.
C<ffi> gives the shared FFI::Platypus object; C<check> throws for non-zero status.
This package is also the C error detail record class.
Platypus, the record layout and the shared library load on the first numerical call.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
