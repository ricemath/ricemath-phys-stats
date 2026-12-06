function failures = run_tests()
    % Run every Octave binding test and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for item = files'
        [passed, total] = test(fullfile(item.folder, item.name), 'verbose');
        failures = failures + total - passed;
        if total == 0
            failures = failures + 1;
        end
    end
end
