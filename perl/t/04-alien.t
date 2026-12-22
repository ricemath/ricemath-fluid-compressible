package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec ();
use File::Temp qw(tempdir);
use Math::RiceMath::FluidCompressible::FFI;

my $FFI   = 'Math::RiceMath::FluidCompressible::FFI';
my $alien = $FFI->can('_alien');
my @names = $FFI->can('library_names')->($^O);
my $dir   = tempdir( CLEANUP => 1 );
my $mine  = File::Spec->catfile( $dir, $names[-1] );
my $other = File::Spec->catfile( $dir, 'libricemath_other_capi.so' );
for my $f ( $mine, $other ) {
    open my $fh, '>', $f or die "cannot write $f";
    close $fh or die "cannot close $f";
}

# The made-up package: each case sets what it lists.
$INC{'Alien/RiceMath.pm'} = __FILE__;
my @dyn;
my $for;
{
    no warnings 'once';
    *Alien::RiceMath::dynamic_libs = sub { return @dyn };
}

# Given another module's library first, the loader returns this module's library.
@dyn = ( $other, $mine );
is( $alien->( \@names ), $mine, 'skips the library of another module' );

# Given only another module's library, the loader returns nothing.
@dyn = ($other);
is( $alien->( \@names ), undef, 'does not return another module file' );

# Given library_for, the loader uses it.
{
    no warnings 'once';
    *Alien::RiceMath::library_for = sub { return $for };
}
@dyn = ($other);
$for = $mine;
is( $alien->( \@names ), $mine, 'uses library_for' );
$for = $other;
is( $alien->( \@names ), undef, 'library_for of a wrong name is not taken' );

# Given an Alien::RiceMath that dies, the loader returns nothing.
{
    no warnings 'redefine';
    *Alien::RiceMath::library_for = sub { die 'broken' };
}
is( $alien->( \@names ), undef, 'a dying Alien gives undef' );

done_testing;
1;
