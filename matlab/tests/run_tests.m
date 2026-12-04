function failures = run_tests()
%RUN_TESTS  Run test() on every test_*.m file beside this file.
%   FAILURES = run_tests() returns the number of failed %!test blocks.
%   Use exit(run_tests()) in a batch run.
%
%   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for i = 1:numel(files)
        [~, name] = fileparts(files(i).name);
        [passed, total] = test(name, 'quiet', stdout);
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed);
    end
end
