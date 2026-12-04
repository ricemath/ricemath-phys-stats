function result = ricemath_physstats_call(name, varargin)
    % Broadcast real arrays and call the shared C-library gateway.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    use_single = false;
    for index = 1:numel(varargin)
        value = varargin{index};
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
    result = ricemath_physstats_mex(name, use_single, varargin{:});
end
