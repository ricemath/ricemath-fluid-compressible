package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();
use lib "$FindBin::Bin/lib";
use NativeLib ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
plan skip_all => 'repository checkout required' if !-e File::Spec->catfile( $root, '.git' );
if ( defined( my $why = NativeLib::skip_reason() ) ) { plan skip_all => $why }
require Math::RiceMath::FluidCompressible;
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $doc    = File::Spec->catfile( $root, 'docs', 'perl.md' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

my $text   = read_text($doc);
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( $before, $after ) = split /\Q$marker\E/msx, $text, 2;
my ($source) = ( $before // q{} ) =~ m{^```perl\n((?:(?!```).*\n)*)```\n\s*\z}mx;
is( $source, read_text($script), 'document Perl block equals example script' );
my ($expected) = ( $after // q{} ) =~ m{\A\s*```text\n(.*?)^```$}gmsx;
ok( defined $expected && length $expected, 'expected output block exists' );

open my $example, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "run example: $!";
my @actual = <$example>;
ok( close($example), 'example exits successfully' );
my @expected = split /\n/msx, $expected // q{};
is( scalar @actual, scalar @expected, 'output line count' );
for my $index ( 0 .. $#expected ) {
    chomp $actual[$index] if defined $actual[$index];
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}
for my $name (@Math::RiceMath::FluidCompressible::EXPORT_OK) {
    like( $text, qr/`\Q$name\E`/msx, "$name is documented" );
}

done_testing;
1;
