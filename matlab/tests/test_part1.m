function test_part1()
%TEST_PART1  Octave %!test blocks for the MEX gateway and the wrappers (part 1).
%   Run with run_tests. The expected bits come from one run of the native Rust replay
%   (the file named by RICEMATH_FLUID_COMPRESSIBLE_RESULTS), not from typed values.
%
%   Copyright (c) 2026 Kevin J. Rice
end

%!function row = first_row(kind, name)
%!  fid = fopen(getenv('RICEMATH_FLUID_COMPRESSIBLE_RESULTS'));
%!  row = {};
%!  line = fgetl(fid);
%!  while ischar(line) && isempty(row)
%!    f = strsplit(line, "\t");
%!    if numel(f) == 8 && strcmp(f{1}, 'R') && strcmp(f{2}, kind) && ...
%!       strcmp(f{3}, name) && strcmp(f{6}, '0')
%!      row = f;
%!    end
%!    line = fgetl(fid);
%!  end
%!  fclose(fid);
%!endfunction

%!function u = hex_bits(s)
%!  u = bitor(bitshift(uint64(hex2dec(s(1:8))), 32), uint64(hex2dec(s(9:16))));
%!endfunction

%!function a = hex_args(s)
%!  parts = strsplit(s, ',');
%!  a = zeros(1, numel(parts));
%!  for i = 1:numel(parts)
%!    a(i) = typecast(hex_bits(parts{i}), 'double');
%!  end
%!endfunction

%!function check_bits(got, row)
%!  assert(typecast(double(got), 'uint64'), hex_bits(row{7}));
%!endfunction

%!test
%! r = first_row('f64', 'isentropic_temperature_ratio');
%! a = hex_args(r{5});
%! got = ricemath.fluidcompressible.isentropic_temperature_ratio(a(1), a(2));
%! assert(class(got), 'double');
%! check_bits(got, r);
%! r = first_row('f32', 'isentropic_temperature_ratio');
%! a = hex_args(r{5});
%! got = ricemath.fluidcompressible.isentropic_temperature_ratio(single(a(1)), single(a(2)));
%! assert(class(got), 'single');
%! check_bits(got, r);

%!test
%! r = first_row('f64', 'normal_shock_mach');
%! a = hex_args(r{5});
%! check_bits(ricemath.fluidcompressible.normal_shock_mach(a(1), a(2)), r);
%! r = first_row('f32', 'normal_shock_mach');
%! a = hex_args(r{5});
%! check_bits(ricemath.fluidcompressible.normal_shock_mach(single(a(1)), single(a(2))), r);

%!test
%! r = first_row('f64', 'prandtl_meyer_angle');
%! a = hex_args(r{5});
%! check_bits(ricemath.fluidcompressible.prandtl_meyer_angle(a(1), a(2)), r);
%! r = first_row('f32', 'prandtl_meyer_angle');
%! a = hex_args(r{5});
%! check_bits(ricemath.fluidcompressible.prandtl_meyer_angle(single(a(1)), single(a(2))), r);

%!test
%! r = first_row('f64', 'isentropic_temperature_ratio');
%! a = hex_args(r{5});
%! gamma = [a(1), a(1)];
%! mach = [a(2); a(2); a(2)];
%! got = ricemath.fluidcompressible.isentropic_temperature_ratio(gamma, mach);
%! assert(size(got), [3 2]);
%! check_bits(got(3, 2), r);
%! mach = repmat(a(2), 2, 4);
%! got = ricemath.fluidcompressible.isentropic_temperature_ratio(a(1), mach);
%! assert(size(got), [2 4]);

%!test
%! try
%!   ricemath.fluidcompressible.isentropic_temperature_ratio(0.5, 2);
%!   id = 'none';
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:fluidcompressible:invalid_input');

%!test
%! here = fileparts(which('test_part1'));
%! text = fileread(fullfile(here, '..', '..', 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.fluidcompressible.version(), tok{1});

%!test
%! here = fileparts(which('test_part1'));
%! dirname = fullfile(here, '..', 'generated', '+ricemath', '+fluidcompressible');
%! names = ricemath_fluidcompressible_mex('functions');
%! assert(numel(names), 50);
%! for i = 1:numel(names)
%!   assert(exist(fullfile(dirname, [names{i} '.m']), 'file'), 2);
%! end
