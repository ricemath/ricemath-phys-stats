function test_replay()
    % Given native fixture rows, public wrappers preserve statuses, bits and fields.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_PHYS_STATS_RESULTS');
    assert(~isempty(path), 'RICEMATH_PHYS_STATS_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = ricemath_physstats_mex('functions');
    seen = false(2, numel(names));
    counts = [0, 0];
    details = native_details();
    error_count = 0;
    differences = 0;
    for index = 1:numel(lines) - 1
        cols = strsplit(lines{index}, '\t');
        assert(numel(cols), 8);
        assert(cols{1}, 'R');
        precision = find(strcmp(cols{2}, {'f64', 'f32'}));
        assert(numel(precision), 1);
        id = str2double(cols{3}) + 1;
        assert(id >= 1 && id <= numel(names) && fix(id) == id);
        name = names{id};
        seen(precision, id) = true;
        counts(precision) = counts(precision) + 1;
        try
            error_count = error_count + replay_row(cols, name, details);
        catch fault
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'line %d %s: %s\n', index, name, fault.message);
            end
        end
    end
    ending = regexp(lines{end}, '^END ([0-9]+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing END count');
    assert(sum(counts), str2double(ending{1}));
    assert(error_count, size(details, 1));
    % The beta and fraction functions replay from tests/data in test_fraction_cash.
    % The five on/off and Gaussian Feldman-Cousins functions replay in test_z_bi_fc_gauss.
<<<<<<< HEAD
    % The two ratio limits replay from tests/data/count_ratio.tsv in test_ratio.
    % The four Cash functions with vector inputs have no fixture rows.
    % test_vector_args covers them.
    pattern = ['^(beta_|fraction_|onoff_p_bi$|onoff_z_bi$|fc_gauss_|', ...
               'cash$|cstat$|cstat_expected$|wstat$|count_ratio_interval|hardness_ratio_interval)'];
=======
    % The two count ratio functions replay from tests/data in test_count_ratio.
    % The four Cash functions with vector inputs have no fixture rows.
    % test_vector_args covers them.
    pattern = ['^(beta_|fraction_|onoff_p_bi$|onoff_z_bi$|fc_gauss_|', ...
               'cash$|cstat$|cstat_expected$|wstat$|', ...
               'count_ratio_interval$|hardness_ratio_interval$)'];
>>>>>>> 11121cf23757e06efe5b768877cd1626f4ab5ad2
    covered = ~cellfun(@isempty, regexp(names, pattern, 'once'));
    assert(all(all(seen(:, ~covered))), 'Every bound function needs a fixture in both precisions');
    fprintf('MATLAB replay: %d f64 + %d f32 = %d rows, %d differences\n', ...
            counts(1), counts(2), sum(counts), differences);
    assert(differences, 0);
end

function failed = replay_row(cols, name, details)
    % Decode hexadecimal doubles without treating the absent marker as a number.
    % Copyright (c) 2026 Kevin J. Rice
    args = num2cell(decode_bits(cols{5}));
    expected = decode_bits(cols{6});
    if strcmp(cols{2}, 'f32')
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    call = @() feval(['ricemath.physstats.', name], args{:});
    [result, fault] = call();
    status = str2double(cols{7});
    failed = status ~= 0;
    if status == 0
        assert(isempty(fault));
        assert(result_bits(result), result_bits(expected));
        assert(result_bits(call()), result_bits(expected));
        assert(cols{8}, '-');
    else
        assert(isempty(result));
        assert(fault.status, status);
        field = fault.field;
        if isempty(field)
            field = '-';
        end
        assert(field, cols{8});
        assert(fault.code, status);
        assert(fault.set, uint32(0));
        match = strcmp(details(:, 2), cols{2}) & strcmp(details(:, 3), cols{3}) & ...
                strcmp(details(:, 4), cols{4});
        assert(sum(match), 1);
        reference = details(match, :);
        assert(fault.status, str2double(reference{5}));
        assert(field, reference{6});
        assert(fault.reason, reference{7});
        assert(fault.set, uint32(str2double(reference{8})));
        check_numbers(fault, reference(9:13));
        assert(sort(fieldnames(fault)), ...
               sort({'status'; 'kind_name'; 'message'; 'code'; 'set'; 'field'; 'reason'}));
        check_thrown(call, fault);
    end
end

function details = native_details()
    % The optional native mode supplies every detail without changing the shared R format.
    % Copyright (c) 2026 Kevin J. Rice
    [status, text] = system(['nice -n 10 cargo run --offline --locked -j 2 --quiet ', ...
                             '-p ricemath-phys-stats-wasm --example fixture_results -- --details']);
    assert(status, 0, 'Native error-detail producer failed');
    lines = strsplit(strtrim(text), '\n');
    details = cell(numel(lines) - 1, 13);
    for index = 1:size(details, 1)
        columns = strsplit(lines{index}, '\t');
        assert(numel(columns), 13);
        assert(columns{1}, 'D');
        details(index, :) = columns;
    end
    assert(lines{end}, sprintf('END %d', size(details, 1)));
end

function check_numbers(fault, reference)
    % Set bits determine field presence; integers retain all 64 bits.
    % Copyright (c) 2026 Kevin J. Rice
    fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:numel(fields)
        present = bitget(fault.set, index) ~= 0;
        assert(isfield(fault, fields{index}), present);
        if present
            value = fault.(fields{index});
            if index <= 3
                expected = bitor(bitshift(uint64(hex2dec(reference{index}(1:8))), 32), ...
                                 uint64(hex2dec(reference{index}(9:16))));
                assert(value, expected);
            else
                assert(num2hex(value), reference{index});
            end
        end
    end
end

function check_thrown(call, fault)
    % Given a failed two-output call, one output throws the same kind and text.
    % Copyright (c) 2026 Kevin J. Rice
    caught = false;
    try
        call();
    catch thrown
        caught = true;
        assert(thrown.identifier, ['ricemath:physstats:', fault.kind_name]);
        assert(thrown.message, fault.message);
    end
    assert(caught);
end

function values = decode_bits(text)
    % A dash denotes an absent list, including on every error row.
    % Copyright (c) 2026 Kevin J. Rice
    values = [];
    if ~strcmp(text, '-')
        assert(~isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once')));
        values = hex2num(strsplit(text, ',')');
    end
end

function bits = result_bits(result)
    % Compare NaNs by bits too; structured fields retain the C output order.
    % Copyright (c) 2026 Kevin J. Rice
    if isstruct(result)
        result = cell2mat(struct2cell(result));
    end
    bits = num2hex(double(result(:)));
end

%!test
%! test_replay();

%!test
%! saved = getenv('RICEMATH_PHYS_STATS_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_PHYS_STATS_RESULTS', saved));
%! setenv('RICEMATH_PHYS_STATS_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_PHYS_STATS_RESULTS');
