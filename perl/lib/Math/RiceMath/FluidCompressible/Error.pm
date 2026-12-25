package Math::RiceMath::FluidCompressible::Error;
use strict;
use warnings;
use Carp qw(croak);
our $VERSION = 'v0.1.2';
use overload
    q{""}    => \&message,
    q{bool}  => sub { return 1 },
    fallback => 1;
my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value message);

sub new {
    my ( $class, %arg ) = @_;
    my $self = bless {%arg}, $class;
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
for my $short (
    qw(LibraryNotFound InvalidInput NoValue NoConvergence NullPointer Panic UnknownError
    BadStdDev BadCorrelation Unavailable)
    )
{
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

Subclasses: C<::InvalidInput>, C<::NoValue>, C<::NoConvergence>, C<::NullPointer>,
C<::Panic>, C<::UnknownError>, and C<::LibraryNotFound> for a missing library. The measured calls
add C<::BadStdDev> (a bad C<std_dev>), C<::BadCorrelation> and C<::Unavailable> (no output has a correct deviation).

=head1 METHODS

C<new> builds from key/value pairs; C<throw> dies with the object.
C<message> is its string representation. Accessors: C<status> (C code), C<kind>
(low eight bits), C<kind_name>, C<field>, C<reason>, C<position> (argument index,
or -1). C<expected>, C<found>, C<index>, C<expected_value>, C<found_value>
return numbers marked as set by the C detail, otherwise undef.

=cut
