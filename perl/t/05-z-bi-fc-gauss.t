package main;
use 5.020;
use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
use autodie                   qw(open close);
use FindBin                   qw($Bin);
use Math::RiceMath::PhysStats qw(
    onoff_p_bi onoff_z_bi onoff_p_bi_f32 fc_gauss_acceptance fc_gauss_interval
    fc_gauss_interval_sigma fc_gauss_interval_f32
);

# Given the reference rows of tests/data, when each function is called, then it agrees to the Rust tolerance.
my $FILE = "$Bin/../../tests/data/z_bi_fc_gauss.tsv";
plan( skip_all => 'repository checkout required' ) if !-f $FILE;

sub near {
    my ( $got, $want ) = @_;
    my $scale = abs($want) > 1 ? abs($want) : 1;
    return abs( $got - $want ) <= 1e-10 * $scale;
}

open my $fh, '<', $FILE;
my @lines;
while ( my $row = <$fh> ) {
    chomp $row;
    push @lines, $row if $row !~ /\A\#/xms;
}
close $fh;
my $rows = 0;
for my $line (@lines) {
    my ( $kind, $args, $vals ) = split /\t/xms, $line;
    my @a = split /[|]/xms, $args;
    my @v = split /\s+/xms, $vals;
    $rows++;
    if ( $kind eq 'zbi' ) {
        my $p = onoff_p_bi(@a);
        ok( abs( $p - $v[0] ) <= 1e-11 * abs( $v[0] ), "onoff_p_bi @a" );
        if ( $a[0] == 0 ) {
            isa_ok(
                dies( sub { onoff_z_bi(@a) } ),
                ['Math::RiceMath::PhysStats::Error::NoValue'],
                "onoff_z_bi @a"
            );
        }
        else {
            my $z = onoff_z_bi(@a);
            ok( abs( $z - $v[1] ) <= 1e-11 * ( abs( $v[1] ) > 1 ? abs( $v[1] ) : 1 ),
                "onoff_z_bi @a" );
        }
    }
    elsif ( $kind eq 'fcacc' ) {
        my $r = fc_gauss_acceptance(@a);
        ok( near( $r->[0], $v[0] ) && near( $r->[1], $v[1] ), "fc_gauss_acceptance @a" );
    }
    elsif ( $kind eq 'fcint' ) {
        my $r = fc_gauss_interval(@a);
        ok( near( $r->[0], $v[0] ) && near( $r->[1], $v[1] ), "fc_gauss_interval @a" );
        my $s = fc_gauss_interval_sigma( 2 * $a[0], 2, $a[1] );
        ok( near( $s->[1], 2 * $r->[1] ), "fc_gauss_interval_sigma @a" );
        is( scalar @{ fc_gauss_interval_f32(@a) }, 2, "f32 form @a" );
    }
}
ok( $rows > 100, 'rows read' );

# Given an invalid input, when called, then InvalidInput is thrown.
isa_ok(
    dies( sub { onoff_p_bi( 3, 3, 0 ) } ),
    ['Math::RiceMath::PhysStats::Error::InvalidInput'],
    'tau 0'
);
isa_ok( dies( sub { fc_gauss_interval( 1, 2 ) } ),
    ['Math::RiceMath::PhysStats::Error::InvalidInput'], 'cl 2' );
isa_ok(
    dies( sub { fc_gauss_interval_sigma( 1, 0, 0.9 ) } ),
    ['Math::RiceMath::PhysStats::Error::InvalidInput'],
    'sigma 0'
);
like( dies( sub { onoff_p_bi_f32( 1, 1 ) } ), qr/needs\s3\sarguments/xms, 'argument count' );
done_testing();
1;
