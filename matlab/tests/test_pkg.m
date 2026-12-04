function test_pkg()
    % TEST_PKG  Install and exercise the archive with no checkout paths available.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    old_path = path();
    [prefix, archprefix] = pkg('prefix');
    old_list = pkg('local_list');
    work = tempname();
    mkdir(work);
    cleanup = onCleanup(@() restore_package(work, old_path, prefix, archprefix, old_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_fluidcompressible_mex');
    expected = ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2);
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(work, 'install'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_fluidcompressible_mex ricemath_fluidcompressible_call;
    pkg('load', 'ricemath-fluidcompressible');
    loaded = which('ricemath_fluidcompressible_mex');
    assert(strncmp(loaded, work, numel(work)), 'MEX must load from temporary prefix');
    wrapper = which('ricemath.fluidcompressible.isentropic_temperature_ratio');
    assert(strncmp(wrapper, work, numel(work)), 'wrapper must load from temporary prefix');
    got = ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2);
    assert(typecast(got, 'uint64'), typecast(expected, 'uint64'));
    assert(ricemath.fluidcompressible.version(), '0.1.0');
    pkg('uninstall', '-local', 'ricemath-fluidcompressible');
end

function restore_package(work, old_path, prefix, archprefix, old_list)
    % RESTORE_PACKAGE  Restore settings and remove only this test's temporary tree.
    clear ricemath_fluidcompressible_mex ricemath_fluidcompressible_call;
    path(old_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', old_list);
    if exist(work, 'dir')
        rmdir(work, 's');
    end
end

%!test
%! test_pkg();
