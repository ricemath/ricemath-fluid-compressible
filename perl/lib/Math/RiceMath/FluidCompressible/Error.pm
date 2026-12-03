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
    my $self = bless { %arg }, $class;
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
my $kind = 0;
for my $short (qw(LibraryNotFound InvalidInput NoValue NoConvergence NullPointer Panic UnknownError)) {
    my $class = __PACKAGE__ . "::$short";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subclasses from one list
    @{"${class}::ISA"} = (__PACKAGE__);
    $KIND_CLASS{$kind} = $class;
    ++$kind;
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

C<new> builds an object from key/value pairs; C<throw> dies with that object.
C<message> returns its string representation. C<status> is the C return code;
C<kind> is its low eight bits, C<kind_name> its C name. C<field> names the input,
C<reason> explains the error, and C<position> is the zero-based argument index
(or -1 when none applies). C<expected>, C<found>, C<index>, C<expected_value>,
and C<found_value> return numbers only when the C detail marks them as set;
otherwise they return undef.

=cut
