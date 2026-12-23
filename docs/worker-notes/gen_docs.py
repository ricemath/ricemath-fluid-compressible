import re
names = open('docs/worker-notes/names.txt').read().strip().split(', ')
bases = sorted({re.sub(r'_(u|propagate)$', '', n) for n in names})
what = {
    'normal_shock_mach': 'downstream Mach number',
    'normal_shock_pressure_ratio': 'static pressure ratio',
    'normal_shock_density_ratio': 'density ratio',
    'normal_shock_temperature_ratio': 'temperature ratio',
    'normal_shock_total_pressure_ratio': 'total pressure ratio',
    'normal_shock_pitot_ratio': 'Pitot pressure ratio',
}
ins = {}
for b in bases:
    if b.startswith('oblique_shock_max'):
        ins[b] = ['gamma', 'mach']
    elif b.startswith('oblique_shock'):
        ins[b] = ['gamma', 'mach', 'beta']
    elif b == 'normal_shock_mach_from_downstream_mach':
        ins[b] = ['gamma', 'mach2']
    elif b.startswith('normal_shock_mach_from') or b.startswith('isentropic_mach_from'):
        ins[b] = ['gamma', 'ratio']
    else:
        ins[b] = ['gamma', 'mach']
note = {
    'normal_shock_total_pressure_ratio': 'The plain function changes its expression at Mach 1e6 and at gamma 1.01; within 2 standard deviations of such a seam a small step gives the result with the warning and a raised std_dev, and a large step makes the output unavailable with a reason (a function with one output gives an error).',
    'normal_shock_mach_from_total_pressure_ratio': 'At ratio 1 the slope is infinite: `_u` gives the plain value with std_dev 0 when the ratio is exact and an error otherwise; `_propagate` gives an error.',
}


def desc(b):
    if b.startswith('oblique'):
        return ' '.join(b.split('_')[2:]).replace('max deflection', 'largest attached deflection (radians)')
    return what.get(b) or b.replace('_', ' ')


def sec(n, md):
    is_u = n.endswith('_u')
    b = re.sub(r'_(u|propagate)$', '', n)
    k = len(ins[b])
    names_ = ins[b]
    d = desc(b)
    link = '[%s](#%s)' % (b, b)
    area = b == 'isentropic_mach_from_area_ratio'
    if is_u:
        pw = 'Gives the same result as %s (%s) and also the standard deviation that the standard deviations of the inputs cause. Use it when %s are measured numbers.' % (link, d, ', '.join(names_))
        args = ''.join('    %s: Measured<T>,\n' % x for x in names_)
        if area:
            args += '    regime: Regime,\n'
        call = 'pub fn %s<T: Float>(\n%s) -> Result<Uncertain<T>, UncertainError>' % (n, args)
    else:
        pw = 'Gives the same result as %s (%s) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.' % (link, d)
        extra = '\n    regime: Regime,' if area else ''
        call = 'pub fn %s<T: Float>(\n    values: [T; %d],\n    std_devs: [T; %d],\n    correlation: Option<&[[T; %d]; %d]>,%s\n) -> Result<Propagated<T, %d>, UncertainError>' % (n, k, k, k, k, extra, k)
    un = 'The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. ' + note.get(b, 'Every output is available; there is no corner and no jump.')
    if md:
        return '### %s\n\n**In plain words:** %s\n\n**Uncertain form:** `%s`. %s\n\n' % (n, pw, call.replace('\n', ' '), un)
    return '### `%s`\n\n**In plain words:** %s\n\n**Call:**\n\n```rust\n%s\n```\n\n**Uncertain form:** %s\n\n' % (n, pw, call, un)


def patch(path, md):
    t = open(path).read()
    last = 'isentropic_mach_from_temperature_ratio_propagate'
    pat = ('### ' + last) if md else ('### `' + last + '`')
    i = t.index(pat)
    m = re.compile(r'^#{1,3} ', re.M).search(t, i + 5)
    j = m.start() if m else len(t)
    new = ''.join(sec(n, md) for n in names)
    open(path, 'w').write(t[:j] + new + t[j:])


patch('README.md', False)
patch('docs/pages/functions.md', True)
joined = ', '.join(names)
for p in ['docs/ada.md', 'docs/c-api.md', 'docs/excel.md', 'docs/matlab.md', 'docs/perl.md', 'fortran/README.md', 'go/README.md', 'java/README.md', 'python/README.md', 'r/README.md', 'wasm/js/README.md']:
    L = open(p).read().split('\n')
    for i, l in enumerate(L):
        if l.startswith('Not in this language:'):
            L[i] = l.rstrip() + ', ' + joined
    open(p, 'w').write('\n'.join(L))
