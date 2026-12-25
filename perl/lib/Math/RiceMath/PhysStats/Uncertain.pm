package Math::RiceMath::PhysStats::Uncertain;
use 5.020;
use strict;
use warnings;
use Carp         qw(carp);
use Scalar::Util qw(blessed looks_like_number);
use Exporter     qw(import);
use Math::RiceMath::PhysStats::Error;
use Math::RiceMath::PhysStats::FFI qw(ffi check);
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(measured propagate);

my $ERROR           = 'Math::RiceMath::PhysStats::Error';
my $NOTE_NEAR_LIMIT = 1;
my $NOTE_LOST       = 2;
my $KIND_MASK       = 255;
my $DETAIL          = 'record(Math::RiceMath::PhysStats::FFI)*';
my %COUNT           = map { $_ => 1 } qw(n n_on n_off k);

sub _bad {
    my ( $field, $reason, $position ) = @_;
    return "${ERROR}::InvalidInput"->throw(
        kind_name => 'invalid_input',
        field     => $field,
        reason    => $reason,
        position  => $position,
    );
}

sub _is_uncertain_object {
    my ($item) = @_;
    return blessed($item) && ( $item->can('nominal') || ref($item) =~ /Uncertain/xms );
}

# Turn one argument into [value, std_dev, is_record].
sub measured {
    my ( $name, $position, $item ) = @_;
    if ( _is_uncertain_object($item) ) {
        return _bad(
            $name,
            'RiceMath Uncertain objects are rejected: their correlation would be lost; '
                . 'pass { value => ..., std_dev => ... } and use the gradient for correlated inputs',
            $position
        );
    }
    if ( ref $item ) {
        return _bad( $name, 'a record must be a hash reference { value, std_dev }', $position )
            if ref $item ne 'HASH';
        for my $key ( sort keys %{$item} ) {
            return _bad( $name, "unknown record key $key", $position )
                if $key ne 'value' && $key ne 'std_dev';
        }
        my ( $value, $dev ) = @{$item}{qw(value std_dev)};
        return _bad( $name, 'record needs value and std_dev', $position )
            if !defined $value || !defined $dev;
        return _bad( $name, 'value must be a number', $position )
            if ref $value || !looks_like_number($value);
        return _bad( 'std_dev', 'std_dev must be a finite number, 0 or more', $position )
            if ref $dev
            || !looks_like_number($dev)
            || $dev != $dev
            || $dev < 0
            || $dev == 9**9**9;
        return [ $value, $dev, 1 ];
    }
    return _bad( $name, 'value must be a number', $position )
        if !defined $item || !looks_like_number($item);
    return [ $item, 0, 0 ];
}

# $name: function name, $suffix: '' or '_f32', $params: names, $outputs: number of results.
sub propagate {
    my ( $name, $suffix, $params, $outputs, @args ) = @_;
    my $f32    = $suffix ? 1       : 0;
    my $pack   = $f32    ? 'f'     : 'd';
    my $outfmt = $f32    ? 'f f l' : 'd d l x4';
    my $outlen = $f32    ? 12      : 24;
    my ( @counts, @items, @names );
    for my $i ( 0 .. $#{$params} ) {
        my $param = $params->[$i];
        if ( $COUNT{$param} ) {
            return _bad( $param, 'a count must be a plain number', $i ) if ref $args[$i];
            push @counts, $args[$i];
            next;
        }
        push @items, measured( $param, $i, $args[$i] );
        push @names, $param;
    }
    require FFI::Platypus::Buffer;
    my $count  = scalar @items;
    my $values = pack "$pack*", map { $_->[0] } @items;
    my $devs   = pack "$pack*", map { $_->[1] } @items;
    my $out    = "\0" x ( $outlen * $outputs );
    my $grad   = "\0" x ( ( $f32 ? 4 : 8 ) * $count * $outputs );
    my ($vp)   = FFI::Platypus::Buffer::scalar_to_buffer($values);
    my ($dp)   = FFI::Platypus::Buffer::scalar_to_buffer($devs);
    my ($op)   = FFI::Platypus::Buffer::scalar_to_buffer($out);
    my ($gp)   = FFI::Platypus::Buffer::scalar_to_buffer($grad);
    my $call   = ffi()->function(
        "rm_phys_stats_${name}${suffix}_propagate" => [
            ( map {'uint32'} @counts ), 'opaque', 'opaque', 'opaque',
            'opaque', 'opaque', $DETAIL
        ] => 'sint32'
    );
    my $detail = Math::RiceMath::PhysStats::FFI->new;
    check( $call->call( @counts, $vp, $dp, undef, $op, $gp, $detail ), $detail );
    my $note_text = ffi()->function( rm_phys_stats_note_text => ['sint32'] => 'string' );
    my ( @value, @dev, @gradient, %lost, %warned );
    my @row = unpack( join( q{ }, ($outfmt) x $outputs ), $out );
    my @all = unpack( "$pack*",                           $grad );

    for my $k ( 0 .. $outputs - 1 ) {
        my ( $v, $s, $note ) = @row[ 3 * $k .. 3 * $k + 2 ];
        my $kind = $note & $KIND_MASK;
        if ( $kind == $NOTE_LOST ) {
            $lost{$k} = $note_text->call($note);
            ( $v, $s ) = ( undef, undef );
            push @gradient, undef;
        }
        else {
            if ( $kind == $NOTE_NEAR_LIMIT ) {
                my $position = $note >> 8;
                if ( $position >= 1 && $position <= $count && !$warned{$position}++ ) {
                    carp "near_limit: $names[$position - 1]: the two-standard-deviation "
                        . 'interval leaves its range or reaches a corner; the result is complete';
                }
            }
            push @gradient, [ @all[ $k * $count .. $k * $count + $count - 1 ] ];
        }
        push @value, $v;
        push @dev,   $s;
    }
    my %result
        = $outputs == 1
        ? ( value => $value[0], std_dev => $dev[0], gradient => $gradient[0] )
        : ( value => \@value, std_dev => \@dev, gradient => \@gradient );
    $result{unavailable} = \%lost;
    return \%result;
}

1;
__END__

=head1 NAME

Math::RiceMath::PhysStats::Uncertain - Internal measured-input path of Math::RiceMath::PhysStats

=head1 DESCRIPTION

A function of L<Math::RiceMath::PhysStats> calls C<propagate> only when an argument is a reference.
An argument is a number or C<< { value => 1.5, std_dev => 0.2 } >>. The result is a hash reference
with C<value>, C<std_dev>, C<gradient> and C<unavailable>. A function with several outputs gives array
references in output order. A lost output is C<undef> and C<unavailable> maps its index to the reason.
Inputs are independent. A RiceMath Uncertain object throws C<InvalidInput>, because its correlation is lost.
A two-standard-deviation interval that leaves a range gives a C<carp> warning that starts with C<near_limit>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
