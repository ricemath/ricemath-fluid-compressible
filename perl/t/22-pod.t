package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find                             ();
use File::Spec                             ();
use File::Temp                             qw(tempfile);
use FindBin                                ();
use Pod::Checker                           ();
use Math::RiceMath::FluidCompressible::FFI ();

my $dist = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, File::Spec->updir ) );
my $lib  = File::Spec->catdir( $dist, 'lib' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

# Given each module, Pod::Checker must report no errors and no warnings.
my @modules;
File::Find::find( { no_chdir => 1, wanted => sub { push @modules, $_ if -f $_ && /[.]pm\z/msx } },
    $lib );
ok( scalar @modules, 'modules found in this distribution' );
for my $file ( sort @modules ) {
    my $checker     = Pod::Checker->new( -warnings => 1 );
    my $diagnostics = q{};
    open my $sink, '>', \$diagnostics or croak "POD diagnostics: $!";
    $checker->parse_from_file( $file, $sink );
    close $sink or croak "close diagnostics: $!";
    is( $checker->num_errors,   0, "$file: no POD errors" )   or diag $diagnostics;
    is( $checker->num_warnings, 0, "$file: no POD warnings" ) or diag $diagnostics;
}
my $source = read_text( File::Spec->catfile( $lib, qw(Math RiceMath FluidCompressible.pm) ) );
my ($pod) = $source =~ / ^ __END__ \n (.*) \z /msx;
$pod //= q{};
my @sections = $pod =~ /^=head1[ ]([^\n]+)$/gmsx;
is( \@sections,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    'all 13 CPAN sections occur in order'
);
like( $pod, qr{https://justanyone[.]com}msx, 'author home page is present' );

# The table supplies coverage names even on a bare machine without the C library.
my @names      = map { ( $_, "${_}_f32" ) } $source =~ /^\s*\[\s*(\w+)\s*=>/gmsx;
my $native     = eval { Math::RiceMath::FluidCompressible::FFI::library_path() };
my $load_error = $@;
my $configured = length( $ENV{RICEMATH_COMPRESSIBLE_LIB} // q{} )
    || length( $ENV{RICEMATH_FLUID_COMPRESSIBLE_LIB} // q{} );
ok( !$configured || defined $native, 'an explicit library path must resolve' );
if ( defined $native ) {
    require Math::RiceMath::FluidCompressible;
    @names = @Math::RiceMath::FluidCompressible::EXPORT_OK;
}
else {
    isa_ok(
        $load_error,
        ['Math::RiceMath::FluidCompressible::Error::LibraryNotFound'],
        'only a missing native library permits the bare-machine route'
    );
}
ok( scalar @names, 'public export names found' );
for my $name (@names) {
    ok( $pod =~ /^=head2[ ]\Q$name\E\n(?:(?!^=head[12]|^=cut)\s)*[^=\s]/msx,
        "$name has a heading and non-empty documentation" );
}
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1)/msx;
my $code = join q{}, ( $synopsis // q{} ) =~ /^([ ]{4}[^\n]*\n)/gmsx;
$code =~ s/^[ ]{4}//gmsx;
like( $code, qr/use[ ]strict;/msx,                                'synopsis enables strict' );
like( $code, qr/use[ ]warnings;/msx,                              'synopsis enables warnings' );
like( $code, qr/use[ ]Math::RiceMath::FluidCompressible[ ]qw/msx, 'synopsis imports functions' );
unlike( $code, qr/\$VERSION/msx, 'synopsis demonstrates calculations rather than VERSION' );
SKIP: {
    skip 'no native library is present on this machine', 2 if !defined $native;
    my ( $fh, $file ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$fh} $code or croak "write synopsis: $!";
    close $fh         or croak "close synopsis: $!";
    open my $run, '-|', $^X, "-I$lib", $file or croak "run synopsis: $!";
    my $output = do { local $/ = undef; <$run> };
    ok( close($run), 'extracted synopsis exits successfully' );
    like( $output // q{}, qr/\S/msx, 'extracted synopsis prints results' );
}
my ($version) = $source =~ /our[ ]\$VERSION[ ]=[ ]'v?([^']+)'/msx;
ok( defined $version, 'current version found' );
my $changes = File::Spec->catfile( $dist, 'Changes' );
ok( -f $changes, 'Changes exists' );
like(
    read_text($changes),
    qr/(?<![\d.])v?\Q$version\E(?![\d.])/msx,
    'Changes mentions the current version'
);

done_testing;
1;
