package main;
use 5.020;
use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
use autodie                   qw(open close);
use FindBin                   qw($Bin);
use Math::RiceMath::PhysStats qw(
    beta_cdf beta_quantile fraction_interval_bayes fraction_median_bayes fraction_interval_exact
    fraction_interval_wilson cash cstat cstat_expected wstat cash_f32 beta_cdf_f32
    fraction_interval_wilson_f32 cstat_expected_f32
);

# Given the reference rows of tests/data, when each function is called, then it agrees to the Rust tolerance.
my $FILE = "$Bin/../../tests/data/fraction_cash.tsv";
plan( skip_all => 'repository checkout required' ) if !-f $FILE;

sub near {
    my ( $got, $want ) = @_;
    my $scale = abs($want) > 1 ? abs($want) : 1;
    return abs( $got - $want ) <= 1e-9 * $scale + 1e-14;
}

sub list {
    my ($text) = @_;
    return [ split /\s+/xms, $text ];
}

open my $fh, '<', $FILE;
my @lines;
while ( my $row = <$fh> ) {
    chomp $row;
    push @lines, $row if $row !~ /\A\#/xms;
}
close $fh;
my %seen;
for my $line (@lines) {
    my ( $kind, $args, $vals ) = split /\t/xms, $line;
    my @a = split /[|]/xms, $args;
    my @v = split /\s+/xms, $vals;
    $seen{$kind}++;
    if ( $kind eq 'beta_cdf' ) {
        ok( near( beta_cdf(@a), $v[0] ), "beta_cdf $args" );
    }
    elsif ( $kind eq 'beta_quantile' ) {
        ok( near( beta_quantile(@a), $v[0] ), "beta_quantile $args" );
    }
    elsif ( $kind eq 'median' ) {
        ok( near( fraction_median_bayes(@a), $v[0] ), "fraction_median_bayes $args" );
    }
    elsif ( $kind eq 'bayes' || $kind eq 'exact' || $kind eq 'wilson' ) {
        my $code
            = $kind eq 'bayes' ? \&fraction_interval_bayes
            : $kind eq 'exact' ? \&fraction_interval_exact
            :                    \&fraction_interval_wilson;
        my $r = $code->(@a);
        ok( near( $r->[0], $v[0] ) && near( $r->[1], $v[1] ), "fraction_interval_$kind $args" );
    }
    elsif ( $kind eq 'cash' || $kind eq 'cstat' ) {
        my $code = $kind eq 'cash' ? \&cash : \&cstat;
        ok( near( $code->( list( $a[0] ), list( $a[1] ) ), $v[0] ), "$kind $args" );
    }
    elsif ( $kind eq 'cstat_expected' ) {
        my $r = cstat_expected( list( $a[0] ) );
        ok( near( $r->[0], $v[0] ) && near( $r->[1], $v[1] ), "cstat_expected $args" );
    }
    elsif ( $kind eq 'wstat' ) {
        my $w = wstat( list( $a[0] ), list( $a[1] ), $a[2], list( $a[3] ) );
        ok( near( $w, $v[0] ), "wstat $args" );
    }
}
for my $kind (qw(beta_cdf beta_quantile median bayes exact wilson cash cstat cstat_expected wstat))
{
    ok( $seen{$kind}, "reference rows for $kind" );
}

# Given a single-precision call, when it runs, then it has the shape of the double form.
is( scalar @{ fraction_interval_wilson_f32( 3, 10, 0.9 ) }, 2, 'wilson f32 pair' );
is( scalar @{ cstat_expected_f32( [55] ) },                 2, 'cstat_expected f32 pair' );
ok( near( beta_cdf_f32( 0.3, 1, 1 ), 0.3 ) || abs( beta_cdf_f32( 0.3, 1, 1 ) - 0.3 ) < 1e-6,
    'beta_cdf f32' );
ok( abs( cash_f32( [ 3, 0 ], [ 2.5, 1.25 ] ) - cash( [ 3, 0 ], [ 2.5, 1.25 ] ) ) < 1e-4,
    'cash f32' );

# Given an invalid input, when called, then InvalidInput is thrown.
my $invalid = ['Math::RiceMath::PhysStats::Error::InvalidInput'];
isa_ok( dies( sub { beta_cdf( 2, 1, 1 ) } ),                        $invalid, 'beta_cdf x 2' );
isa_ok( dies( sub { fraction_interval_wilson( 9, 4, 0.5 ) } ),      $invalid, 'wilson k above n' );
isa_ok( dies( sub { fraction_interval_exact( 1, 2, 1 ) } ),         $invalid, 'exact cl 1' );
isa_ok( dies( sub { fraction_interval_bayes( 1, 2, 0.9, 0, 1 ) } ), $invalid, 'bayes prior 0' );
isa_ok( dies( sub { fraction_median_bayes( 3, 2, 1, 1 ) } ),        $invalid, 'median k above n' );
isa_ok( dies( sub { cash( [ 1, 2 ], [1.0] ) } ),                    $invalid, 'cash length' );
isa_ok( dies( sub { cash( [1_000_001], [1.0] ) } ),                 $invalid, 'cash count' );
isa_ok( dies( sub { cstat_expected( [0.0] ) } ),                    $invalid, 'cstat_expected 0' );
isa_ok( dies( sub { wstat( [1], [1], 0, [0.0] ) } ),                $invalid, 'wstat tau 0' );
like( dies( sub { cash_f32( [1] ) } ), qr/needs\s2\sarguments/xms, 'argument count' );
done_testing();
1;
