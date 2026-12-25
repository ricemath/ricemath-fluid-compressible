package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use NativeLib ();
my $PKG = 'Math::RiceMath::FluidCompressible';
my $E   = "${PKG}::Error";

if ( defined( my $why = NativeLib::skip_reason() ) ) {
    plan skip_all => $why;
}
require Math::RiceMath::FluidCompressible;
my $TSV = "$FindBin::Bin/../../tests/data/uncertain_reference.tsv";

sub fn {
    my ($name) = @_;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- lookup by name
    return \&{"${PKG}::$name"};
}

sub warnings_of {
    my ($code) = @_;
    my @w;
    local $SIG{__WARN__} = sub { push @w, @_ };
    my $r = eval { $code->() };
    return ( $r, $@, @w );
}

# Given plain numbers, the plain path returns a bare number and the same bits as before.
{
    my $plain = fn('isentropic_pressure_ratio')->( 1.4, 2 );
    is( ref \$plain, 'SCALAR',                                    'plain call returns a number' );
    is( $plain,      fn('isentropic_pressure_ratio')->( 1.4, 2 ), 'plain call repeats' );
    my $m = fn('isentropic_pressure_ratio')->( 1.4, { value => 2, std_dev => 0 } );
    is( $m->{value},   $plain, 'measured value has the plain bits' );
    is( $m->{std_dev}, 0,      'zero deviation gives zero variance' );
    my $err = dies { fn('isentropic_pressure_ratio')->(1.4) };
    like( "$err", qr/needs\ 2\ arguments/msx, 'argument count error unchanged' );
}

# Given the reference table, measured results agree in value, gradient and deviation.
sub check_reference {
    open my $fh, '<', $TSV or croak "cannot open $TSV: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";    ## no critic (InputOutput::RequireBriefOpen) -- reads at once
    my ( $rows, $skipped ) = ( 0, 0 );
    for my $line (@lines) {
        chomp $line;
        next if $line =~ /^\#/msx;
        my ( $name, $branch, $g, $x, $ug, $ux, $value, $dg, $dx, $sd ) = split /\t/msx, $line;
        next if !defined $sd;
        my $f = $PKG->can($name);
        if ( !$f || $name =~ /:/msx ) { ++$skipped; next }
        my %br   = ( sub => 'subsonic', super => 'supersonic', sup => 'supersonic' );
        my @tail = $branch eq q{-} ? () : ( $br{$branch} // $branch );
        my ( $r, $err ) = warnings_of(
            sub {
                $f->( { value => $g, std_dev => $ug }, { value => $x, std_dev => $ux }, @tail );
            }
        );
        if ( !$r ) { ++$skipped; next }
        my ( $plain, $perr ) = warnings_of( sub { $f->( $g, $x, @tail ) } );
        next if !defined $r->{value};
        ++$rows;
        is( $r->{value}, $plain, "$name value bits" ) if defined $plain;
        my $tol = 1e-9 * ( 1 + abs $sd );
        ok( abs( $r->{std_dev} - $sd ) <= $tol + 1e-9 * abs $sd, "$name std_dev $x" )
            or diag "got $r->{std_dev} want $sd";
        my $var = ( $r->{gradient}[0] * $ug )**2 + ( $r->{gradient}[1] * $ux )**2;
        ok( abs( sqrt($var) - $r->{std_dev} ) <= 1e-12 * ( 1 + $r->{std_dev} ),
            "$name variance is the sum of squares" );
        my $z = $f->( $g, { value => $x, std_dev => 0 }, @tail );
        is( $z->{std_dev}, 0, "$name zero deviation" ) if ref $z;
    }
    ok( $rows > 100, "compared $rows reference rows ($skipped skipped)" );
    return;
}

# The reference table exists only in a repository checkout.
check_reference() if -e $TSV;

# Given invalid inputs, the error names the reason.
{
    my $f = fn('isentropic_pressure_ratio');
    for my $bad ( -1, 9**9**9, -( 9**9**9 ), 9**9**9 / 9**9**9 ) {
        my $err = dies { $f->( 1.4, { value => 2, std_dev => $bad } ) };
        isa_ok( $err, ["${E}::BadStdDev"], "bad std_dev $bad" );
        like( "$err", qr/std_dev/msx, 'names std_dev' );
    }
    my $obj = bless {}, 'Math::RiceMath::Uncertain';
    my $err = dies { $f->( 1.4, $obj ) };
    isa_ok( $err, ["${E}::InvalidInput"], 'Uncertain object' );
    like( "$err", qr/correlation/msx, 'explains correlation loss' );
    $err = dies { $f->( 1.4, { value => -2, std_dev => 0 } ) };
    isa_ok( $err, ["${E}::InvalidInput"], 'core error for the nominal value' );
    $err = dies { $f->( 1.4, { value => 2, std_dev => 0, extra => 1 } ) };
    isa_ok( $err, ["${E}::InvalidInput"], 'unknown record key' );
}

# Given an input near its limit, the full result comes with a near_limit warning.
{
    my ( $r, $err, @w ) = warnings_of(
        sub {
            fn('normal_shock_mach')->( 1.4, { value => 1.01, std_dev => 0.02 } );
        }
    );
    ok( $r && !$err, 'full result' ) or diag $err;
    like( "@w", qr/near_limit.*mach/msx, 'carp near_limit names the input' );
    ok( defined $r->{std_dev} && @{ $r->{gradient} } == 2, 'std_dev and gradient present' );
}

# Given a jump, the output is unavailable and a call with no output raises an error.
{
    my $err = dies {
        fn('isentropic_mach_from_temperature_ratio')->( 1.4, { value => 1, std_dev => 0.1 } );
    };
    isa_ok( $err, ["${E}::Unavailable"], 'no available output' );
    like( "$err", qr/unavailable/msx, 'reason is unavailable' );
}

# Given the f32 form, measured calls also work.
{
    my $r = fn('isentropic_pressure_ratio_f32')->( 1.4, { value => 2, std_dev => 0.02 } );
    ok( $r->{std_dev} > 0.24 && $r->{std_dev} < 0.25, 'f32 deviation' );
    is( $r->{unavailable}, {}, 'nothing is unavailable' );
}
done_testing;
1;
