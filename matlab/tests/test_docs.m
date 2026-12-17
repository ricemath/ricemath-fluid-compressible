function test_docs(document)
    % TEST_DOCS  Check the documented script, output lines, and complete API index.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    blocks = regexp(document, '```matlab\n(.*?)```', 'tokens');
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    assert(any(cellfun(@(b) strcmp(b{1}, script), blocks)), ...
           'documented MATLAB block differs from example.m');
    % Each matlab block that a marker comment and a text block follow is run;
    % its printed output must equal the text block.
    pairs = regexp(document, ['```matlab\n((?:(?!```).)*)```\s*' ...
                              '<!-- expected output[^>]*-->\s*```text\n((?:(?!```).)*)```'], ...
                   'tokens');
    assert(numel(pairs) >= 52, 'expected an example for each function and the quick start');
    for k = 1:numel(pairs)
        actual = strsplit(evalc(pairs{k}{1}), sprintf('\n'), 'CollapseDelimiters', false);
        expected = strsplit(pairs{k}{2}, sprintf('\n'), 'CollapseDelimiters', false);
        for i = 1:max(numel(expected), numel(actual))
            assert(i <= numel(expected) && i <= numel(actual) && ...
                   strcmp(expected{i}, actual{i}), ...
                   sprintf('example output line %d differs from docs/matlab.md', i));
        end
    end
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quote = char(39);
    quoted = [quote strrep(generator, quote, [quote '"' quote '"' quote]) quote];
    [probe, ~] = system('python3 -I -c "" 2>&1');
    if probe ~= 0
        fprintf('SKIPPED: python3 is missing; the API index check needs it\n');
        return
    end
    [status, names] = system(['python3 -I ' quoted ' --list']);
    assert(status, 0);
    names = strsplit(strtrim(names), sprintf('\n'));
    for i = 1:numel(names)
        assert(~isempty(strfind(document, ['fc.' names{i} '('])), ...
               ['missing documented function ' names{i}]);
    end
end

%!test
%! test_docs();
%!test
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! changed = strrep(document, sprintf('```text\n'), sprintf('```text\nchanged '));
%! fail('test_docs(changed)', 'example output line 1 differs');
