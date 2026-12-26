function [result, err] = ricemath_physstats_call(name, varargin)
    % Broadcast real arrays and call the shared C-library gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if any(cellfun(@isstruct, varargin))
        % A plain call never reaches this branch; the gateway reads the records.
        if nargout > 1
            [result, err] = ricemath_physstats_mex(name, false, varargin{:});
        else
            result = ricemath_physstats_mex(name, false, varargin{:});
            err = [];
        end
        return
    end
    [varargin, use_single] = physstats_broadcast(varargin);
    [result, err] = ricemath_physstats_mex(name, use_single, varargin{:});
    if ~isempty(err)
        err.message = physstats_message(err);
        if nargout < 2 && ~strcmp(err.kind_name, 'absent_limit')
            error(['ricemath:physstats:', err.kind_name], '%s', err.message);
        end
    end
end

function message = physstats_message(err)
    % Build the text of one error record; absent_limit keeps NaN in the value.
    switch err.kind_name
        case 'absent_limit'
            message = ['absent limit: ', err.reason];
        case 'invalid_input'
            message = ['invalid input ', err.field, ': ', err.reason];
        case 'no_value'
            message = ['no value: ', err.reason];
        otherwise
            message = [err.kind_name, ': ', err.field, ': ', err.reason];
    end
end

function [values, use_single] = physstats_broadcast(values)
    % Check that each input is a full real array and broadcast all to one shape.
    shape = 0;
    use_single = false;
    for index = 1:numel(values)
        value = values{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:physstats:invalid_input', 'Inputs must be full real numeric arrays');
        end
        use_single = use_single || isa(value, 'single');
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:physstats:invalid_input', 'Input shapes cannot broadcast');
        end
    end
    for index = 1:numel(values)
        values{index} = bsxfun(@plus, double(values{index}), shape);
    end
end
