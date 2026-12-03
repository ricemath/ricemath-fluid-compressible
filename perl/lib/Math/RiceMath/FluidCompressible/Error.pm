package Math::RiceMath::FluidCompressible::Error;

use strict;
use warnings;
use Carp qw(croak);

our $VERSION = '0.1.0';

use overload
    q{""}    => \&message,
    q{bool}  => sub { return 1 },
    fallback => 1;

my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value message);

sub new {
    my ( $class, %arg ) = @_;
    my $self = bless { map { $_ => $arg{$_} } @FIELDS }, $class;
    if ( !defined $self->{message} ) {
        $self->{message} = join q{: }, grep { defined && length } $self->{kind_name},
            $self->{field}, $self->{reason};
    }
    return $self;
}

sub throw {
    my ( $class, %arg ) = @_;
    croak $class->new(%arg);
}

for my $name (@FIELDS) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors from one list
    *{$name} = sub { return $_[0]{$name} };
}

# One subclass for each kind of the C library (the kind code is the number).
our %KIND_CLASS;
for my $row (
    [ 1 => 'InvalidInput' ],
    [ 2 => 'NoValue' ],
    [ 3 => 'NoConvergence' ],
    [ 4 => 'NullPointer' ],
    [ 5 => 'Panic' ],
    [ 6 => 'UnknownError' ],
    [ 0 => 'LibraryNotFound' ]
    )
{
    my ( $kind, $short ) = @{$row};
    my $class = "Math::RiceMath::FluidCompressible::Error::$short";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subclasses from one list
    @{"${class}::ISA"} = (__PACKAGE__);
    $KIND_CLASS{$kind} = $class if $kind;
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidCompressible::Error - exceptions of the compressible flow functions

=head1 DESCRIPTION

Each non-zero code of the C library is thrown as an object of one subclass:
C<::InvalidInput>, C<::NoValue>, C<::NoConvergence>, C<::NullPointer>, C<::Panic> and
C<::UnknownError>. C<::LibraryNotFound> is thrown when the shared library is missing.
The object stringifies to its message.

=head1 METHODS

=head2 throw

Class method. Builds the object from C<key =E<gt> value> pairs and dies with it.

=head2 status

The code of the C call.

=head2 kind

The kind (the low 8 bits of the code).

=head2 kind_name

The name of the kind, from the C library.

=head2 field

The name of the argument that the C library names, or an empty string.

=head2 reason

The text of the reason.

=head2 position

The zero-based argument position, or C<-1> when no argument matches.

=head2 expected

Number field of the detail, or undef when the C library did not set it.

=head2 found

Number field of the detail, or undef when the C library did not set it.

=head2 index

Number field of the detail, or undef when the C library did not set it.

=head2 expected_value

Number field of the detail, or undef when the C library did not set it.

=head2 found_value

Number field of the detail, or undef when the C library did not set it.

=head2 message

The text that the object gives as a string.

=head2 new

Class method. Builds the object without dying.

=cut
