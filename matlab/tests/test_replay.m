function test_replay()
    % TEST_REPLAY  Replay every native Rust result through the public wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FLUID_COMPRESSIBLE_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_COMPRESSIBLE_RESULTS must name the native replay');
    lines = strsplit(fileread(path), sprintf('\n'));
    names = ricemath_fluidcompressible_mex('functions');
    functions = cellfun(@(n) str2func(['ricemath.fluidcompressible.' n]), ...
                        names, 'UniformOutput', false);
    counts = [0 0];
    ending = -1;
    seen = {};
    differences = {};
    for i = 1:numel(lines)
        if strncmp(lines{i}, 'END ', 4)
            ending = str2double(lines{i}(5:end));
        elseif strncmp(lines{i}, sprintf('R\t'), 2)
            row = strsplit(lines{i}, sprintf('\t'));
            assert(numel(row), 8);
            assert(any(strcmp(row{2}, {'f64', 'f32'})));
            slot = 1 + strcmp(row{2}, 'f32');
            counts(slot) = counts(slot) + 1;
            seen{end + 1} = row{3};
            try
                check_row(row, functions{find(strcmp(names, row{3}), 1)});
            catch err
                differences{end + 1} = sprintf('line %d %s: %s', i, row{3}, err.message);
            end
        end
    end
    fprintf('Octave replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for i = 1:min(10, numel(differences))
        fprintf('%s\n', differences{i});
    end
    assert(isempty(differences), 'Octave fixture replay differs');
    assert(sum(counts), ending);
    assert(counts, [6653 6609]);
    assert(numel(names), 50);
    assert(all(ismember(names, seen)), 'a bound function has no replay line');
end

function check_row(row, fn)
    % CHECK_ROW  Compare status, result bits and the optional core field name.
    args = hex2num(char(strsplit(row{5}, ','))).';
    if strcmp(row{2}, 'f32')
        args = single(args);
    end
    args = num2cell(args);
    if ~strcmp(row{4}, '-1')
        args{end + 1} = str2double(row{4});
    end
    [result, err] = fn(args{:});
    status = str2double(row{6});
    if status == 0
        assert(isempty(err));
        assert(typecast(double(result), 'uint64'), hex_bits(row{7}));
        return
    end
    assert(strcmp(row{7}, '-'), 'error result must be absent');
    assert(isempty(result));
    assert(err.status, status);
    assert(err.position, floor(status / 256) - 1);
    field = row{8};
    if strcmp(field, '-')
        field = '';
    end
    assert(err.field, field);
    assert(err.set, 0);
    assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; ...
                                        'position'; 'field'; 'reason'; 'set'}));
end

function bits = hex_bits(text)
    % HEX_BITS  Decode the stored bits directly, including NaN payloads.
    assert(~strcmp(text, '-'), 'an absent field is not a hexadecimal number');
    bits = typecast(hex2num(text), 'uint64');
end

%!test
%! test_replay();
%!test
%! previous = getenv('RICEMATH_FLUID_COMPRESSIBLE_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_FLUID_COMPRESSIBLE_RESULTS', '');
%!   fail('test_replay()', 'RICEMATH_FLUID_COMPRESSIBLE_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_FLUID_COMPRESSIBLE_RESULTS', previous);
%! end_unwind_protect
