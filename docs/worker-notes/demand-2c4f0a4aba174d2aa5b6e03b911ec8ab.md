Start: investigate failing 'subprocess-exited-with-error' (build failure) after merge.
Reproducing sdist build + install check (likely maturin offline build failure after ricemath-core patch).
Put vendor copy back in both sdist-check branches (module-maturin pip path lacked vendor). Build+install verified; replay needs wasm results (not run).
