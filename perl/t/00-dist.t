package main;

use 5.020;
use strict;
use warnings;

require Test2::V0;
Test2::V0->import;
use autodie            qw(chdir close open);
use ExtUtils::Manifest qw(maniread);
use File::Find         qw(find);
use FindBin            qw($Bin);
use version            ();

chdir "$Bin/..";

# Given the dist, when its manifest is checked, then both file sets agree.
my $manifest = maniread('MANIFEST');
my @files;
find(
    {   wanted => sub {
            return if !-f $File::Find::name;
            ( my $name = $File::Find::name ) =~ s{\A[.]/}{}xms;
            return if $name =~ m{\Ablib/}xms;
            return if $name =~ m{\A(?:Makefile|pm_to_blib)\z}xms;
            return if $name =~ m{\A(?:MY)?META[.](?:yml|json)\z}xms;
            push @files, $name;
        },
        no_chdir => 1,
    },
    '.',
);
my @listed = grep { !/\A(?:MY)?META[.](?:yml|json)\z/xms } keys %{$manifest};
is( [ sort @files ], [ sort @listed ], 'MANIFEST lists every distribution file' );
for my $name ( sort keys %{$manifest} ) {
    ok( -f $name, "manifest entry exists: $name" );
}

# Given Cargo metadata, when the module loads, then its version agrees.
require Math::RiceMath::PhysStats;
pass('module loads');
ok( version::is_strict($Math::RiceMath::PhysStats::VERSION), 'strict CPAN version' );
if ( -f '../Cargo.toml' ) {
    open my $cargo, '<', '../Cargo.toml';
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo;
    ok( defined $version, 'Cargo version found' );
    is( $Math::RiceMath::PhysStats::VERSION =~ s/\Av//xmsr, $version, 'version matches Cargo.toml' );

}

done_testing();

1;
