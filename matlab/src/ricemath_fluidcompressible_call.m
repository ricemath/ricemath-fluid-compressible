function out = ricemath_fluidcompressible_call(name, nint, varargin)
%RICEMATH_FLUIDCOMPRESSIBLE_CALL  Call one C function through the MEX gateway.
%   OUT = ricemath_fluidcompressible_call(NAME, NINT, A1, ..., AN) checks the inputs,
%   broadcasts the real arrays A1..AN to one size, keeps that shape, and calls the gateway.
%   NINT is 1 when the last input is a scalar integer code, else 0.
%   A single input gives the f32 export and a single result; else the result is double.
%   Errors: ricemath:fluidcompressible:invalid_argument for a bad input, and the kind of
%   the C status (for example ricemath:fluidcompressible:invalid_input) for a C error.
%
%   Copyright (c) 2026 Kevin J. Rice
    nfloat = numel(varargin) - nint;
    floats = varargin(1:nfloat);
    for i = 1:nfloat
        if ~isfloat(floats{i}) || ~isreal(floats{i})
            error('ricemath:fluidcompressible:invalid_argument', ...
                  'input %d must be a real floating-point array', i);
        end
    end
    cls = 'double';
    if any(cellfun(@issingle, floats))
        cls = 'single';
    end
    shape = zeros(size(floats{1}), cls);
    for i = 2:nfloat
        shape = shape + zeros(size(floats{i}), cls);
    end
    for i = 1:nfloat
        floats{i} = cast(floats{i}, cls);
        if ~isequal(size(floats{i}), size(shape))
            floats{i} = floats{i} .* ones(size(shape), cls);
        end
    end
    out = ricemath_fluidcompressible_mex(name, floats{:}, varargin{nfloat + 1:end});
end
