package Math::RiceMath::FluidCompressible;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::FluidCompressible - compressible flow relations over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidCompressible ();
    print $Math::RiceMath::FluidCompressible::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-fluid-compressible crate with
L<FFI::Platypus>. Later releases of this dist add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
