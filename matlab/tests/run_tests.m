function failures = run_tests()
    % RUN_TESTS  Run test() on every test_*.m file beside this file.
    %   FAILURES = run_tests() returns the number of failed %!test blocks.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for i = 1:numel(files)
        [passed, total] = test(fullfile(here, files(i).name), 'quiet', stdout);
        printf('%s: %d of %d passed\n', files(i).name, passed, total);
        failures = failures + (total - passed);
    end
end
