package Math::RiceMath::PhysStats;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::PhysStats - Counting statistics for physics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::PhysStats;

=head1 DESCRIPTION

This distribution provides the foundation for Perl bindings to the RiceMath
physics statistics C library using FFI::Platypus 2.x. Numerical functions will
be added in subsequent binding modules. No functions are exported yet.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
