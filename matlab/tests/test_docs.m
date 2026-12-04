function test_docs(document)
    % TEST_DOCS  Check the documented script, output lines, and complete API index.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    marker = '<!-- expected output of matlab/examples/example.m -->';
    blocks = regexp(document, '```matlab\n(.*?)```', 'tokens');
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    assert(any(cellfun(@(b) strcmp(b{1}, script), blocks)), ...
           'documented MATLAB block differs from example.m');
    tail = strsplit(document, marker);
    assert(numel(tail), 2, 'expected exactly one example output marker');
    block = regexp(tail{2}, '^\s*```text\n(.*?)```', 'tokens', 'once');
    assert(~isempty(block), 'missing example output block');
    actual = evalc(script);
    expected = strsplit(block{1}, sprintf('\n'), 'CollapseDelimiters', false);
    actual = strsplit(actual, sprintf('\n'), 'CollapseDelimiters', false);
    for i = 1:max(numel(expected), numel(actual))
        assert(i <= numel(expected) && i <= numel(actual) && ...
               strcmp(expected{i}, actual{i}), ...
               sprintf('example output line %d differs from docs/matlab.md', i));
    end
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quote = char(39);
    quoted = [quote strrep(generator, quote, [quote '"' quote '"' quote]) quote];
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
