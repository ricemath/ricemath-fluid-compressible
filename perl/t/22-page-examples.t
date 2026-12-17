package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use File::Temp qw(tempdir);
use FindBin    ();
use lib "$FindBin::Bin/lib";
use NativeLib ();

# Run every Perl example block of docs/perl.md and compare its output
# with the text block that follows it.

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $lib  = File::Spec->catdir( $root,         'perl',            'lib' );
my $doc  = File::Spec->catfile( $root, 'docs', 'perl.md' );

plan skip_all => q{repository checkout required} if !-e File::Spec->catfile( $root, q{.git} );
if ( defined( my $why = NativeLib::skip_reason() ) ) { plan skip_all => $why }

open my $in, '<', $doc or croak "open $doc: $!";
local $/ = undef;
my $text = <$in>;
close $in or croak "close $doc: $!";

my $body    = qr{((?:(?!```).*\n)*)}mx;
my $pair_re = qr{^```perl\n$body```\n\s*```text\n$body```$}mx;
my @pairs;
while ( $text =~ m{$pair_re}gmx ) {
    push @pairs, [ $1, $2 ];
}
ok( scalar(@pairs) >= 50, 'page has at least one example per function' );

my $dir = tempdir( CLEANUP => 1 );
my $n   = 0;
for my $pair (@pairs) {
    my ( $code, $expected ) = @{$pair};
    $n++;
    my $file = File::Spec->catfile( $dir, "ex$n.pl" );
    open my $out, '>', $file or croak "write $file: $!";
    print {$out} $code or croak "print: $!";
    close $out         or croak "close $file: $!";
    open my $run, '-|', $^X, "-I$lib", $file or croak "run: $!";
    my $actual = <$run>;
    close $run;
    $actual //= q{};
    is( $actual, $expected, "page example $n output" );
}

done_testing;
1;
