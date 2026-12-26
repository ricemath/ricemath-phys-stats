function [result, err] = ricemath_physstats_call(name, varargin)
    % Broadcast real arrays and call the shared C-library gateway.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    use_single = false;
    for index = 1:numel(varargin)
        value = varargin{index};
        if isstruct(value)
            % A plain call never reaches this branch; the gateway reads the records.
            if nargout > 1
                [result, err] = ricemath_physstats_mex(name, false, varargin{:});
            else
                result = ricemath_physstats_mex(name, false, varargin{:});
                err = [];
            end
            return
        end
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
    for index = 1:numel(varargin)
        varargin{index} = bsxfun(@plus, double(varargin{index}), shape);
    end
    [result, err] = ricemath_physstats_mex(name, use_single, varargin{:});
    if ~isempty(err)
        if strcmp(err.kind_name, 'absent_limit')
            % The value holds NaN for the limit that does not exist; the kind says why.
            err.message = ['absent limit: ', err.reason];
        elseif strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ', err.field, ': ', err.reason];
        elseif strcmp(err.kind_name, 'no_value')
            err.message = ['no value: ', err.reason];
        else
            err.message = [err.kind_name, ': ', err.field, ': ', err.reason];
        end
        if nargout < 2 && ~strcmp(err.kind_name, 'absent_limit')
            error(['ricemath:physstats:', err.kind_name], '%s', err.message);
        end
    end
end
