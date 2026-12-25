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

# Each row kind gives the call: the arguments of the row in, the numbers out.
my %CALL = (
    beta_cdf       => sub { return [ beta_cdf(@_) ] },
    beta_quantile  => sub { return [ beta_quantile(@_) ] },
    median         => sub { return [ fraction_median_bayes(@_) ] },
    bayes          => sub { return fraction_interval_bayes(@_) },
    exact          => sub { return fraction_interval_exact(@_) },
    wilson         => sub { return fraction_interval_wilson(@_) },
    cash           => sub { return [ cash( list( $_[0] ), list( $_[1] ) ) ] },
    cstat          => sub { return [ cstat( list( $_[0] ), list( $_[1] ) ) ] },
    cstat_expected => sub { return cstat_expected( list( $_[0] ) ) },
    wstat => sub { return [ wstat( list( $_[0] ), list( $_[1] ), $_[2], list( $_[3] ) ) ] },
);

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
    next if !$CALL{$kind};
    my @v   = split /\s+/xms, $vals;
    my $got = $CALL{$kind}->( split /[|]/xms, $args );
    $seen{$kind}++;
    my $same = @{$got} == @v;
    for my $index ( 0 .. $#v ) {
        $same &&= near( $got->[$index], $v[$index] );
    }
    ok( $same, "$kind $args" );
}
is( [ sort keys %seen ], [ sort keys %CALL ], 'reference rows for every kind' );

# Given a single-precision call, when it runs, then it has the shape of the double form.
is( scalar @{ fraction_interval_wilson_f32( 3, 10, 0.9 ) }, 2, 'wilson f32 pair' );
is( scalar @{ cstat_expected_f32( [55] ) },                 2, 'cstat_expected f32 pair' );
ok( abs( beta_cdf_f32( 0.3, 1, 1 ) - 0.3 ) < 1e-6, 'beta_cdf f32' );
ok( abs( cash_f32( [ 3, 0 ], [ 2.5, 1.25 ] ) - cash( [ 3, 0 ], [ 2.5, 1.25 ] ) ) < 1e-4,
    'cash f32' );

# Given an invalid input, when called, then InvalidInput is thrown.
my $invalid = ['Math::RiceMath::PhysStats::Error::InvalidInput'];
my %BAD     = (
    'beta_cdf x 2'     => sub { return beta_cdf( 2, 1, 1 ) },
    'wilson k above n' => sub { return fraction_interval_wilson( 9, 4, 0.5 ) },
    'exact cl 1'       => sub { return fraction_interval_exact( 1, 2, 1 ) },
    'bayes prior 0'    => sub { return fraction_interval_bayes( 1, 2, 0.9, 0, 1 ) },
    'median k above n' => sub { return fraction_median_bayes( 3, 2, 1, 1 ) },
    'cash length'      => sub { return cash( [ 1, 2 ],    [1.0] ) },
    'cash count'       => sub { return cash( [1_000_001], [1.0] ) },
    'cstat_expected 0' => sub { return cstat_expected( [0.0] ) },
    'wstat tau 0'      => sub { return wstat( [1], [1], 0, [0.0] ) },
);
for my $label ( sort keys %BAD ) {
    isa_ok( dies( $BAD{$label} ), $invalid, $label );
}
like( dies( sub { cash_f32( [1] ) } ), qr/needs\s2\sarguments/xms, 'argument count' );
done_testing();
1;
