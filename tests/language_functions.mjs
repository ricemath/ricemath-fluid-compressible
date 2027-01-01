import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";

function python(code) {
  const result = spawnSync(
    "python3",
    [
      "-I",
      "-c",
      `
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('coverage', 'tools/check_language_functions.py')
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
${code}
`,
    ],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

test("Given a lost function, When checked, Then language and function are named", () => {
  python(`
have = {'go': {'isentropicarearatio'}}
assert c.self_test(['isentropic_area_ratio'], have) == []
lost = c.absent(['isentropic_area_ratio'], {'go': set()})
assert c.check(lost, [], set()) == ['go: isentropic_area_ratio is absent']
`);
});

test("Given a completed gap, When checked, Then it fails until removed", () => {
  python(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    path = Path(folder) / 'gaps.txt'
    lost = {('go', 'alpha'), ('ada', 'alpha')}
    c.write_gaps(path, lost, [])
    assert c.read_gaps(path) == lost
    remaining = {('ada', 'alpha')}
    assert c.check(remaining, [], c.read_gaps(path)) == ['go: alpha is there: run --write']
    c.write_gaps(path, remaining | {('go', 'beta')}, [])
    assert c.read_gaps(path) == remaining
    assert c.check(remaining, [], c.read_gaps(path)) == []
    assert c.check({('go', 'beta')}, [], c.read_gaps(path))
`);
});

test("Given header and library names, When compared, Then both mismatch directions fail", () => {
  python(`
from tempfile import TemporaryDirectory
from unittest.mock import AsyncMock, patch
with TemporaryDirectory() as folder:
    root = Path(folder)
    (root / 'capi/include').mkdir(parents=True)
    (root / 'capi/include/api.h').write_text('int rm_comp_alpha(void);')
    with patch.object(c, 'export_text', new=AsyncMock(return_value='rm_comp_alpha T 0 1\\n')):
        assert c.exports(root, 'library.so') == []
    with patch.object(c, 'export_text', new=AsyncMock(return_value='rm_comp_beta T 0 1\\n')):
        assert c.exports(root, 'library.so') == [
            'rm_comp_alpha is in the header and not in the library',
            'rm_comp_beta is in the library and not in the header']
`);
});

test("Given exceptions and variants, When checked, Then invalid reasons and unused rows fail", () => {
  python(`
assert 'alphaf32u' in c.spellings('alpha_f32_u')
assert c.check({('go', 'alpha')}, [('go', '*', 'later')], set())
assert c.check(set(), [('go', 'alpha', 'the name is Beta')], set())
assert c.check({('go', 'alpha')}, [('go', 'alpha', 'the name is Beta')], set()) == []
`);
});

test("Given the compiled C library, When checked, Then exports equal all headers", () => {
  const result = spawnSync(
    "python3",
    [
      "-I",
      "tools/check_language_functions.py",
      "--exports",
      "target/release/libricemath_fluid_compressible_capi.so",
    ],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /languages: good/);
});

test("Given header comments and test sources, When scanned, Then they supply no functions", () => {
  python(String.raw`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    root = Path(folder)
    (root / 'capi/include').mkdir(parents=True)
    (root / 'capi/include/api.h').write_text(
        '/* rm_comp_hidden(void); */\n// rm_comp_comment(void);\n'
        '#define EXAMPLE rm_comp_macro()\nint rm_comp_alpha(void);\n')
    assert c.c_names(root) == {'rm_comp_alpha'}
    (root / 'go/tests').mkdir(parents=True)
    (root / 'go/alpha.go').write_text('func Alpha() {}')
    (root / 'go/beta_test.go').write_text('func Beta() {}')
    (root / 'go/tests/gamma.go').write_text('func Gamma() {}')
    have = c.names(root, 'go')
    assert 'alpha' in have
    assert 'beta' not in have and 'gamma' not in have
`);
});


test("Given completed wasm forms, When checked, Then missing forms cannot be deferred", () => {
  python(`
assert c.absent(['alpha', 'alpha_ratio', 'alpha_i64'], {'wasm': {'alpha'}}) == {
    ('wasm', 'alpha_ratio'), ('wasm', 'alpha_i64')}
assert c.check({('wasm', 'alpha_ratio')}, [], {('wasm', 'alpha')})
`);
});
