function test_x28()
    % TEST_X28  Replay of the X28 results of Rust (RICEMATH_FLUID_COMPRESSIBLE_X28_RESULTS)
    %   through the MATLAB/Octave wrappers: status and result bits must agree.
    %   Each line of the file: type, function number, branch, arguments, status, result bits.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function u = hex_bits(s)
%!  u = bitor(bitshift(uint64(hex2dec(s(1:8))), 32), uint64(hex2dec(s(9:16))));
%!endfunction
%!function [names, branched] = x28_names()
%!  names = {'conical_shock_flow_taylor_maccoll', 'conical_shock_max_cone_angle_taylor_maccoll', ...
%!           'conical_shock_wave_angle_taylor_maccoll', 'shock_polar_velocity', ...
%!           'shock_polar_pressure', 'oblique_shock_regular_reflection', ...
%!           'end_wall_reflected_shock_pressure_ratio', 'vibrational_gamma', ...
%!           'vibrational_isentropic_mach', 'vibrational_isentropic_pressure_ratio', ...
%!           'vibrational_normal_shock'};
%!  branched = [0 0 1 0 0 1 0 0 0 0 0];
%!endfunction
%!test
%! [names, branched] = x28_names();
%! lines = strsplit(strtrim(fileread(getenv('RICEMATH_FLUID_COMPRESSIBLE_X28_RESULTS'))), "\n");
%! seen = false(1, numel(names));
%! for i = 1:numel(lines)
%!   row = strsplit(lines{i}, "\t");
%!   n = str2double(row{2}) + 1;
%!   a = str2double(strsplit(row{4}, ','));
%!   if strcmp(row{1}, 'f32')
%!     a = single(a);
%!   end
%!   args = num2cell(a);
%!   if branched(n)
%!     args{end + 1} = str2double(row{3});
%!   end
%!   fn = str2func(['ricemath.fluidcompressible.' names{n}]);
%!   if strcmp(row{5}, '0')
%!     got = fn(args{:});
%!     assert(class(got), class(a));
%!     want = strsplit(row{6}, ',');
%!     assert(numel(got), numel(want));
%!     for j = 1:numel(want)
%!       assert(typecast(double(got(j)), 'uint64'), hex_bits(want{j}));
%!     end
%!     seen(n) = true;
%!   else
%!     [got, err] = fn(args{:});
%!     assert(isempty(got));
%!     assert(bitand(err.status, 255), str2double(row{5}));
%!   end
%! end
%! assert(all(seen));
