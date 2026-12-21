local K = require('shard/config')

local F = {}
F.G = nil        -- shard.lua gives it its game (the tests their own)

local SIM = {
    gravity = 9.81, spinAir = 0.50, restE = 0.35, spinDamp = 0.10, touchRest = 0.25, restV = 0.40, settle = 0.18,
    maxV = 12.0, maxW = 30.0, floorLift = 0.02, step = 0.02, flightMax = 10.0,
}
local THROW = { window = 0.20, spin = 0.06, hist = 24, ema = 0.45, gain = 1.30, gainLo = 0.30, gainHi = 1.00, snap = 0.15 }
F.SIM, F.THROW = SIM, THROW

local SOFT = { 'foliage', 'grass', 'leaf', 'leaves', 'bush', 'plant', 'vegetation', 'tree', 'fabric' }

local function len3(x, y, z) return math.sqrt(x * x + y * y + z * z) end

local function qrot(i, j, k, r, x, y, z)
    local tx = 2.0 * (j * z - k * y)
    local ty = 2.0 * (k * x - i * z)
    local tz = 2.0 * (i * y - j * x)
    return x + r * tx + (j * tz - k * ty), y + r * ty + (k * tx - i * tz), z + r * tz + (i * ty - j * tx)
end

local function qmul(ax, ay, az, aw, bx, by, bz, bw)
    return aw * bx + ax * bw + ay * bz - az * by,
           aw * by - ax * bz + ay * bw + az * bx,
           aw * bz + ax * by - ay * bx + az * bw,
           aw * bw - ax * bx - ay * by - az * bz
end

local function qnorm(q)
    local l = math.sqrt(q[1] * q[1] + q[2] * q[2] + q[3] * q[3] + q[4] * q[4])
    if l < 1e-9 then return { 0.0, 0.0, 0.0, 1.0 } end
    return { q[1] / l, q[2] / l, q[3] / l, q[4] / l }
end

local function qslerp(a, b, t)
    local d = a[1] * b[1] + a[2] * b[2] + a[3] * b[3] + a[4] * b[4]
    local s = 1.0
    if d < 0.0 then d, s = -d, -1.0 end
    if d > 0.9995 then
        return qnorm({ a[1] + (s * b[1] - a[1]) * t, a[2] + (s * b[2] - a[2]) * t, a[3] + (s * b[3] - a[3]) * t,
                       a[4] + (s * b[4] - a[4]) * t })
    end
    local th = math.acos(d)
    local sn = math.sin(th)
    local wa, wb = math.sin((1.0 - t) * th) / sn, s * math.sin(t * th) / sn
    return qnorm({ a[1] * wa + b[1] * wb, a[2] * wa + b[2] * wb, a[3] * wa + b[3] * wb, a[4] * wa + b[4] * wb })
end

local function arc(ax, ay, az, bx, by, bz)
    local d = ax * bx + ay * by + az * bz
    if d < -0.9999 then
        local px, py, pz = 1.0, 0.0, 0.0
        if math.abs(ax) > 0.9 then px, py, pz = 0.0, 1.0, 0.0 end
        local cx, cy, cz = ay * pz - az * py, az * px - ax * pz, ax * py - ay * px
        local l = len3(cx, cy, cz)
        return cx / l, cy / l, cz / l, 0.0
    end
    local cx, cy, cz = ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx
    local q = qnorm({ cx, cy, cz, 1.0 + d })
    return q[1], q[2], q[3], q[4]
end

local function isSoft(mat)
    if mat == nil or mat == '' then return false end
    local m = string.lower(mat)
    for i = 1, #SOFT do
        if string.find(m, SOFT[i], 1, true) then return true end
    end
    return false
end

local function rayFirstHard(x1, y1, z1, x2, y2, z2)
    local sx, sy, sz = x2 - x1, y2 - y1, z2 - z1
    local l = len3(sx, sy, sz)
    if l < 1e-6 then return nil end
    local ux, uy, uz = sx / l, sy / l, sz / l
    local ax, ay, az = x1, y1, z1
    for _ = 1, 4 do
        local hp, hn, mat = F.G.ray(ax, ay, az, x2, y2, z2)
        if hp == nil then return nil end
        if not isSoft(mat) then return hp, hn, mat end
        ax, ay, az = hp[1] + ux * 0.05, hp[2] + uy * 0.05, hp[3] + uz * 0.05
        if ((x2 - ax) * ux + (y2 - ay) * uy + (z2 - az) * uz) <= 0.0 then return nil end
    end
    return nil
end

local function floorHeight(x, y, fz, px, py)
    if px == nil or py == nil then return fz end
    local function groundBelow(gx, gy)
        local hp = rayFirstHard(gx, gy, fz + 0.1, gx, gy, fz - 50.0)
        return hp and hp[3] or nil
    end
    local below = groundBelow(x, y)
    if below == nil then return fz - SIM.floorLift end
    -- Keep the measured height when a short sweep misses thin ground.
    -- A lower surface beyond a ledge must not create a floor at foot height.
    if below >= fz - 0.10 then return below end
    local feet = groundBelow(px, py)
    if feet and below >= math.min(fz, feet) - 0.05 then return below end
    return false
end


function F.tracker()
    return { h = {}, hn = 0, trail = {}, vx = 0.0, vy = 0.0, vz = 0.0, px = 0.0, py = 0.0, pz = 0.0, last = nil }
end

function F.track(A, now, p, q, P, Q)
    local prev = A.last
    if prev ~= nil then
        local dt = now - prev.t
        local turn = 0.0
        local d = math.abs(Q[1] * prev.Q[1] + Q[2] * prev.Q[2] + Q[3] * prev.Q[3] + Q[4] * prev.Q[4])
        if d < 1.0 then turn = 2.0 * math.acos(d) end
        if dt > 0.1 or turn > THROW.snap then
            A.h, A.hn, A.trail = {}, 0, {}
            A.vx, A.vy, A.vz, A.px, A.py, A.pz = 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
        elseif dt > 1e-4 then
            local iv = 1.0 / dt
            local pvx, pvy, pvz = (P[1] - prev.P[1]) * iv, (P[2] - prev.P[2]) * iv, (P[3] - prev.P[3]) * iv
            local a = THROW.ema
            A.px = A.px + (pvx - A.px) * a
            A.py = A.py + (pvy - A.py) * a
            A.pz = A.pz + (pvz - A.pz) * a
            A.vx = A.vx + ((p[1] - prev.p[1]) * iv - pvx - A.vx) * a
            A.vy = A.vy + ((p[2] - prev.p[2]) * iv - pvy - A.vy) * a
            A.vz = A.vz + ((p[3] - prev.p[3]) * iv - pvz - A.vz) * a
            A.hn = A.hn + 1
            local slot = (A.hn - 1) % THROW.hist + 1
            local e = A.h[slot]
            if e == nil then e = {}; A.h[slot] = e end
            e[1], e[2], e[3], e[4] = A.vx, A.vy, A.vz, now
        end
    end
    A.last = { t = now, p = { p[1], p[2], p[3] }, q = { q[1], q[2], q[3], q[4] }, P = { P[1], P[2], P[3] },
               Q = { Q[1], Q[2], Q[3], Q[4] } }
    local tr = A.trail
    tr[#tr + 1] = { t = now, q = A.last.q }
    while #tr > 2 and now - tr[2].t > THROW.spin do table.remove(tr, 1) end
end

local function releaseVelocity(A, now)
    local seq = {}
    local n = math.min(A.hn, THROW.hist)
    for k = 0, n - 1 do
        local q = A.h[(A.hn - 1 - k) % THROW.hist + 1]
        if q ~= nil and (now - q[4]) <= THROW.window then seq[#seq + 1] = q end
    end
    if #seq == 0 then return A.vx, A.vy, A.vz end
    local peak, best = 1, -1.0
    for i = 1, #seq do
        local l = len3(seq[i][1], seq[i][2], seq[i][3])
        if l > best then best, peak = l, i end
    end
    local p = seq[peak]
    if peak > 1 and peak < #seq then
        local a, b = seq[peak - 1], seq[peak + 1]
        return (a[1] + p[1] + b[1]) / 3.0, (a[2] + p[2] + b[2]) / 3.0, (a[3] + p[3] + b[3]) / 3.0
    end
    return p[1], p[2], p[3]
end

local function releaseSpin(A)
    local tr = A.trail
    if #tr < 2 then return 0.0, 0.0, 0.0 end
    local first, last = tr[1], tr[#tr]
    local span = last.t - first.t
    if span <= 1e-4 then return 0.0, 0.0, 0.0 end
    local a, b = last.q, first.q
    local di, dj, dk, dr = qmul(a[1], a[2], a[3], a[4], -b[1], -b[2], -b[3], b[4])
    local s = (dr < 0.0 and -2.0 or 2.0) / span
    local wx, wy, wz = di * s, dj * s, dk * s
    local wl = len3(wx, wy, wz)
    if wl > SIM.maxW then wx, wy, wz = wx / wl * SIM.maxW, wy / wl * SIM.maxW, wz / wl * SIM.maxW end
    return wx, wy, wz
end


local S = { live = {}, clock = 0.0, farAt = 0.0, pz = nil, throws = 0 }
F._S = S

local function remove(i)
    local B = table.remove(S.live, i)
    if B ~= nil then
        F.G.delete(B.id)
        if B.item then B.item.id = nil end
    end
end

local function place(B)
    local q, c, ctr = B.q, B.c, B.def.centre
    local ox, oy, oz = qrot(q[1], q[2], q[3], q[4], ctr[1], ctr[2], ctr[3])
    F.G.setWorld(B.e, c[1] - ox, c[2] - oy, c[3] - oz, q[1], q[2], q[3], q[4])
end

-- The simulation owns the entity until it expires or a hand successfully attaches it.
function F.reclaim(body)
    for i, live in ipairs(S.live) do
        if live == body then
            table.remove(S.live, i)
            return
        end
    end
end

function F.launch(e, id, def, A, pose, item)
    local now = S.clock
    local last = A and A.last
    local p, q
    local vx, vy, vz, wx, wy, wz = 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
    if last ~= nil then
        p, q = last.p, qnorm(last.q)
        local rx, ry, rz = releaseVelocity(A, now)
        local sp = len3(rx, ry, rz)
        local g = (sp - THROW.gainLo) / (THROW.gainHi - THROW.gainLo)
        if g < 0.0 then g = 0.0 elseif g > 1.0 then g = 1.0 end
        g = 1.0 + (THROW.gain - 1.0) * g
        rx, ry, rz = rx * g, ry * g, rz * g
        sp = sp * g
        if sp > SIM.maxV then rx, ry, rz = rx / sp * SIM.maxV, ry / sp * SIM.maxV, rz / sp * SIM.maxV end
        wx, wy, wz = releaseSpin(A)
        local ctr = def.centre
        local ox, oy, oz = qrot(q[1], q[2], q[3], q[4], ctr[1], ctr[2], ctr[3])
        vx = A.px + rx + (wy * oz - wz * oy)
        vy = A.py + ry + (wz * ox - wx * oz)
        vz = A.pz + rz + (wx * oy - wy * ox)
    elseif pose ~= nil then
        p, q = { pose[1], pose[2], pose[3] }, qnorm({ pose[4], pose[5], pose[6], pose[7] })
    else
        F.G.delete(id)
        if item then item.id = nil end
        return 0.0
    end
    local ctr = def.centre
    local ox, oy, oz = qrot(q[1], q[2], q[3], q[4], ctr[1], ctr[2], ctr[3])
    local B = { item = item, def = def, id = id, e = e, born = now, t = 0.0, c = { p[1] + ox, p[2] + oy, p[3] + oz },
                v = { vx, vy, vz }, w = { wx, wy, wz }, q = q, rest = nil, settled = false, touch = 0.0, hits = 0,
                floorZ = nil }
    S.live[#S.live + 1] = B
    S.throws = S.throws + 1
    while #S.live > K.KEEP do remove(1) end
    place(B)
    return len3(vx, vy, vz)
end

local function settleOn(B, hp, hn)
    local d, q, c = B.def, B.q, B.c
    local nx, ny, nz = hn[1], hn[2], hn[3]
    local tx, ty, tz = qrot(q[1], q[2], q[3], q[4], d.thin[1], d.thin[2], d.thin[3])
    if (tx * nx + ty * ny + tz * nz) < 0.0 then nx, ny, nz = -nx, -ny, -nz end
    local ai, aj, ak, ar = arc(tx, ty, tz, nx, ny, nz)
    nx, ny, nz = hn[1], hn[2], hn[3]
    local t1, t2, t3, t4 = qmul(ai, aj, ak, ar, q[1], q[2], q[3], q[4])
    B.q0 = { q[1], q[2], q[3], q[4] }
    B.q1 = qnorm({ t1, t2, t3, t4 })
    local hgt = (c[1] - hp[1]) * nx + (c[2] - hp[2]) * ny + (c[3] - hp[3]) * nz
    B.c0 = { c[1], c[2], c[3] }
    B.c1 = { c[1] + nx * (d.flat - hgt), c[2] + ny * (d.flat - hgt), c[3] + nz * (d.flat - hgt) }
    B.rest = 0.0
    B.v[1], B.v[2], B.v[3] = 0.0, 0.0, 0.0
    B.w[1], B.w[2], B.w[3] = 0.0, 0.0, 0.0
end
F._settleOn = settleOn

local function step(B, h, fz, px, py)
    B.t = B.t + h
    if B.rest ~= nil then
        B.rest = B.rest + h
        local t = B.rest / SIM.settle
        if t > 1.0 then t = 1.0 end
        B.q = qslerp(B.q0, B.q1, t)
        for k = 1, 3 do B.c[k] = B.c0[k] + (B.c1[k] - B.c0[k]) * t end
        if t >= 1.0 then B.settled = true end
        return
    end
    local d, c, v, w, q = B.def, B.c, B.v, B.w, B.q
    v[3] = v[3] - SIM.gravity * h
    local sp = len3(v[1], v[2], v[3])
    if sp > 1e-6 and d.drag > 0.0 then
        local f = 1.0 / (1.0 + d.drag * sp * h)
        v[1], v[2], v[3] = v[1] * f, v[2] * f, v[3] * f
    end
    local sg = 1.0 - SIM.spinAir * h
    if sg < 0.0 then sg = 0.0 end
    w[1], w[2], w[3] = w[1] * sg, w[2] * sg, w[3] * sg
    if (w[1] * w[1] + w[2] * w[2] + w[3] * w[3]) > 1e-8 then
        local a1, a2, a3, a4 = qmul(w[1] * 0.5 * h, w[2] * 0.5 * h, w[3] * 0.5 * h, 0.0, q[1], q[2], q[3], q[4])
        q = qnorm({ q[1] + a1, q[2] + a2, q[3] + a3, q[4] + a4 })
        B.q = q
    end
    local n1, n2, n3 = c[1] + v[1] * h, c[2] + v[2] * h, c[3] + v[3] * h
    local sx, sy, sz = n1 - c[1], n2 - c[2], n3 - c[3]
    local sl = len3(sx, sy, sz)
    local ax, ay, az = qrot(q[1], q[2], q[3], q[4], d.long[1], d.long[2], d.long[3])
    local rr, armL = d.probe, d.arm
    local touching, best = {}, nil
    for pi = -1, 1 do
        local ox, oy, oz = ax * armL * pi, ay * armL * pi, az * armL * pi
        local p1, p2, p3 = c[1] + ox, c[2] + oy, c[3] + oz
        local q1, q2, q3 = n1 + ox, n2 + oy, n3 + oz
        local hp, hn
        if sl > 1e-4 then
            local kk = (sl + rr) / sl
            hp, hn = rayFirstHard(p1, p2, p3, p1 + sx * kk, p2 + sy * kk, p3 + sz * kk)
            if hp ~= nil and (v[1] * hn[1] + v[2] * hn[2] + v[3] * hn[3]) > -1e-4 then hp = nil end
        end
        if hp == nil and fz ~= nil and v[3] < 0.0 and (q3 - rr) <= fz and (p3 - rr) >= fz - 0.10 - armL then
            if B.floorZ == nil or len3(q1 - B.floorX, q2 - B.floorY, 0.0) > 0.5 then
                B.floorZ, B.floorX, B.floorY = floorHeight(q1, q2, fz, px, py), q1, q2
            end
            if B.floorZ and q3 - rr <= B.floorZ then
                hp, hn = { q1, q2, B.floorZ }, { 0.0, 0.0, 1.0 }
            end
        end
        if hp ~= nil then
            local pen = rr + 0.001 - ((q1 - hp[1]) * hn[1] + (q2 - hp[2]) * hn[2] + (q3 - hp[3]) * hn[3])
            if pen > 0.0 then
                touching[#touching + 1] = { pen = pen, hp = hp, hn = hn, rx = ox, ry = oy, rz = oz }
                best = touching[#touching]
            end
        end
    end
    c[1], c[2], c[3] = n1, n2, n3
    local II = d.inertia
    for ci = 1, #touching do
        local ct = touching[ci]
        local hn, rx, ry, rz = ct.hn, ct.rx, ct.ry, ct.rz
        local corr = ct.pen - 0.001
        if corr > 0.0 then
            c[1], c[2], c[3] = c[1] + hn[1] * corr * 0.8, c[2] + hn[2] * corr * 0.8, c[3] + hn[3] * corr * 0.8
        end
        local cvx = v[1] + (w[2] * rz - w[3] * ry)
        local cvy = v[2] + (w[3] * rx - w[1] * rz)
        local cvz = v[3] + (w[1] * ry - w[2] * rx)
        local vn = cvx * hn[1] + cvy * hn[2] + cvz * hn[3]
        if vn < 0.0 then
            local e2 = (-vn > SIM.restE) and d.bounce or 0.0
            local cx, cy, cz = ry * hn[3] - rz * hn[2], rz * hn[1] - rx * hn[3], rx * hn[2] - ry * hn[1]
            local kn = 1.0 + (cx * cx + cy * cy + cz * cz) / II
            local jn = -(1.0 + e2) * vn / kn
            v[1], v[2], v[3] = v[1] + hn[1] * jn, v[2] + hn[2] * jn, v[3] + hn[3] * jn
            w[1], w[2], w[3] = w[1] + cx * jn / II, w[2] + cy * jn / II, w[3] + cz * jn / II
            local tx, ty, tz = cvx - vn * hn[1], cvy - vn * hn[2], cvz - vn * hn[3]
            local tl = len3(tx, ty, tz)
            if tl > 1e-6 then
                local ux, uy, uz = tx / tl, ty / tl, tz / tl
                local dx, dy, dz = ry * uz - rz * uy, rz * ux - rx * uz, rx * uy - ry * ux
                local kt = 1.0 + (dx * dx + dy * dy + dz * dz) / II
                local jt = tl / kt
                if jt > d.friction * jn then jt = d.friction * jn end
                v[1], v[2], v[3] = v[1] - ux * jt, v[2] - uy * jt, v[3] - uz * jt
                w[1], w[2], w[3] = w[1] - dx * jt / II, w[2] - dy * jt / II, w[3] - dz * jt / II
            end
            local dl = 1.0 - SIM.spinDamp
            w[1], w[2], w[3] = w[1] * dl, w[2] * dl, w[3] * dl
            local wl = len3(w[1], w[2], w[3])
            if wl > SIM.maxW then w[1], w[2], w[3] = w[1] / wl * SIM.maxW, w[2] / wl * SIM.maxW, w[3] / wl * SIM.maxW end
        end
        B.hits = B.hits + 1
    end
    if best ~= nil then
        B.touch = B.touch + h
        if (len3(v[1], v[2], v[3]) < SIM.restV and len3(w[1], w[2], w[3]) < 3.0) or B.touch > SIM.touchRest then
            settleOn(B, best.hp, best.hn)
        end
    end
end
F._step = step

function F.tick(dt, paused, px, py, pz, airborne)
    if not paused then S.clock = S.clock + dt end
    if #S.live == 0 then S.pz = pz; return end
    local fz = pz and (pz + SIM.floorLift) or nil
    if pz ~= nil then
        local vz = (S.pz ~= nil and dt > 0.0) and (pz - S.pz) / dt or 0.0
        if math.abs(vz) > 1.0 or airborne then fz = nil end
    end
    S.pz = pz
    local farCheck = S.clock >= S.farAt
    if farCheck then S.farAt = S.clock + 0.5 end
    for i = #S.live, 1, -1 do
        local B = S.live[i]
        local age = S.clock - B.born
        local drop = age > K.LIFE or (not B.settled and B.t > SIM.flightMax)
            or (pz ~= nil and B.c[3] < pz - 60.0)
            or (farCheck and px ~= nil and len3(B.c[1] - px, B.c[2] - py, B.c[3] - pz) > K.FAR)
        if drop then
            remove(i)
        elseif not paused and not B.settled then
            local n = math.ceil(dt / SIM.step)
            if n < 1 then n = 1 elseif n > 3 then n = 3 end
            local h = dt / n
            if h > SIM.step then h = SIM.step end
            for _ = 1, n do
                if B.settled then break end
                step(B, h, fz, px, py)
            end
            place(B)
        end
    end
end

function F.clear()
    for i = #S.live, 1, -1 do remove(i) end
    S.pz = nil
end

function F.count() return #S.live end
function F.bodies() return S.live end

return F
