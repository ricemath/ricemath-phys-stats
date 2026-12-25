function test_vector_args()
    % The four Cash functions with vector inputs agree with the reference rows.
    % Bad vector calls name the bad input.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'data', 'fraction_cash.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    checked = 0;
    for index = 1:numel(lines)
        line = lines{index};
        if isempty(line) || line(1) == '#'
            continue
        end
        cols = strsplit(line, '\t');
        kind = cols{1};
        if ~any(strcmp(kind, {'cash', 'cstat', 'cstat_expected', 'wstat'}))
            continue
        end
        args = strsplit(cols{2}, '|');
        want = str2double(strsplit(strtrim(cols{3}), ' '));
        if strcmp(kind, 'cash') || strcmp(kind, 'cstat')
            counts = str2double(strsplit(args{1}, ' '));
            model = str2double(strsplit(args{2}, ' '));
            got = feval(['ricemath.physstats.', kind], counts, model);
            bound = 1e-13 * abs(want) + 1e-13;
        elseif strcmp(kind, 'cstat_expected')
            model = str2double(strsplit(args{1}, ' '));
            got = ricemath.physstats.cstat_expected(model);
            bound = 1e-9 * abs(want) + 1e-12;
        else
            % The reference row gives tau before the model; the C order is model, then tau.
            on = str2double(strsplit(args{1}, ' '));
            off = str2double(strsplit(args{2}, ' '));
            tau = str2double(args{3});
            model = str2double(strsplit(args{4}, ' '));
            got = ricemath.physstats.wstat(on, off, model, tau);
            bound = 1e-12 * abs(want) + 1e-12;
        end
        assert(all(size(got) == size(want)), line);
        assert(all(abs(double(got(:)) - want(:)) <= bound(:)), line);
        checked = checked + 1;
    end
    assert(checked >= 4, 'reference rows were not read');
    % One call with unequal lengths, and one call with a count that is not a whole number.
    failed = false;
    try
        ricemath.physstats.cash([1 2 3], [1 2]);
    catch error_value
        failed = true;
        assert(~isempty(strfind(error_value.message, 'model')), error_value.message);
    end
    assert(failed, 'unequal lengths must fail');
    failed = false;
    try
        ricemath.physstats.cstat([1.5 2], [1 2]);
    catch error_value
        failed = true;
        assert(~isempty(strfind(error_value.message, 'counts')), error_value.message);
    end
    assert(failed, 'a bad count must fail');
end

%!test
%! test_vector_args();
