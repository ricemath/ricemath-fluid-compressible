//! Given/When/Then checks for density grids and destination protection, without oracle dependencies.
use std::process::Command;

#[test]
fn density_grids_and_cli_preserve_defaults_and_protect_fixtures() {
    // Extract only the sampling and CLI helpers so the offline gate needs only Python's stdlib.
    let script = r"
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
with tempfile.TemporaryDirectory(dir=root / 'target') as temporary:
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
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Python 3 is required by the repository gate");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
