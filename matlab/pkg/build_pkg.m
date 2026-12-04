function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage an Octave binary package entirely under OUT_DIR, outside the checkout.
    %   ARCHIVE = build_pkg(OUT_DIR, MEX_FILE) copies a prebuilt MEX for this platform.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = external_directory(out_dir, root);
    assert(exist(mex_file, 'file') == 3, 'mex_file must name a compiled MEX file');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\n]+)', 'tokens', 'once', 'lineanchors');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    core = regexp(manifest, '^version = "([^"]+)"', 'tokens', 'once', 'lineanchors');
    assert(strcmp(version{1}, core{1}), 'DESCRIPTION version differs from Cargo.toml');
    name = ['ricemath-fluidcompressible-' version{1}];
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    folder = fullfile(staging, name);
    mkdir(folder);
    inst = fullfile(folder, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), folder);
    copyfile(fullfile(root, 'LICENSE-MIT'), folder);
    copyfile(fullfile(root, 'LICENSE-APACHE'), folder);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(folder, 'COPYING'));
    write_index(folder, root);
    tar_file = fullfile(staging, [name '.tar']);
    tar(tar_file, name, staging);
    compressed = gzip(tar_file, out_dir);
    archive = compressed{1};
end

function out_dir = external_directory(out_dir, root)
    % EXTERNAL_DIRECTORY  Reject checkout paths, including existing symlink parents.
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    real_parent = canonicalize_file_name(ancestor);
    root = canonicalize_file_name(root);
    assert(~strcmp(real_parent, root) && ...
           ~strncmp(real_parent, [root filesep], numel(root) + 1), ...
           'out_dir must be outside the checkout');
    if ~exist(out_dir, 'dir')
        [ok, message] = mkdir(out_dir);
        assert(ok, message);
    end
end

function write_index(folder, root)
    % WRITE_INDEX  Use the generator's public list without changing generated files.
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quote = char(39);
    quoted = [quote strrep(generator, quote, [quote '"' quote '"' quote]) quote];
    [status, names] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0 && ~isempty(strtrim(names)), 'cannot list C bindings');
    names = strsplit(strtrim(names), sprintf('\n'));
    file = fopen(fullfile(folder, 'INDEX'), 'w');
    assert(file >= 0, 'cannot write INDEX');
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-fluidcompressible >> Perfect-gas compressible flow\n');
    fprintf(file, 'Flow functions\n');
    for i = 1:numel(names)
        fprintf(file, ' ricemath.fluidcompressible.%s\n', names{i});
    end
    fprintf(file, ' ricemath.fluidcompressible.version\n');
end
