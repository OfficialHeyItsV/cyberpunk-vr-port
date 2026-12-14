# r65_twin_build.py -- builds the corrected copies ("twins") of the glass shaders of ReFRACT / Blur Begone that carry the
# "pane seen from behind" test, with r65_glass_twins.py (which must sit beside this file).
# It READS the containers in CDIR and WRITES only under OUT.  Nothing is installed.  Standard library only.
#
# Usage:  py -3 -B r65_twin_build.py scan  CDIR OUT --dxc DXC.EXE [--expect COUNT,DIGEST]
#             text only: lists every container, which ones carry the test, and whether the rewrite fits each
#         py -3 -B r65_twin_build.py build CDIR OUT --dxc DXC.EXE --tool DXIL_TOOL.EXE --sdk SDKBINDIR [--expect COUNT,DIGEST]
#             the scan, then for every container the rewrite fits: assemble and validate the rewritten listing
#             (DXIL_TOOL.EXE SDKBINDIR in.ll out.dxil), check the result, and write OUT\twins\FNV.dxil
#             (FNV = FNV-1a 64 of the mod's own container, the name the port looks a replacement up by)
#         py -3 -B r65_twin_build.py check
import hashlib, os, struct, subprocess, sys, zlib
from math import sin
from operator import and_, lshift, rshift, inv
import r65_glass_twins as gt

M32 = 0xFFFFFFFF
LE = chr(60)
_S = [7, 12, 17, 22] * 4 + [5, 9, 14, 20] * 4 + [4, 11, 16, 23] * 4 + [6, 10, 15, 21] * 4
_K = [and_(int(abs(sin(i + 1)) * 2 ** 32), M32) for i in range(64)]
SAME_PARTS = ('ISG1', 'OSG1', 'PSV0', 'SFI0', 'PSG1')        # these must be byte for byte the mod's own


def _rotl(x, c):
    x = and_(x, M32)
    return and_(lshift(x, c) | rshift(x, 32 - c), M32)


def _transform(state, block):
    x = struct.unpack(LE + '16I', block)
    a, b, c, d = state
    for i in range(64):
        r = i // 16
        if r == 0:
            f, g = and_(b, c) | and_(inv(b), d), i
        elif r == 1:
            f, g = and_(d, b) | and_(inv(d), c), (5 * i + 1) % 16
        elif r == 2:
            f, g = b ^ c ^ d, (3 * i + 5) % 16
        else:
            f, g = c ^ (b | and_(inv(d), M32)), (7 * i) % 16
        f = and_(f + a + _K[i] + x[g], M32)
        a, d, c, b = d, c, b, and_(b + _rotl(f, _S[i]), M32)
    return [and_(s + v, M32) for s, v in zip(state, (a, b, c, d))]


def dxbc_hash(container):
    """The 16-byte hash at offset 4 of a DXBC container (what D3D12 and the port's loader check)."""
    data = bytes(container[20:])
    size = len(data)
    state = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476]
    full = size - size % 64
    for at in range(0, full, 64):
        state = _transform(state, data[at:at + 64])
    tail = data[full:]
    count = len(tail)
    bits = and_(size * 8, M32)
    last = struct.pack(LE + 'I', (size * 2) | 1)
    if count in range(56, 64):
        state = _transform(state, tail + bytes([128]) + bytes(63 - count))
        block = struct.pack(LE + 'I', bits) + bytes(56) + last
    else:
        block = struct.pack(LE + 'I', bits) + tail + bytes([128]) + bytes(64 - 4 - count - 1 - 4) + last
    state = _transform(state, block)
    return struct.pack(LE + '4I', *state)


def fnv1a64(content):
    h = 1469598103934665603
    for byte in bytes(content):
        h = and_((h ^ byte) * 1099511628211, 0xFFFFFFFFFFFFFFFF)
    return h


def parts(container):
    """{fourcc: bytes} of a DXBC container; raises ValueError when it is not a whole one."""
    if container[:4] != b'DXBC' or len(container) in range(0, 32):
        raise ValueError('not a DXBC container')
    total, count = struct.unpack_from(LE + 'II', container, 24)
    if total != len(container):
        raise ValueError('the size field says %d, the file has %d bytes' % (total, len(container)))
    out = {}
    for offset in struct.unpack_from(LE + '%dI' % count, container, 32):
        fourcc, size = struct.unpack_from(LE + '4sI', container, offset)
        out[fourcc.decode('latin-1')] = bytes(container[offset + 8:offset + 8 + size])
    return out


def sha256(data):
    return hashlib.sha256(data).hexdigest().upper()


def read_text(path):
    return open(path, encoding='utf-8', errors='strict', newline='').read().replace('\r\n', '\n')


def write_text(path, text):
    with open(path, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write(text)


def inside(path, root):
    path, root = os.path.abspath(path), os.path.abspath(root)
    if os.path.commonpath([path, root]) != root:
        raise RuntimeError('refusing to write outside %s: %s' % (root, path))
    return path


def dump(dxc, fixed_path, out):
    """dxc -dumpbin: the listing of a container, as text."""
    r = subprocess.run([dxc, '-dumpbin', fixed_path, '-Fc', out], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if r.returncode != 0 or not os.path.isfile(out):
        raise RuntimeError('dxc -dumpbin failed on %s: %s' % (fixed_path, r.stdout.decode('utf-8', 'replace')[-400:]))
    return read_text(out)


def scan(cdir, out, dxc):
    """One row per container: (name, bytes, fnv, status, text, new text, info or message)."""
    lldir = inside(os.path.join(out, 'll'), out)
    os.makedirs(lldir, exist_ok=True)
    rows = []
    for name in sorted(os.listdir(cdir)):
        if not name.lower().endswith('.dxbc'):
            continue
        data = open(os.path.join(cdir, name), 'rb').read()
        row = {'name': name, 'data': data, 'fnv': '%016x' % fnv1a64(data), 'sha': sha256(data), 'new': None, 'info': None}
        try:
            parts(data)
            if dxbc_hash(data) != data[4:20]:
                raise ValueError('its stored hash is not the hash of its bytes')
            row['text'] = dump(dxc, os.path.join(cdir, name), os.path.join(lldir, name[:-5] + '.ll'))
        except (ValueError, RuntimeError) as e:
            row['status'], row['msg'] = 'BAD', str(e)
            rows.append(row)
            continue
        try:
            row['new'], row['info'] = gt.fix(row['text'])
            row['status'], row['msg'] = 'FIX', ''
        except gt.NoTest as e:
            row['status'], row['msg'] = 'NONE', str(e)
        except gt.Fail as e:
            row['status'], row['msg'] = 'FAIL', str(e)
        rows.append(row)
    return rows


def names_digest(names):
    """One number for a set of names: the SHA-256 of the sorted names, one per line."""
    return sha256(''.join(n + '\n' for n in sorted(names)).encode('ascii'))


def say_scan(rows, out, expect=None):
    count = {}
    for r in rows:
        key = (r['name'].split('_')[0], r['status'])
        count[key] = count.get(key, 0) + 1
    print('SCAN: %d containers: %s' % (len(rows), ', '.join('%s %s %d' % (k[0], k[1], count[k]) for k in sorted(count))))
    lines = ['name\tsize\tfnv\tsha256\tstatus\tnote']
    for r in rows:
        note = r['msg']
        if r['status'] == 'FIX':
            i = r['info']
            note = 'mod %s x %s b0 %s b1 %s b12 %s sv %d flags %s in %d at %d changed %d own %d folds %d' % (
                i['mod'], i['x'], i['b0'], i['b1'], i['b12'], i['svpos'], i['flags'], i['inserted'], i['at'], i['changed'], i['own'], i['folds'])
        lines.append('\t'.join([r['name'], str(len(r['data'])), r['fnv'], r['sha'], r['status'], note]))
        if r['status'] in ('FAIL', 'BAD'):
            print('%s %s: %s' % (r['status'], r['name'], r['msg']))
    write_text(inside(os.path.join(out, 'scan.tsv'), out), '\n'.join(lines) + '\n')
    fixes = [r for r in rows if r['status'] == 'FIX']
    kinds = {}
    for r in fixes:
        i = r['info']
        key = 'mod %s, flags by %s, %d lines in, %d changed, %d own reads, %d own folds' % (i['mod'], i['flags'], i['inserted'], i['changed'], i['own'], i['folds'])
        kinds[key] = kinds.get(key, 0) + 1
    for key in sorted(kinds):
        print('FIX kind: %s: %d containers' % (key, kinds[key]))
    by = {}
    for r in fixes:
        by.setdefault(r['fnv'], []).append(r)
    for fnv in sorted(by):
        if len(set(x['sha'] for x in by[fnv])) != 1:
            print('FAIL two different containers share the FNV %s: %s' % (fnv, ', '.join(x['name'] for x in by[fnv])))
    print('SCAN: the rewrite fits %d containers, %d different ones by FNV' % (len(fixes), len(by)))
    digest = names_digest(by)
    print('FIX SET: %d names, digest %s' % (len(by), digest))
    as_expected = True
    if expect:
        want_count, want_digest = expect.split(',')
        as_expected = int(want_count) == len(by) and want_digest.strip().upper() == digest
        print('FIX SET %s (%s names, digest %s)' % ('AS EXPECTED' if as_expected else 'NOT AS EXPECTED: wanted', want_count, want_digest.strip().upper()))
    return by, as_expected


def build(rows, out, dxc, tool, sdk, expect=None):
    by, as_expected = say_scan(rows, out, expect)
    work = inside(os.path.join(out, 'work'), out)
    twins = inside(os.path.join(out, 'twins'), out)
    os.makedirs(work, exist_ok=True)
    os.makedirs(twins, exist_ok=True)
    for n in os.listdir(twins):                              # a twin of an earlier run must not outlive a failed rebuild
        if n.lower().endswith('.dxil'):
            os.remove(inside(os.path.join(twins, n), out))
    table = ['fnv\tsha256 of the twin\tsize\tmod container sha256\tmod size\tresult\tlabels']
    good = bad = 0
    for fnv in sorted(by):
        r = by[fnv][0]
        labels = ' '.join(x['name'][:-5] for x in by[fnv])
        fixed_path, built, relist = (os.path.join(work, fnv + e) for e in ('.fix.ll', '.dxil', '.built.ll'))
        for p in (built, relist):
            if os.path.isfile(p):
                os.remove(p)
        write_text(fixed_path, r['new'])
        result, twin = 'PASS', b''
        try:
            run = subprocess.run([tool, sdk, fixed_path, built], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            said = run.stdout.decode('utf-8', 'replace').strip()
            if run.returncode != 0 or not os.path.isfile(built):
                raise RuntimeError('assemble or validate failed (exit %d): %s' % (run.returncode, said[-600:]))
            twin = open(built, 'rb').read()
            now = parts(twin)
            if dxbc_hash(twin) != twin[4:20]:
                raise RuntimeError('the built container is not signed (its stored hash is not the hash of its bytes)')
            if twin[4:20] == bytes(16):
                raise RuntimeError('the built container has an empty hash')
            was = parts(r['data'])
            for tag in SAME_PARTS:
                if was.get(tag) != now.get(tag):
                    raise RuntimeError('part %s differs from the mod\'s own (%s bytes against %s)'
                                       % (tag, len(now.get(tag) or b''), len(was.get(tag) or b'')))
            if 'DXIL' not in now:
                raise RuntimeError('no DXIL part')
            if now['DXIL'] == was.get('DXIL'):
                raise RuntimeError('the built code is the mod\'s own, unchanged')
            (a, ar), (b, br) = gt.plain(r['new']), gt.plain(dump(dxc, built, relist))
            if a != b:
                n = 0
                while n != min(len(a), len(b)) and a[n] == b[n]:
                    n += 1
                raise RuntimeError('line %d of the built function is not the wanted one: wanted [%s] built [%s]'
                                   % (n + 1, a[n] if n != len(a) else '(end)', b[n] if n != len(b) else '(end)'))
            (o, orr) = gt.plain(r['text'])
            outside = len([l for l in orr if l not in set(br)]) + len([l for l in br if l not in set(orr)])
            if outside:
                result = 'PASS (%d lines outside the function differ from the mod\'s listing)' % outside
            with open(inside(os.path.join(twins, fnv + '.dxil'), out), 'wb') as fh:
                fh.write(twin)
            good += 1
        except (RuntimeError, ValueError) as e:
            result = 'FAIL ' + str(e)
            bad += 1
            print('FAIL %s (%s): %s' % (fnv, labels, e))
        table.append('\t'.join([fnv, sha256(twin) if twin else '-', str(len(twin)), r['sha'], str(len(r['data'])), result, labels]))
    write_text(inside(os.path.join(out, 'twins.tsv'), out), '\n'.join(table) + '\n')
    there = sorted(n for n in os.listdir(twins) if n.lower().endswith('.dxil'))
    stale = [n for n in there if n[:-5] not in by]
    print('BUILD: %d twins built and checked, %d failed; %d files in %s%s' % (good, bad, len(there), twins,
                                                                             '; NOT of this run: ' + ', '.join(stale) if stale else ''))
    table_text = '\n'.join(table) + '\n'
    print('BUILD: twins.tsv SHA-256 %s, %d bytes of twins in all' % (sha256(table_text.encode('utf-8')), sum(os.path.getsize(os.path.join(twins, n)) for n in there)))
    clean = good and not bad and not stale and as_expected and not [r for r in rows if r['status'] in ('FAIL', 'BAD')]
    print('BUILD %s' % ('DONE: ALL PASSED' if clean else 'NOT CLEAN'))
    return 0 if clean else 1


def main(argv):
    if len(argv) == 2 and argv[1] == 'check':
        print('script check %s (r65_twin_build.py)' % gt.script_check(__file__))
        print('script check %s (r65_glass_twins.py)' % gt.script_check(gt.__file__))
        return 0
    args = argv[1:]
    opt = {}
    for flag in ('--dxc', '--tool', '--sdk', '--expect'):
        if flag in args:
            i = args.index(flag)
            opt[flag] = args[i + 1]
            del args[i:i + 2]
    if len(args) == 3 and args[0] in ('scan', 'build') and '--dxc' in opt and (args[0] == 'scan' or ('--tool' in opt and '--sdk' in opt)):
        cdir, out = os.path.abspath(args[1]), os.path.abspath(args[2])
        os.makedirs(out, exist_ok=True)
        rows = scan(cdir, out, opt['--dxc'])
        if args[0] == 'scan':
            say_scan(rows, out, opt.get('--expect'))
            return 0
        return build(rows, out, opt['--dxc'], opt['--tool'], opt['--sdk'], opt.get('--expect'))
    print('usage: scan CDIR OUT --dxc DXC.EXE | build CDIR OUT --dxc DXC.EXE --tool DXIL_TOOL.EXE --sdk SDKBINDIR | check   (both take --expect COUNT,DIGEST)')
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv))
