"""The Rust SDK against its mirrors: every public item, by module path.

    python scripts/parity.py [--lang ts|py] [prefix] [v]

`--lang ts` (the default) compares `diverge-sdk-js`, `--lang py`
compares `diverge-sdk-py`. `prefix` narrows to the modules under it,
e.g. `provider/endpoints/images`; a third argument `v` lists every
missing item by module.

A Rust item's module is the path of `pub mod`s leading to the file that
defines it, a private `mod x; pub use x::*;` flattening x into its parent.
A JS item's module is the path of `export * as x` barrels the same way,
`export * from` flattening. Prints, per module, the Rust items with no JS
item of the same name (case-insensitively, since Rust consts are
SCREAMING and fns snake_case like the JS), and a total.
"""
import os, re, sys, collections
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/'
RS = ROOT + 'diverge-sdk-rs/src'
JS = ROOT + 'diverge-sdk-js/src'
PY = ROOT + 'diverge-sdk-py/src/diverge_sdk'

def rs_items():
    items = collections.defaultdict(set)
    def walk(path, mod):
        # path: a directory with mod.rs, or a file
        src = open(path, encoding='utf-8').read()
        src = re.sub(r'#\[cfg\(test\)\]\s*mod\s+\w+\s*\{.*', '', src, flags=re.S)
        for m in re.finditer(r'^pub(?:\(crate\))?\s+(?:async\s+)?(struct|enum|type|const|fn|trait|static)\s+([A-Za-z_][A-Za-z0-9_]*)', src, re.M):
            if 'pub(crate)' in m.group(0): continue
            items[mod].add(m.group(2))
        base = os.path.dirname(path) if os.path.basename(path) in ('mod.rs', 'lib.rs') else os.path.splitext(path)[0]
        for m in re.finditer(r'^\s*(#\[[^\]]*\]\s*)*(pub\s+)?mod\s+([a-z_0-9]+)\s*;', src, re.M):
            name = m.group(3); public = bool(m.group(2))
            cfgs = m.group(0)
            child = None
            for cand in (os.path.join(base, name + '.rs'), os.path.join(base, name, 'mod.rs')):
                if os.path.exists(cand): child = cand; break
            pm = re.search(r'#\[path\s*=\s*"([^"]+)"\]', cfgs)
            if pm: child = os.path.join(base, pm.group(1))
            if not child: continue
            if 'windows' in cfgs and 'path' in cfgs: continue
            walk(child, (mod + '/' + name).lstrip('/') if public else mod)
    walk(RS + '/lib.rs', '')
    return items

def js_items():
    items = collections.defaultdict(set)
    def walk(path, mod):
        src = open(path, encoding='utf-8').read()
        for m in re.finditer(r'^export\s+(?:declare\s+)?(?:async\s+)?(?:const|function|type|interface|class|enum|let)\s+([A-Za-z_][A-Za-z0-9_]*)', src, re.M):
            items[mod].add(m.group(1))
        for m in re.finditer(r'^export\s+(?:type\s+)?\{([^}]*)\}', src, re.M):
            for part in m.group(1).split(','):
                part = part.strip().replace('type ', '')
                if part: items[mod].add(part.split(' as ')[-1].strip())
        here = os.path.dirname(path)
        for m in re.finditer(r'^export\s+\*\s+(?:as\s+([A-Za-z_0-9]+)\s+)?from\s+"(\./[^"]+)"', src, re.M):
            target = os.path.normpath(os.path.join(here, m.group(2))).replace('.js', '.ts')
            if not os.path.exists(target):
                alt = target[:-3] if target.endswith('.ts') else target
                if os.path.isdir(alt): target = os.path.join(alt, 'index.ts')
            if os.path.basename(target) == 'index.ts' and not os.path.exists(target):
                continue
            if not os.path.exists(target): continue
            walk(target, (mod + '/' + m.group(1)).lstrip('/') if m.group(1) else mod)
    walk(JS + '/index.ts', '')
    walk(JS + '/node.ts', '')
    return items


def py_items():
    items = collections.defaultdict(set)
    def resolve(base, name):
        for cand in (os.path.join(base, name + '.py'), os.path.join(base, name, '__init__.py')):
            if os.path.exists(cand):
                return cand
        return None
    def walk(path, mod):
        src = open(path, encoding='utf-8').read()
        base = os.path.dirname(path)
        alls = re.search(r'^__all__\s*=\s*\[([^\]]*)\]', src, re.M | re.S)
        if alls:
            for name in re.findall(r'"([A-Za-z_][A-Za-z0-9_]*)"', alls.group(1)):
                items[mod].add(name)
        else:
            for m in re.finditer(r'^(?:class|def|async\s+def)\s+([A-Za-z][A-Za-z0-9_]*)', src, re.M):
                items[mod].add(m.group(1))
            for m in re.finditer(r'^([A-Za-z][A-Za-z0-9_]*)\s*(?::[^=\n]*)?=', src, re.M):
                if m.group(1) != 'TYPE_CHECKING':
                    items[mod].add(m.group(1))
        for m in re.finditer(r'^\s*from\s+\.([A-Za-z_0-9]+)\s+import\s+\*', src, re.M):
            child = resolve(base, m.group(1))
            if child:
                walk(child, mod)
        for m in re.finditer(r'submodules\(\s*__name__\s*,\s*\(([^)]*)\)', src, re.S):
            for name in re.findall(r"""['"]([a-z_0-9]+)['"]""", m.group(1)):
                child = resolve(base, name)
                if child:
                    walk(child, (mod + '/' + name).lstrip('/'))
    walk(PY + '/__init__.py', '')
    return items

args = [a for a in sys.argv[1:]]
lang = 'ts'
if '--lang' in args:
    at = args.index('--lang'); lang = args[at + 1]; del args[at:at + 2]
sys.argv = [sys.argv[0]] + args
rs = rs_items()
js = py_items() if lang == 'py' else js_items()
prefix = sys.argv[1] if len(sys.argv) > 1 else ''
missing_mods, missing_items, total = [], 0, 0
byarea = collections.Counter()
# Idioms that differ by language, not gaps: a frame's own decode-error
# enum and an execute's error alias are one shared error class in JS
# (`DecodeError`, `OneShotError`, ...); and JS flattens `client/execute`
# into `client`.
IDIOM = {'FrameError', 'FrameEncodeError', 'ExecuteError'}
for mod in sorted(rs):
    if not mod.startswith(prefix): continue
    rs[mod] = {n for n in rs[mod] if n not in IDIOM}
    jsmod = mod[:-len('/execute')] if mod.endswith('/client/execute') else mod
    have = {n.lower().replace('_', '') for n in js.get(jsmod, set()) | js.get(mod, set())}
    want = sorted(rs[mod])
    total += len(want)
    lack = [n for n in want if n.lower().replace('_', '') not in have]
    if mod not in js and jsmod not in js: missing_mods.append(mod)
    if lack:
        missing_items += len(lack)
        byarea['/'.join(mod.split('/')[:2])] += len(lack)
        if len(sys.argv) > 2: print(f'{mod}: {", ".join(lack)}')
print(f'rust items {total}, missing in {lang} {missing_items}; rust modules with no {lang} module {len(missing_mods)}')
for area, n in byarea.most_common(): print(f'  {n:5}  {area}')
