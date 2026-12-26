package main;
use 5.020;
use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
use autodie                   qw(open close);
use FindBin                   qw($Bin);
use Math::RiceMath::PhysStats qw(count_ratio_interval hardness_ratio_interval count_ratio_interval_f32);

# Given the oracle rows of tests/data/count_ratio.tsv, when each limit is read, then it agrees to the
# Rust tolerance, and a limit that does not exist is undef with the kind absent_limit.
my $FILE = "$Bin/../../tests/data/count_ratio.tsv";
plan( skip_all => 'repository checkout required' ) if !-f $FILE;

sub near {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 + 1e-9 * abs($want);
}

open my $fh, '<', $FILE;
my @lines;
while ( my $row = <$fh> ) {
    chomp $row;
    push @lines, $row if $row !~ /\A\#/xms;
}
close $fh;
my ( $rows, $absent ) = ( 0, 0 );
for my $line (@lines) {
    my ( $kind, $args, $vals ) = split /\t/xms, $line;
    my @a = split /[|]/xms, $args;
    my @v = split /\s+/xms, $vals;
    push @a, 1, 1 if @a == 6;
    my $r = $kind eq 'ratio' ? count_ratio_interval(@a) : hardness_ratio_interval(@a);
    $rows++;
    ok( near( $r->{lower}, $v[0] ), "$kind lower $args" );
    if ( $v[1] eq 'none' ) {
        $absent++;
        is( $r->{upper}, undef,          "$kind upper is undef $args" );
        is( $r->{kind},  'absent_limit', "$kind kind $args" );
    }
    else {
        ok( near( $r->{upper}, $v[1] ), "$kind upper $args" );
        is( $r->{kind}, 'ok', "$kind kind ok $args" );
    }
}
ok( $rows > 0 && $absent > 0, 'rows and absent rows were replayed' );

my $single = count_ratio_interval_f32( 3, 0, 1, 1, 0.9, 'wilson', 1, 1 );
is( $single->{upper}, undef, 'single precision: absent upper limit is undef' );
my $hard = hardness_ratio_interval( 3, 0, 1, 1, 0.9, 'exact', 1, 1 );
is( $hard->{upper}, 1, 'hardness upper limit is 1' );
isa_ok(
    dies( sub { count_ratio_interval( 0, 0, 1, 1, 0.9, 'exact', 1, 1 ) } ),
    ['Math::RiceMath::PhysStats::Error::InvalidInput'], 'both counts 0'
);
isa_ok(
    dies( sub { count_ratio_interval( 1, 1, 1, 1, 0.9, 'other', 1, 1 ) } ),
    ['Math::RiceMath::PhysStats::Error::InvalidInput'], 'bad method name'
);
done_testing();
1;
