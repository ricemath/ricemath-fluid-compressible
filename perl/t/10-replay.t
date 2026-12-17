package main;
use strict;
use warnings;

use Test2::V0;
use File::Spec ();
use FindBin    ();

use lib "$FindBin::Bin/lib";
use NativeLib ();
if ( defined( my $why = NativeLib::skip_reason() ) ) { plan skip_all => $why }
if ( !length( $ENV{RICEMATH_FLUID_COMPRESSIBLE_RESULTS} // q{} ) ) {
    plan skip_all => 'repository checkout required: RICEMATH_FLUID_COMPRESSIBLE_RESULTS is not set'
        if !-e File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2, '.git' );
    die "RICEMATH_FLUID_COMPRESSIBLE_RESULTS is not set\n";
}
use lib "$FindBin::Bin/lib";
use Replay ();

# Given the Rust results, replay every row through the public Perl subs.
my ( $rows, $end ) = Replay::read_results();
my $table = Replay::table();
my ( %seen, %counts );
my @differences;
my $different = 0;
for my $row ( @{$rows} ) {
    ++$counts{ $row->{kind} };
    ++$seen{ $row->{kind} }{ $row->{function} };
    my $difference = Replay::compare( $row, $table );
    next if !defined $difference;
    ++$different;
    push @differences, $difference if @differences < 10;
}
note $_ for @differences;
note sprintf 'Replayed %d rows (f64 %d, f32 %d); %d differences',
    scalar @{$rows}, $counts{f64} // 0, $counts{f32} // 0, $different;
is( $different,      0,    'every R line has equal status, result bits and detail field' );
is( scalar @{$rows}, $end, 'R count equals END' );
is( \%counts,        { f64 => 6653, f32 => 6609 }, 'both fixture files are complete' );
for my $kind (qw(f64 f32)) {
    is( [ sort keys %{ $seen{$kind} // {} } ],
        [ sort keys %{$table} ],
        "$kind covers every function"
    );
}
my @public = sort @Math::RiceMath::FluidCompressible::EXPORT_OK;
my @mapped = sort map { ( $_, "${_}_f32" ) } keys %{$table};
is( \@mapped, \@public, 'table covers every public export' );

# Given an unset variable, reading results fails and names that variable.
{
    local $ENV{RICEMATH_FLUID_COMPRESSIBLE_RESULTS} = undef;
    delete $ENV{RICEMATH_FLUID_COMPRESSIBLE_RESULTS};
    like(
        dies { Replay::read_results() },
        qr/RICEMATH_FLUID_COMPRESSIBLE_RESULTS/msx,
        'missing results variable fails explicitly'
    );
}

# Mutate expectations from generated rows to prove each comparison detects a mismatch.
my ($success) = grep { !$_->{status} } @{$rows};
my ($invalid) = grep { $_->{field} ne q{-} } @{$rows};
my %changed   = %{$success};
$changed{result}
    = $changed{result} eq '0000000000000000'
    ? '8000000000000000'
    : '0000000000000000';
ok( defined Replay::compare( \%changed, $table ), 'changed result bits are rejected' );
%changed = %{$success};
$changed{status} = 1;
ok( defined Replay::compare( \%changed, $table ), 'changed status is rejected' );
%changed = %{$success};
$changed{field} = 'wrong_field';
ok( defined Replay::compare( \%changed, $table ), 'changed success detail field is rejected' );
%changed = %{$invalid};
$changed{field} = 'wrong_field';
ok( defined Replay::compare( \%changed, $table ), 'changed detail field is rejected' );
my $negative_zero = Replay::from_bits('8000000000000000');
is( Replay::bits($negative_zero),        '8000000000000000', 'f64 keeps negative zero' );
is( Replay::single_bits($negative_zero), '80000000',         'f32 keeps negative zero' );

done_testing;
1;
