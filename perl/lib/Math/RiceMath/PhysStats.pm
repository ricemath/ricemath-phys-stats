package Math::RiceMath::PhysStats;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::PhysStats::Error;
use Math::RiceMath::PhysStats::FFI qw(ffi check);
our $VERSION = 'v0.1.1';
my @TABLE = (
    [qw(asimov_discovery_z s b)],               [qw(asimov_discovery_z_unc s b sigma_b)],
    [qw(asimov_exclusion_z s b)],               [qw(normal_sf z)],
    [qw(normal_cdf z)],                         [qw(z_from_p p)],
    [qw(p_value_from_q q)],                     [qw(p_value_q_tilde q mu_over_sigma)],
    [qw(cls_from_q q q_asimov)],                [qw(expected_cls_limit sigma cl n_sigma)],
    [qw(gross_vitells_p_global q n_ref q_ref)], [qw(trials_factor q n_ref q_ref)],
    [qw(sidak_p_global p_local trials)],        [qw(li_ma_z n_on n_off alpha)],
    [qw(onoff_profile_b n_on n_off tau s)],     [qw(onoff_q n_on n_off tau s)],
    [qw(poisson_pmf n mu)],                     [qw(poisson_cdf n mu)],
    [qw(poisson_sf n mu)],                      [qw(cls_values n s b)],
    [qw(cls_upper_limit n b cl)],               [qw(cls_expected_limits b cl)],
    [qw(discovery_p_value n b)],                [qw(lr_discovery_z n b)],
    [qw(discovery_count b z)],                  [qw(fc_acceptance mu b cl)],
    [qw(fc_interval n b cl step mu_max)],       [qw(upper_limit n cl)],
    [qw(lower_limit n cl)],                     [qw(central_interval n cl)],
);
my %PAIR = map { $_ => 1 } qw(p_value_from_q p_value_q_tilde);

my %COUNT = map { $_ => 1 } qw(n n_on n_off);

# Functions that fill a list of values, and those whose outputs are counts.
my %SHAPE = (
    cls_values          => 3,
    cls_expected_limits => 5,
    discovery_p_value   => 2,
    fc_acceptance       => 2,
    fc_interval         => 2,
    central_interval    => 2,
);
my %UINT = map { $_ => 1 } qw(discovery_count fc_acceptance);

my $DETAIL = 'record(Math::RiceMath::PhysStats::FFI)*';

sub library_names {
    my ($os) = @_;
    return qw(ricemath_phys_stats_capi.dll libricemath_phys_stats_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_phys_stats_capi.dylib'                              if $os eq 'darwin';
    return 'libricemath_phys_stats_capi.so';
}

sub _first_library {
    my @paths = @_;
    my ($path) = grep { defined $_ && !ref $_ && -f $_ } @paths;
    return $path;
}

sub _alien_library {
    my @names = @_;
    return eval {
        require Alien::RiceMath;
        my $path = _first_library( Alien::RiceMath->dynamic_libs );
        $path // _first_library( map { File::Spec->catfile( Alien::RiceMath->dist_dir, $_ ) }
                @names );
    };
}

sub _check_library {
    return eval {
        require FFI::CheckLib;
        _first_library( FFI::CheckLib::find_lib( lib => 'ricemath_phys_stats_capi' ) );
    };
}

sub _system_dirs {
    my ($os)      = @_;
    my @vars      = $os eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator = $os eq 'MSWin32' ? ';'      : ':';
    return (
        (   map {
                grep {length} split /\Q$separator\E/xms, $ENV{$_} // q{}
            } @vars
        ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
}

sub _library_error {
    my ($given) = @_;
    my $names   = join ', ', library_names($^O);
    return
        'Math::RiceMath::PhysStats::Error::LibraryNotFound'->throw(
              reason => "library not found: $given; expected $names; target/release fallback; "
            . 'set RICEMATH_PHYSSTATS_LIB; download a C archive from '
            . 'https://github.com/ricemath/ricemath-phys-stats/releases' );
}

sub library_path {
    for my $var (qw(RICEMATH_PHYSSTATS_LIB RICEMATH_PHYS_STATS_LIB)) {
        my $path = $ENV{$var};
        next         if !defined $path || !length $path;
        return $path if -f $path;
        return _library_error("$var=$path");
    }
    my @names = library_names($^O);
    my $alien = _first_library( _alien_library(@names) );
    return $alien if defined $alien;
    for my $inc ( grep { !ref } @INC ) {
        my $share
            = _first_library(
            map { File::Spec->catfile( $inc, qw(auto share dist Math-RiceMath-PhysStats), $_ ) }
                @names );
        return $share if defined $share;
    }
    my $checked = _first_library( _check_library() );
    return $checked if defined $checked;
    my $root = File::Spec->catdir( dirname(__FILE__), ('..') x 4 );
    for my $dir ( _system_dirs($^O), File::Spec->catdir( $root, 'target', 'release' ) ) {
        my $path = _first_library( map { File::Spec->catfile( $dir, $_ ) } @names );
        return $path if defined $path;
    }
    return _library_error('RICEMATH_PHYSSTATS_LIB=(unset)');
}

sub _make {
    my ( $name, $suffix, @args ) = @_;
    my $type = $suffix ? 'float' : 'double';
    my $pair = $PAIR{$name};
    my @in   = map { $COUNT{$_} ? 'uint32' : $type } @args;
    my $kind = $UINT{$name} ? 'uint32' : $type;
    my $size = $SHAPE{$name};
    my $out  = $pair ? "$type\[2]" : $size ? "$kind\[$size]" : "$kind*";
    my $call;
    my $want = scalar @args;
    return sub {
        croak "$name$suffix needs $want arguments" if @_ != $want;
        $call ||= ffi()
            ->function( "rm_physstats_$name$suffix" => [ @in, $out, $DETAIL ] => 'sint32' );
        my $detail = Math::RiceMath::PhysStats::FFI->new;
        my $value  = $pair ? [ 0, 0 ] : $size ? [ (0) x $size ] : 0;
        check( $call->call( @_, ref $value ? $value : \$value, $detail ), $detail );
        return $pair ? { p => $value->[0], z => $value->[1] } : $value;
    };
}

our @EXPORT_OK;

## no critic (TestingAndDebugging::ProhibitNoStrict) -- the subs are made from one table
{
    no strict 'refs';
    for my $row (@TABLE) {
        my ( $name, @args ) = @{$row};
        for my $suffix ( q{}, '_f32' ) {
            *{ __PACKAGE__ . "::$name$suffix" } = _make( $name, $suffix, @args );
            push @EXPORT_OK, "$name$suffix";
        }
    }
}
## use critic

1;

__END__

=head1 NAME

Math::RiceMath::PhysStats - Probabilities, significances, and limits for counting experiments

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::PhysStats qw(normal_sf asimov_discovery_z poisson_pmf);

    printf "normal_sf(3) = %.15g\n", normal_sf(3);
    printf "asimov_discovery_z(10, 100) = %.15g\n", asimov_discovery_z(10, 100);
    printf "poisson_pmf(10, 3.2) = %.15g\n", poisson_pmf(10, 3.2);

=head1 DESCRIPTION

This module calculates probabilities, significances, and confidence limits for
experiments that count rare events. It includes normal tails, Poisson probabilities,
classical limits, Asimov significances, CLs, Feldman-Cousins intervals, asymptotic
profile likelihood helpers, on/off statistics, and look-elsewhere corrections.

The module calls the verified Rust core through the C shared library
C<ricemath-phys-stats-capi> via L<FFI::Platypus>. It has no numerical code of its own.
There are 30 numerical functions. Each has a double-precision form and an C<_f32> form.
The native library loads on the first numerical call.

=head1 INSTALLATION

Use Perl 5.20 or later with double-precision numbers and C<FFI::Platypus> 2.00 or later.
The tests also need C<Test2::V0>.

Install the prebuilt C<ricemath-phys-stats-capi> shared library from
L<https://github.com/ricemath/ricemath-phys-stats/releases> in a system library path.
Or set C<RICEMATH_PHYSSTATS_LIB> to its full path before the first numerical call.
Then install the Perl module:

    cpanm Math::RiceMath::PhysStats

C<RICEMATH_PHYS_STATS_LIB> is a compatibility alias. An explicit path takes priority.
A missing explicit path throws an error. Without an explicit path, discovery checks
optional C<Alien::RiceMath>, installed C<auto/share/dist/Math-RiceMath-PhysStats>
folders, optional C<FFI::CheckLib>, system library paths, and C<target/release> in a checkout.
Windows uses C<.dll>, macOS uses C<.dylib>, and other systems use C<.so>.

To install from source, build the C library from the repository root:

    cargo build --release -p ricemath-phys-stats-capi

Then run these commands in the C<perl/> folder:

    perl Makefile.PL
    make
    make test
    make install

=head1 EXPORTS

Nothing is exported by default. C<@EXPORT_OK> contains all 60 function names in
L</FUNCTIONS>. Name each function to import it:

    use Math::RiceMath::PhysStats qw(normal_sf normal_sf_f32);

You can also use a full name, such as C<Math::RiceMath::PhysStats::normal_sf(3)>.

=head1 FUNCTIONS

Arguments are positional. A wrong argument count dies with a text message.
All functions can throw the library errors in L</ERRORS>. In each section,
C<InvalidInput> and C<NoValue> refer to subclasses of C<Math::RiceMath::PhysStats::Error>.
Input limits apply after FFI conversion. The module does not validate Perl values
before conversion. See L</NUMBER TYPES AND ACCURACY> before passing counts or strings.
Array references remain references in list context. Keys C<p> and C<z> in hash
references mean p-value and significance in standard deviations.

=head2 normal_sf

Tells you how likely it is to land at least C<z> standard deviations above the middle of a bell
curve.

    normal_sf($z);

C<z>: the distance from the middle, in standard deviations. Any number that is not NaN (not a
number).

Returns a number. The upper-tail probability, from 0 to 1. Throws C<InvalidInput> for inputs outside
these limits.

    use Math::RiceMath::PhysStats qw(normal_sf);
    printf "%.10g\n", normal_sf(1.96);

=head2 normal_sf_f32

Single-precision form of L</normal_sf>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(normal_sf_f32);
    printf "%.10g\n", normal_sf_f32(1.96);

=head2 normal_cdf

Tells you how likely it is to land at most C<z> standard deviations above the middle of a bell
curve.

    normal_cdf($z);

C<z>: the distance from the middle, in standard deviations. Any number that is not NaN.

Returns a number. The lower-tail probability, from 0 to 1. Throws C<InvalidInput> for inputs outside
these limits.

    use Math::RiceMath::PhysStats qw(normal_cdf);
    printf "%.10g\n", normal_cdf(1.96);

=head2 normal_cdf_f32

Single-precision form of L</normal_cdf>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(normal_cdf_f32);
    printf "%.10g\n", normal_cdf_f32(1.96);

=head2 z_from_p

Tells you how many standard deviations a p-value is worth.

    z_from_p($p);

C<p>: the p-value (a probability). At least the smallest normal number of the type, and below 1.

Returns a number. The significance C<z>, in standard deviations. Throws C<InvalidInput> for inputs
outside these limits.

    use Math::RiceMath::PhysStats qw(z_from_p);
    printf "%.10g\n", z_from_p(0.025);

=head2 z_from_p_f32

Single-precision form of L</z_from_p>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(z_from_p_f32);
    printf "%.10g\n", z_from_p_f32(0.025);

=head2 poisson_pmf

Tells you how likely it is to count exactly C<n> events when you expect C<mu>.

    poisson_pmf($n, $mu);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<mu>: the expected number
of events. A finite number from 0 to 10,000,000.

Returns a number. The probability of exactly C<n> events, from 0 to 1. Throws C<InvalidInput> for
inputs outside these limits.

    use Math::RiceMath::PhysStats qw(poisson_pmf);
    printf "%.10g\n", poisson_pmf(3, 2.5);

=head2 poisson_pmf_f32

Single-precision form of L</poisson_pmf>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(poisson_pmf_f32);
    printf "%.10g\n", poisson_pmf_f32(3, 2.5);

=head2 poisson_cdf

Tells you how likely it is to count C<n> events or fewer when you expect C<mu>.

    poisson_cdf($n, $mu);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<mu>: the expected number
of events. A finite number from 0 to 10,000,000.

Returns a number. The probability of C<n> events or fewer, from 0 to 1. Throws C<InvalidInput> for
inputs outside these limits.

    use Math::RiceMath::PhysStats qw(poisson_cdf);
    printf "%.10g\n", poisson_cdf(3, 2.5);

=head2 poisson_cdf_f32

Single-precision form of L</poisson_cdf>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(poisson_cdf_f32);
    printf "%.10g\n", poisson_cdf_f32(3, 2.5);

=head2 poisson_sf

Gives the probability of at least C<n> events for the mean C<mu>. The endpoint is included.

    poisson_sf($n, $mu);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<mu>: the expected number
of events. A finite number from 0 to 10,000,000.

Returns a number: P(N E<gt>= n), from 0 to 1. It is 1 at n = 0. Throws C<InvalidInput> for inputs
outside these limits.

    use Math::RiceMath::PhysStats qw(poisson_sf);
    printf "%.10g\n", poisson_sf(3, 2.5);

=head2 poisson_sf_f32

Single-precision form of L</poisson_sf>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(poisson_sf_f32);
    printf "%.10g\n", poisson_sf_f32(3, 2.5);

=head2 upper_limit

Tells you the largest average that still fits a count of C<n> events at your confidence level.

    upper_limit($n, $cl);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<cl>: the confidence level,
as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

Returns a number. The upper limit of the mean, as an expected count. Throws C<InvalidInput> for
inputs outside these limits.

    use Math::RiceMath::PhysStats qw(upper_limit);
    printf "%.10g\n", upper_limit(3, 0.9);

=head2 upper_limit_f32

Single-precision form of L</upper_limit>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(upper_limit_f32);
    printf "%.10g\n", upper_limit_f32(3, 0.9);

=head2 lower_limit

Tells you the smallest average that still fits a count of C<n> events at your confidence level.

    lower_limit($n, $cl);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<cl>: the confidence level,
as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

Returns a number. The lower limit of the mean, as an expected count. It is 0 when C<n> is 0. Throws
C<InvalidInput> for inputs outside these limits.

    use Math::RiceMath::PhysStats qw(lower_limit);
    printf "%.10g\n", lower_limit(3, 0.9);

=head2 lower_limit_f32

Single-precision form of L</lower_limit>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(lower_limit_f32);
    printf "%.10g\n", lower_limit_f32(3, 0.9);

=head2 central_interval

Gives you a low and a high value for the average that fit a count of C<n> events.

    central_interval($n, $cl);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<cl>: the confidence level,
as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

Returns an array reference of 2 numbers. A pair C<[low, high]> of expected counts. Throws
C<InvalidInput> for inputs outside these limits.

    use Math::RiceMath::PhysStats qw(central_interval);
    my $result = central_interval(3, 0.9);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 central_interval_f32

Single-precision form of L</central_interval>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(central_interval_f32);
    my $result = central_interval_f32(3, 0.9);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 asimov_discovery_z

Tells you how strong a signal of size C<s> over a background C<b> will look on average.

    asimov_discovery_z($s, $b);

C<s>: the expected signal count. A finite number, 0 or more. C<b>: the expected background count. A
finite number above 0.

Returns a number. The expected discovery significance, in standard deviations. Throws
C<InvalidInput> for inputs outside these limits. C<NoValue> if s / b or the significance is not
finite.

    use Math::RiceMath::PhysStats qw(asimov_discovery_z);
    printf "%.10g\n", asimov_discovery_z(5.0, 10.0);

=head2 asimov_discovery_z_f32

Single-precision form of L</asimov_discovery_z>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(asimov_discovery_z_f32);
    printf "%.10g\n", asimov_discovery_z_f32(5.0, 10.0);

=head2 asimov_discovery_z_unc

Does the same as C<asimov_discovery_z>, and also counts the doubt about the background.

    asimov_discovery_z_unc($s, $b, $sigma_b);

C<s>: the expected signal count. A finite number, 0 or more. C<b>: the expected background count. A
finite number above 0. C<sigma_b>: the uncertainty of the background count. A finite number, 0 or
more.

Returns a number. The expected discovery significance, in standard deviations. Throws
C<InvalidInput> for inputs outside these limits. C<NoValue> if s / b or the significance is not
finite.

    use Math::RiceMath::PhysStats qw(asimov_discovery_z_unc);
    printf "%.10g\n", asimov_discovery_z_unc(5.0, 10.0, 2.0);

=head2 asimov_discovery_z_unc_f32

Single-precision form of L</asimov_discovery_z_unc>. Uses the same inputs, limits, return structure,
and errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(asimov_discovery_z_unc_f32);
    printf "%.10g\n", asimov_discovery_z_unc_f32(5.0, 10.0, 2.0);

=head2 asimov_exclusion_z

Tells you how strongly an experiment can rule out a signal of size C<s> over a background C<b>.

    asimov_exclusion_z($s, $b);

C<s>: the expected signal count. A finite number, 0 or more. C<b>: the expected background count. A
finite number above 0.

Returns a number. The expected exclusion significance, in standard deviations. Throws
C<InvalidInput> for inputs outside these limits. C<NoValue> if s / b or the significance is not
finite.

    use Math::RiceMath::PhysStats qw(asimov_exclusion_z);
    printf "%.10g\n", asimov_exclusion_z(5.0, 10.0);

=head2 asimov_exclusion_z_f32

Single-precision form of L</asimov_exclusion_z>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(asimov_exclusion_z_f32);
    printf "%.10g\n", asimov_exclusion_z_f32(5.0, 10.0);

=head2 discovery_p_value

Tells you how likely it is that the background alone gives C<n> events or more.

    discovery_p_value($n, $b);

C<n>: the number of events you counted. A whole number, 1 to 1,000,000. C<b>: the expected
background count. A finite number above 0, up to 10,000,000.

Returns an array reference of 2 numbers. A pair C<[p, z]>: the p-value, and the same result as a
significance in standard deviations. Throws C<InvalidInput> for inputs outside these limits. Throws
C<NoValue> if the p-value is below the smallest normal value or is at least 1.

    use Math::RiceMath::PhysStats qw(discovery_p_value);
    my $result = discovery_p_value(15, 10.0);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 discovery_p_value_f32

Single-precision form of L</discovery_p_value>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(discovery_p_value_f32);
    my $result = discovery_p_value_f32(15, 10.0);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 lr_discovery_z

Tells you the significance of C<n> events over a background C<b> by the likelihood ratio.

    lr_discovery_z($n, $b);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<b>: the expected
background count. A finite number above 0, up to 10,000,000.

Returns a number. The significance in standard deviations. It is negative when C<n> is below C<b>.
Throws C<InvalidInput> for inputs outside these limits. C<NoValue> if the excess ratio or
significance is not finite.

    use Math::RiceMath::PhysStats qw(lr_discovery_z);
    printf "%.10g\n", lr_discovery_z(15, 10.0);

=head2 lr_discovery_z_f32

Single-precision form of L</lr_discovery_z>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(lr_discovery_z_f32);
    printf "%.10g\n", lr_discovery_z_f32(15, 10.0);

=head2 discovery_count

Tells you the smallest count that would be a discovery at significance C<z> over a background C<b>.

    discovery_count($b, $z);

C<b>: the expected background count. A finite number above 0, up to 10,000,000. C<z>: the
significance you want, in standard deviations. A finite number above 0.

Returns an integer. The smallest whole count that reaches the significance. Throws C<InvalidInput>
for inputs outside these limits. Throws C<NoValue> if the count would exceed 1,000,000.

    use Math::RiceMath::PhysStats qw(discovery_count);
    printf "%d\n", discovery_count(10.0, 3.0);

=head2 discovery_count_f32

Single-precision form of L</discovery_count>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(discovery_count_f32);
    printf "%d\n", discovery_count_f32(10.0, 3.0);

=head2 cls_values

Tells you how well the data fits a signal of size C<s> over a background C<b>, for a count of C<n>.

    cls_values($n, $s, $b);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<s>: the expected signal
count. A finite number, 0 or more. C<b>: the expected background count. A finite number from 0 to
10,000,000.

Returns an array reference of 3 numbers. Three values C<[CLs+b, CLb, CLs]>. They are probabilities,
from 0 to 1, and C<CLs> is the first divided by the second. Throws C<InvalidInput> for inputs
outside these limits. Throws C<NoValue> if CLb is below the smallest normal value.

    use Math::RiceMath::PhysStats qw(cls_values);
    my $result = cls_values(3, 5.0, 2.0);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 cls_values_f32

Single-precision form of L</cls_values>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(cls_values_f32);
    my $result = cls_values_f32(3, 5.0, 2.0);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 cls_upper_limit

Tells you the largest signal that the data still allows, when you counted C<n> events over a
background C<b>.

    cls_upper_limit($n, $b, $cl);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<b>: the expected
background count. A finite number from 0 to 10,000,000. C<cl>: the confidence level, as a fraction
(0.9 means 90 percent). A finite number above 0 and below 1.

Returns a number. The upper limit of the signal, as an expected count. Throws C<InvalidInput> for
inputs outside these limits. C<NoValue> if the background CDF is below the smallest normal value, or
the root search fails.

    use Math::RiceMath::PhysStats qw(cls_upper_limit);
    printf "%.10g\n", cls_upper_limit(3, 2.0, 0.95);

=head2 cls_upper_limit_f32

Single-precision form of L</cls_upper_limit>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(cls_upper_limit_f32);
    printf "%.10g\n", cls_upper_limit_f32(3, 2.0, 0.95);

=head2 cls_expected_limits

Tells you the limits that you expect to get when only the background is present.

    cls_expected_limits($b, $cl);

C<b>: the expected background count. A finite number above 0, up to 10,000,000. C<cl>: the
confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

Returns an array reference of 5 numbers. Five limits as expected counts, from the lowest band to the
highest band, with the median in the middle. Throws C<InvalidInput> for inputs outside these limits.
C<NoValue> if a quantile count exceeds 1,000,000, the background CDF is below the smallest normal
value, or the root search fails.

    use Math::RiceMath::PhysStats qw(cls_expected_limits);
    my $result = cls_expected_limits(2.0, 0.95);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 cls_expected_limits_f32

Single-precision form of L</cls_expected_limits>. Uses the same inputs, limits, return structure,
and errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(cls_expected_limits_f32);
    my $result = cls_expected_limits_f32(2.0, 0.95);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 fc_acceptance

Tells you which counts the method accepts when the true signal is C<mu>.

    fc_acceptance($mu, $b, $cl);

C<mu>: the signal mean you test. A finite number from 0 to 10,000,000. C<b>: the expected background
count. A finite number from 0 to 10,000,000. C<cl>: the confidence level, as a fraction (0.9 means
90 percent). A finite number above 0 and below 1. C<mu + b> must be at most 10,000,000.

Returns an array reference of 2 integers. A pair C<[low, high]> of whole counts. Counts between them
are accepted. Throws C<InvalidInput> for inputs outside these limits.

    use Math::RiceMath::PhysStats qw(fc_acceptance);
    my $result = fc_acceptance(2.0, 1.0, 0.9);
    printf "[%s]\n", join q{ }, map { sprintf q{%d}, $_ } @{$result};

=head2 fc_acceptance_f32

Single-precision form of L</fc_acceptance>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(fc_acceptance_f32);
    my $result = fc_acceptance_f32(2.0, 1.0, 0.9);
    printf "[%s]\n", join q{ }, map { sprintf q{%d}, $_ } @{$result};

=head2 fc_interval

Gives you the range of signal values that fit your count C<n> over a background C<b>.

    fc_interval($n, $b, $cl, $step, $mu_max);

C<n>: the number of events you counted. A whole number, 0 to 1,000,000. C<b>: the expected
background count. A finite number from 0 to 10,000,000. C<cl>: the confidence level, as a fraction
(0.9 means 90 percent). A finite number above 0 and below 1. C<step>: the spacing of the signal
values to try. A finite number above 0. C<mu_max>: the largest signal value to try. A finite number,
0 or more. C<mu_max / step> must be at most 1,000,000.

Returns an array reference of 2 numbers. A pair C<[low, high]> of signal values on the grid. Throws
C<InvalidInput> for inputs outside these limits. Each scanned signal plus b must be at most
10,000,000. C<NoValue> if no grid value accepts n, or the last grid value still accepts n.

    use Math::RiceMath::PhysStats qw(fc_interval);
    my $result = fc_interval(3, 1.0, 0.9, 0.01, 15.0);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 fc_interval_f32

Single-precision form of L</fc_interval>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(fc_interval_f32);
    my $result = fc_interval_f32(3, 1.0, 0.9, 0.01, 15.0);
    printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};

=head2 p_value_from_q

Turns a test statistic C<q> into a p-value and a significance.

    p_value_from_q($q);

C<q>: the test statistic. A finite number, 0 or more.

Returns a hash reference C<{ p => ..., z => ... }>. The significance is in standard deviations.
Throws C<InvalidInput> for inputs outside these limits.

    use Math::RiceMath::PhysStats qw(p_value_from_q);
    my $result = p_value_from_q(9.0);
    printf "p = %.10g, z = %.10g\n", @{$result}{qw(p z)};

=head2 p_value_from_q_f32

Single-precision form of L</p_value_from_q>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(p_value_from_q_f32);
    my $result = p_value_from_q_f32(9.0);
    printf "p = %.10g, z = %.10g\n", @{$result}{qw(p z)};

=head2 p_value_q_tilde

Does the same for the one-sided limit statistic, which cannot go below zero signal.

    p_value_q_tilde($q, $mu_over_sigma);

C<q>: the test statistic. A finite number, 0 or more. C<mu_over_sigma>: the tested signal divided by
its spread. A finite number above 0.

Returns a hash reference C<{ p => ..., z => ... }>. The significance is in standard deviations.
Throws C<InvalidInput> for inputs outside these limits. C<NoValue> if the significance is not
finite.

    use Math::RiceMath::PhysStats qw(p_value_q_tilde);
    my $result = p_value_q_tilde(9.0, 1.5);
    printf "p = %.10g, z = %.10g\n", @{$result}{qw(p z)};

=head2 p_value_q_tilde_f32

Single-precision form of L</p_value_q_tilde>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(p_value_q_tilde_f32);
    my $result = p_value_q_tilde_f32(9.0, 1.5);
    printf "p = %.10g, z = %.10g\n", @{$result}{qw(p z)};

=head2 cls_from_q

Gives you CLs from the test statistic of your data and the test statistic of the Asimov data.

    cls_from_q($q, $q_asimov);

C<q>: the test statistic of the data. A finite number, 0 or more. C<q_asimov>: the test statistic of
the Asimov data. A finite number, 0 or more.

Returns a number. CLs, a number from 0 to 1. Throws C<InvalidInput> for inputs outside these limits.
C<NoValue> if the denominator is below the smallest normal value or the ratio is not finite.

    use Math::RiceMath::PhysStats qw(cls_from_q);
    printf "%.10g\n", cls_from_q(4.0, 6.0);

=head2 cls_from_q_f32

Single-precision form of L</cls_from_q>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(cls_from_q_f32);
    printf "%.10g\n", cls_from_q_f32(4.0, 6.0);

=head2 expected_cls_limit

Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate.

    expected_cls_limit($sigma, $cl, $n_sigma);

C<sigma>: the spread of the signal estimate. A finite number above 0. C<cl>: the confidence level,
as a fraction (0.9 means 90 percent). A finite number above 0 and below 1. C<n_sigma>: the band, in
standard deviations from the median (0 is the median). A finite number.

Returns a number. The expected limit, in the unit of C<sigma>. Throws C<InvalidInput> for inputs
outside these limits. C<NoValue> if the intermediate p-value is below the smallest normal value, is
at least 1, or the limit is not finite.

    use Math::RiceMath::PhysStats qw(expected_cls_limit);
    printf "%.10g\n", expected_cls_limit(1.0, 0.95, 0.0);

=head2 expected_cls_limit_f32

Single-precision form of L</expected_cls_limit>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(expected_cls_limit_f32);
    printf "%.10g\n", expected_cls_limit_f32(1.0, 0.95, 0.0);

=head2 li_ma_z

Tells you how strong a signal looks when you count C<n_on> events in the signal region and C<n_off>
in the control region.

    li_ma_z($n_on, $n_off, $alpha);

C<n_on>: the count in the signal region. A whole number, 0 to 1,000,000. C<n_off>: the count in the
control region. A whole number, 0 to 1,000,000. C<alpha>: the ratio of the exposure of the signal
region to that of the control region. A finite number above 0.

Returns a number. The significance in standard deviations. It is 0 when both counts are 0. Throws
C<InvalidInput> for inputs outside these limits. C<NoValue> if the significance is not finite.

    use Math::RiceMath::PhysStats qw(li_ma_z);
    printf "%.10g\n", li_ma_z(30, 100, 0.2);

=head2 li_ma_z_f32

Single-precision form of L</li_ma_z>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(li_ma_z_f32);
    printf "%.10g\n", li_ma_z_f32(30, 100, 0.2);

=head2 onoff_profile_b

Tells you the best fit for the background when the signal is fixed to C<s>.

    onoff_profile_b($n_on, $n_off, $tau, $s);

C<n_on>: the count in the signal region. A whole number, 0 to 1,000,000. C<n_off>: the count in the
control region. A whole number, 0 to 1,000,000. C<tau>: the ratio of the control exposure to the
signal exposure. A finite number above 0. C<s>: the fixed signal count. A finite number, 0 or more.

Returns a number. The fitted background in the signal region, as an expected count. Throws
C<InvalidInput> for inputs outside these limits. Throws C<NoValue> if the result is not finite.

    use Math::RiceMath::PhysStats qw(onoff_profile_b);
    printf "%.10g\n", onoff_profile_b(30, 100, 5.0, 8.0);

=head2 onoff_profile_b_f32

Single-precision form of L</onoff_profile_b>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(onoff_profile_b_f32);
    printf "%.10g\n", onoff_profile_b_f32(30, 100, 5.0, 8.0);

=head2 onoff_q

Gives you the test statistic for a signal C<s> in an on/off search.

    onoff_q($n_on, $n_off, $tau, $s);

C<n_on>: the count in the signal region. A whole number, 0 to 1,000,000. C<n_off>: the count in the
control region. A whole number, 0 to 1,000,000. C<tau>: the ratio of the control exposure to the
signal exposure. A finite number above 0. C<s>: the signal count to test. A finite number, 0 or
more.

Returns a number. The test statistic C<q>, 0 or more. Throws C<InvalidInput> for inputs outside
these limits. C<NoValue> if the profiled background or statistic is not finite, or a positive count
has a nonpositive fitted mean.

    use Math::RiceMath::PhysStats qw(onoff_q);
    printf "%.10g\n", onoff_q(30, 100, 5.0, 8.0);

=head2 onoff_q_f32

Single-precision form of L</onoff_q>. Uses the same inputs, limits, return structure, and errors.
Number inputs round to C<float>; number results widen to Perl numbers. Counts stay C<uint32>.

    use Math::RiceMath::PhysStats qw(onoff_q_f32);
    printf "%.10g\n", onoff_q_f32(30, 100, 5.0, 8.0);

=head2 gross_vitells_p_global

Tells you the chance that a peak this high shows up anywhere in your search range.

    gross_vitells_p_global($q, $n_ref, $q_ref);

C<q>: the test statistic of the peak. A finite number, 0 or more. C<n_ref>: the expected number of
up-crossings at the level C<q_ref>. A finite number, 0 or more. C<q_ref>: the reference level. A
finite number, 0 or more.

Returns a number. The global p-value bound. It is not cut at 1. Throws C<InvalidInput> for inputs
outside these limits. Throws C<NoValue> if the result is not finite.

    use Math::RiceMath::PhysStats qw(gross_vitells_p_global);
    printf "%.10g\n", gross_vitells_p_global(9.0, 2.0, 1.0);

=head2 gross_vitells_p_global_f32

Single-precision form of L</gross_vitells_p_global>. Uses the same inputs, limits, return structure,
and errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(gross_vitells_p_global_f32);
    printf "%.10g\n", gross_vitells_p_global_f32(9.0, 2.0, 1.0);

=head2 trials_factor

Tells you how many times larger the global p-value is than the local one.

    trials_factor($q, $n_ref, $q_ref);

C<q>: the test statistic of the peak. A finite number, 0 or more. C<n_ref>: the expected number of
up-crossings at the level C<q_ref>. A finite number, 0 or more. C<q_ref>: the reference level. A
finite number, 0 or more.

Returns a number. The ratio of the global p-value to the local p-value. Throws C<InvalidInput> for
inputs outside these limits. C<NoValue> if the global bound or ratio is not finite, or the local
p-value is below the smallest normal value.

    use Math::RiceMath::PhysStats qw(trials_factor);
    printf "%.10g\n", trials_factor(9.0, 2.0, 1.0);

=head2 trials_factor_f32

Single-precision form of L</trials_factor>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(trials_factor_f32);
    printf "%.10g\n", trials_factor_f32(9.0, 2.0, 1.0);

=head2 sidak_p_global

Tells you the chance that at least one of several independent trials gives a p-value this small.

    sidak_p_global($p_local, $trials);

C<p_local>: the local p-value. A finite number from 0 to 1. C<trials>: the number of independent
trials. A finite number, 1 or more.

Returns a number. The global p-value, from 0 to 1. Throws C<InvalidInput> for inputs outside these
limits.

    use Math::RiceMath::PhysStats qw(sidak_p_global);
    printf "%.10g\n", sidak_p_global(0.01, 5.0);

=head2 sidak_p_global_f32

Single-precision form of L</sidak_p_global>. Uses the same inputs, limits, return structure, and
errors. Number inputs round to C<float>; number results widen to Perl numbers. Counts stay
C<uint32>.

    use Math::RiceMath::PhysStats qw(sidak_p_global_f32);
    printf "%.10g\n", sidak_p_global_f32(0.01, 5.0);

=head1 ERRORS

A refused native call throws a subclass of L<Math::RiceMath::PhysStats::Error>.
The classes are:

=over 4

=item C<Math::RiceMath::PhysStats::Error::InvalidInput>

An argument is outside its domain.

=item C<Math::RiceMath::PhysStats::Error::NoValue>

Valid arguments have no usable result. For example, a required probability is too small.

=item C<Math::RiceMath::PhysStats::Error::NullPointer>

The C interface received a null output pointer. This indicates an internal fault.

=item C<Math::RiceMath::PhysStats::Error::Panic>

The C interface caught a Rust panic. This indicates an internal fault.

=item C<Math::RiceMath::PhysStats::Error::UnknownError>

The C library returned a status that this module does not know.

=item C<Math::RiceMath::PhysStats::Error::LibraryNotFound>

Discovery could not find the C shared library. C<reason> gives the path and install guidance.
This error has no native status or detail fields.

=back

All subclasses inherit C<new(%fields)>, C<throw(%fields)>, C<message>, and the field
accessors below. C<new> constructs an object. C<throw> dies with that object.
Printing an object calls C<message>, which joins C<kind_name>, C<field>, and C<reason>.
Unset fields return C<undef>.

C<status> is the C status code. C<kind> is its low byte. C<kind_name> is the text name,
such as C<invalid_input>. C<field> names the bad argument. C<reason> gives the cause.
C<position> is the argument position counted from zero; it is C<undef> if no argument is named.
The status is C<kind + 256 * (position + 1)> for a named argument.

C<expected>, C<found>, C<index>, C<expected_value>, and C<found_value> are optional
number fields. They are C<undef> unless the C detail sets their bits.
The current core gives text details only.

A wrong argument count dies with plain text. It does not throw an error object.
Use C<eval> to catch errors. Save C<$@> at once. Check C<ref> and C<isa> before using methods:

    use Math::RiceMath::PhysStats qw(asimov_discovery_z);
    eval { asimov_discovery_z(5, 0); 1 } or do {
        my $error = $@;
        die $error if !ref $error
            || !$error->isa('Math::RiceMath::PhysStats::Error::InvalidInput');
        printf "argument %s: %s\n", $error->field, $error->reason;
    };

=head1 NUMBER TYPES AND ACCURACY

Names without C<_f32> use C<double> (Rust C<f64>). The C<_f32> forms round each
non-count argument to C<float> (Rust C<f32>). They return results widened to Perl numbers.
This conversion does not restore lost digits. Single precision has about 7 decimal digits.
The smallest positive normal values are about C<2.2250738585072014e-308> for C<f64>
and C<1.1754943508222875e-38> for C<f32>.

Counts C<n>, C<n_on>, and C<n_off> use C<uint32> in both forms. Give exact whole
numbers from 0 to 1,000,000, subject to each function's lower bound.
These counts are exact in both float types. The module does not check a Perl value
before FFI conversion. Do not pass negative or fractional counts. Do not rely on
conversion of strings, references, undefined values, or values outside C<uint32> range.
There is no separate string-number API or arbitrary-precision path.

Poisson means are at most 10,000,000. Confidence levels are above 0 and below 1.
Other limits are in each function section. Results are numbers, integer counts,
array references, or hash references, as stated there.

The module returns C library values without change. The C library calls the Rust core.
Tests compare results with the Rust results and high-precision references.
Perl tests replay every generated row and compare values, codes, and error details.
These tests do not guarantee accuracy for every input. The Rust function documentation
gives each function's limits. Near ranking ties, C<_f32> Feldman-Cousins endpoints
can differ by a count or a grid step.

=head1 SEE ALSO

L<Math::RiceMath::PhysStats::Error>, L<Math::RiceMath::PhysStats::FFI>,
L<Math::RiceMath>, L<FFI::Platypus>,
L<https://github.com/ricemath/ricemath-phys-stats/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report faults or ask questions at
L<https://github.com/ricemath/ricemath-phys-stats/issues>.
See the module page at L<https://metacpan.org/pod/Math::RiceMath::PhysStats>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See L<https://justanyone.com>.

=cut
