package Math::RiceMath::PhysStats;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use Exporter qw(import);
use Math::RiceMath::PhysStats::Error;
use Math::RiceMath::PhysStats::FFI qw(ffi check);

our $VERSION = '0.1.0';

# One line for each public function: name, then the names of its arguments.
# A name that starts with n_ is a count (uint32); any other is a real number.
my @TABLE = (
    [qw(asimov_discovery_z s b)],
    [qw(asimov_discovery_z_unc s b sigma_b)],
    [qw(asimov_exclusion_z s b)],
    [qw(normal_sf z)],
    [qw(normal_cdf z)],
    [qw(z_from_p p)],
    [qw(p_value_from_q q)],
    [qw(p_value_q_tilde q mu_over_sigma)],
    [qw(cls_from_q q q_asimov)],
    [qw(expected_cls_limit sigma cl n_sigma)],
    [qw(gross_vitells_p_global q n_ref q_ref)],
    [qw(trials_factor q n_ref q_ref)],
    [qw(sidak_p_global p_local trials)],
    [qw(li_ma_z n_on n_off alpha)],
    [qw(onoff_profile_b n_on n_off tau s)],
    [qw(onoff_q n_on n_off tau s)],
);

# These functions give two values, returned as the hash { p, z }.
my %PAIR = map { $_ => 1 } qw(p_value_from_q p_value_q_tilde);

# Counts are the only integer arguments of this table.
my %COUNT = map { $_ => 1 } qw(n_on n_off);

my $DETAIL = 'record(Math::RiceMath::PhysStats::FFI)*';

sub _make {
    my ( $name, $suffix, @args ) = @_;
    my $type = $suffix ? 'float' : 'double';
    my $pair = $PAIR{$name};
    my @in   = map { $COUNT{$_} ? 'uint32' : $type } @args;
    my $out  = $pair ? "$type\[2]" : "$type*";
    my $call = ffi()->function( "rm_physstats_$name$suffix" => [ @in, $out, $DETAIL ] => 'sint32' );
    my $want = scalar @args;
    return sub {
        croak "$name$suffix needs $want arguments" if @_ != $want;
        my $detail = Math::RiceMath::PhysStats::FFI->new;
        my $value  = $pair ? [ 0, 0 ] : 0;
        check( $call->call( @_, $pair ? $value : \$value, $detail ), $detail );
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

=head1 SYNOPSIS

    use Math::RiceMath::PhysStats qw(asimov_discovery_z p_value_from_q);

    my $z      = asimov_discovery_z( 10, 4 );
    my $result = p_value_from_q(9);    # { p => ..., z => ... }

=head1 DESCRIPTION

This distribution calls the RiceMath physics statistics C library with
FFI::Platypus 2.x. Each function has a twin with the suffix C<_f32> that works
in single precision. A function returns a number; a function that gives a
p-value and a significance returns a hash reference with the keys C<p> and C<z>.
Nothing is exported by default.

=head1 FUNCTIONS

=head2 asimov_discovery_z, asimov_discovery_z_f32

C<asimov_discovery_z(s, b)>: median discovery significance.

=head2 asimov_discovery_z_unc, asimov_discovery_z_unc_f32

C<asimov_discovery_z_unc(s, b, sigma_b)>: the same, with background uncertainty.

=head2 asimov_exclusion_z, asimov_exclusion_z_f32

C<asimov_exclusion_z(s, b)>: median exclusion significance.

=head2 normal_sf, normal_sf_f32

C<normal_sf(z)>: standard normal upper tail.

=head2 normal_cdf, normal_cdf_f32

C<normal_cdf(z)>: standard normal distribution function.

=head2 z_from_p, z_from_p_f32

C<z_from_p(p)>: one-sided Gaussian significance of a p-value.

=head2 p_value_from_q, p_value_from_q_f32

C<p_value_from_q(q)>: half-chi-square p-value and significance, as C<{ p, z }>.

=head2 p_value_q_tilde, p_value_q_tilde_f32

C<p_value_q_tilde(q, mu_over_sigma)>: boundary-adjusted p-value and
significance, as C<{ p, z }>.

=head2 cls_from_q, cls_from_q_f32

C<cls_from_q(q, q_asimov)>: asymptotic CLs ratio.

=head2 expected_cls_limit, expected_cls_limit_f32

C<expected_cls_limit(sigma, cl, n_sigma)>: expected asymptotic CLs upper limit.

=head2 gross_vitells_p_global, gross_vitells_p_global_f32

C<gross_vitells_p_global(q, n_ref, q_ref)>: Gross-Vitells global p-value bound.

=head2 trials_factor, trials_factor_f32

C<trials_factor(q, n_ref, q_ref)>: Gross-Vitells trials factor.

=head2 sidak_p_global, sidak_p_global_f32

C<sidak_p_global(p_local, trials)>: Sidak global p-value.

=head2 li_ma_z, li_ma_z_f32

C<li_ma_z(n_on, n_off, alpha)>: signed Li-Ma on/off significance.

=head2 onoff_profile_b, onoff_profile_b_f32

C<onoff_profile_b(n_on, n_off, tau, s)>: profiled background of the on/off model.

=head2 onoff_q, onoff_q_f32

C<onoff_q(n_on, n_off, tau, s)>: on/off profile likelihood-ratio statistic.

=head1 ERRORS

A call that the C library refuses throws an object of a subclass of
L<Math::RiceMath::PhysStats::Error>: C<InvalidInput>, C<NoValue>,
C<NullPointer>, C<Panic> or C<UnknownError>. The object has the fields
C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, C<position> and the
number fields that the C detail sets. A call with the wrong number of
arguments dies with a message. When the library file is missing, loading the
module throws C<Math::RiceMath::PhysStats::Error::LibraryNotFound>.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
