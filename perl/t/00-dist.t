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
    $line =~ s{\s\s+.*\z}{}msx;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $fh or croak "close: $!";

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [   grep { !-f File::Spec->catfile( $perl_dir, $_ ) && $_ !~ m{\AMETA[.](?:yml|json)\z}msx }
        sort keys %listed
    ],
    [],
    'every MANIFEST line exists'
);

# $VERSION is strict and equals the version of Cargo.toml (only in a repository checkout).
my $cargo = File::Spec->catfile( $perl_dir, File::Spec->updir, 'Cargo.toml' );

# Loading installs the C functions. A missing library is reported by the other tests.
my $loaded = eval { require Math::RiceMath::FluidCompressible; 1 };
if ( !$loaded ) {
    my $load_error = $@;
    croak $load_error
        if $load_error !~ /LibraryNotFound/msx || $load_error !~ /RICEMATH_COMPRESSIBLE_LIB/msx;
}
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
ok( Math::RiceMath::FluidCompressible->can('import'), 'the module loads' );

# The CPAN workflow (repository checkout only: the copy of perl/ in the gate has no .git).
my $root = File::Spec->catdir( $perl_dir, File::Spec->updir );
if ( -e File::Spec->catfile( $root, '.git' ) ) {
    my $workflow = File::Spec->catfile( $root, '.github', 'workflows', 'cpan.yml' );
    ok( -f $workflow, 'cpan.yml exists' );
    open my $wfh, '<', $workflow or croak "cpan.yml: $!";
    my $yml = do { local $/ = undef; <$wfh> };
    close $wfh or croak "close: $!";
    like( $yml, qr{^ \s* - \s* "v\*" # }msx,                  'triggers on v* tags' );
    like( $yml, qr{^ \s* - \s* "perl-v\*" # }msx,             'triggers on perl-v* tags' );
    like( $yml, qr{^\s{2}workflow_dispatch:}msx,              'triggers on workflow_dispatch' );
    like( $yml, qr{ubuntu-24[.]04}msx,                        'tests on ubuntu-24.04' );
    like( $yml, qr{ricemath-fluid-compressible-capi}msx,      'builds the C library' );
    like( $yml, qr{make \s+ dist}msx,                         'builds the tarball' );
    like( $yml, qr{make \s+ test}msx,                         'tests the unpacked tarball' );
    like( $yml, qr{RICEMATH_COMPRESSIBLE_LIB}msx,             'tests against the built library' );
    like( $yml, qr{fastapi[.]metacpan[.]org/v1/release/}msx,  'checks MetaCPAN for duplicates' );
    like( $yml, qr{environment:\s*cpan}msx,                   'publish runs in environment cpan' );
    like( $yml, qr{github[.]event_name \s* == \s* 'push'}msx, 'publish runs on push events only' );
    like(
        $yml,
        qr{startsWith [(] github[.]ref , \s* 'refs/tags/v' [)]}msx,
        'publish runs on v* tags'
    );
    like(
        $yml,
        qr{startsWith [(] github[.]ref , \s* 'refs/tags/perl-v' [)]}msx,
        'publish runs on perl-v* tags'
    );
    like(
        $yml,
        qr{cpan-upload \s+ -u \s+ "\$PAUSE_USER" \s+ -p \s+ "\$PAUSE_PASSWORD"}msx,
        'uploads with cpan-upload'
    );
    like( $yml, qr{secrets[.]PAUSE_USER}msx,     'takes the user from secrets.PAUSE_USER' );
    like( $yml, qr{secrets[.]PAUSE_PASSWORD}msx, 'takes the password from secrets.PAUSE_PASSWORD' );
}

done_testing;

1;
