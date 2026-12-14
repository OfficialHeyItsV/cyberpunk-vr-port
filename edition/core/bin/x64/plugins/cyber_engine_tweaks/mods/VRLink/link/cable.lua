local V = require('link/vec')
local K = require('link/config')

local C = {}

C.SEG = 0.050         -- m, the piece's own length (tools/make_link_assets.py: SEG_LEN)
C.SPACING = 0.044     -- m between the starts of two pieces
C.MAX = K.SEGMENTS    -- pieces in the cable entity (tools/make_link_assets.py: SEGMENTS)
C.SAMPLES = 24        -- the curve measured at this many steps for its length
C.SAG = 0.10          -- of the span, at most
C.SAG_MAX = 0.085     -- m
C.HANDLE = 0.38       -- the ends' tangents, of the span ...
C.HANDLE_MIN, C.HANDLE_MAX = 0.012, 0.22   -- ... within these (m)

function C.buffers()
    local out = { x = {}, y = {}, z = {}, dx = {}, dy = {}, dz = {}, n = 0, length = 0 }
    for i = 1, C.MAX do out.x[i], out.y[i], out.z[i], out.dx[i], out.dy[i], out.dz[i] = 0, 0, 0, 0, 1, 0 end
    out.sx, out.sy, out.sz, out.sl = {}, {}, {}, {}
    for k = 0, C.SAMPLES do out.sx[k], out.sy[k], out.sz[k], out.sl[k] = 0, 0, 0, 0 end
    return out
end

local function bez(p0, p1, p2, p3, t)
    local u = 1 - t
    return u * u * u * p0 + 3 * u * u * t * p1 + 3 * u * t * t * p2 + t * t * t * p3
end

local function at(out, s)
    local sl = out.sl
    local K = C.SAMPLES
    if s <= 0 then return out.sx[0], out.sy[0], out.sz[0] end
    if s >= sl[K] then return out.sx[K], out.sy[K], out.sz[K] end
    local k = 1
    while k < K and sl[k] < s do k = k + 1 end
    local a, b = sl[k - 1], sl[k]
    local f = (b > a) and (s - a) / (b - a) or 0
    return out.sx[k - 1] + (out.sx[k] - out.sx[k - 1]) * f,
           out.sy[k - 1] + (out.sy[k] - out.sy[k - 1]) * f,
           out.sz[k - 1] + (out.sz[k] - out.sz[k - 1]) * f
end
C.at = at

function C.layout(out, p0x, p0y, p0z, t0x, t0y, t0z, p3x, p3y, p3z, t3x, t3y, t3z, gx, gy, gz, tight)
    local ex, ey, ez = p3x - p0x, p3y - p0y, p3z - p0z
    local span = V.len(ex, ey, ez)
    local h = V.clamp(C.HANDLE * span, C.HANDLE_MIN, C.HANDLE_MAX)
    local across = 1.0
    if span > 1e-6 then
        local v = (ex * gx + ey * gy + ez * gz) / span
        across = math.sqrt(math.max(0, 1 - v * v))
    end
    local sag = math.min(C.SAG * span, C.SAG_MAX) * across * (1 - V.clamp(tight or 0, 0, 1))
    local drop = sag * (4 / 3)
    local p1x, p1y, p1z = p0x + t0x * h + gx * drop, p0y + t0y * h + gy * drop, p0z + t0z * h + gz * drop
    local p2x, p2y, p2z = p3x + t3x * h + gx * drop, p3y + t3y * h + gy * drop, p3z + t3z * h + gz * drop
    local K = C.SAMPLES
    local sx, sy, sz, sl = out.sx, out.sy, out.sz, out.sl
    local length = 0
    for k = 0, K do
        local t = k / K
        local x, y, z = bez(p0x, p1x, p2x, p3x, t), bez(p0y, p1y, p2y, p3y, t), bez(p0z, p1z, p2z, p3z, t)
        if k > 0 then length = length + V.len(x - sx[k - 1], y - sy[k - 1], z - sz[k - 1]) end
        sx[k], sy[k], sz[k], sl[k] = x, y, z, length
    end
    out.length = length
    local seg = C.SEG
    local n
    if length <= seg then n = 1 else n = math.min(C.MAX, math.ceil((length - seg) / C.SPACING - 1e-9) + 1) end
    local step = (n > 1) and (length - seg) / (n - 1) or 0
    for i = 1, n do
        local s0 = (n > 1) and (i - 1) * step or (length - seg)
        local ax, ay, az, bx, by, bz
        if s0 < 0 then
            bx, by, bz = p3x, p3y, p3z
            local dx, dy, dz, d = V.norm(ex, ey, ez)
            if d < 1e-6 then dx, dy, dz = -t3x, -t3y, -t3z end
            ax, ay, az = bx - dx * seg, by - dy * seg, bz - dz * seg
        else
            ax, ay, az = at(out, s0)
            bx, by, bz = at(out, s0 + seg)
        end
        local dx, dy, dz, d = V.norm(bx - ax, by - ay, bz - az)
        if d < 1e-6 then dx, dy, dz = t0x, t0y, t0z end
        if i == n and n > 1 then
            ax, ay, az = bx - dx * seg, by - dy * seg, bz - dz * seg
        end
        out.x[i], out.y[i], out.z[i] = ax, ay, az
        out.dx[i], out.dy[i], out.dz[i] = dx, dy, dz
    end
    out.n = n
    return n
end

C.FINE = true                   -- false: the cable as r52 drew it (C.layout), whatever the pieces can do
C.CLASS = { 0.001, 0.0014, 0.002, 0.0028, 0.004, 0.0057, 0.008, 0.0113, 0.016, 0.0226, 0.032, 0.0453, 0.064,
            0.0905, 0.128 }
C.FINE_TURN = { 3, 4, 5, 6.5, 8, 10, 12, 14, 17, 20, 24, 30, 38, 48, 60, 180 }
C.FINE_SAG = { 0.001, 0.001, 0.001, 0.001, 0.001, 0.001, 0.001, 0.001, 0.001, 0.001, 0.002, 0.004, 0.008, 0.016,
               0.032, 1000 }
C.SLOTS = 34                    -- at most this many pieces at once (of MAX: the others, off, wait to be given a length)
C.SPARE = 6                     -- a cable laid from end to end leaves this many of them for what is mended later
C.FINER = 2                     -- a finer level takes over from the one in force when it leaves this many more
C.AGAIN = 20                    -- frames between two looks at whether a finer level fits again
C.GUESS = 1.1                   -- of the cable's turn shared among the pieces: where the search for a level starts
C.RELAX = 1.3                   -- a piece kept from the frame before may turn this much of what a new one may
C.HYST = 0.003                  -- m, a middle piece goes when the cable has shrunk this much more than it takes
C.MERGE = 0.9                   -- two pieces become one only on a stretch that turns this much of what it may
C.FIXES = 8                     -- changes to a set of pieces in one frame; more, and it is mended or laid anew
C.REACH = 4                     -- a new middle piece may end within this many pieces of the other side
C.DEAR = 0.25                   -- and is worth this much less for each of them that goes for it
C.LINGER = 0.0025               -- m a frame: slower than this, a piece that is replaced stays lit a frame more
C.STEPS, C.ARC_STEPS = 40, 10   -- the curve measured at this many steps between its ends' arcs, and each arc
C.RADIUS = 0.00275              -- m, the cable's own (tools/make_link_assets.py: CABLE_R)
C.POKE = 0.0003                 -- m, how far the end of one of the two pieces that meet may stand out of the other
C.MEET = 0.0005                 -- m, the two pieces that meet lie over one another by this much at least
C.END_IN = 0.0005               -- m, the last piece ends this far inside the plug's back
C.FACE = 75 * math.pi / 180     -- an end may stand this far off the line to the other end
C.BEND, C.BEND_MIN, C.BEND_MAX = 0.2, 0.003, 0.025    -- the radius of an end's arc: of the span, within these (m)
C.SIDE = 0.02                   -- an end with the other straight behind it bends the way the weight pulls

function C.fineBuffers(out)
    out.fx, out.fy, out.fz, out.fl, out.fa = {}, {}, {}, {}, {}
    for k = 0, C.STEPS + 2 * C.ARC_STEPS do out.fx[k], out.fy[k], out.fz[k], out.fl[k], out.fa[k] = 0, 0, 0, 0, 0 end
    out.jx, out.jy, out.jz, out.ju, out.c, out.ang = {}, {}, {}, {}, {}, {}
    out.cls, out.len, out.e0, out.lim, out.lis = {}, {}, {}, {}, {}
    out.tcls, out.tang, out.rcls, out.rang, out.was, out.wang = {}, {}, {}, {}, {}, {}
    for i = 0, C.MAX + 2 do
        out.jx[i], out.jy[i], out.jz[i], out.ju[i], out.c[i], out.ang[i] = 0, 0, 0, 0, 0, 0
        out.cls[i], out.len[i], out.e0[i] = 1, 0, 0
        out.tcls[i], out.tang[i], out.rcls[i], out.rang[i], out.was[i], out.wang[i] = 1, 0, 1, 0, 1, 0
    end
    for k = 1, #C.CLASS do out.lim[k], out.lis[k] = 0, 0 end
    out.path = { rho = 0, a0 = 0, a3 = 0,
                 o0x = 0, o0y = 0, o0z = 0, t0x = 0, t0y = 0, t0z = 1, m0x = 1, m0y = 0, m0z = 0,
                 o3x = 0, o3y = 0, o3z = 0, t3x = 0, t3y = 0, t3z = 1, m3x = 1, m3y = 0, m3z = 0,
                 c0x = 0, c0y = 0, c0z = 0, c1x = 0, c1y = 0, c1z = 0,
                 c2x = 0, c2y = 0, c2z = 0, c3x = 0, c3y = 0, c3z = 0 }
    out.qx, out.qy, out.qz, out.qu = 0, 0, 0, 0
    out.m, out.level, out.wait, out.fresh, out.why, out.keepP, out.keepQ = 0, nil, C.AGAIN, false, 'new', 0, 0
    out.poke = 0
    return out
end

local function angle(ax, ay, az, bx, by, bz)
    local cx, cy, cz = V.cross(ax, ay, az, bx, by, bz)
    return math.atan2(V.len(cx, cy, cz), V.dot(ax, ay, az, bx, by, bz))
end

local function toward(tx, ty, tz, dx, dy, dz, gx, gy, gz, bias)
    local k, j = V.dot(tx, ty, tz, dx, dy, dz), V.dot(tx, ty, tz, gx, gy, gz) * bias
    local mx, my, mz, n = V.norm(dx - k * tx + bias * gx - j * tx, dy - k * ty + bias * gy - j * ty,
                                 dz - k * tz + bias * gz - j * tz)
    if n < 1e-6 then
        local ax, ay, az = 1, 0, 0
        if math.abs(tx) > 0.9 then ax, ay, az = 0, 1, 0 end
        k = V.dot(tx, ty, tz, ax, ay, az)
        mx, my, mz = V.norm(ax - k * tx, ay - k * ty, az - k * tz)
    end
    return mx, my, mz
end

local function fineEnd(px, py, pz, tx, ty, tz, dx, dy, dz, gx, gy, gz, h, drop, rho)
    local ux, uy, uz = tx, ty, tz
    local over = angle(tx, ty, tz, dx, dy, dz) - C.FACE
    if over > 0 then
        local sx, sy, sz = toward(tx, ty, tz, dx, dy, dz, gx, gy, gz, C.SIDE)
        local c, s = math.cos(over), math.sin(over)
        ux, uy, uz = c * tx + s * sx, c * ty + s * sy, c * tz + s * sz
    end
    local wx, wy, wz, k = V.norm(ux * h + gx * drop, uy * h + gy * drop, uz * h + gz * drop)
    if k < 1e-9 then wx, wy, wz, k = ux, uy, uz, 0 end
    local psi = angle(tx, ty, tz, wx, wy, wz)
    local mx, my, mz = toward(tx, ty, tz, wx, wy, wz, gx, gy, gz, 0)
    local c, s = math.cos(psi), math.sin(psi)
    return wx, wy, wz, k, psi, mx, my, mz,
           px + rho * (s * tx + (1 - c) * mx), py + rho * (s * ty + (1 - c) * my), pz + rho * (s * tz + (1 - c) * mz)
end

local function fineAt(P, k, f)
    local A, K = C.ARC_STEPS, C.STEPS
    if k <= A then
        local a = P.a0 * (k - 1 + f) / A
        local c, s = math.cos(a), math.sin(a)
        return P.o0x + P.rho * (s * P.t0x + (1 - c) * P.m0x), P.o0y + P.rho * (s * P.t0y + (1 - c) * P.m0y),
               P.o0z + P.rho * (s * P.t0z + (1 - c) * P.m0z)
    elseif k <= A + K then
        local t = (k - A - 1 + f) / K
        local u = 1 - t
        local b0, b1, b2, b3 = u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t
        return b0 * P.c0x + b1 * P.c1x + b2 * P.c2x + b3 * P.c3x, b0 * P.c0y + b1 * P.c1y + b2 * P.c2y + b3 * P.c3y,
               b0 * P.c0z + b1 * P.c1z + b2 * P.c2z + b3 * P.c3z
    end
    local a = P.a3 * (1 - (k - A - K - 1 + f) / A)
    local c, s = math.cos(a), math.sin(a)
    return P.o3x + P.rho * (s * P.t3x + (1 - c) * P.m3x), P.o3y + P.rho * (s * P.t3y + (1 - c) * P.m3y),
           P.o3z + P.rho * (s * P.t3z + (1 - c) * P.m3z)
end
C.fineAt = fineAt

local function mitre(a)
    return C.RADIUS * math.tan(math.min(a, 1.4) / 2)
end

function C.fineLimit(level, k)
    return math.min(C.FINE_TURN[level] * math.pi / 180, 8 * C.FINE_SAG[level] / C.CLASS[k])
end
local function limits(out, level)
    for k = 1, #C.CLASS do
        out.lim[k] = C.fineLimit(level, k)
        out.lis[k] = math.min(out.lim[k], 8 * math.max(C.POKE, C.FINE_SAG[level] * C.POKE / 0.001) / C.CLASS[k])
    end
end

local function fineCurve(out, p0x, p0y, p0z, t0x, t0y, t0z, p3x, p3y, p3z, t3x, t3y, t3z, gx, gy, gz, tight)
    local P = out.path
    local rho = V.clamp(C.BEND * V.len(p3x - p0x, p3y - p0y, p3z - p0z), C.BEND_MIN, C.BEND_MAX)
    local slack = 1 - V.clamp(tight or 0, 0, 1)
    local q0x, q0y, q0z, q3x, q3y, q3z = p0x, p0y, p0z, p3x, p3y, p3z
    local w0x, w0y, w0z, k0, a0, m0x, m0y, m0z
    local w3x, w3y, w3z, k3, a3, m3x, m3y, m3z
    for _ = 1, 3 do
        local dx, dy, dz, s = V.norm(q3x - q0x, q3y - q0y, q3z - q0z)
        if s < 1e-9 then dx, dy, dz = t0x, t0y, t0z end
        local h = math.min(C.HANDLE * s, C.HANDLE_MAX)
        local v = V.dot(dx, dy, dz, gx, gy, gz)
        local across = (s > 1e-6) and math.sqrt(math.max(0, 1 - v * v)) or 1.0
        local drop = math.min(C.SAG * s, C.SAG_MAX) * across * slack * (4 / 3)
        w0x, w0y, w0z, k0, a0, m0x, m0y, m0z, q0x, q0y, q0z =
            fineEnd(p0x, p0y, p0z, t0x, t0y, t0z, dx, dy, dz, gx, gy, gz, h, drop, rho)
        w3x, w3y, w3z, k3, a3, m3x, m3y, m3z, q3x, q3y, q3z =
            fineEnd(p3x, p3y, p3z, t3x, t3y, t3z, -dx, -dy, -dz, gx, gy, gz, h, drop, rho)
    end
    P.rho, P.a0, P.a3 = rho, a0, a3
    P.o0x, P.o0y, P.o0z, P.t0x, P.t0y, P.t0z, P.m0x, P.m0y, P.m0z = p0x, p0y, p0z, t0x, t0y, t0z, m0x, m0y, m0z
    P.o3x, P.o3y, P.o3z, P.t3x, P.t3y, P.t3z, P.m3x, P.m3y, P.m3z = p3x, p3y, p3z, t3x, t3y, t3z, m3x, m3y, m3z
    P.c0x, P.c0y, P.c0z, P.c3x, P.c3y, P.c3z = q0x, q0y, q0z, q3x, q3y, q3z
    P.c1x, P.c1y, P.c1z = q0x + w0x * k0, q0y + w0y * k0, q0z + w0z * k0
    P.c2x, P.c2y, P.c2z = q3x + w3x * k3, q3y + w3y * k3, q3z + w3z * k3
    local A, K = C.ARC_STEPS, C.STEPS
    local fx, fy, fz, fl, fa = out.fx, out.fy, out.fz, out.fl, out.fa
    local length, turn = 0, 0
    fx[0], fy[0], fz[0], fl[0], fa[0] = p0x, p0y, p0z, 0, 0
    for k = 1, A do
        length, turn = length + rho * a0 / A, turn + a0 / A
        fx[k], fy[k], fz[k] = fineAt(P, k, 1)
        fl[k], fa[k] = length, turn
    end
    local ax, ay, az = P.c1x - q0x, P.c1y - q0y, P.c1z - q0z
    local bx, by, bz = P.c2x - P.c1x, P.c2y - P.c1y, P.c2z - P.c1z
    local cx, cy, cz = q3x - P.c2x, q3y - P.c2y, q3z - P.c2z
    local lx, ly, lz, sx, sy, sz = q0x, q0y, q0z, w0x, w0y, w0z
    for k = 1, K do
        local t = k / K
        local u = 1 - t
        local x, y, z = fineAt(P, A + k, 1)
        local d0, d1, d2 = u * u, 2 * u * t, t * t
        local vx, vy, vz, vn = V.norm(d0 * ax + d1 * bx + d2 * cx, d0 * ay + d1 * by + d2 * cy,
                                      d0 * az + d1 * bz + d2 * cz)
        if vn < 1e-9 then vx, vy, vz = sx, sy, sz end
        length, turn = length + V.len(x - lx, y - ly, z - lz), turn + angle(sx, sy, sz, vx, vy, vz)
        fx[A + k], fy[A + k], fz[A + k], fl[A + k], fa[A + k] = x, y, z, length, turn
        lx, ly, lz, sx, sy, sz = x, y, z, vx, vy, vz
    end
    for k = A + K + 1, A + K + A do
        length, turn = length + rho * a3 / A, turn + a3 / A
        fx[k], fy[k], fz[k] = fineAt(P, k, 1)
        fl[k], fa[k] = length, turn
    end
    return length
end

local function turnAt(out, u)
    local fa, N = out.fa, C.STEPS + 2 * C.ARC_STEPS
    local k = math.floor(u)
    if k >= N then return fa[N] end
    return fa[k] + (fa[k + 1] - fa[k]) * (u - k)
end
local function lenAt(out, u)
    local fl, N = out.fl, C.STEPS + 2 * C.ARC_STEPS
    local k = math.floor(u)
    if k >= N then return fl[N] end
    return fl[k] + (fl[k + 1] - fl[k]) * (u - k)
end

local function turnAtLen(out, s, k)
    local fl, fa, N = out.fl, out.fa, C.STEPS + 2 * C.ARC_STEPS
    if s >= fl[N] then return fa[N] end
    if s <= 0 then return 0 end
    while k < N and fl[k] < s do k = k + 1 end
    local a, b = fl[k - 1], fl[k]
    return fa[k - 1] + (fa[k] - fa[k - 1]) * ((b > a) and (s - a) / (b - a) or 0)
end
local function turnAtLenDown(out, s, k)
    local fl, fa = out.fl, out.fa
    if s <= 0 then return 0 end
    while k > 1 and fl[k - 1] > s do k = k - 1 end
    local a, b = fl[k - 1], fl[k]
    return fa[k - 1] + (fa[k] - fa[k - 1]) * ((b > a) and (s - a) / (b - a) or 0)
end

local function reach(out, u0, x0, y0, z0, c)
    local N = C.STEPS + 2 * C.ARC_STEPS
    local fx, fy, fz = out.fx, out.fy, out.fz
    local k = math.floor(u0) + 1
    if k > N then return nil end
    local lo, dlo = u0 - (k - 1), 0
    local dhi = V.len(fx[k] - x0, fy[k] - y0, fz[k] - z0)
    while dhi < c do
        if k >= N then return nil end
        k, lo, dlo = k + 1, 0, dhi
        dhi = V.len(fx[k] - x0, fy[k] - y0, fz[k] - z0)
    end
    local P, hi = out.path, 1
    local f, x, y, z = hi, fx[k], fy[k], fz[k]
    for _ = 1, 3 do
        if dhi - dlo < 1e-12 then break end
        f = lo + (hi - lo) * (c - dlo) / (dhi - dlo)
        x, y, z = fineAt(P, k, f)
        local d = V.len(x - x0, y - y0, z - z0)
        if d < c then lo, dlo = f, d else hi, dhi = f, d end
    end
    return k - 1 + f, x, y, z
end

local function reachBack(out, u0, x0, y0, z0, c)
    local fx, fy, fz = out.fx, out.fy, out.fz
    local k = math.ceil(u0)
    if k < 1 then return nil end
    local hi, dhi = u0 - (k - 1), 0
    local dlo = V.len(fx[k - 1] - x0, fy[k - 1] - y0, fz[k - 1] - z0)
    while dlo < c do
        if k <= 1 then return nil end
        k, hi, dhi = k - 1, 1, dlo
        dlo = V.len(fx[k - 1] - x0, fy[k - 1] - y0, fz[k - 1] - z0)
    end
    local P, lo = out.path, 0
    local f, x, y, z = lo, fx[k - 1], fy[k - 1], fz[k - 1]
    for _ = 1, 3 do
        if dlo - dhi < 1e-12 then break end
        f = hi - (hi - lo) * (c - dhi) / (dlo - dhi)
        x, y, z = fineAt(P, k, f)
        local d = V.len(x - x0, y - y0, z - z0)
        if d < c then hi, dhi = f, d else lo, dlo = f, d end
    end
    return k - 1 + f, x, y, z
end

local function place(out, n, m)
    local CL, N = C.CLASS, C.STEPS + 2 * C.ARC_STEPS
    local cls, ang, lim, e0 = out.cls, out.ang, out.lim, out.e0
    local ju, jx, jy, jz = out.ju, out.jx, out.jy, out.jz
    local fp, fq, tp, tq = nil, nil, 0, 0
    ju[0], jx[0], jy[0], jz[0] = 0, out.fx[0], out.fy[0], out.fz[0]
    ju[n], jx[n], jy[n], jz[n] = N, out.fx[N], out.fy[N], out.fz[N]
    local u, x, y, z, au = 0, jx[0], jy[0], jz[0], 0
    for i = 1, m do
        local k = cls[i]
        local D = CL[k]
        local a = (i > 1) and math.min(mitre(ang[i - 1]), D / 4) or 0
        local b = (i < m) and math.min(mitre(ang[i]), D / 4) or 0
        e0[i] = a
        local v, vx, vy, vz = reach(out, u, x, y, z, D - a - b)
        if not v then return 'over', 1 end
        local av = turnAt(out, v)
        if not fp and k > 1 and av - au > lim[k] * C.RELAX then fp, tp = i, av - au end
        ju[i], jx[i], jy[i], jz[i] = v, vx, vy, vz
        u, x, y, z, au = v, vx, vy, vz, av
    end
    u, x, y, z, au = N, jx[n], jy[n], jz[n], out.fa[N]
    for j = n, m + 1, -1 do
        local k = cls[j]
        local D = CL[k]
        local a = (j > m + 1) and math.min(mitre(ang[j - 1]), D / 4) or 0
        local b = (j < n) and math.min(mitre(ang[j]), D / 4) or C.END_IN
        e0[j] = a
        local v, vx, vy, vz = reachBack(out, u, x, y, z, D - a - b)
        if not v then return 'over', 2 end
        local av = turnAt(out, v)
        if not fq and k > 1 and au - av > lim[k] * C.RELAX then fq, tq = j, au - av end
        if j > m + 1 then
            ju[j - 1], jx[j - 1], jy[j - 1], jz[j - 1] = v, vx, vy, vz
        else
            out.qu, out.qx, out.qy, out.qz = v, vx, vy, vz
        end
        u, x, y, z, au = v, vx, vy, vz, av
    end
    out.fp, out.fq = fp, fq
    if fp then return 'turn', fp, tp end
    if fq then return 'turn', fq, tq end
    local sA, sB = lenAt(out, ju[m]), lenAt(out, out.qu)
    return nil, sA - sB - C.MEET, sB - lenAt(out, ju[m - 1]), lenAt(out, ju[m + 1]) - sA
end

local function shape(out, n, m)
    local jx, jy, jz, dx, dy, dz, c, ang, e0 = out.jx, out.jy, out.jz, out.dx, out.dy, out.dz, out.c, out.ang, out.e0
    local lx, ly, lz = out.path.t0x, out.path.t0y, out.path.t0z
    for i = 1, n do
        local sx, sy, sz = jx[i - 1], jy[i - 1], jz[i - 1]
        if i == m + 1 then sx, sy, sz = out.qx, out.qy, out.qz end
        local ux, uy, uz, d = V.norm(jx[i] - sx, jy[i] - sy, jz[i] - sz)
        if d < 1e-7 then ux, uy, uz = lx, ly, lz end
        dx[i], dy[i], dz[i], c[i] = ux, uy, uz, d
        out.x[i], out.y[i], out.z[i] = sx - ux * e0[i], sy - uy * e0[i], sz - uz * e0[i]
        out.len[i] = C.CLASS[out.cls[i]]
        lx, ly, lz = ux, uy, uz
    end
    local most = 0
    ang[0], ang[n] = 0, 0
    for i = 1, n - 1 do
        local a = angle(dx[i], dy[i], dz[i], dx[i + 1], dy[i + 1], dz[i + 1])
        if math.abs(a - ang[i]) > most then most = math.abs(a - ang[i]) end
        ang[i] = a
    end
    return most
end

local function fit(out, way, u, x, y, z, lims, cmax, near, at, far, top)
    local CL = C.CLASS
    local s, a = lenAt(out, u), turnAt(out, u)
    for k = top, 1, -1 do
        local D = CL[k]
        local c = D - (near or math.min(mitre(at), D / 4)) - (far and math.min(mitre(far), D / 4) or 0)
        if c <= cmax then
            if way > 0 then
                if k == 1 or turnAtLen(out, s + c, math.floor(u) + 1) - a <= lims[k] then
                    local v, vx, vy, vz = reach(out, u, x, y, z, c)
                    if v and (k == 1 or turnAt(out, v) - a <= lims[k]) then return k, v, vx, vy, vz end
                end
            else
                if k == 1 or a - turnAtLenDown(out, s - c, math.max(1, math.ceil(u))) <= lims[k] then
                    local v, vx, vy, vz = reachBack(out, u, x, y, z, c)
                    if v and (k == 1 or a - turnAt(out, v) <= lims[k]) then return k, v, vx, vy, vz end
                end
            end
        end
    end
    return nil
end

local function plan(out, level, grow, most, n, keepP, keepQ)
    local CL, NC, N = C.CLASS, #C.CLASS, C.STEPS + 2 * C.ARC_STEPS
    limits(out, level)
    local lim, lis, cls, ang = out.lim, out.lis, out.cls, out.ang
    local ju, jx, jy, jz = out.ju, out.jx, out.jy, out.jz
    local tc, ta, rc, ra = out.tcls, out.tang, out.rcls, out.rang
    local uP, xP, yP, zP = 0, out.fx[0], out.fy[0], out.fz[0]
    local uQ, xQ, yQ, zQ = N, out.fx[N], out.fy[N], out.fz[N]
    local atP, atQ = 0, 0                 -- the turn at the joint each side has got to
    if keepP > 0 then uP, xP, yP, zP, atP = ju[keepP], jx[keepP], jy[keepP], jz[keepP], ang[keepP] end
    if keepQ > 0 then
        local j = n - keepQ
        uQ, xQ, yQ, zQ, atQ = ju[j], jx[j], jy[j], jz[j], ang[j]
    end
    if uP >= uQ - 1e-6 then return nil end
    local np, nq = 0, 0                   -- new pieces on the port's side (tc), on the plug's (rc: from the plug in)
    local kp, kq = nil, nil               -- the two that meet
    local wg, ws = 1, 1
    if grow > 0 then wg = 1 / 3 elseif grow < 0 then ws = 1 / 3 end
    local turn = C.FINE_TURN[level] * math.pi / 180
    while true do
        if keepP + np + nq + keepQ + 2 > most then return nil end
        local g = V.len(xQ - xP, yQ - yP, zQ - zP)
        local nearP = (keepP + np == 0) and 0 or nil
        local nearQ = (keepQ + nq == 0) and C.END_IN or nil
        local sP, sQ = lenAt(out, uP), lenAt(out, uQ)
        local topP, uA = fit(out, 1, uP, xP, yP, zP, lis, g - C.MEET, nearP, atP, nil, NC)
        local topQ, uB = nil, nil
        if topP then topQ, uB = fit(out, -1, uQ, xQ, yQ, zQ, lis, g - C.MEET, nearQ, atQ, nil, NC) end
        if topP and topQ and lenAt(out, uA) - lenAt(out, uB) >= C.MEET then
            local best = nil
            for a = topP, math.max(1, topP - 3), -1 do
                local cp = CL[a] - (nearP or math.min(mitre(atP), CL[a] / 4))
                local va = uA
                if a < topP then va = reach(out, uP, xP, yP, zP, cp) end
                local sA = va and lenAt(out, va)
                for b = topQ, math.max(1, topQ - 3), -1 do
                    local cq = CL[b] - (nearQ or math.min(mitre(atQ), CL[b] / 4))
                    local vb = uB
                    if b < topQ then vb = reachBack(out, uQ, xQ, yQ, zQ, cq) end
                    if va and vb then
                        local sB = lenAt(out, vb)
                        local over = sA - sB
                        local rg, rs = over - C.MEET, math.min(sA - sP, sQ - sB) - over
                        local least = math.min(0.0015, 0.25 * math.min(cp, cq))
                        if rg >= least and rs >= least then
                            local score = math.min(rg * wg, rs * ws)
                            if best == nil or score > best then best, kp, kq = score, a, b end
                        end
                    end
                end
            end
            if kp then break end
        end
        local reserve = math.min(0.004, g / 3)
        local farP = (np > 0 or keepP > 0) and atP or turn / 2
        local farQ = (nq > 0 or keepQ > 0) and atQ or turn / 2
        local a, va, vax, vay, vaz = fit(out, 1, uP, xP, yP, zP, lim, g - reserve, nearP, atP, farP, NC)
        local b, vb, vbx, vby, vbz = fit(out, -1, uQ, xQ, yQ, zQ, lim, g - reserve, nearQ, atQ, farQ, NC)
        if not a and not b then
            kp = 1
            while kp < NC and 2 * CL[kp] - C.END_IN < g + 2 * C.MEET do kp = kp + 1 end
            kq = kp
            break
        end
        if a and (not b or a <= b) then
            np = np + 1
            local t = turnAt(out, va) - turnAt(out, uP)
            tc[np], ta[np] = a, t
            uP, xP, yP, zP, atP = va, vax, vay, vaz, t
            if b and a == b and V.len(xQ - xP, yQ - yP, zQ - zP) > g / 2 and keepP + np + nq + keepQ + 3 <= most then
                b, vb, vbx, vby, vbz = fit(out, -1, uQ, xQ, yQ, zQ, lim,
                    V.len(xQ - xP, yQ - yP, zQ - zP) - reserve, nearQ, atQ, farQ, b)
            else
                b = nil
            end
        else
            a = nil
        end
        if b and not a or (a and b) then
            nq = nq + 1
            local t = turnAt(out, uQ) - turnAt(out, vb)
            rc[nq], ra[nq] = b, t
            uQ, xQ, yQ, zQ, atQ = vb, vbx, vby, vbz, t
        end
    end
    local newn = keepP + np + 2 + nq + keepQ
    local shift = newn - n
    if shift > 0 then
        for j = n, n - keepQ + 1, -1 do cls[j + shift] = cls[j] end
        for j = n - 1, n - keepQ, -1 do if j >= 1 then ang[j + shift] = ang[j] end end
    elseif shift < 0 then
        for j = n - keepQ + 1, n do cls[j + shift] = cls[j] end
        for j = n - keepQ, n - 1 do if j >= 1 and j + shift >= 1 then ang[j + shift] = ang[j] end end
    end
    local i = keepP
    for t = 1, np do
        i = i + 1
        cls[i], ang[i] = tc[t], ta[t]
    end
    cls[i + 1], cls[i + 2], ang[i + 1] = kp, kq, 0
    out.m = i + 1
    i = i + 2
    for t = nq, 1, -1 do
        cls[i + 1], ang[i] = rc[t], ra[t]
        i = i + 1
    end
    if keepQ > 0 and nq == 0 then ang[i] = atQ end
    ang[0], ang[newn] = 0, 0
    return newn
end

local function hold(out, n, any)
    local m = out.m
    for _ = 1, 2 do
        if place(out, n, m) then return false end
        shape(out, n, m)
    end
    local what, meet, restP, restQ = place(out, n, m)
    if what or meet < 0 then return false end
    shape(out, n, m)
    return any or (restP > 0 and restQ > 0)
end

local function off(px, py, pz, ax, ay, az, bx, by, bz)
    local ux, uy, uz, d = V.norm(bx - ax, by - ay, bz - az)
    if d < 1e-9 then return V.len(px - ax, py - ay, pz - az) end
    local t = V.dot(px - ax, py - ay, pz - az, ux, uy, uz)
    return V.len(px - ax - ux * t, py - ay - uy * t, pz - az - uz * t)
end

local function judge(out, n, m)
    local what, a, b, c = place(out, n, m)
    if what then return what, a, b end
    local meet, restP, restQ = a, b, c
    if meet < 0 then return 'more' end
    local CL, cls = C.CLASS, out.cls
    local goP = m > 1 and restP <= -(C.MEET + math.min(C.HYST, 0.5 * CL[cls[m - 1]]))
    local goQ = m + 2 <= n and restQ <= -(C.MEET + math.min(C.HYST, 0.5 * CL[cls[m + 2]]))
    if goP and goQ then return 'less', (cls[m] >= cls[m + 1]) and 1 or 2 end
    if goP then return 'less', 1 end
    if goQ then return 'less', 2 end
    local ju, jx, jy, jz = out.ju, out.jx, out.jy, out.jz
    local ax, ay, az, bx, by, bz = jx[m], jy[m], jz[m], out.qx, out.qy, out.qz
    local sx, sy, sz, ex, ey, ez = jx[m - 1], jy[m - 1], jz[m - 1], jx[m + 1], jy[m + 1], jz[m + 1]
    local worst, ref = 0, m
    local d
    if restQ >= 0 then
        worst, ref = off(ax, ay, az, bx, by, bz, ex, ey, ez), m + 1
    else
        worst, ref = off(ax, ay, az, ex, ey, ez, jx[m + 2], jy[m + 2], jz[m + 2]), m + 2
        d = off(ex, ey, ez, sx, sy, sz, ax, ay, az)
        if d > worst then worst, ref = d, m end
    end
    if restP >= 0 then
        d = off(bx, by, bz, sx, sy, sz, ax, ay, az)
        if d > worst then worst, ref = d, m end
    else
        d = off(bx, by, bz, jx[m - 2], jy[m - 2], jz[m - 2], sx, sy, sz)
        if d > worst then worst, ref = d, m - 1 end
        d = off(sx, sy, sz, bx, by, bz, ex, ey, ez)
        if d > worst then worst, ref = d, m + 1 end
    end
    out.poke = worst
    if worst > C.POKE * C.RELAX and cls[ref] > 2 then
        return 'poke', ref, turnAt(out, ju[ref]) - turnAt(out, (ref == m + 1) and out.qu or ju[ref - 1])
    end
    return nil
end

local function more(out, n, m, slot)
    local CL, cls, ang, ju, jx, jy, jz = C.CLASS, out.cls, out.ang, out.ju, out.jx, out.jy, out.jz
    local turn = ang[m]
    local sA, sB = lenAt(out, ju[m]), lenAt(out, out.qu)
    local pick, best, side, gone, tier = nil, 0, 0, 0, 0
    local D = CL[cls[m]]
    local far = math.min(n, m + C.REACH)
    local u, x, y, z = reach(out, ju[m - 1], jx[m - 1], jy[m - 1], jz[m - 1],
                             D - out.e0[m] - math.min(mitre(turn), D / 4))
    if u and u < ju[m + 1] then
        local top = fit(out, 1, u, x, y, z, out.lis, V.len(jx[far] - x, jy[far] - y, jz[far] - z) - C.MEET,
                        nil, turn, nil, #CL)
        for k = top or 0, math.max(1, (top or 0) - 4), -1 do
            local c = CL[k] - math.min(mitre(turn), CL[k] / 4)
            local v = reach(out, u, x, y, z, c)
            if v then
                local sv, i, s0 = lenAt(out, v), m + 1, sB
                while i < far and sv > lenAt(out, ju[i]) - C.MEET do i, s0 = i + 1, lenAt(out, ju[i]) end
                local room, less = sv - s0 - C.MEET, i - m - 1
                local t, score = 0, c
                if room >= math.min(0.0015, 0.25 * c) then
                    t, score = 3, (c + room) / (1 + C.DEAR * less)
                elseif room >= 0 then
                    t, score = 2, room
                elseif less == 0 then
                    t = 1
                end
                if (less > 0 or slot) and (t > tier or (t == tier and t > 0 and score > best)) then
                    pick, best, side, gone, tier = k, score, 1, less, t
                end
            end
        end
    end
    D = CL[cls[m + 1]]
    far = math.max(1, m + 1 - C.REACH)
    u, x, y, z = reachBack(out, ju[m + 1], jx[m + 1], jy[m + 1], jz[m + 1],
                           D - math.min(mitre(turn), D / 4)
                             - ((m + 1 < n) and math.min(mitre(ang[m + 1]), D / 4) or C.END_IN))
    if u and u > ju[m - 1] then
        local top = fit(out, -1, u, x, y, z, out.lis,
                        V.len(jx[far - 1] - x, jy[far - 1] - y, jz[far - 1] - z) - C.MEET, nil, turn, nil, #CL)
        for k = top or 0, math.max(1, (top or 0) - 4), -1 do
            local c = CL[k] - math.min(mitre(turn), CL[k] / 4)
            local v = reachBack(out, u, x, y, z, c)
            if v then
                local sv, i, s0 = lenAt(out, v), m, sA
                while i > far and sv < lenAt(out, ju[i - 1]) + C.MEET do i, s0 = i - 1, lenAt(out, ju[i - 1]) end
                local room, less = s0 - sv - C.MEET, m - i
                local t, score = 0, c
                if room >= math.min(0.0015, 0.25 * c) then
                    t, score = 3, (c + room) / (1 + C.DEAR * less)
                elseif room >= 0 then
                    t, score = 2, room
                elseif less == 0 then
                    t = 1
                end
                if (less > 0 or slot) and (t > tier or (t == tier and t > 0 and score > best)) then
                    pick, best, side, gone, tier = k, score, 2, less, t
                end
            end
        end
    end
    if not pick then return nil end
    local shift = 1 - gone
    if shift > 0 then
        for j = n, m + 1, -1 do cls[j + 1], ang[j + 1] = cls[j], ang[j] end
    elseif shift < 0 then
        for j = m + 1 + ((side == 1) and gone or 0), n do cls[j + shift], ang[j + shift] = cls[j], ang[j] end
    end
    if side == 1 then
        cls[m + 1], ang[m], ang[m + 1], out.m = pick, turn, 0, m + 1
    else
        local t = m - gone
        cls[t + 1], ang[t], ang[t + 1], out.m = pick, 0, turn, t
    end
    return n + shift
end

local function less(out, n, m, which)
    local cls, ang = out.cls, out.ang
    local gone = m
    if which == 1 then
        if m < 2 then return nil end
        out.m = m - 1
    else
        if n - m < 2 then return nil end
        gone = m + 1
    end
    for j = gone, n - 1 do cls[j] = cls[j + 1] end
    for j = gone, n - 1 do ang[j] = ang[j + 1] end
    ang[out.m], ang[n - 1] = 0, 0
    return n - 1
end

local function split(out, n, m, i, t)
    local cls, ang = out.cls, out.ang
    local k = cls[i]
    if k == 2 then
        cls[i] = 1
        return n
    end
    for j = n, i + 1, -1 do cls[j + 1] = cls[j] end
    for j = n, i, -1 do ang[j + 1] = ang[j] end
    cls[i], cls[i + 1], ang[i] = k - 2, k - 2, t / 2
    if i <= m then out.m = m + 1 end
    return n + 1
end

local function merge(out, n, m)
    local cls, ang, ju, lim = out.cls, out.ang, out.ju, out.lim
    local pick, best = nil, C.MERGE
    for i = 1, n - 1 do
        local k = cls[i]
        if k == cls[i + 1] and k + 2 <= #C.CLASS and (i + 1 < m or i > m + 1) then
            local r = (turnAt(out, ju[i + 1]) - turnAt(out, ju[i - 1])) / lim[k + 2]
            if r <= best then pick, best = i, r end
        end
    end
    if not pick then return nil end
    cls[pick] = cls[pick] + 2
    for j = pick + 1, n - 1 do cls[j] = cls[j + 1] end
    for j = pick, n - 1 do ang[j] = ang[j + 1] end
    if pick < m then out.m = m - 1 end
    ang[n - 1] = 0
    return n - 1
end

local function fix(out, n, m, what, a, b)
    if what == 'over' or what == 'less' then
        return less(out, n, m, a), 'less'
    elseif what == 'more' then
        local k = more(out, n, m, n < C.SLOTS)
        if k then return k, 'more' end
        if n < C.SLOTS then return nil end
        return merge(out, n, m), 'merge'
    end
    if out.cls[a] > 2 and n >= C.SLOTS then return merge(out, n, m), 'merge' end
    return split(out, n, m, a, b), 'split'
end

local function mend(out, n, grow)
    local m = out.m
    local keepP, keepQ = m - 1, n - m - 1
    local what = place(out, n, m)
    if what == 'over' then return nil end
    if what == 'turn' then
        if out.fp then keepP = math.min(keepP, out.fp - 1) end
        if out.fq then keepQ = math.min(keepQ, n - out.fq) end
    end
    local k = plan(out, out.level, grow, C.SLOTS, n, keepP, keepQ)
    if k and hold(out, k, false) then
        out.keepP, out.keepQ = keepP, keepQ
        return k
    end
    return nil
end

local function lay(out, grow, finer)
    local held, last, N = out.level, #C.FINE_TURN, C.STEPS + 2 * C.ARC_STEPS
    local most = C.SLOTS - C.SPARE
    if finer then
        local n = plan(out, held - 1, grow, most - C.FINER, 0, 0, 0)
        if n and hold(out, n, false) then
            out.level, out.wait = held - 1, C.AGAIN
            return n
        end
        limits(out, held)
        return nil
    end
    local left = most - 2 - out.fl[N] / C.CLASS[#C.CLASS]
    local need = (left > 1) and C.GUESS * out.fa[N] / left or math.pi
    local first = held or 1
    while first < last and C.FINE_TURN[first] * math.pi / 180 < need do first = first + 1 end
    for level = first, last do
        local n = plan(out, level, grow, (level == last) and C.SLOTS or most, 0, 0, 0)
        if n and hold(out, n, level == last) then
            while not held and level > 1 and n * C.FINE_TURN[level] / C.FINE_TURN[level - 1] <= most do
                local k = plan(out, level - 1, grow, most, 0, 0, 0)
                if not (k and hold(out, k, false)) then
                    n = plan(out, level, grow, C.SLOTS, 0, 0, 0)
                    hold(out, n, true)
                    break
                end
                n, level = k, level - 1
            end
            out.level, out.wait = level, C.AGAIN
            return n
        end
    end
    return nil
end

function C.fine(out, p0x, p0y, p0z, t0x, t0y, t0z, p3x, p3y, p3z, t3x, t3y, t3z, gx, gy, gz, tight)
    if not out.path then C.fineBuffers(out) end
    local length = fineCurve(out, p0x, p0y, p0z, t0x, t0y, t0z, p3x, p3y, p3z, t3x, t3y, t3z, gx, gy, gz, tight)
    local n, grow = out.n or 0, 0
    if n > 1 and out.level then
        grow = length - out.length
        if math.abs(grow) < 0.0002 then grow = 0 end
    else
        n, out.level = 0, nil
    end
    out.length, out.fresh, out.why, out.keepP, out.keepQ = length, false, 'new', 0, 0
    if n > 0 and out.level > 1 then
        out.wait = out.wait - 1
        if out.wait <= 0 then
            out.wait = C.AGAIN
            if n * C.FINE_TURN[out.level] / C.FINE_TURN[out.level - 1] <= C.SLOTS - C.SPARE - C.FINER then
                local was, wang, cls, ang, m = out.was, out.wang, out.cls, out.ang, out.m
                for i = 1, n do was[i], wang[i] = cls[i], ang[i] end
                local k = lay(out, grow, true)
                if k then
                    out.n, out.fresh, out.why = k, true, 'finer'
                    return k
                end
                for i = 1, n do cls[i], ang[i] = was[i], wang[i] end
                ang[0], ang[n], out.m = 0, 0, m
            end
        end
    end
    if n > 0 then
        local fixes, settled = 0, true
        while true do
            local m = out.m
            local what, a, b = judge(out, n, m)
            if not what then
                shape(out, n, m)
                if settled then
                    out.n = n
                    return n
                end
                settled = true
            else
                if fixes >= C.FIXES then break end
                local k, why = fix(out, n, m, what, a, b)
                if not k then break end
                if fixes == 0 then out.why = why end
                n, fixes, settled, out.fresh = k, fixes + 1, false, true
            end
        end
        out.fresh = true
        local k = mend(out, n, grow)
        if k then
            out.n, out.why = k, 'mend'
            return k
        end
        out.why = 'all'
    end
    n = lay(out, grow, false) or 0
    out.n, out.fresh = n, true
    return n
end

return C
