package Math::RiceMath::PhysStats::Error;

use 5.020;
use strict;
use warnings;

use overload
    q{""}    => sub { return $_[0]->message },
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position expected found index
    expected_value found_value);
my @KINDS = qw(InvalidInput NoValue NullPointer Panic UnknownError LibraryNotFound);

## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors and subclasses come from tables
{
    no strict 'refs';
    for my $name (@FIELDS) {
        *{ __PACKAGE__ . "::$name" } = sub { return $_[0]{$name} };
    }
    for my $kind (@KINDS) {
        @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__);
    }
}
## use critic

sub new {
    my ( $class, %args ) = @_;
    return bless {%args}, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    die $class->new(%args);    ## no critic (ErrorHandling::RequireCarping) -- throws an object
}

sub message {
    my ($self) = @_;
    my @parts = grep { defined $_ && length $_ } @{$self}{qw(kind_name field reason)};
    return join ': ', @parts;
}

1;

__END__

=head1 NAME

Math::RiceMath::PhysStats::Error - Exceptions of Math::RiceMath::PhysStats

=head1 SYNOPSIS

    use Math::RiceMath::PhysStats qw(normal_sf);
    my $value = eval { normal_sf('x') };
    if ( ref $@ && $@->isa('Math::RiceMath::PhysStats::Error::InvalidInput') ) {
        print $@->field, "\n";
    }

=head1 DESCRIPTION

Every call of the C library that returns a non-zero status throws an object of
this class or of one of its subclasses. The object stringifies to its message.

=head1 SUBCLASSES

C<Math::RiceMath::PhysStats::Error::InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> and C<UnknownError> (one for each kind of the C library), and
C<LibraryNotFound> (the library file is missing).

=head1 METHODS

=head2 new

Make an error object from named fields.

=head2 throw

Make an error object from named fields and die with it.

=head2 message

The text of the object: kind name, field and reason.

=head2 status

The raw status code of the C call.

=head2 kind

The kind number (the low byte of the status).

=head2 kind_name

The name of the kind from the C library.

=head2 field

The name of the argument that caused the error, or an empty text.

=head2 reason

The reason text of the C detail.

=head2 position

The zero-based position of the argument, or undef.

=head2 expected

=head2 found

=head2 index

=head2 expected_value

=head2 found_value

The number fields of the C detail. Each one is undef when the C library did
not set it.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
