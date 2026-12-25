function out = ricemath_fluidcompressible_measured(name, nint, varargin)
    % RICEMATH_FLUIDCOMPRESSIBLE_MEASURED  Call one function with measured scalar inputs.
    %   OUT = ricemath_fluidcompressible_measured(NAME, NINT, A1, ..., AN)
    %   Each real input is a real scalar (exact) or a scalar struct with the fields
    %   value and std_dev (std_dev is 0 when absent). Inputs are independent.
    %   OUT is a struct with value, std_dev, gradient (one number per real input, in
    %   argument order) and unavailable (field name -> reason, empty when all are available).
    %   An output that has no correct standard deviation is NaN and named in unavailable.
    %   Errors: ricemath:fluidcompressible:invalid_argument, bad_std_dev, invalid_input,
    %   unavailable and the other kinds of the C status.
    %   Warning: ricemath:fluidcompressible:near_limit.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    names = strsplit(ricemath_fluidcompressible_mex('measured_args', name), ',');
    n = numel(names);
    if numel(varargin) ~= n + nint
        error('ricemath:fluidcompressible:invalid_argument', 'wrong number of arguments');
    end
    values = zeros(1, n);
    devs = zeros(1, n);
    for i = 1:n
        [values(i), devs(i)] = split_input(varargin{i}, names{i});
    end
    row = ricemath_fluidcompressible_mex('measured', name, values, devs, varargin{n + 1:end});
    out = build_result(row, n, names);
end

function [value, dev] = split_input(arg, label)
    % Return the nominal value and deviation of one input; a plain number is exact.
    dev = 0;
    if isstruct(arg)
        if numel(arg) ~= 1
            error('ricemath:fluidcompressible:invalid_argument', ...
                  'input %s: an array of structs is not accepted, pass one scalar struct', label);
        end
        extra = setdiff(fieldnames(arg), {'value'; 'std_dev'});
        if ~isempty(extra) || ~isfield(arg, 'value')
            error('ricemath:fluidcompressible:invalid_argument', ...
                  'input %s: a struct needs the field value and may have std_dev only', label);
        end
        if isfield(arg, 'std_dev')
            dev = scalar_of(arg.std_dev, label, 'std_dev');
        end
        value = scalar_of(arg.value, label, 'value');
    else
        value = scalar_of(arg, label, 'value');
    end
end

function x = scalar_of(arg, label, part)
    % Return one real finite-or-not number as double, or raise a clear error.
    if ~(isnumeric(arg) && isreal(arg) && isscalar(arg))
        id = 'invalid_argument';
        if strcmp(part, 'std_dev')
            id = 'bad_std_dev';
        end
        error(['ricemath:fluidcompressible:' id], ...
              'input %s: %s must be a real numeric scalar (std_dev is the field name)', ...
              label, part);
    end
    x = double(arg);
end

function out = build_result(row, n, names)
    % Make the result struct and apply the note: near_limit warns, unavailable gives NaN.
    out = struct('value', row(1), 'std_dev', row(2), 'gradient', row(4:3 + n), ...
                 'unavailable', struct());
    note = row(3);
    kind = mod(note, 256);
    at = floor(note / 256);
    if kind == 1
        label = 'a seam';
        if at >= 1 && at <= n
            label = ['input ' names{at}];
        end
        warning('ricemath:fluidcompressible:near_limit', ...
                'near_limit: %s is within 2 standard deviations of a limit', label);
    elseif kind == 2
        out = mark_unavailable(out);
    end
end

function out = mark_unavailable(out)
    % Name each NaN output in out.unavailable; raise when no output is available.
    reason = 'the output has no correct standard deviation';
    for key = {'value', 'std_dev'}
        if isnan(out.(key{1}))
            out.unavailable.(key{1}) = reason;
        end
    end
    if any(isnan(out.gradient))
        out.unavailable.gradient = reason;
    end
    if isfield(out.unavailable, 'value') && isfield(out.unavailable, 'std_dev')
        error('ricemath:fluidcompressible:unavailable', 'unavailable: %s', reason);
    end
end
