package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    ();
use version    ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

# Every file of perl/ (build output excluded).
my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            my $rel = File::Spec->abs2rel( $_, $perl_dir );
            $rel =~ s{\\}{/}gmsx;
            return if $rel =~ m{\A(?:blib|pm_to_blib|Makefile\z|MYMETA|Makefile\.old)}msx;
            return if $rel =~ m{\AMETA[.](?:yml|json)\z}msx;
            $on_disk{$rel} = 1;
        },
    },
    $perl_dir
);

open my $fh, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $fh or croak "close: $!";

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-f File::Spec->catfile( $perl_dir, $_ ) } sort keys %listed ],
    [], 'every MANIFEST line exists' );

# $VERSION is strict and equals the version of Cargo.toml (only in a repository checkout).
my $cargo = File::Spec->catfile( $perl_dir, File::Spec->updir, 'Cargo.toml' );
require Math::RiceMath::FluidCompressible;
my $version = $Math::RiceMath::FluidCompressible::VERSION;
ok( version::is_strict($version), 'VERSION is a strict version' );
if ( -f $cargo ) {
    open my $cfh, '<', $cargo or croak "Cargo.toml: $!";
    my $cargo_version;
    while ( my $line = <$cfh> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}msx ) { $cargo_version = $1; last; }
    }
    close $cfh or croak "close: $!";
    ( my $bare = $version ) =~ s{\Av}{}msx;
    is( $bare, $cargo_version, 'VERSION equals Cargo.toml' );
}
is( $Math::RiceMath::FluidCompressible::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::FluidCompressible->can('import'), 'the module loads' );

done_testing;

1;
