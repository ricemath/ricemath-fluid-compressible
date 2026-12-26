function test_pipe_flow()
    % TEST_PIPE_FLOW  The six pipe flow functions against the reference rows of
    %   tests/pipe_flow/refs.rs (read in place) at the tolerance of tests/pipe_flow.rs, one
    %   invalid input for each, and a check that the wrappers of the C header exist.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function path = repo_file(varargin)
%!  root = fileparts(fileparts(fileparts(which('test_pipe_flow'))));
%!  path = fullfile(root, varargin{:});
%!endfunction
%!function rows = ref_rows(tag)
%!  lines = strsplit(fileread(repo_file('tests', 'pipe_flow', 'refs.rs')), "\n");
%!  rows = {};
%!  on = false;
%!  for i = 1:numel(lines)
%!    s = strtrim(lines{i});
%!    if ~isempty(strfind(s, ['const ' tag ':']))
%!      on = true;
%!    elseif on && strncmp(s, '];', 2)
%!      on = false;
%!    elseif on && s(1) == '['
%!      s = strrep(s(2:end - 2), '_', '');
%!      rows{end + 1} = str2double(strsplit(s, ','));
%!    end
%!  end
%!endfunction
%!function close_to(got, want, tol)
%!  assert(abs(got - want) <= tol * abs(want));
%!endfunction
%!test
%! % isothermal rows: p1, G, T, R, f, L, D, p2
%! rows = ref_rows('ISO');
%! assert(numel(rows), 5);
%! fc = @ricemath.fluidcompressible;
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   flow = ricemath.fluidcompressible.isothermal_mass_flux(r(1), r(8), r(3), r(4), r(5), r(6), r(7));
%!   assert(flow(3), 0);
%!   close_to(flow(1), r(2), 1e-9);
%!   close_to(ricemath.fluidcompressible.isothermal_outlet_pressure(r(1), r(2), r(3), r(4), r(5), r(6), r(7)), r(8), 1e-9);
%!   close_to(ricemath.fluidcompressible.isothermal_inlet_pressure(r(8), r(2), r(3), r(4), r(5), r(6), r(7)), r(1), 1e-9);
%! end
%!test
%! ratio = ricemath.fluidcompressible.isothermal_choke_pressure_ratio(0.02 * 100 / 0.05);
%! close_to(ratio^2 - 1 - 2 * log(ratio), 40, 1e-9);
%! assert(ricemath.fluidcompressible.isothermal_choke_pressure_ratio(0), 1);
%! flow = ricemath.fluidcompressible.isothermal_mass_flux(5e5, 1e3, 300, 287.05, 0.02, 100, 0.05);
%! assert(flow(3), 1);
%! close_to(flow(2), 5e5 / ratio, 1e-9);
%!test
%! % adiabatic rows: gamma, M1, f L / D, M2, p2/p1, T2/T1
%! rows = ref_rows('ADI');
%! assert(numel(rows), 6);
%! p1 = 3e5; t1 = 300; gas = 287.05;
%! for i = 1:numel(rows)
%!   r = rows{i};
%!   flow = ricemath.fluidcompressible.adiabatic_mass_flux(r(1), p1, t1, p1 * r(5), gas, r(3));
%!   assert(flow(6), 0);
%!   close_to(flow(2), r(2), 1e-8);
%!   close_to(flow(3), r(4), 1e-8);
%!   close_to(flow(4), t1 * r(6), 1e-9);
%!   close_to(flow(1), p1 * r(2) * sqrt(r(1) / (gas * t1)), 1e-8);
%! end
%! flow = ricemath.fluidcompressible.adiabatic_mass_flux(1.4, 3e5, 300, 1e3, 287.05, 32);
%! assert([flow(3) flow(6)], [1 1]);
%!test
%! close_to(ricemath.fluidcompressible.volumetric_flow_at_reference(2, 287.05, 101325, 273.15), 2 * 287.05 * 273.15 / 101325, 1e-14);
%! assert(ricemath.fluidcompressible.volumetric_flow_at_reference(0, 287.05, 1e5, 300), 0);
%! s = ricemath.fluidcompressible.volumetric_flow_at_reference(single(2), single(287.05), single(101325), single(273.15));
%! assert(class(s), 'single');
%!test
%! % an invalid input raises ricemath:fluidcompressible:invalid_input
%! cases = {@() ricemath.fluidcompressible.isothermal_mass_flux(0, 4e5, 300, 287.05, 0.02, 100, 0.05), ...
%!          @() ricemath.fluidcompressible.isothermal_choke_pressure_ratio(-1), ...
%!          @() ricemath.fluidcompressible.isothermal_outlet_pressure(5e5, 100, 300, 287.05, 0.02, 100, 0), ...
%!          @() ricemath.fluidcompressible.isothermal_inlet_pressure(4e5, 100, 300, 287.05, 0.02, -1, 0.05), ...
%!          @() ricemath.fluidcompressible.adiabatic_mass_flux(0.5, 3e5, 300, 2e5, 287.05, 5), ...
%!          @() ricemath.fluidcompressible.volumetric_flow_at_reference(1, 287.05, 0, 300)};
%! for i = 1:numel(cases)
%!   try
%!     cases{i}();
%!     error('test:noerror', 'case %d did not raise an error', i);
%!   catch e
%!     assert(e.identifier, 'ricemath:fluidcompressible:invalid_input');
%!   end
%! end
%!test
%! % every function of the pipe flow header has a wrapper in matlab/generated
%! text = fileread(repo_file('capi', 'include', 'ricemath_fluid_compressible_pipe_flow.h'));
%! names = regexp(text, 'int32_t rm_comp_(\w+)\(', 'tokens');
%! names = cellfun(@(c) c{1}, names, 'UniformOutput', false);
%! names = names(cellfun(@isempty, regexp(names, '_f32$')));
%! assert(numel(names), 6);
%! for i = 1:numel(names)
%!   assert(exist(repo_file('matlab', 'generated', '+ricemath', '+fluidcompressible', [names{i} '.m']), 'file') == 2, ...
%!          ['not in the MATLAB folder: ' names{i}]);
%! end
