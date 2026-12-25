function [out, err] = ricemath_fluidcompressible_call(outputs, name, nint, varargin)
    % RICEMATH_FLUIDCOMPRESSIBLE_CALL  Call one C function through the MEX gateway.
    %   [OUT, ERR] = ricemath_fluidcompressible_call(OUTPUTS, NAME, NINT, A1, ..., AN)
    %   broadcasts the real inputs, keeps their shape, and calls the gateway.
    %   OUTPUTS is the public caller output count; one output raises a C error.
    %   With two outputs, a C error returns OUT = [] and ERR details; success has ERR = [].
    %   NINT is 1 when the last input is a scalar integer code, else 0.
    %   A single input gives the f32 export and a single result; else the result is double.
    %   A scalar struct among the inputs gives the measured call (see
    %   ricemath_fluidcompressible_measured).
    %   Errors: ricemath:fluidcompressible:invalid_argument for a bad input, and the kind of
    %   the C status (for example ricemath:fluidcompressible:invalid_input) for a C error.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    floats = varargin(1:numel(varargin) - nint);
    if ~all(cellfun(@(x) isfloat(x) && isreal(x), floats))
        if any(cellfun(@isstruct, floats))
            out = ricemath_fluidcompressible_measured(name, nint, varargin{:});
            err = [];
            return
        end
        error('ricemath:fluidcompressible:invalid_argument', ...
              'inputs must be real floating-point arrays');
    end
    cls = 'double';
    if any(cellfun(@(x) isa(x, 'single'), floats))
        cls = 'single';
    end
    shape = zeros(size(floats{1}), cls);
    for i = 2:numel(floats)
        shape = shape + zeros(size(floats{i}), cls);
    end
    floats = cellfun(@(x) cast(x, cls) .* ones(size(shape), cls), floats, 'UniformOutput', false);
    [out, err] = ricemath_fluidcompressible_mex(name, floats{:}, ...
                                                varargin{numel(floats) + 1:end});
    if ~isempty(err) && outputs < 2
        error(['ricemath:fluidcompressible:' err.kind_name], '%s', err.message);
    end
end
