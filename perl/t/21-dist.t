package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Copy   qw(copy);
use File::Path   qw(make_path);
use File::Spec   ();
use File::Temp   qw(tempdir);
use FindBin      ();
use Archive::Tar ();

my $git = File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2, '.git' );
plan skip_all => 'repository checkout required' if !-e $git;
my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
plan skip_all => 'make is not installed; cannot check the distribution' if !$make;

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $temp     = tempdir( CLEANUP => 1 );
open my $manifest, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' )
    or croak "open MANIFEST: $!";
my @files = <$manifest>;
close $manifest or croak "close MANIFEST: $!";
for my $required (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( scalar( grep { $_ eq "$required\n" } @files ), "$required is in MANIFEST" );
}
for my $file (@files) {
    chomp $file;
    next if $file eq q{};
    my ( $volume, $directory ) = File::Spec->splitpath($file);
    make_path( File::Spec->catdir( $temp, $directory ) );
    copy( File::Spec->catfile( $perl_dir, $file ), File::Spec->catfile( $temp, $file ) )
        or croak "copy $file: $!";
}

sub run_in_temp {
    my (@command) = @_;
    my $pid       = open my $child, '-|';
    croak "fork: $!" if !defined $pid;
    if ( !$pid ) {
        chdir $temp or croak "chdir temporary dist: $!";
        open STDERR, '>&', \*STDOUT or croak "redirect stderr: $!";
        exec @command or croak "exec @command: $!";
    }
    my $output  = do { local $/ = undef; <$child> };
    my $success = close $child;
    ok( $success, "@command succeeds" ) or diag $output;
    return $output;
}

run_in_temp( $^X, 'Makefile.PL' );
my $check = run_in_temp( $make, 'distcheck' );
unlike(
    $check,
    qr/(?:Not\s+in\s+MANIFEST|No\s+such\s+file|does\s+not\s+exist)/msx,
    'distcheck reports no missing or unlisted files'
);
run_in_temp( $make, 'dist' );
my @archives = glob File::Spec->catfile( $temp, '*.tar.gz' );
is( scalar @archives, 1, 'one dist tarball was built' );
like(
    $archives[0] // q{},
    qr{Math-RiceMath-FluidCompressible-v0[.]1[.]1[.]tar[.]gz\z}msx,
    'tarball name has the strict version'
);

if (@archives) {
    my $archive = Archive::Tar->new( $archives[0], 1 );
    ok( $archive, 'dist tarball can be read' );
    my @names = $archive->list_files;
    for my $file (@files) {
        ok( scalar( grep {m{/\Q$file\E\z}msx} @names ), "tarball contains $file" );
    }
}

done_testing;
1;
