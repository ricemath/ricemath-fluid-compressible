function test_pkg(isolated)
    % TEST_PKG  Install and exercise the archive with no checkout paths available.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        quote = char(39);
        here = strrep(fileparts(mfilename('fullpath')), quote, [quote quote]);
        expression = ['addpath(' quote here quote '); try; test_pkg(true); ' ...
                      'catch err; disp(err.message); exit(1); end; exit(0);'];
        quoted = [quote strrep(expression, quote, [quote '"' quote '"' quote]) quote];
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ' quoted];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    assert(isolated);
    old_path = path();
    work = tempname();
    mkdir(work);
    cleanup = onCleanup(@() restore_package(work, old_path));
    pkg('local_list', fullfile(work, 'packages'));
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_fluidcompressible_mex');
    expected = ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2);
    fail('build_pkg(root, mex_file)', 'out_dir must be outside the checkout');
    link = fullfile(work, 'checkout');
    [status, message] = symlink(root, link);
    assert(status == 0, message);
    fail('build_pkg(fullfile(link, ''staging''), mex_file)', ...
         'out_dir must be outside the checkout');
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    entries = dir(fullfile(work, 'build'));
    assert(sum(~[entries.isdir]), 1);
    assert(sum([entries.isdir]), 2, 'staging folder must be removed');
    unpack(archive, fullfile(work, 'unpacked'));
    folder = dir(fullfile(work, 'unpacked', 'ricemath-*'));
    folder = fullfile(work, 'unpacked', folder(1).name);
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(folder, name{1})), fileread(fullfile(root, name{1})));
    end
    assert(fileread(fullfile(folder, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    index = fileread(fullfile(folder, 'INDEX'));
    names = ricemath_fluidcompressible_mex('functions');
    for i = 1:numel(names)
        relative = fullfile('inst', '+ricemath', '+fluidcompressible', [names{i} '.m']);
        assert(exist(fullfile(folder, relative), 'file'), 2);
        assert(~isempty(strfind(index, ['ricemath.fluidcompressible.' names{i}])));
    end
    pkg('prefix', fullfile(work, 'install'), fullfile(work, 'arch'));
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
    description = fileread(fullfile(folder, 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\n]+)', 'tokens', 'once', 'lineanchors');
    assert(ricemath.fluidcompressible.version(), version{1});
    pkg('uninstall', '-local', 'ricemath-fluidcompressible');
end

function restore_package(work, old_path)
    % RESTORE_PACKAGE  Restore settings and remove only this test's temporary tree.
    clear ricemath_fluidcompressible_mex ricemath_fluidcompressible_call;
    path(old_path);
    if exist(work, 'dir')
        rmdir(work, 's');
    end
end

%!test
%! test_pkg();
