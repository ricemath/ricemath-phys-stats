package Math::RiceMath::PhysStats;
use 5.020;
use strict;
use warnings;
use Carp     qw(croak);
use Exporter qw(import);
use Math::RiceMath::PhysStats::Error;
use Math::RiceMath::PhysStats::FFI qw(ffi check);
our $VERSION = '0.1.1';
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

Math::RiceMath::PhysStats - Counting statistics for physics through the RiceMath C library

=head1 DESCRIPTION

Calls the RiceMath C library with FFI::Platypus; C<_f32> twins use single precision.
Functions return numbers, except C<p_value_from_q> and C<p_value_q_tilde>, which
return hash references with keys C<p> and C<z>, and C<cls_values>, C<cls_expected_limits>,
C<discovery_p_value>, C<fc_acceptance>, C<fc_interval> and C<central_interval>, which
return array references. Nothing is exported by default.

=head1 FUNCTIONS

Each name below has an C<_f32> twin; the arguments are in the brackets.

=head2 asimov_discovery_z(s, b), asimov_discovery_z_unc(s, b, sigma_b), asimov_exclusion_z(s, b)

Return median discovery or exclusion significance, with optional background uncertainty.

=head2 normal_sf(z), normal_cdf(z), z_from_p(p)

Return the normal upper tail, cumulative probability, or one-sided significance.

=head2 p_value_from_q(q), p_value_q_tilde(q, mu_over_sigma), cls_from_q(q, q_asimov), expected_cls_limit(sigma, cl, n_sigma)

Return asymptotic probabilities and significances, a CLs ratio, or an expected limit.

=head2 gross_vitells_p_global(q, n_ref, q_ref), trials_factor(q, n_ref, q_ref), sidak_p_global(p_local, trials)

Return the global probability bound, trials factor, or Sidak global probability.

=head2 li_ma_z(n_on, n_off, alpha), onoff_profile_b(n_on, n_off, tau, s), onoff_q(n_on, n_off, tau, s)

Return signed Li-Ma significance, profiled background, or the likelihood-ratio statistic.

=head2 poisson_pmf(n, mu), poisson_cdf(n, mu), poisson_sf(n, mu)

Return the Poisson probability mass, distribution function, or upper tail above n.

=head2 cls_values(n, s, b), cls_upper_limit(n, b, cl), cls_expected_limits(b, cl)

Return three CLs values, the CLs upper limit on the signal, or five expected limits.

=head2 discovery_p_value(n, b), lr_discovery_z(n, b), discovery_count(b, z)

Return the counting p-value and significance, the likelihood-ratio significance, or the smallest count.

=head2 fc_acceptance(mu, b, cl), fc_interval(n, b, cl, step, mu_max)

Return the Feldman-Cousins acceptance counts or the Feldman-Cousins interval.

=head2 upper_limit(n, cl), lower_limit(n, cl), central_interval(n, cl)

Return the classical Poisson upper limit, lower limit, or central interval.

=head1 ERRORS

A refused call throws a subclass of L<Math::RiceMath::PhysStats::Error> with
the fields of the C detail. A wrong argument count dies with a message. A
missing library throws C<Math::RiceMath::PhysStats::Error::LibraryNotFound>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
