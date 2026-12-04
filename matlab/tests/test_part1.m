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

%!function check_both(name)
%!  fn = str2func(['ricemath.fluidcompressible.' name]);
%!  for kind = {'f64', 'f32'}
%!    r = first_row(kind{1}, name);
%!    a = hex_args(r{5});
%!    if strcmp(kind{1}, 'f32')
%!      a = single(a);
%!    end
%!    got = fn(a(1), a(2));
%!    assert(class(got), class(a));
%!    assert(typecast(double(got), 'uint64'), hex_bits(r{7}));
%!  end
%!endfunction

%!test
%! check_both('isentropic_temperature_ratio');
%! check_both('normal_shock_mach');
%! check_both('prandtl_meyer_angle');

%!test
%! r = first_row('f64', 'isentropic_temperature_ratio');
%! a = hex_args(r{5});
%! got = ricemath.fluidcompressible.isentropic_temperature_ratio([a(1), a(1)], [a(2); a(2); a(2)]);
%! assert(size(got), [3 2]);
%! assert(typecast(got(3, 2), 'uint64'), hex_bits(r{7}));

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
%! dirname = fullfile(here, '..', 'generated', '+ricemath', '+fluidcompressible');
%! names = ricemath_fluidcompressible_mex('functions');
%! assert(numel(names), 50);
%! for i = 1:numel(names)
%!   assert(exist(fullfile(dirname, [names{i} '.m']), 'file'), 2);
%! end
