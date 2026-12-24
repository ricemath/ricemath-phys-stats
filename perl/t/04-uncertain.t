package main;
use 5.020;
use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
use autodie                   qw(open close);
use FindBin                   qw($Bin);
use Math::RiceMath::PhysStats qw(asimov_discovery_z normal_sf discovery_p_value discovery_count);

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";

sub caught {
    my ($code) = @_;
    my @warn;
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $result = eval { $code->() };
    return ( $result, $@, \@warn );
}

# Given plain calls, when the same calls run, then the results are plain numbers and errors stay.
my $plain = asimov_discovery_z( 10, 100 );
is( ref( \$plain ), 'SCALAR', 'plain call returns a number' );
my ( undef, $plain_err ) = caught( sub { asimov_discovery_z( 1, 0 ) } );
like( "$plain_err", qr/invalid_input/xms, 'plain error is unchanged' );

# Given the reference file, when records give each input, then value and gradient agree.
open my $fh, '<', "$Bin/../../tests/data/uncertain_reference.tsv";
my @lines = <$fh>;
close $fh;
my $checked = 0;
for my $line (@lines) {
    next if $line =~ /\A\#/xms;
    chomp $line;
    my ( $name, $output, $inputs, $value, $gradient ) = split /\t/xms, $line;
    next if $name ne 'asimov_discovery_z' && $name ne 'normal_sf';
    next if $output != 0;
    my @grad = split /;/xms, $gradient;
    my @args = map { { value => $_, std_dev => 0.01 } } split /;/xms, $inputs;
    my $r    = Math::RiceMath::PhysStats->can($name)->(@args);
    ok( abs( $r->{value} - $value ) <= 1e-9 * ( 1 + abs $value ), "$name value" );

    for my $i ( 0 .. $#grad ) {
        ok( abs( $r->{gradient}[$i] - $grad[$i] ) <= 1e-9 * ( 1 + abs $grad[$i] ),
            "$name gradient $i" );
    }
    $checked++;
}
ok( $checked > 0, 'reference rows were checked' );

# Given exact records, when the function runs, then the deviation is zero and bits equal plain.
my $exact = asimov_discovery_z( { value => 10, std_dev => 0 }, { value => 100, std_dev => 0 } );
is( $exact->{std_dev}, 0,      'all-exact inputs give zero deviation' );
is( $exact->{value},   $plain, 'nominal equals the plain result' );

# Given bad input, when the function runs, then the error names the reason.
for my $bad ( -1, 9**9**9, 'nan' ) {
    my ( undef, $err )
        = caught( sub { asimov_discovery_z( 10, { value => 100, std_dev => $bad } ) } );
    is( $err->field, 'std_dev', "std_dev $bad names std_dev" );
}
my $fake = bless {}, 'RiceMath::Uncertain';
my ( undef, $oops ) = caught( sub { asimov_discovery_z( 10, $fake ) } );
like( $oops->reason, qr/correlation/xms, 'Uncertain object is rejected for lost correlation' );

# Given an interval outside the range, then the result is complete and carp emits near_limit.
my ( $near, undef, $warn )
    = caught( sub { asimov_discovery_z( 10, { value => 1, std_dev => 0.8 } ) } );
ok( defined $near, 'full result returned' );
like( "@{$warn}", qr/near_limit:\sb/xms, 'near_limit names the input' );

# Given a function with a count output, then it has no measured form.
my ( undef, $nocount ) = caught( sub { discovery_count( 10, { value => 3, std_dev => 1 } ) } );
ok( $nocount, 'discovery_count has no measured form' );

# Given a function with two outputs, then the outputs are array references.
my $pair = discovery_p_value( 15, { value => 10, std_dev => 1 } );
is( scalar @{ $pair->{value} }, 2, 'two outputs' );
my $tail = normal_sf( { value => 1, std_dev => 0.1 } );
ok( defined $tail->{std_dev}, 'one-input function gives std_dev' );
done_testing();
1;
