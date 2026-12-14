# r65_glass_twins.py -- rewrites the TEXT listing of one glass shader of ReFRACT / Blur Begone so that the
# "pane seen from behind" test places the pixel with its own eye's numbers when the game draws two eyes side by side.
# It reads a listing file and writes a listing file; it touches nothing else.  Standard library only.
#
# What the two mods' test does (the names are Blur Begone's; ReFRACT's are the same with rf):
#     world  = rows 69..72 of cbuffer b12 applied to (SV_Position.x, .y, .z, 1)      (the single-screen matrix)
#     toEye  = b12 row 0 - world ;  facesEye = dot(normal, toEye) is positive ;  discard(backFace and facesEye)
# Side by side, rows 69..72 are the middle camera over both eyes' pictures, so each eye places its pixels wrong.
# The game's own glass shaders do it this way, and so does the rewrite (nothing else in the shader changes):
#     stereo = b0 row 32 .x (as integer) is not 0
#     half   = (b0 row 11 .w as integer is 0) ? b0 row 3 .x * 0.5 : b1 row 47 .x
#     right  = x is at or past half ;  x2 = ((right ? x - half : x) * 2)
#     rows   = z is at or past 0.9 ? (right ? 121 : 117) : (right ? 101 : 81)      (first person / world, per eye)
#     stereo: the same sum with x2 and rows..rows+3 ;  not stereo: exactly as before (x and rows 69..72)
#
# Usage:  py -3 -B r65_glass_twins.py fix IN.ll OUT.ll        (writes OUT.ll; prints FIX OK ... or FIX FAIL ...)
#         py -3 -B r65_glass_twins.py verify IN.ll BUILT.ll   (BUILT.ll must be fix(IN.ll), comments aside)
#         py -3 -B r65_glass_twins.py check                   (prints the script check only)
import hashlib, re, sys, zlib

P = '%fx.'
DEF = re.compile(r'^  (%[\w.]+) = (.*)$')
HAND = re.compile(r'^call (%dx\.types\.Handle[.\d]*) @dx\.op\.createHandle\(i32 57, i8 (\d+), i32 (\d+), i32 (\d+), i1 false\)$')
CBL = re.compile(r'^call (%dx\.types\.CBufRet\.f32[.\d]*) @dx\.op\.cbufferLoadLegacy\.f32\(i32 59, (%dx\.types\.Handle[.\d]*) (%[\w.]+), i32 (\d+)\)$')
CBI = re.compile(r'call (%dx\.types\.CBufRet\.i32[.\d]*) @dx\.op\.cbufferLoadLegacy\.i32\(i32 59, ')
EXT = re.compile(r'^extractvalue (%dx\.types\.CBufRet\.f32[.\d]*) (%[\w.]+), (\d)$')
LIN = re.compile(r'^call float @dx\.op\.loadInput\.f32\(i32 4, i32 (\d+), i32 0, i8 (\d), i32 undef\)$')
MUL = re.compile(r'^fmul fast float (%[\w.]+), (%[\w.]+)$')
MAD = re.compile(r'^call float @dx\.op\.tertiary\.f32\(i32 46, float (%[\w.]+), float (%[\w.]+), float (%[\w.]+)\)$')
ADD = re.compile(r'^fadd fast float (%[\w.]+), (%[\w.]+)$')
FOLD = re.compile(r'^fcmp fast oge float (%[\w.]+), %[\w.]+$')
SIGREC = re.compile(r'^!\d+ = !\{i32 (\d+), !"([A-Za-z_]+)", i8 \d+, i8 \d+,')
MODEL = re.compile(r'^!\d+ = !\{!"(ps|vs|cs|gs|hs|ds|lib)", i32 \d+, i32 \d+\}')
ROWS = (69, 70, 71, 72)
EYE_ROWS = (81, 101)            # left, right: the world pass
FPP_ROWS = (117, 121)           # left, right: the first-person pass (depth at or past 0.9)
NINE_TENTHS = '0x3FECCCCCC0000000'


class Fail(Exception):
    pass


class NoTest(Fail):
    """The listing does not carry the mods' test at all (nothing to rewrite)."""


def body_of(text):
    return text.split('  ; ')[0].rstrip()


def resources(lines):
    """(class, rangeId) -- (register, space), from the !dx.resources metadata."""
    md = {}
    for l in lines:
        if l.startswith('!') and ' = ' in l:
            k, v = l.split(' = ', 1)
            md[k] = v
    root = None
    for l in lines:
        if l.startswith('!dx.resources'):
            m = re.search(r'!\{(![0-9]+)\}', l)
            root = m.group(1) if m else None
    out = {}
    if root is None or root not in md:
        return out
    lists = re.findall(r'(![0-9]+|null)', md[root])
    for cls, lst in enumerate(lists[:4]):
        if lst == 'null' or lst not in md:
            continue
        for r in re.findall(r'![0-9]+', md[lst]):
            m = re.match(r'!\{i32 (\d+), [^!]*!"([^"]*)", i32 (\d+), i32 (\d+), i32 (\d+)', md.get(r, ''))
            if m:
                out[(cls, int(m.group(1)))] = (int(m.group(4)), int(m.group(3)))
    return out


def lt(a, b):
    return a != b and min(a, b) == a


def one(found, what):
    if len(found) != 1:
        raise Fail('%s: expected 1, found %d' % (what, len(found)))
    return found[0]


def fix(text):
    """The rewritten listing and a dict of what was found. Raises Fail when the listing is not the expected shape."""
    lines = text.split('\n')
    if P in text:
        raise Fail('the listing already has %s names' % P)
    # the mods' test is told by its named reads of rows 69..72 (the game's own values have numbers for names)
    named = 0
    for l in lines:
        m = DEF.match(l)
        mm = CBL.match(body_of(m.group(2))) if m else None
        if mm and int(mm.group(4)) in ROWS and not m.group(1)[1:].isdigit():
            named += 1
    if not named:
        raise NoTest('no named read of rows 69..72: the test is not in this listing')
    model = [m.group(1) for m in (MODEL.match(l) for l in lines) if m]
    if model != ['ps']:
        raise Fail('not one pixel shader: %r' % model)
    svpos = [int(m.group(1)) for m in (SIGREC.match(l) for l in lines) if m and m.group(2) == 'SV_Position']
    if not svpos:
        raise Fail('no SV_Position in the signatures')
    svpos = svpos[0]                                     # the input signature comes first
    start = one([i for i, l in enumerate(lines) if l.startswith('define void @')], 'function')
    end = start + lines[start:].index('}')
    res = resources(lines)
    defs, at = {}, {}
    for i in range(start, end):
        m = DEF.match(lines[i])
        if m:
            if m.group(1) in defs:
                raise Fail('%s defined twice' % m.group(1))
            defs[m.group(1)] = body_of(m.group(2))
            at[m.group(1)] = i
    hands = {}
    htype = None
    for k, v in defs.items():
        m = HAND.match(v)
        if m and int(m.group(2)) == 2:
            bind = res.get((2, int(m.group(3))))
            if bind is None:
                raise Fail('cbuffer handle %s is not in the resource list' % k)
            if bind[0] != int(m.group(4)):
                raise Fail('cbuffer handle %s: index %s is not its register %d' % (k, m.group(4), bind[0]))
            hands.setdefault(bind, []).append(k)
            htype = m.group(1)
    def handle(reg):
        return one(hands.get((reg, 0), []), 'handle of cbuffer b%d, space 0' % reg)
    b0, b1, b12 = handle(0), handle(1), handle(12)
    # the four row loads of the single-screen matrix: the mod's own (named), once each
    load = {}
    ftype = None
    own = 0
    for k, v in defs.items():
        m = CBL.match(v)
        if m and m.group(3) == b12 and int(m.group(4)) in ROWS:
            row = int(m.group(4))
            if k[1:].isdigit():
                own += 1                                 # the game's own read (its not-stereo branch): left as it is
                continue
            if row in load:
                raise Fail('row %d of b12 is loaded more than once by the mod (%s, %s)' % (row, load[row], k))
            load[row] = k
            ftype = m.group(1)
    if sorted(load) != list(ROWS):
        raise Fail('rows of b12 found: %s (need 69, 70, 71, 72)' % sorted(load))
    prefix = load[69][:3]
    if prefix not in ('%bb', '%rf') or [r for r in ROWS if load[r][:3] != prefix]:
        raise Fail('the row loads are not one mod\'s: %s' % [load[r] for r in ROWS])
    if [r for r in ROWS[1:] if not lt(at[load[69]], at[load[r]])]:
        raise Fail('row 69 is not loaded first')
    comp = {}
    for k, v in defs.items():
        m = EXT.match(v)
        if m:
            for row in ROWS:
                if m.group(2) == load[row]:
                    if (row, int(m.group(3))) in comp:
                        raise Fail('component %d of row %d is taken twice' % (int(m.group(3)), row))
                    comp[(row, int(m.group(3)))] = k
    if len(comp) != 16:
        raise Fail('components of rows 69..72 found: %d (need 16)' % len(comp))
    uses = {}
    for i in range(start, end):
        body = body_of(lines[i])
        m = DEF.match(body)
        rest = m.group(2) if m else body
        for name in set(re.findall(r'%[\w.]+', rest)):
            uses.setdefault(name, []).append(i)
    def use_of(name, what):
        return one(uses.get(name, []), 'uses of %s (%s)' % (name, what))
    def inp(name, col, what):
        m = LIN.match(defs.get(name, ''))
        if not m or int(m.group(1)) != svpos or int(m.group(2)) != col:
            raise Fail('%s is %s, not SV_Position.%s (%s)' % (name, defs.get(name), 'xyz'[col], what))
    xs, mul_lines = set(), []
    for c in range(4):
        # clip_c = row69.c * x + row70.c * y + row71.c * z + row72.c, in the mod's own order
        i = use_of(comp[(69, c)], 'row 69')
        m = DEF.match(body_of(lines[i]))
        mm = MUL.match(m.group(2)) if m else None
        if not mm or comp[(69, c)] not in mm.groups():
            raise Fail('row 69 component %d is not used in one fmul: %s' % (c, lines[i].strip()))
        x = [g for g in mm.groups() if g != comp[(69, c)]]
        x = one(x, 'the x factor of row 69 component %d' % c)
        inp(x, 0, 'the factor of row 69')
        xs.add(x)
        mul_lines.append(i)
        ax = m.group(1)
        i = use_of(ax, 'x term')
        m = DEF.match(body_of(lines[i]))
        mm = MAD.match(m.group(2)) if m else None
        if not mm or mm.group(1) != comp[(70, c)] or mm.group(3) != ax or use_of(comp[(70, c)], 'row 70') != i:
            raise Fail('row 70 component %d is not the y term: %s' % (c, lines[i].strip()))
        inp(mm.group(2), 1, 'the factor of row 70')
        by = m.group(1)
        i = use_of(by, 'y term')
        m = DEF.match(body_of(lines[i]))
        mm = MAD.match(m.group(2)) if m else None
        if not mm or mm.group(1) != comp[(71, c)] or mm.group(3) != by or use_of(comp[(71, c)], 'row 71') != i:
            raise Fail('row 71 component %d is not the z term: %s' % (c, lines[i].strip()))
        inp(mm.group(2), 2, 'the factor of row 71')
        cz = m.group(1)
        i = use_of(cz, 'z term')
        m = DEF.match(body_of(lines[i]))
        mm = ADD.match(m.group(2)) if m else None
        if not mm or sorted(mm.groups()) != sorted([cz, comp[(72, c)]]) or use_of(comp[(72, c)], 'row 72') != i:
            raise Fail('row 72 component %d is not the last term: %s' % (c, lines[i].strip()))
    x = one(sorted(xs), 'the x of the four sums')
    # how often the game's own code in this shader folds the same pixel x for two eyes (x at or past the half)
    raw_x = set(k for k, v in defs.items() if LIN.match(v) and LIN.match(v).groups() == (str(svpos), '0'))
    folds = len([k for k, v in defs.items() if FOLD.match(v) and FOLD.match(v).group(1) in raw_x])
    first = at[load[69]]
    # everything the new lines read must be defined above them: in the first block, or in the test's own block
    labels = [i for i in range(start, end) if lines[i].startswith('; ' + chr(60) + 'label' + chr(62)) or re.match(r'^[\w.]+:', lines[i])]
    def block(i):
        return max([start] + [j for j in labels if lt(j, i)])
    for name in (b0, b1, b12, x):
        if not lt(at[name], first):
            raise Fail('%s is defined after the row loads' % name)
        if block(at[name]) not in (start, block(first)):
            raise Fail('%s is defined in another block than the first one or the test\'s own' % name)
    itype = None
    for l in lines:
        m = CBI.search(l)
        if m:
            itype = m.group(1)
            break
    def flag(name, handle_name, row, col):
        """An integer component of a cbuffer row: with the i32 load when the shader has one, else the float's bits."""
        if itype:
            return ['  %s%s.r = call %s @dx.op.cbufferLoadLegacy.i32(i32 59, %s %s, i32 %d)' % (P, name, itype, htype, handle_name, row),
                    '  %s%s = extractvalue %s %s%s.r, %d' % (P, name, itype, P, name, col)]
        return ['  %s%s.r = call %s @dx.op.cbufferLoadLegacy.f32(i32 59, %s %s, i32 %d)' % (P, name, ftype, htype, handle_name, row),
                '  %s%s.f = extractvalue %s %s%s.r, %d' % (P, name, ftype, P, name, col),
                '  %s%s = bitcast float %s%s.f to i32' % (P, name, P, name)]
    head = flag('mode', b0, 32, 0) + ['  %ssbs = icmp ne i32 %smode, 0' % (P, P)]
    head += flag('whole', b0, 11, 3) + ['  %sfull = icmp eq i32 %swhole, 0' % (P, P)]
    head += [
        '  %sw.r = call %s @dx.op.cbufferLoadLegacy.f32(i32 59, %s %s, i32 3)' % (P, ftype, htype, b0),
        '  %sw = extractvalue %s %sw.r, 0' % (P, ftype, P),
        '  %shalfw = fmul fast float %sw, 5.000000e-01' % (P, P),
        '  %sc.r = call %s @dx.op.cbufferLoadLegacy.f32(i32 59, %s %s, i32 47)' % (P, ftype, htype, b1),
        '  %shalfc = extractvalue %s %sc.r, 0' % (P, ftype, P),
        '  %shalf = select i1 %sfull, float %shalfw, float %shalfc' % (P, P, P, P),
        '  %sright = fcmp fast oge float %s, %shalf' % (P, x, P),
        '  %sxl = fsub fast float %s, %shalf' % (P, x, P),
        '  %sxe = select i1 %sright, float %sxl, float %s' % (P, P, P, x),
        '  %sx2 = fmul fast float %sxe, 2.000000e+00' % (P, P),
        '  %sx = select i1 %ssbs, float %sx2, float %s' % (P, P, P, x),
        '  %sz = call float @dx.op.loadInput.f32(i32 4, i32 %d, i32 0, i8 2, i32 undef)' % (P, svpos),
        '  %sfpp = fcmp fast oge float %sz, %s' % (P, P, NINE_TENTHS),
        '  %seye = select i1 %sright, i32 %d, i32 %d' % (P, P, EYE_ROWS[1], EYE_ROWS[0]),
        '  %seyef = select i1 %sright, i32 %d, i32 %d' % (P, P, FPP_ROWS[1], FPP_ROWS[0]),
        '  %srowe = select i1 %sfpp, i32 %seyef, i32 %seye' % (P, P, P, P),
        '  %srow0 = select i1 %ssbs, i32 %srowe, i32 %d' % (P, P, P, ROWS[0]),
        '  %srow1 = add i32 %srow0, 1' % (P, P),
        '  %srow2 = add i32 %srow0, 2' % (P, P),
        '  %srow3 = add i32 %srow0, 3' % (P, P),
    ]
    changed = 0
    for n, row in enumerate(ROWS):
        i = at[load[row]]
        new, count = re.subn(r', i32 %d\)' % row, ', i32 %srow%d)' % (P, n), lines[i])
        if count != 1:
            raise Fail('the load of row %d was not rewritten' % row)
        lines[i] = new
        changed += 1
    for i in mul_lines:
        m = DEF.match(lines[i])
        tail = lines[i][len(body_of(lines[i])):]
        rest, count = re.subn(re.escape(x) + r'(?![\w.])', P + 'x', body_of(m.group(2)))
        if count != 1:
            raise Fail('the x factor was not rewritten: %s' % lines[i].strip())
        lines[i] = '  %s = %s%s' % (m.group(1), rest, tail)
        changed += 1
    lines[first:first] = head
    info = {'own': own, 'mod': prefix[1:], 'x': x, 'b0': b0, 'b1': b1, 'b12': b12, 'svpos': svpos, 'flags': 'i32' if itype else 'bits',
            'inserted': len(head), 'changed': changed, 'at': first + 1, 'folds': folds}
    return '\n'.join(lines), info


def plain(text):
    """A listing without its comments, as (lines of the function, the other lines): what the assembler reads."""
    body, rest, inside = [], [], False
    for l in text.replace('\r\n', '\n').split('\n'):
        if l.startswith(';'):
            continue
        l = body_of(l).rstrip()
        if not l:
            continue
        if l.startswith('define '):
            inside = True
        (body if inside else rest).append(l)
        if l == '}':
            inside = False
    return body, rest


def script_check(path=None):
    """Four numbers that check a script. They are the CRC-32 of its text without white space, its lines, its leading
    spaces, and the SHA-256 of the text itself (with plain line ends and one line end at the end)."""
    listing_text = open(path or __file__, 'rb').read().decode('utf-8').replace('\r\n', '\n').rstrip('\n') + '\n'
    lines = listing_text.split('\n')
    lead = sum(len(l) - len(l.lstrip(' ')) for l in lines)
    return '%08X lines %d lead %d text %s' % (zlib.crc32(''.join(listing_text.split()).encode('utf-8')) % (1 + 0xFFFFFFFF), len(lines), lead,
                                              hashlib.sha256(listing_text.encode('utf-8')).hexdigest().upper()[:16])


def main(argv):
    if len(argv) == 2 and argv[1] == 'check':
        print('script check ' + script_check())
        return 0
    if len(argv) == 4 and argv[1] == 'fix':
        text = open(argv[2], encoding='utf-8', errors='strict', newline='').read().replace('\r\n', '\n')
        try:
            new, info = fix(text)
        except Fail as e:
            print('FIX FAIL %s: %s' % (argv[2], e))
            return 1
        with open(argv[3], 'w', encoding='utf-8', newline='\n') as fh:
            fh.write(new)
        print('FIX OK %s: mod %s, x %s, b0 %s, b1 %s, b12 %s, SV_Position input %d, flags by %s, %d lines put in before line %d, %d lines changed, '
              '%d reads of rows 69..72 by the game itself left alone, %d folds of x by the game itself'
              % (argv[2], info['mod'], info['x'], info['b0'], info['b1'], info['b12'], info['svpos'], info['flags'],
                 info['inserted'], info['at'], info['changed'], info['own'], info['folds']))
        return 0
    if len(argv) == 4 and argv[1] == 'verify':
        text = open(argv[2], encoding='utf-8', errors='strict', newline='').read().replace('\r\n', '\n')
        built = open(argv[3], encoding='utf-8', errors='strict', newline='').read()
        try:
            new, info = fix(text)
        except Fail as e:
            print('VERIFY FAIL %s: %s' % (argv[2], e))
            return 1
        (a, ar), (b, br) = plain(new), plain(built)
        if a != b:
            n = 0
            while n != min(len(a), len(b)) and a[n] == b[n]:
                n += 1
            print('VERIFY FAIL %s: line %d of the function differs (%d lines wanted, %d built)' % (argv[3], n + 1, len(a), len(b)))
            print('  wanted: ' + (a[n] if n != len(a) else '(end)'))
            print('  built : ' + (b[n] if n != len(b) else '(end)'))
            return 1
        just_a = [l for l in ar if l not in set(br)]
        just_b = [l for l in br if l not in set(ar)]
        print('VERIFY OK %s: the built function is the mod\'s with %d lines put in and %d changed, nothing else (%d lines); '
              'outside the function %d lines only in the wanted listing and %d only in the built one'
              % (argv[3], info['inserted'], info['changed'], len(b), len(just_a), len(just_b)))
        for l in just_a[:8]:
            print('  only wanted: ' + l[:200])
        for l in just_b[:8]:
            print('  only built : ' + l[:200])
        return 0
    print(__doc__ or 'usage: fix IN OUT | verify IN BUILT | check')
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv))
