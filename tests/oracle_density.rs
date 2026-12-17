//! Given/When/Then checks for density grids and destination protection, without oracle dependencies.
use std::process::Command;

// Extract production helpers so the offline gate needs only Python's stdlib.
const SCRIPT: &str = r"
import __future__
import argparse
import ast
import pathlib
import tempfile

root = pathlib.Path.cwd()
source = root / 'tools/oracle/gen_fixtures.py'
names = {'density_grid', 'parse_args'}
tree = ast.parse(source.read_text())
functions = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name in names]
assert len(functions) == len(names), 'density sampling and CLI helpers must exist'
namespace = {'argparse': argparse, 'pathlib': pathlib, 'FIX': root / 'tests/fixtures'}
exec(compile(ast.Module(body=functions, type_ignores=[]), str(source), 'exec'), namespace)
grid = namespace['density_grid']
parse = namespace['parse_args']

# Given existing unsorted grids, when density grows, then old points remain and new points lie between them.
for original in ([1.4, 1.3, 1.1, 5 / 3, 1.001], [0., 1., 2., 100.], [1., 1. + 2**-20], [1e8, 1e20]):
    assert grid(original, 1, 0) == original
    for k in (2, 3, 10):
        slices = [grid(original, k, phase) for phase in range(k)]
        samples = [value for part in slices for value in part]
        assert slices[0] == original
        assert len(samples) == k * len(original)
        assert len(set(samples)) == len(samples)
        assert all(min(original) < x < max(original) for part in slices[1:] for x in part)

# Given the normal command, when parsed, then density and destination retain their defaults.
args = parse(['--date', '2026-11-30'])
assert args.density == 1 and args.out == root / 'tests/fixtures'
with tempfile.TemporaryDirectory() as temporary:
    out = pathlib.Path(temporary) / 'dense'
    args = parse(['--date', '2026-11-30', '--density', '10', '--out', str(out)])
    assert args.density == 10 and args.out == out
    assert not out.exists(), 'argument parsing must not write files'
    link = pathlib.Path(temporary) / 'link'
    link.symlink_to(root / 'tests/fixtures', target_is_directory=True)
    # Given unsafe or invalid CLI input, when parsed, then it fails before writing.
    invalid = [
        ['--density', '0'], ['--density', '-1'], ['--density', '1.5'],
        ['--density', '10'],
        ['--density', '10', '--out', str(root / 'tests/fixtures')],
        ['--density', '10', '--out', str(root / 'tests/fixtures/nested')],
        ['--density', '10', '--out', str(link)],
        ['--density', '10', '--out', str(root / 'tests')],
    ]
    for options in invalid:
        try:
            parse(['--date', '2026-11-30', *options])
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError(options)

# Given the writer, when density changes, then output stays in its destination and states dense sampling.
import contextlib
import io
import platform
from types import SimpleNamespace

helpers = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name in {'text', 'header', 'write'}]
constants = [node for node in tree.body if isinstance(node, ast.Assign)
             and any(isinstance(target, ast.Name) and target.id in {'VERSION', 'K_INVERSE', 'COLUMNS'} for target in node.targets)]
class Generator:
    def __init__(self, typ, density):
        self.rows = [dict(function='probe', gamma=None, branch='-', a1=None, a2=None,
                          error='NoValue', o=None, scale=None, k=None, x=None, mono='-')]
        self.mirror_err = {}
        self.s_diff = self.dropped = self.x_dropped = 0
    def run(self):
        pass

namespace.update(Gen=Generator, platform=platform)
for name in ('mp', 'np', 'scipy', 'sympy'):
    namespace[name] = SimpleNamespace(__version__='test', nstr=lambda value, digits: str(value))
# Preserve the generator's deferred annotations when compiling extracted helpers.
exec(compile(ast.Module(body=constants + helpers, type_ignores=[]), str(source), 'exec',
             flags=__future__.annotations.compiler_flag), namespace)
with tempfile.TemporaryDirectory() as temporary:
    for density in (1, 10):
        out = pathlib.Path(temporary) / str(density)
        out.mkdir()
        args = parse(['--date', '2026-11-30', '--density', str(density), '--out', str(out)])
        with contextlib.redirect_stdout(io.StringIO()):
            name, count = namespace['write'](SimpleNamespace(f32=False), args)
        content = (out / name).read_text()
        assert count == 1
        assert ('# density: 10;' in content) == (density == 10)
        assert 'k * eps * scale' in content
        assert len(list(out.iterdir())) == 1

# Given the oracle README, when read, then it describes both command-line options.
readme = (root / 'tools/oracle/README.md').read_text()
assert '--density K' in readme and '--out DIR' in readme

";

#[test]
fn density_grids_and_cli_preserve_defaults_and_protect_fixtures() {
    // This test checks a repository tool. An environment without Python 3 (for example an
    // emulator container) skips it. The gate requires Python 3, so the gate always runs it.
    if !Command::new("python3")
        .args(["-I", "-c", ""])
        .output()
        .is_ok_and(|probe| probe.status.success())
    {
        eprintln!("SKIPPED: python3 is missing; the fixture generator check needs it");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-X", "utf8", "-c", SCRIPT])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run python3");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
