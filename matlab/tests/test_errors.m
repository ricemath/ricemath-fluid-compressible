function test_errors()
    % TEST_ERRORS  Both output forms preserve error text and caller-owned details.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! for cls = {'double', 'single'}
%!   f = @ricemath.fluidcompressible.isentropic_temperature_ratio;
%!   a = cast(0.5, cls{1});
%!   [r, err] = f(a, a);
%!   assert(isempty(r));
%!   assert(err.status, 257);
%!   assert(err.kind_name, 'invalid_input');
%!   assert(err.position, 0);
%!   assert(err.field, 'gamma');
%!   assert(err.reason, 'must be finite and greater than 1');
%!   assert(err.set, 0);
%!   assert(err.message, 'invalid input gamma: must be finite and greater than 1');
%!   assert(~isfield(err, 'expected') && ~isfield(err, 'found_value'));
%!   try
%!     f(a, a);
%!     error('test:missing', 'expected a C error');
%!   catch thrown
%!     assert(thrown.identifier, ['ricemath:fluidcompressible:' err.kind_name]);
%!     assert(thrown.message, err.message);
%!   end
%!   f = @ricemath.fluidcompressible.isentropic_pressure_ratio;
%!   [r, err] = f(cast(1.4, cls{1}), realmax(cls{1}));
%!   assert(isempty(r));
%!   assert(err.status, 2);
%!   assert(err.kind_name, 'no_value');
%!   assert(err.position, -1);
%!   assert(err.field, '');
%!   assert(err.message, ['no value: ' err.reason]);
%!   try
%!     f(cast(1.4, cls{1}), realmax(cls{1}));
%!     error('test:missing', 'expected a C error');
%!   catch thrown
%!     assert(thrown.identifier, 'ricemath:fluidcompressible:no_value');
%!     assert(thrown.message, err.message);
%!   end
%! end
%!test
%! [r, err] = ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, [0 1]);
%! assert(isempty(err));
%! assert(size(r), [1 2]);
%! [r, err] = ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, [1 -1]);
%! assert(isempty(r));
%! assert(err.status, 513);
%! assert(err.field, 'mach');
%! [r, err] = ricemath.fluidcompressible.isentropic_mach_from_area_ratio(1.4, 2, 9);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(err.position, 2);
%! assert(err.field, 'regime');
%!test
%! fail("ricemath_fluidcompressible_mex('isentropic_temperature_ratio', 0.5, 2)", ...
%!      'invalid input gamma: must be finite and greater than 1');
