function test_replay()
    % TEST_REPLAY  Replay every native Rust result through the public wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FLUID_COMPRESSIBLE_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_COMPRESSIBLE_RESULTS must name the native replay');
    lines = strsplit(fileread(path), sprintf('\n'));
    ending = lines(strncmp(lines, 'END ', 4));
    assert(numel(ending), 1);
    ending = str2double(ending{1}(5:end));
    selected = find(strncmp(lines, sprintf('R\t'), 2));
    rows = textscan(sprintf('%s\n', lines{selected}), repmat('%s', 1, 8), ...
                    'Delimiter', sprintf('\t'));
    names = ricemath_fluidcompressible_mex('functions');
    assert(numel(names), 96);
    % the 11 X28 functions are replayed by test_x28, the 6 pipe flow functions by test_pipe_flow, the 29 nozzle and pipeline functions by test_nozzle_pipeline
    names = names(1:50);
    counts = [sum(strcmp(rows{2}, 'f64')) sum(strcmp(rows{2}, 'f32'))];
    differences = {};
    for n = 1:numel(names)
        fullname = ['ricemath.fluidcompressible.' names{n}];
        fn = str2func(fullname);
        signature = regexp(fileread(which(fullname)), ...
                           '^function[^\n]+\(([^)]*)\)', 'tokens', 'once');
        parameters = strtrim(strsplit(signature{1}, ','));
        for kind = {'f64', 'f32'}
            indices = find(strcmp(rows{3}, names{n}) & strcmp(rows{2}, kind{1}));
            assert(~isempty(indices), ['no replay line for ' names{n}]);
            good = indices(strcmp(rows{6}(indices), '0'));
            try
                bad = check_success(rows, good, fn, kind{1});
                for i = bad.'
                    differences{end + 1} = sprintf('line %d %s: result bits differ', ...
                                                   selected(i), names{n});
                end
            catch err
                differences{end + 1} = sprintf('line %d %s: %s', ...
                                               selected(good(1)), names{n}, err.message);
            end
            for i = indices(~strcmp(rows{6}(indices), '0')).'
                try
                    check_row(cellfun(@(c) c{i}, rows, 'UniformOutput', false), fn, parameters);
                catch err
                    differences{end + 1} = sprintf('line %d %s: %s', ...
                                                   selected(i), names{n}, err.message);
                end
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
    assert(all(ismember(rows{3}, names)), 'unknown replay function');
end

function bad = check_success(rows, indices, fn, kind)
    % CHECK_SUCCESS  Batch independent successful rows through an array wrapper call.
    bad = [];
    packed = char(strrep(rows{5}(indices), ',', ''));
    args = {};
    for j = 1:16:size(packed, 2)
        values = hex2num(packed(:, j:j + 15));
        if strcmp(kind, 'f32')
            values = single(values);
        end
        args{end + 1} = values;
    end
    codes = str2double(rows{4}(indices));
    % Branch codes remain scalar; replay each branch in its own batch.
    for code = unique(codes).'
        mask = codes == code;
        inputs = cellfun(@(a) a(mask), args, 'UniformOutput', false);
        if code ~= -1
            inputs{end + 1} = code;
        end
        [result, err] = fn(inputs{:});
        assert(isempty(err));
        expected = typecast(hex2num(char(rows{7}(indices(mask)))), 'uint64');
        subset = indices(mask);
        bad = [bad; subset(typecast(double(result), 'uint64') ~= expected)];
    end
end

function check_row(row, fn, parameters)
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
    assert(strcmp(row{7}, '-'), 'error result must be absent');
    assert(isempty(result));
    field = row{8};
    if strcmp(field, '-')
        field = '';
    end
    position = find(strcmp(parameters, field), 1) - 1;
    if isempty(position)
        position = -1;
    end
    assert(err.status == status + 256 * (position + 1) && ...
           err.position == position && strcmp(err.field, field) && err.set == 0);
    assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; ...
                                        'position'; 'field'; 'reason'; 'set'}));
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
