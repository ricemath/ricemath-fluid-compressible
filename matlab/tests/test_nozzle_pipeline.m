function test_nozzle_pipeline()
    % TEST_NOZZLE_PIPELINE  The nozzle, compressor and pipeline functions against
    %   tests/data/nozzle_reference.tsv, tests/pipeline/refs.rs and
    %   tests/pipeline/refs_compression.rs (read in place) at the tolerances of tests/nozzle.rs,
    %   tests/pipeline.rs and tests/compression.rs, one invalid input for each function, and a
    %   check that every function of the two C headers has a wrapper.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function path = repo_file(varargin)
%!  root = fileparts(fileparts(fileparts(which('test_nozzle_pipeline'))));
%!  path = fullfile(root, varargin{:});
%!endfunction
%!function out = fc(name, varargin)
%!  out = feval(['ricemath.fluidcompressible.' name], varargin{:});
%!endfunction
%!function close_to(got, want, tol)
%!  assert(abs(got - want) <= tol * abs(want));
%!endfunction
%!function rows = tsv_rows(kind)
%!  lines = strsplit(fileread(repo_file('tests', 'data', 'nozzle_reference.tsv')), "\n");
%!  rows = {};
%!  for i = 1:numel(lines)
%!    parts = strsplit(lines{i}, "\t");
%!    if numel(parts) > 1 && strcmp(parts{1}, kind)
%!      rows{end + 1} = str2double(parts(2:end));
%!    end
%!  end
%!endfunction
%!function pipe = pipe_args(r)
%!  pipe = {r(2), r(3), r(4), r(5), r(6), r(7), r(8), r(9), r(10), 288.7, 101325};
%!endfunction
%!test
%! % every function of the two headers has a wrapper in matlab/generated
%! missing = {};
%! for h = {'nozzle_pipeline', 'pipe_flow'}
%!   text = fileread(repo_file('capi', 'include', ['ricemath_fluid_compressible_' h{1} '.h']));
%!   names = regexp(text, 'int32_t rm_comp_(\w+)\(', 'tokens');
%!   names = cellfun(@(c) c{1}, names, 'UniformOutput', false);
%!   names = names(cellfun(@isempty, regexp(names, '_f32$')));
%!   for i = 1:numel(names)
%!     file = repo_file('matlab', 'generated', '+ricemath', '+fluidcompressible', [names{i} '.m']);
%!     if exist(file, 'file') ~= 2
%!       missing{end + 1} = names{i};
%!     end
%!   end
%! end
%! assert(missing, {});
%!test
%! rows = tsv_rows('critical');
%! for i = 1:numel(rows)
%!   close_to(fc('nozzle_critical_pressure_ratio', rows{i}(1)), rows{i}(2), 1e-11);
%! end
%! rows = tsv_rows('choked_param');
%! for i = 1:numel(rows)
%!   close_to(fc('nozzle_choked_flow_parameter', rows{i}(1)), rows{i}(2), 1e-11);
%! end
%! rows = tsv_rows('param');
%! for i = 1:numel(rows)
%!   close_to(fc('nozzle_mass_flow_parameter', rows{i}(2), rows{i}(1)), rows{i}(3), 1e-11);
%! end
%!test
%! rows = tsv_rows('ratios');
%! assert(numel(rows) > 10);
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   tol = 1e-11 + 1e-8 * (r(2) < 1.01);
%!   got = fc('nozzle_pressure_ratios', r(2), r(1));
%!   for j = 1:3
%!     close_to(got(j), r(2 + j), tol);
%!   end
%! end
%! rows = tsv_rows('cf');
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   tol = 1e-11 + 1e-8 * (r(2) < 1.01);
%!   close_to(fc('nozzle_thrust_coefficient', r(2), r(3), r(1)), r(4), tol);
%! end
%!test
%! rows = tsv_rows('regime');
%! assert(numel(rows) > 100);
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   assert(fc('nozzle_regime', r(2), r(3), r(1)), round(r(4)));
%! end
%! rows = tsv_rows('shock');
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   tol = 1e-10 + 1e-7 * (r(2) < 1.01);
%!   got = fc('nozzle_shock_location', r(2), r(3), r(1));
%!   for j = 1:4
%!     close_to(got(j), r(3 + j), tol);
%!   end
%! end
%!test
%! rows = tsv_rows('choked_mdot');
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   close_to(fc('nozzle_choked_mass_flow', r(1), r(2), r(3), r(4), r(5)), r(6), 1e-11);
%!   close_to(fc('nozzle_throat_area_for_mass_flow', r(6), r(2), r(3), r(4), r(5)), r(1), 1e-11);
%! end
%! rows = tsv_rows('discharge');
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   got = fc('nozzle_discharge_mass_flow', r(1), r(2), r(3), r(4), r(5), r(6), r(7));
%!   close_to(got(1), r(8), 1e-11);
%!   assert(got(2), round(r(9)));
%! end
%! rows = tsv_rows('cstar');
%! for i = 1:numel(rows)
%!   close_to(fc('nozzle_characteristic_velocity', rows{i}(1), rows{i}(2), rows{i}(3)), ...
%!            rows{i}(4), 1e-11);
%! end
%! rows = tsv_rows('isp');
%! for i = 1:numel(rows)
%!   close_to(fc('nozzle_specific_impulse', rows{i}(1), rows{i}(2)), rows{i}(3), 1e-11);
%! end
%! close_to(fc('nozzle_thrust', 0.001, 1e6, 1.5), 1500, 1e-15);
%! close_to(fc('nozzle_mass_flow', 0.001, 1, 1e6, 300, 1.4, 287.05), ...
%!          fc('nozzle_choked_mass_flow', 0.001, 1e6, 300, 1.4, 287.05), 1e-11);
%!test
%! % compression constants of tests/pipeline/refs_compression.rs
%! lines = strsplit(fileread(repo_file('tests', 'pipeline', 'refs_compression.rs')), "\n");
%! c = struct();
%! for i = 1:numel(lines)
%!   t = regexp(lines{i}, 'const (\w+): f64 = ([0-9_.]+);', 'tokens');
%!   if ~isempty(t)
%!     c.(t{1}{1}) = str2double(strrep(t{1}{2}, '_', ''));
%!   end
%! end
%! assert(numel(fieldnames(c)), 6);
%! close_to(fc('isothermal_work_compression', 1e5, 1e6, 300, 1), c.ISO_WORK, 1e-13);
%! close_to(fc('isentropic_work_compression', 300, 1.4, 1e5, 1e6, 1, 0.78), c.ISEN_WORK, 1e-13);
%! close_to(fc('isentropic_t_rise_compression', 286.8, 54050, 432400, 1.4, 1), ...
%!          c.T_RISE_ETA1, 1e-13);
%! close_to(fc('isentropic_t_rise_compression', 286.8, 54050, 432400, 1.4, 0.78), ...
%!          c.T_RISE_ETA078, 1e-13);
%! n = fc('polytropic_exponent', 1.4, 0.78);
%! close_to(n, c.POLY_EXP, 1e-13);
%! close_to(fc('polytropic_efficiency_from_exponent', 1.4, n), 0.78, 1e-13);
%! s = fc('isentropic_efficiency_from_polytropic', 10, 1.4, 0.78);
%! close_to(s, c.ETA_S, 1e-13);
%! close_to(fc('polytropic_efficiency_from_isentropic', 10, 1.4, s), 0.78, 1e-12);
%! assert(fc('compression_power', 5000, 3), 15000);
%! close_to(fc('compression_power_mass', 5000, 0.016, 2), 625000, 1e-15);
%!test
%! % the sixty pipeline cases of tests/pipeline/refs.rs: formula, sg, t_avg, length, diameter,
%! % p1, p2, z_avg, efficiency, viscosity, Q
%! lines = strsplit(fileread(repo_file('tests', 'pipeline', 'refs.rs')), "\n");
%! rows = {};
%! on = false;
%! for i = 1:numel(lines)
%!   s = strtrim(lines{i});
%!   if ~isempty(strfind(s, 'const CASES:'))
%!     on = true;
%!   elseif on && strncmp(s, '];', 2)
%!     on = false;
%!   elseif on && s(1) == '['
%!     rows{end + 1} = str2double(strsplit(strrep(s(2:end - 2), '_', ''), ','));
%!   end
%! end
%! assert(numel(rows), 60);
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   f = round(r(1));
%!   a = pipe_args(r);
%!   q = r(11);
%!   close_to(fc('pipeline_flow', a{:}, f), q, 1e-12);
%!   close_to(fc('pipeline_inlet_pressure', a{:}, q, f), r(6), 1e-10);
%!   close_to(fc('pipeline_outlet_pressure', a{:}, q, f), r(7), 1e-10);
%!   close_to(fc('pipeline_length', a{:}, q, f), r(4), 1e-10);
%!   close_to(fc('pipeline_diameter', a{:}, q, f), r(5), 1e-10);
%!   all = fc('pipeline_flow_all', a{:});
%!   assert(numel(all), 8);
%!   close_to(all(f + 1), q, 1e-12);
%! end
%!test
%! % one invalid input for each function raises ricemath:fluidcompressible:invalid_input
%! good = {0.7, 280, 1e5, 0.3, 9e6, 2e6, 0.9, 1, 1e-5, 288.7, 101325};
%! bad = good;
%! bad{1} = 0;
%! cases = {@() fc('nozzle_mass_flow_parameter', NaN, 1.4), ...
%!   @() fc('nozzle_choked_flow_parameter', NaN), ...
%!   @() fc('nozzle_mass_flow', NaN, 1, 1e6, 300, 1.4, 287), ...
%!   @() fc('nozzle_choked_mass_flow', NaN, 1e6, 300, 1.4, 287), ...
%!   @() fc('nozzle_throat_area_for_mass_flow', NaN, 1e6, 300, 1.4, 287), ...
%!   @() fc('nozzle_critical_pressure_ratio', NaN), ...
%!   @() fc('nozzle_thrust_coefficient', NaN, 0.1, 1.4), ...
%!   @() fc('nozzle_thrust', NaN, 1e6, 1.5), ...
%!   @() fc('nozzle_characteristic_velocity', NaN, 1.2, 400), ...
%!   @() fc('nozzle_specific_impulse', NaN, 1700), ...
%!   @() fc('nozzle_discharge_mass_flow', NaN, 1e6, 300, 8e5, 1.4, 287, 0.9), ...
%!   @() fc('nozzle_pressure_ratios', NaN, 1.4), ...
%!   @() fc('nozzle_shock_location', NaN, 0.6, 1.4), ...
%!   @() fc('isothermal_work_compression', NaN, 1e6, 300, 1), ...
%!   @() fc('isentropic_work_compression', NaN, 1.4, 1e5, 1e6, 1, 0.78), ...
%!   @() fc('isentropic_t_rise_compression', NaN, 54050, 432400, 1.4, 1), ...
%!   @() fc('polytropic_exponent', NaN, 0.78), ...
%!   @() fc('polytropic_efficiency_from_exponent', NaN, 1.5), ...
%!   @() fc('isentropic_efficiency_from_polytropic', NaN, 1.4, 0.78), ...
%!   @() fc('polytropic_efficiency_from_isentropic', NaN, 1.4, 0.7), ...
%!   @() fc('compression_power', NaN, 3), ...
%!   @() fc('compression_power_mass', NaN, 0.016, 2), ...
%!   @() fc('nozzle_regime', NaN, 0.6, 1.4), ...
%!   @() fc('pipeline_flow', bad{:}, 0), ...
%!   @() fc('pipeline_flow_all', bad{:}), ...
%!   @() fc('pipeline_inlet_pressure', bad{:}, 30, 0), ...
%!   @() fc('pipeline_outlet_pressure', bad{:}, 30, 0), ...
%!   @() fc('pipeline_length', bad{:}, 30, 0), ...
%!   @() fc('pipeline_diameter', bad{:}, 30, 0)};
%! assert(numel(cases), 29);
%! for i = 1:numel(cases)
%!   try
%!     cases{i}();
%!     error('test:noerror', 'case %d did not raise an error', i);
%!   catch e
%!     assert(e.identifier, 'ricemath:fluidcompressible:invalid_input');
%!   end
%! end
