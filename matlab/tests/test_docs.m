function test_docs()
    % Given the guide, the executable example and every public name stay in sync.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    block = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(~isempty(block), 'Missing MATLAB example block');
    assert(block{end}{1}, fileread(script), 'Documented MATLAB script differs');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing expected output block');
    actual = evalc('eval(fileread(script))');
    compare_lines(actual, expected{1});
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I "', generator, '" --list']);
    assert(status, 0);
    names = [strsplit(strtrim(listed), '\n'), {'version'}];
    for name = names
        assert(~isempty(strfind(document, ['`ricemath.physstats.', name{1}, '('])), ...
               ['Missing API entry: ', name{1}]);
    end
end

function compare_lines(actual, expected)
    % Report the first changed output line, including missing or extra lines.
    % Copyright (c) 2026 Kevin J. Rice
    actual = strsplit(actual, '\n', 'CollapseDelimiters', false);
    expected = strsplit(expected, '\n', 'CollapseDelimiters', false);
    for index = 1:max(numel(actual), numel(expected))
        assert(index <= numel(actual) && index <= numel(expected), ...
               sprintf('Example output line %d: line count differs', index));
        assert(strcmp(actual{index}, expected{index}), ...
               sprintf('Example output line %d: expected "%s", got "%s"', ...
                       index, expected{index}, actual{index}));
    end
end

%!test
%! test_docs();

%!test
%! compare_lines(sprintf('first\nsecond\n'), sprintf('first\nsecond\n'));
%! fail('compare_lines(sprintf(''first\nchanged\n''), sprintf(''first\nsecond\n''))', ...
%!      'Example output line 2');
