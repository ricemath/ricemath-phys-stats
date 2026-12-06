function test_part1()
    % Verify namespace coverage, shape, errors, and native Rust bits.
    % Copyright (c) 2026 Kevin J. Rice
    names = ricemath_physstats_mex('functions');
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    assert(sort(strsplit(strtrim(listed), '\n')), sort(names(:)'));
    for item = names(:)'
        assert(~isempty(which(['ricemath.physstats.', item{1}])));
    end
    cargo = fileread('Cargo.toml');
    version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(ricemath.physstats.version(), version{1});
    assert(size(ricemath.physstats.asimov_discovery_z([1; 2], [3, 4, 5])), [2, 3]);
    assert(size(ricemath.physstats.normal_sf(zeros(0, 3))), [0, 3]);
    pair = ricemath.physstats.p_value_from_q(single([0, 1]));
    assert(size(pair.p), [1, 2]);
    assert(isa(pair.z, 'single'));
    assert(isa(ricemath.physstats.discovery_count(1, single(2)), 'uint32'));
    caught = false;
    try
        ricemath.physstats.poisson_pmf(-1, 2);
    catch fault
        caught = strcmp(fault.identifier, 'ricemath:physstats:invalid_input');
    end
    assert(caught);
    caught = false;
    try
        ricemath.physstats.asimov_discovery_z(ones(2, 3), ones(4, 1));
    catch fault
        caught = strcmp(fault.identifier, 'ricemath:physstats:invalid_input');
    end
    assert(caught);
    % Expected bits come from one Rust fixture_results run supplied by the gate.
    rows = strsplit(strtrim(fileread(getenv('RICEMATH_PHYS_STATS_RESULTS'))), '\n');
    chosen = {'normal_sf', 'asimov_discovery_z', 'poisson_pmf'};
    for name = chosen
        for precision = {'f64', 'f32'}
            check_native(rows, names, name{1}, precision{1});
        end
    end
end

function check_native(rows, names, name, precision)
    % Compare a successful Rust result without decimal conversion of its bits.
    % Copyright (c) 2026 Kevin J. Rice
    for row = rows
        cols = strsplit(row{1}, '\t');
        if numel(cols) ~= 8 || ~strcmp(cols{2}, precision) || ~strcmp(cols{7}, '0')
            continue
        end
        if ~strcmp(names{str2double(cols{3}) + 1}, name)
            continue
        end
        args = num2cell(hex2num(strsplit(cols{5}, ',')'));
        if strcmp(precision, 'f32')
            args = cellfun(@single, args, 'UniformOutput', false);
        end
        expected = hex2num(cols{6});
        if any(expected == [0, 0.5, 1])
            continue
        end
        actual = feval(['ricemath.physstats.', name], args{:});
        if strcmp(precision, 'f32')
            assert(isa(actual, 'single'));
            assert(typecast(actual, 'uint32'), typecast(single(expected), 'uint32'));
        else
            assert(typecast(actual, 'uint64'), typecast(expected, 'uint64'));
        end
        return
    end
    error('Missing native result for %s %s', name, precision);
end

%!test
%! test_part1();
