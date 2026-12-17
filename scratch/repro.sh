#!/bin/bash
set -u
REPO="$1"
D=$(mktemp -d "$REPO/scratch/src.XXXX")
O=$(mktemp -d "$REPO/scratch/out.XXXX")
cp -R "$REPO/perl/." "$D/"
cd "$D" || exit 1
perl Makefile.PL >/dev/null 2>&1
make distcheck 2>&1 | tail -3
make dist 2>&1 | tail -2
tar -xzf Math-RiceMath-FluidCompressible-v0.1.1.tar.gz -C "$O"
cd "$O/Math-RiceMath-FluidCompressible-v0.1.1" || exit 1
perl Makefile.PL >/dev/null 2>&1
make test 2>&1 | tail -60
echo "D=$D O=$O"
