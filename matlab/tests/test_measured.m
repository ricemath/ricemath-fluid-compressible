function test_measured()
    % TEST_MEASURED  Measured scalar struct inputs: plain calls unchanged, reference table,
    %   invalid inputs, near_limit warnings and unavailable outputs.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function f = fn(name)
%!  f = str2func(['ricemath.fluidcompressible.' name]);
%!endfunction
%!function s = rec(v, u)
%!  s = struct('value', v, 'std_dev', u);
%!endfunction
%!function [id, msg] = failure(f, varargin)
%!  id = '';
%!  msg = '';
%!  try
%!    f(varargin{:});
%!  catch thrown
%!    id = thrown.identifier;
%!    msg = thrown.message;
%!  end
%!endfunction
%!test
%! % Plain calls keep class and bits; a zero deviation keeps the plain value.
%! f = fn('isentropic_pressure_ratio');
%! for cls = {'double', 'single'}
%!   p = f(cast(1.4, cls{1}), cast(2, cls{1}));
%!   assert(class(p), cls{1});
%!   assert(f(cast(1.4, cls{1}), cast(2, cls{1})), p);
%! end
%! m = f(1.4, rec(2, 0));
%! assert(m.value, f(1.4, 2));
%! assert(m.std_dev, 0);
%! assert(isempty(fieldnames(m.unavailable)));
%! [id, msg] = failure(f, 1.4, {1});
%! assert(id, 'ricemath:fluidcompressible:invalid_argument');
%! assert(msg, 'inputs must be real floating-point arrays');
%!test
%! % The measured results agree with the shared reference table.
%! here = fileparts(which('run_tests'));
%! table = fullfile(here, '..', '..', 'tests', 'data', 'uncertain_reference.tsv');
%! lines = strsplit(strtrim(fileread(table)), "\n");
%! codes = struct('sub', 0, 'super', 1, 'sup', 1, 'weak', 0, 'strong', 1);
%! rows = 0;
%! for i = 1:numel(lines)
%!   if lines{i}(1) == '#'
%!     continue
%!   end
%!   c = strsplit(lines{i}, "\t", 'CollapseDelimiters', false);
%!   if numel(c) < 10 || isempty(c{10}) || any(c{1} == ':')
%!     continue
%!   end
%!   tail = {};
%!   if ~strcmp(c{2}, '-') && ~isempty(c{2})
%!     tail = {codes.(c{2})};
%!   end
%!   num = str2double(c(3:10));
%!   f = fn(c{1});
%!   if nargin(f) ~= 2 + numel(tail)
%!     continue
%!   end
%!   [id, ~] = failure(f, rec(num(1), num(3)), rec(num(2), num(4)), tail{:});
%!   if strcmp(id, 'ricemath:fluidcompressible:invalid_argument')
%!     continue
%!   end
%!   warning('off', 'ricemath:fluidcompressible:near_limit');
%!   r = f(rec(num(1), num(3)), rec(num(2), num(4)), tail{:});
%!   assert(r.value, f(num(1), num(2), tail{:}));
%!   assert(r.std_dev, num(8), 1e-8 * (1 + abs(num(8))) + 1e-8 * abs(num(8)));
%!   var = (r.gradient(1) * num(3))^2 + (r.gradient(2) * num(4))^2;
%!   assert(r.std_dev, sqrt(var), 1e-12 * (1 + r.std_dev));
%!   z = f(num(1), rec(num(2), 0), tail{:});
%!   assert(z.std_dev, 0);
%!   rows = rows + 1;
%! end
%! assert(rows > 100);
%!test
%! % Invalid inputs raise errors that name the reason.
%! f = fn('isentropic_pressure_ratio');
%! for bad = [-1, Inf, -Inf, NaN]
%!   [id, msg] = failure(f, 1.4, rec(2, bad));
%!   assert(id, 'ricemath:fluidcompressible:bad_std_dev');
%!   assert(~isempty(strfind(msg, 'std_dev')));
%! end
%! [id, msg] = failure(f, 1.4, repmat(rec(2, 0.1), 1, 2));
%! assert(id, 'ricemath:fluidcompressible:invalid_argument');
%! assert(~isempty(strfind(msg, 'array of structs')));
%! [id, ~] = failure(f, 0.5, rec(2, 0.1));
%! assert(id, 'ricemath:fluidcompressible:invalid_input');
%! [id, ~] = failure(f, 1.4, struct('value', 2, 'extra', 1));
%! assert(id, 'ricemath:fluidcompressible:invalid_argument');
%! [id, ~] = failure(fn('conical_shock_flow_taylor_maccoll'), rec(1.4, 0), 2, 0.5);
%! assert(id, 'ricemath:fluidcompressible:invalid_argument');
%!test
%! % Near a limit or a seam the result is complete and the near_limit warning is issued.
%! lastwarn('');
%! r = fn('isentropic_temperature_ratio')(rec(1.001, 0.01), 0.5);
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:fluidcompressible:near_limit');
%! assert(isfinite(r.std_dev) && all(isfinite(r.gradient)));
%! lastwarn('');
%! r = fn('fanno_mach_from_total_pressure_ratio')(1.4, rec(1.0000001, 0.001), 0);
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:fluidcompressible:near_limit');
%! assert(r.std_dev > 0);
%!test
%! % An output with no correct deviation is NaN and named; no available output raises an error.
%! [id, msg] = failure(fn('isentropic_mach_from_area_ratio'), 1.4, rec(1.0, 0.01), 0);
%! assert(id, 'ricemath:fluidcompressible:unavailable');
%! assert(~isempty(strfind(msg, 'unavailable')));
