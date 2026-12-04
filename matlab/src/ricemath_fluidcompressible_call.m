function out = ricemath_fluidcompressible_call(name, nint, varargin)
    % RICEMATH_FLUIDCOMPRESSIBLE_CALL  Call one C function through the MEX gateway.
    %   OUT = ricemath_fluidcompressible_call(NAME, NINT, A1, ..., AN) checks the inputs,
    %   broadcasts the real arrays A1..AN to one size, keeps that shape, and calls the gateway.
    %   NINT is 1 when the last input is a scalar integer code, else 0.
    %   A single input gives the f32 export and a single result; else the result is double.
    %   Errors: ricemath:fluidcompressible:invalid_argument for a bad input, and the kind of
    %   the C status (for example ricemath:fluidcompressible:invalid_input) for a C error.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    floats = varargin(1:numel(varargin) - nint);
    if ~all(cellfun(@(x) isfloat(x) && isreal(x), floats))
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
    out = ricemath_fluidcompressible_mex(name, floats{:}, varargin{numel(floats) + 1:end});
end
