package main;
use 5.020;
use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
use autodie qw(chdir);
use Archive::Tar;
use Carp               qw(croak);
use ExtUtils::Manifest qw(maniread);
use File::Copy         qw(copy);
use File::Basename     qw(dirname);
use File::Path         qw(make_path);
use File::Spec;
use File::Temp                qw(tempdir);
use FindBin                   qw($Bin);
use Math::RiceMath::PhysStats ();

my ($make) = grep { -f $_ && -x _ } map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
plan( skip_all => 'make is not installed' ) if !$make;

# Given the dist, when packaged in a temporary copy, then the checkout stays untouched.
my $source   = File::Spec->rel2abs("$Bin/..");
my $manifest = maniread("$source/MANIFEST");
for my $file (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( exists $manifest->{$file}, "MANIFEST includes $file" );
}
my $temp = tempdir( CLEANUP => 1, TMPDIR => 1 );
for my $file ( sort keys %{$manifest} ) {
    my $dest = File::Spec->catfile( $temp, $file );
    make_path( dirname($dest) );
    copy( "$source/$file", $dest ) or croak "copy $file: $!";
}
chdir $temp;
local $SIG{ALRM} = sub { croak "distribution check exceeded 50 seconds" };
alarm 50;
is( system( $^X,   'Makefile.PL' ), 0, 'perl Makefile.PL succeeds' );
is( system( $make, 'distcheck' ),   0, 'make distcheck succeeds' );
is( system( $make, 'dist' ),        0, 'make dist succeeds' );
my $archive = 'Math-RiceMath-PhysStats-' . $Math::RiceMath::PhysStats::VERSION . '.tar.gz';
ok( -s $archive, 'distribution tarball exists' );
my $tar     = Archive::Tar->new( $archive, 1 );
my @members = $tar->list_files;

for my $file ( sort keys %{$manifest} ) {
    ok( scalar( grep {m{/\Q$file\E\z}xms} @members ), "tarball contains $file" );
}
alarm 0;
chdir $source;
done_testing();
1;
