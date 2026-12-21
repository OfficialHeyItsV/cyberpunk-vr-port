local K = require('link/config')
local V = require('link/vec')
local C = require('link/cable')
local G = require('link/game')

local M = {}
M.G = G          -- the tests put their own game here

local okMeasured, measured = pcall(require, 'link/port_measured')
if okMeasured and type(measured) == 'table' then
    K.PORT.at, K.PORT.out = nil, nil      -- r51: a measured file is BACK, DEPTH and SIDE of the forearm's line
    for k, v in pairs(measured) do K.PORT[k] = v end
end

local THUMB = (function()
    local N, A = K.PALM_OUT_R, K.PALM_AT_R
    local d = V.dot(A[1], A[2], A[3], N[1], N[2], N[3])
    local fx, fy, fz = V.norm(A[1] - d * N[1], A[2] - d * N[2], A[3] - d * N[3])
    return { V.norm(V.cross(fx, fy, fz, N[1], N[2], N[3])) }
end)()
M.THUMB = THUMB

local FINGERS = (function()
    local N, A = K.PALM_OUT_R, K.PALM_AT_R
    local d = V.dot(A[1], A[2], A[3], N[1], N[2], N[3])
    return { V.norm(A[1] - d * N[1], A[2] - d * N[2], A[3] - d * N[3]) }
end)()
M.FINGERS = FINGERS

local S

local function fresh()
    return {
        state = 'idle', since = 0, now = 0, key = nil, beats = nil, arm = nil,
        dev = nil, devName = nil, port = nil, scanAt = -1e9,
        link = { id = nil, e = nil, root = nil, glow = nil, seg = {}, on = {}, attached = false, look = nil, ready = false },
        plug = { id = nil, e = nil, root = nil, comp = nil, compW = nil, owner = nil, shown = nil, ready = false, seat = nil, world = nil },
        trig = 0, armed = false, near = false, letGo = nil,
        grasp = { side = nil, blend = 0, target = 0 },
        conn = nil, ret = nil, seatAnim = nil,
        tickAt = 0, humAt = 0, reelAt = 0,
        usedAt = 0, seenAt = nil, coolFor = nil, into = nil, paid = nil, held = false,     -- r51
        hide = false, flip = false, turn = nil, markAt = -1e9, tries = nil, came = false, waitFrom = nil, able = nil,
        quietSince = 0, pending = {}, said = {},
        buf = C.buffers(),
        F = {},
    }
end
S = fresh()

local function say(key, fmt, ...)
    if key and S.said[key] then return end
    if key then S.said[key] = true end
    M.G.log(fmt, ...)
end

local function dbg(fmt, ...)
    if M.G.debug(S.now) then M.G.log(fmt, ...) end
end

local logged = 0
local function note(fmt, ...)
    if logged >= K.LOG_MAX then
        if M.G.debug(S.now) then M.G.log(fmt, ...) end
        return
    end
    logged = logged + 1
    M.G.log(fmt, ...)
    if logged == K.LOG_MAX then M.G.log('%d lines written: from here on only with the debug switch', logged) end
end

local armFails = 0

local function enter(state, why)
    note('%s -> %s (%s)', S.state, state, why or '')
    S.state, S.since = state, S.now
    S.waitFrom = nil      -- r52: since when a terminal in reach has waited for the link to show (step, idle)
    if S.arm and state ~= 'idle' and state ~= 'cool' then S.arm.shown = true end
    if state == 'ready' then armFails = 0 end
end


local function portLocal()
    local P = K.PORT
    local ax, ay, az = 1, 0, 0
    if not P.at then
        local hx, hy, hz, hi, hj, hk, hr = M.G.bone(K.BONE_LEFT_HAND)
        if hx then
            local fx, fy, fz = M.G.bone(K.BONE_LEFT_FOREARM)
            if fx then
                local dx, dy, dz, n = V.norm(hx - fx, hy - fy, hz - fz)
                if n > 0.05 then ax, ay, az = V.qrot(-hi, -hj, -hk, hr, dx, dy, dz) end
            end
        end
    end
    local O = P.at and P.out or K.PALM_OUT
    local px, py, pz = O[1], O[2], O[3]
    local d = V.dot(px, py, pz, ax, ay, az)
    local vx, vy, vz, n = V.norm(px - d * ax, py - d * ay, pz - d * az)
    if n < 1e-3 then vx, vy, vz = 0, 0, -1 end
    local qi, qj, qk, qr = V.frameYZ(ax, ay, az, vx, vy, vz)
    if P.at then
        local lift = P.lift or 0
        return P.at[1] + lift * vx, P.at[2] + lift * vy, P.at[3] + lift * vz, qi, qj, qk, qr
    end
    local sx, sy, sz = V.cross(vx, vy, vz, ax, ay, az)
    local out = P.depth + (P.lift or 0)
    local x = -P.back * ax + out * vx + (P.side or 0) * sx
    local y = -P.back * ay + out * vy + (P.side or 0) * sy
    local z = -P.back * az + out * vz + (P.side or 0) * sz
    return x, y, z, qi, qj, qk, qr
end
M.portLocal = portLocal

local function poses(pl)
    local F = S.F
    F.slots = M.G.slots(pl)
    F.L = { M.G.slotPose(F.slots, K.LEFT_SLOT) }
    F.R = { M.G.slotPose(F.slots, K.RIGHT_SLOT) }
    if F.L[1] == nil then F.L = nil end
    if F.R[1] == nil then F.R = nil end
    F.P, F.PL = nil, nil
    if F.L then
        local lx, ly, lz, li, lj, lk, lr = portLocal()
        F.PL = { lx, ly, lz, li, lj, lk, lr }
        local L = F.L
        local wx, wy, wz = V.apply(L[1], L[2], L[3], L[4], L[5], L[6], L[7], lx, ly, lz)
        local qi, qj, qk, qr = V.qmul(L[4], L[5], L[6], L[7], li, lj, lk, lr)
        F.P = { wx, wy, wz, qi, qj, qk, qr }
    end
    F.palm = { M.G.palmRight() }
    F.trackedPalm = F.palm[1] and F.palm or nil
    if F.palm[1] == nil then
        F.palm = F.R and { F.R[1], F.R[2], F.R[3] } or nil
    end
    F.fingers, F.pinch, F.palmOut = nil, nil, nil
    local _, _, _, hi, hj, hk, hr = M.G.bone(K.BONE_RIGHT_HAND)
    local ppx, _, _, pli, plj, plk, plr = M.G.playerPose(pl)
    if hi and ppx then
        local wi, wj, wk, wr = V.qmul(pli, plj, plk, plr, hi, hj, hk, hr)
        F.fingers = { V.qrot(wi, wj, wk, wr, FINGERS[1], FINGERS[2], FINGERS[3]) }
        F.palmOut = { V.qrot(wi, wj, wk, wr, K.PALM_OUT_R[1], K.PALM_OUT_R[2], K.PALM_OUT_R[3]) }
        if F.palm then
            local o = K.PINCH_OFF_R
            local ox, oy, oz = V.qrot(wi, wj, wk, wr, o[1], o[2], o[3])
            F.pinch = { F.palm[1] + ox, F.palm[2] + oy, F.palm[3] + oz }
        end
    end
end

local function dist(a, b) return V.len(a[1] - b[1], a[2] - b[2], a[3] - b[3]) end

local function handTo(p)
    local F = S.F
    local d = F.palm and dist(F.palm, p) or nil
    if F.pinch then
        local e = dist(F.pinch, p)
        if d == nil or e < d then d = e end
    end
    return d
end
M._handTo = handTo

local function toLocal(F, x, y, z, qi, qj, qk, qr)
    local lx, ly, lz = V.into(F[1], F[2], F[3], F[4], F[5], F[6], F[7], x, y, z)
    local ci, cj, ck, cr = V.qmul(-F[4], -F[5], -F[6], F[7], qi, qj, qk, qr)
    return lx, ly, lz, ci, cj, ck, cr
end
local function toWorld(F, x, y, z, qi, qj, qk, qr)
    local wx, wy, wz = V.apply(F[1], F[2], F[3], F[4], F[5], F[6], F[7], x, y, z)
    local wi, wj, wk, wr = V.qmul(F[4], F[5], F[6], F[7], qi, qj, qk, qr)
    return wx, wy, wz, wi, wj, wk, wr
end
M.toLocal, M.toWorld = toLocal, toWorld

local function plugInHand()
    local R, s = S.F.R, S.plug.seat
    if not (R and s) then return nil end
    return toWorld(R, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
end

local function plugReeling()
    local r = S.plug.retLocal
    if not (r and S.F.L) then return nil end
    return toWorld(S.F.L, r[1], r[2], r[3], r[4], r[5], r[6], r[7])
end

local function plugWorld()
    local P = S.plug
    local owner = P.owner == 'world' and P.follow or P.owner
    if owner == 'right' then return plugInHand() end
    if owner == 'left' then return plugReeling() end
    if P.owner == 'world' and P.world then
        local w = P.world
        return w[1], w[2], w[3], w[4], w[5], w[6], w[7]
    end
    return nil
end

local function tipOf(px, py, pz, qi, qj, qk, qr)
    return V.apply(px, py, pz, qi, qj, qk, qr, 0, K.PLUG_TIP, 0)
end
local function backOf(px, py, pz, qi, qj, qk, qr)
    return V.apply(px, py, pz, qi, qj, qk, qr, 0, -K.PLUG_TIP, 0)
end


local function release(dev, quest)
    if dev == nil then return end
    S.pending[#S.pending + 1] = { dev = dev, since = S.now, quest = quest }
end

local function settle()
    local keep = {}
    for _, p in ipairs(S.pending) do
        local s = M.G.alive(p.dev) and M.G.status(p.dev) or -1
        if s == 0 or s == -1 or (not p.quest and S.now - p.since > K.PENDING_MAX) then
            if s ~= -1 then M.G.release(p.dev) end
        else
            keep[#keep + 1] = p
        end
    end
    S.pending = keep
end

local function prompt(pl, trig)
    local hide = trig ~= nil and not M.G.promptShown(pl)
    if hide ~= S.hide then
        note('the game\'s own "Jack In" prompt: %s', hide and 'left out at the terminals the hand can jack into (the option is off)'
             or 'shown (the option is on, or this hand\'s trigger cannot be read)')
    end
    S.flip, S.hide, S.turn = hide ~= S.hide or (hide and S.turn == true), hide, nil
end

local function tell(e)
    if S.hide then M.G.seen(e) end
    if S.flip then M.G.refresh(e) end
end

local function held()
    local cur = S.conn and S.dev and S.dev.entity or nil
    if cur then tell(cur) end
    for _, p in ipairs(S.pending) do
        if p.dev ~= cur then tell(p.dev) end
    end
end

local function mark(pl)
    for _, d in ipairs(M.G.devices(pl, K.SCAN_RANGE)) do
        if M.G.canJackIn(d.entity) and M.G.port(d.entity, true) ~= nil then tell(d.entity) end
    end
    held()
end

local function tried()
    local dev = S.dev
    if dev == nil then return end
    if S.conn and S.conn.done then
        M.G.promptBack(dev.entity, false)
        S.tries = nil
        return
    end
    if not (S.hide and S.came) then return end
    local T = S.tries
    if T == nil or T.id ~= dev.id then
        T = { id = dev.id, n = 0 }
        S.tries = T
    end
    T.n = T.n + 1
    if T.n >= K.PROMPT_TRIES then
        M.G.promptBack(dev.entity, true)
        if T.n == K.PROMPT_TRIES then
            note('the plug was brought to %s %d times and went back without a connection: the game\'s own "Jack In" prompt is back there',
                 tostring(S.devName), T.n)
        end
    end
end

local function terminal(d)
    local x, y, z, qi, qj, qk, qr, tag, guide = M.G.port(d.entity)
    if x == nil then return nil end
    return { id = d.id, entity = d.entity, port = { x, y, z, qi, qj, qk, qr, guide = guide }, tag = tag }
end

local function scan(pl)
    local from = S.F.P and { S.F.P[1], S.F.P[2], S.F.P[3] } or nil
    if from == nil then
        local px, py, pz = M.G.playerPose(pl)
        if px == nil then return nil end
        from = { px, py, pz + 1.1 }
    end
    local best, bestD, cur, curD = nil, 1e9, nil, nil
    for _, d in ipairs(M.G.devices(pl, K.SCAN_RANGE)) do
        if M.G.canJackIn(d.entity) then
            local item = terminal(d)
            if item then
                S.seenAt = S.now      -- r51: a terminal in sight (within K.SCAN_RANGE), in reach or not
                tell(d.entity)        -- r52: and one the hand can jack into (the game's own "Jack In" prompt)
                local dd = dist(from, item.port)
                item.d = dd
                if S.dev and d.id == S.dev.id then cur, curD = item, dd end
                if dd < bestD then best, bestD = item, dd end
            end
        end
    end
    if cur and curD <= K.READY_OUT and (best == cur or bestD > curD - K.NEARER_BY) then return cur end
    if best and bestD <= K.READY_IN then return best end
    return nil
end

local function armedItem(pl)
    local A = S.arm
    if not (A and M.G.alive(A.entity) and M.G.canJackIn(A.entity)) then return nil end
    local item = terminal(A)
    if not item then return nil end
    local from = S.F.P and { S.F.P[1], S.F.P[2], S.F.P[3] } or nil
    if from == nil then
        local px, py, pz = M.G.playerPose(pl)
        if px == nil then return nil end
        from = { px, py, pz + 1.1 }
    end
    item.d = dist(from, item.port)
    if item.d > K.ARM_RANGE then return nil end
    return item
end


local function linkEntity()
    local L = S.link
    if L.ready and L.e and M.G.alive(L.e) then return true end
    if L.ready then
        L.ready, L.e, L.attached, L.root, L.glow, L.seg, L.on, L.look = false, nil, false, nil, nil, {}, {}, nil
        if L.id then M.G.delete(L.id); L.id = nil end
    end
    local F = S.F
    if L.id == nil then
        if not F.L then return false end
        L.id = M.G.spawn(K.LINK_ENT, F.L[1], F.L[2], F.L[3], F.L[4], F.L[5], F.L[6], F.L[7])
        L.spawnAt = S.now
        if L.id == nil then say('nolink', 'the cable entity %s could not be spawned (is cyberpunkvrport_link.archive there?)', K.LINK_ENT) end
        return false
    end
    local e = M.G.spawned(L.id)
    if e == nil then
        if S.now - (L.spawnAt or S.now) > 5 then
            say('linkwait', 'the cable entity has not come into the world after 5 s: spawned again')
            M.G.delete(L.id); L.id = nil
        end
        return false
    end
    if not F.slots then return false end
    if not M.G.attach(e, F.slots, K.LEFT_SLOT) then
        say('linkattach', 'the cable could not be hung on the left hand (%s)', K.LEFT_SLOT)
        return false
    end
    L.e, L.attached = e, true
    L.root = M.G.find(e, 'root')
    L.glow = M.G.find(e, 'glow')
    for i = 1, K.SEGMENTS do
        L.seg[i] = M.G.find(e, string.format('s%02d', i))
        L.on[i] = false
        if L.seg[i] then M.G.prepare(L.seg[i]) end
    end
    if L.glow then M.G.prepare(L.glow) end
    L.slot, L.at, L.len, L.off, L.lost, L.tick, L.used, L.late = {}, {}, {}, {}, {}, 0, 0, false
    L.drawn, L.most, L.laid, L.lit, L.given, L.none = 0, 0, 0, 0, 0, 0
    for i = 1, K.SEGMENTS do L.len[i] = C.SEG end
    L.fine = C.FINE == true and L.seg[1] ~= nil and M.G.canLength(L.seg[1])
    if not (L.root and L.glow and L.seg[1]) then
        say('linkparts', 'the cable entity lacks its parts (root %s, glow %s, s01 %s)', tostring(L.root ~= nil),
            tostring(L.glow ~= nil), tostring(L.seg[1] ~= nil))
    end
    L.ready = L.root ~= nil
    note('the cable is on the left hand (%s)', L.ready and 'ready' or 'no root: not ready')
    if L.fine then
        say('fine', 'the cable\'s pieces: of lengths of their own (r53: short ones where it bends)')
    elseif C.FINE == true then
        say('nolength', 'the cable\'s pieces: all 5 cm long, as until r52 -- their lengths cannot be set here')
    else
        say('fineoff', 'the cable\'s pieces: all 5 cm long, as until r52 (C.FINE is off)')
    end
    return L.ready
end

local function plugEntity()
    local P = S.plug
    if P.ready and P.e and M.G.alive(P.e) then return true end
    if P.ready then
        P.ready, P.e, P.root, P.comp, P.compW, P.owner, P.shown = false, nil, nil, nil, nil, nil, nil
        if P.id then M.G.delete(P.id); P.id = nil end
    end
    local F = S.F
    if P.id == nil then
        if not F.L then return false end
        P.id = M.G.spawn(K.PLUG_ENT, F.L[1], F.L[2], F.L[3] - 0.5, F.L[4], F.L[5], F.L[6], F.L[7])
        P.spawnAt = S.now
        if P.id == nil then say('noplug', 'the plug %s could not be spawned', K.PLUG_ENT) end
        return false
    end
    local e = M.G.spawned(P.id)
    if e == nil then
        if S.now - (P.spawnAt or S.now) > 5 then M.G.delete(P.id); P.id = nil end
        return false
    end
    P.e = e
    P.root = M.G.find(e, 'root')
    P.comp = M.G.find(e, 'plug')
    P.compW = M.G.find(e, 'plugw')
    if P.comp then M.G.prepare(P.comp) end
    if P.compW then M.G.prepare(P.compW, 'RPl_Scene') end
    P.owner, P.shown = nil, nil
    P.ready = P.root ~= nil and P.comp ~= nil
    if not P.ready then
        say('plugparts', 'the plug entity lacks its parts (root %s, plug %s)', tostring(P.root ~= nil), tostring(P.comp ~= nil))
    elseif not P.compW then
        say('plugw', 'the plug entity has no "plugw": the plug is drawn with the hands in the terminal too')
    end
    return P.ready
end

local function despawn()
    local L, P = S.link, S.plug
    if L.e and L.attached then M.G.detach(L.e) end
    if P.e and (P.owner == 'left' or P.owner == 'right') then M.G.detach(P.e) end
    if L.id then M.G.delete(L.id) end
    if P.id then M.G.delete(P.id) end
    S.link = { id = nil, e = nil, root = nil, glow = nil, seg = {}, on = {}, attached = false, look = nil, ready = false }
    S.plug = { id = nil, e = nil, root = nil, comp = nil, compW = nil, owner = nil, shown = nil, ready = false, seat = nil, world = nil }
end

local function glow(look)
    local L = S.link
    if not (L.ready and L.glow) then return end
    if L.look == look then return end
    if look == nil then
        M.G.toggle(L.glow, false)
    else
        M.G.look(L.glow, look)
        if L.look == nil then M.G.toggle(L.glow, true) end
    end
    L.look = look
end

local function plugShow(on, world)
    local P = S.plug
    if not P.comp then return end
    local want = nil
    if on then want = (world and P.compW) and 'w' or 'h' end
    if P.shown == want then return end
    if want then M.G.toggle(want == 'w' and P.compW or P.comp, true) end
    if P.shown then M.G.toggle(P.shown == 'w' and P.compW or P.comp, false) end
    P.shown = want
end

local function plugTo(owner, wx, wy, wz, wi, wj, wk, wr)
    local P = S.plug
    if not P.e then return false end
    if P.owner == 'left' or P.owner == 'right' then M.G.detach(P.e) end
    P.owner, P.follow = nil, nil
    if wx then M.G.setWorld(P.e, wx, wy, wz, wi, wj, wk, wr) end
    if owner == 'world' then
        P.owner, P.world = 'world', { wx, wy, wz, wi, wj, wk, wr }
        return true
    end
    local slot = owner == 'right' and K.RIGHT_SLOT or K.LEFT_SLOT
    if S.F.slots and M.G.attach(P.e, S.F.slots, slot) then
        P.owner = owner
        return true
    end
    P.owner, P.world, P.follow = 'world', { wx, wy, wz, wi, wj, wk, wr }, owner
    say('plugattach', 'the plug could not be hung on the %s hand: it follows it placed in the world instead', owner)
    return false
end

local function plugFollow()
    local P = S.plug
    if not (P.e and P.owner == 'world' and P.follow) then return end
    local wx, wy, wz, wi, wj, wk, wr = plugWorld()
    if wx == nil then return end
    P.world = { wx, wy, wz, wi, wj, wk, wr }
    M.G.setWorld(P.e, wx, wy, wz, wi, wj, wk, wr)
end


local function graspStart(px, py, pz, qi, qj, qk, qr)
    local H = K.HOLD.half                         -- r52: the plug's body, what the fingers close on (K.HOLD)
    local g = S.grasp
    M.G.graspBlend(1, g.blend)
    if M.G.graspSet(1, H[1], H[2], H[3], px, py, pz, qi, qj, qk, qr) then
        g.side, g.target = 1, 1
    else
        M.G.graspClear(1)
        g.side, g.blend, g.target = nil, 0, 0
    end
end

local function graspStop() S.grasp.target = 0 end

local function graspFrame(dt)
    local g = S.grasp
    if g.side == nil then return end
    local rate = g.target > g.blend and (1 / K.GRASP_IN) or (1 / K.GRASP_OUT)
    if g.blend < g.target then g.blend = math.min(g.target, g.blend + rate * dt)
    else g.blend = math.max(g.target, g.blend - rate * dt) end
    if g.blend <= 0.001 and g.target == 0 then
        M.G.graspClear(g.side)
        g.side, g.blend = nil, 0
    else
        M.G.graspBlend(g.side, g.blend)
    end
end


local function cableOff()
    local L = S.link
    for i = 1, K.SEGMENTS do
        if L.on[i] and L.seg[i] then M.G.toggle(L.seg[i], false); L.on[i] = false end
    end
    if L.used and L.used > 0 then
        for i = 1, L.used do
            local p = L.slot[i]
            if p then L.at[p], L.off[p] = nil, L.tick end
            L.slot[i] = nil
        end
        L.used, L.late, L.px = 0, false, nil
        S.buf.n = 0
    end
end


local function pieceFor(L, want)
    local free, same, spare, at = nil, nil, nil, nil
    for p = 1, K.SEGMENTS do
        if L.seg[p] and L.at[p] == nil then
            if L.on[p] then
                if L.len[p] == want then return p end
                free = free or p
            elseif L.len[p] == want then
                same = same or p
            else
                local o = L.off[p] or 0
                if at == nil or o < at then spare, at = p, o end
            end
        end
    end
    local p = same or spare or free
    if p == nil then return nil end
    if L.on[p] then M.G.toggle(L.seg[p], false); L.on[p], L.off[p] = false, L.tick end
    if L.len[p] ~= want then
        if not M.G.setLength(L.seg[p], want / C.SEG) then return false end
        L.len[p], L.given = want, L.given + 1
    end
    return p
end

local function fineFailed()
    local L = S.link
    cableOff()
    L.fine = false
    for p = 1, K.SEGMENTS do
        if L.seg[p] then M.G.setLength(L.seg[p], 1); L.len[p] = C.SEG end
    end
    say('nofine', 'a piece of the cable would not take a length: the cable as r52 drew it from here on')
    return 0
end

local function cableFine(L, b, lx, ly, lz, dx, dy, dz, gx, gy, gz, tight)
    local n = C.fine(b, 0, 0, -0.002, 0, 0, 1, lx, ly, lz, dx, dy, dz, gx, gy, gz, tight)
    L.tick, L.drawn = L.tick + 1, L.drawn + 1
    if n > L.most then L.most = n end
    local slow = L.px ~= nil and V.len(lx - L.px, ly - L.py, lz - L.pz) < C.LINGER
    L.px, L.py, L.pz = lx, ly, lz
    local changed = b.fresh or n ~= L.used
    if changed then
        L.laid = L.laid + 1
        for i = 1, math.max(n, L.used) do
            local p = L.slot[i]
            if p and (i > n or L.len[p] ~= b.len[i]) then L.slot[i], L.at[p], L.lost[p] = nil, nil, L.tick end
        end
        for i = 1, n do
            if L.slot[i] == nil then
                local p = pieceFor(L, b.len[i])
                if p == false then return fineFailed() end
                if p then L.slot[i], L.at[p] = p, i else L.none = L.none + 1 end
            end
        end
        L.used = n
    end
    if changed or L.late then
        L.late = false
        for p = 1, K.SEGMENTS do
            if L.on[p] and L.at[p] == nil and L.seg[p] then
                if slow and L.lost[p] == L.tick then
                    L.late = true
                else
                    M.G.toggle(L.seg[p], false)
                    L.on[p], L.off[p] = false, L.tick
                end
            end
        end
    end
    for i = 1, n do
        local p = L.slot[i]
        if p then
            local c = L.seg[p]
            local qi, qj, qk, qr = V.qfromY(b.dx[i], b.dy[i], b.dz[i])
            M.G.setLocal(c, b.x[i], b.y[i], b.z[i], qi, qj, qk, qr)
            if not L.on[p] then M.G.toggle(c, true); L.on[p], L.lit = true, L.lit + 1 end
        end
    end
    return n, b.length
end

local function cableSum()
    local L = S.link
    if not L.fine or L.drawn == 0 then return end
    note('the cable was out for %d frames: %d pieces at most, changed in %d frames, %d pieces turned on, %d given a '
         .. 'length%s', L.drawn, L.most, L.laid, L.lit, L.given,
         L.none > 0 and string.format(', %d times no piece was there to take', L.none) or '')
    L.drawn, L.most, L.laid, L.lit, L.given, L.none = 0, 0, 0, 0, 0, 0
end

local function cable(bx, by, bz, tx, ty, tz)
    local L, P = S.link, S.F.P
    if not (L.ready and P) then return 0 end
    local lx, ly, lz = V.into(P[1], P[2], P[3], P[4], P[5], P[6], P[7], bx, by, bz)
    if lz < 0.004 and lx * lx + ly * ly < 0.035 * 0.035 then cableOff(); return 0 end
    local dx, dy, dz = V.qrot(-P[4], -P[5], -P[6], P[7], tx, ty, tz)
    local gx, gy, gz = V.qrot(-P[4], -P[5], -P[6], P[7], 0, 0, -1)
    local span = V.len(lx, ly, lz)
    local tight = V.clamp((span - K.TIGHT_FROM * K.MAX_LENGTH) / ((1 - K.TIGHT_FROM) * K.MAX_LENGTH), 0, 1)
    local b = S.buf
    if L.fine then return cableFine(L, b, lx, ly, lz, dx, dy, dz, gx, gy, gz, tight) end   -- r53
    local n = C.layout(b, 0, 0, -0.002, 0, 0, 1, lx, ly, lz, dx, dy, dz, gx, gy, gz, tight)
    for i = 1, K.SEGMENTS do
        local c = L.seg[i]
        if c then
            if i <= n then
                local qi, qj, qk, qr = V.qfromY(b.dx[i], b.dy[i], b.dz[i])
                M.G.setLocal(c, b.x[i], b.y[i], b.z[i], qi, qj, qk, qr)
                if not L.on[i] then M.G.toggle(c, true); L.on[i] = true end
            elseif L.on[i] then
                M.G.toggle(c, false); L.on[i] = false
            end
        end
    end
    return n, b.length
end

local function rootFrame()
    local L, PL = S.link, S.F.PL
    if L.ready and L.root and PL then M.G.setLocal(L.root, PL[1], PL[2], PL[3], PL[4], PL[5], PL[6], PL[7]) end
end


local function bar(p) if S.conn and S.conn.bar then M.G.barProgress(S.pl, p) end end

local function barDown(p)
    if S.conn and S.conn.bar then
        M.G.barHide(S.pl, p)
        S.conn.bar = false
    end
end

local function retract(why, felt)
    graspStop()
    tried()                                       -- r52: the game's own prompt, back at a terminal the hand fails at
    local wx, wy, wz, wi, wj, wk, wr = plugWorld()
    if S.conn then barDown(S.conn.done and 1 or 0) end
    if S.dev and S.conn then release(S.dev.entity, S.conn.quest) end
    S.coolFor = (S.conn == nil and S.seatAnim == nil) and K.COOL_FREE or nil
    S.conn, S.seatAnim = nil, nil
    if wx == nil or not S.F.L or not S.F.P then
        plugShow(false); cableOff()
        S.ret = nil
        enter('cool', why .. ', nothing to reel in')
        return
    end
    local inPort = S.plug.owner == 'world' and not S.plug.follow and S.dev and S.dev.port or nil
    plugTo('left', wx, wy, wz, wi, wj, wk, wr)
    S.plug.retLocal = { toLocal(S.F.L, wx, wy, wz, wi, wj, wk, wr) }
    if S.plug.owner == 'left' then
        local r = S.plug.retLocal
        M.G.setLocal(S.plug.root, r[1], r[2], r[3], r[4], r[5], r[6], r[7])
    end
    local P = S.F.P
    local sx, sy, sz, si, sj, sk, sr = toLocal(P, wx, wy, wz, wi, wj, wk, wr)
    local bx, by, bz = backOf(sx, sy, sz, si, sj, sk, sr)
    local length = V.len(bx, by, bz)
    local th = (K.PORT.at and K.PORT.dock) and math.rad(K.PORT.dock) or 0
    local axis = { 0, math.sin(th), math.cos(th) }
    local ai, aj, ak, ar = V.frameYZ(axis[1], axis[2], axis[3], 0, -1, 0)
    S.ret = {
        from = { sx, sy, sz, si, sj, sk, sr },
        endq = { ai, aj, ak, ar },
        axis = axis,
        t = 0, dur = V.clamp(length / K.RETRACT_SPEED, K.RETRACT_MIN, K.RETRACT_MAX),
        length = length,
        port = inPort,
    }
    if felt == 'pop' then M.G.pulse(1, K.POP[1], K.POP[2]) end
    if felt == 'deny' then M.G.haptic(K.HAPTIC.deny, 2) end
    S.reelAt = S.now
    enter('retract', why)
end

local UP = { 0, 0, 1 }
local function retractPose(R, u)
    local f = R.from
    local e = R.endq
    local TIP = K.PLUG_TIP
    local A = R.axis or UP
    local up, inn = TIP + 0.015, -TIP + 0.001
    local axx, axy, axz = A[1] * up, A[2] * up, A[3] * up
    local split = 0.82
    if u < split then
        local t = V.smooth(u / split)
        local bx, by, bz = V.qrot(f[4], f[5], f[6], f[7], 0, -1, 0)
        local k = V.clamp(0.4 * V.len(f[1] - axx, f[2] - axy, f[3] - axz), 0.02, 0.25)
        local p1x, p1y, p1z = f[1] + bx * k, f[2] + by * k, f[3] + bz * k
        local p2x, p2y, p2z = axx + A[1] * k, axy + A[2] * k, axz + A[3] * k
        local function bz3(a, b, c, d, s)
            local w = 1 - s
            return w * w * w * a + 3 * w * w * s * b + 3 * w * s * s * c + s * s * s * d
        end
        local x, y, z = bz3(f[1], p1x, p2x, axx, t), bz3(f[2], p1y, p2y, axy, t), bz3(f[3], p1z, p2z, axz, t)
        local qi, qj, qk, qr = V.qslerp(f[4], f[5], f[6], f[7], e[1], e[2], e[3], e[4], V.smooth(math.min(1, t * 1.25)))
        return x, y, z, qi, qj, qk, qr
    end
    local t = (u - split) / (1 - split)
    local s = up + (inn - up) * t
    return A[1] * s, A[2] * s, A[3] * s, e[1], e[2], e[3], e[4]
end
M.retractPose = retractPose


local function turnOnto(ax, ay, az, bx, by, bz)
    local c = V.dot(ax, ay, az, bx, by, bz)
    if c < -0.9999 then
        local px, py, pz = V.cross(ax, ay, az, 1, 0, 0)
        if V.len(px, py, pz) < 1e-3 then px, py, pz = V.cross(ax, ay, az, 0, 0, 1) end
        px, py, pz = V.norm(px, py, pz)
        return px, py, pz, 0
    end
    local x, y, z = V.cross(ax, ay, az, bx, by, bz)
    return V.qnorm(x, y, z, 1 + c)
end
M._turnOnto = turnOnto

local UNIT = { { 1, 0, 0 }, { 0, 1, 0 }, { 0, 0, 1 } }
local function nearestAxis(qi, qj, qk, qr, x, y, z, ox, oy, oz)
    local bx, by, bz, bd = nil, nil, nil, -2
    for n = 1, 3 do
        local u = UNIT[n]
        local ax, ay, az = V.qrot(qi, qj, qk, qr, u[1], u[2], u[3])
        if ox == nil or math.abs(V.dot(ax, ay, az, ox, oy, oz)) < 0.7 then
            local d = V.dot(ax, ay, az, x, y, z)
            if d < 0 then ax, ay, az, d = -ax, -ay, -az, -d end
            if d > bd then bx, by, bz, bd = ax, ay, az, d end
        end
    end
    return bx, by, bz, bd
end

local function degrees(c) return math.deg(math.acos(V.clamp(c, -1, 1))) end

local function sideSlot(tag)
    if type(tag) ~= 'string' then return nil end
    local t = tag:lower()
    if t:find('right', 1, true) then return 1 end
    if t:find('left', 1, true) then return -1 end
    return nil
end

local AXIS_NAMES = { 'X', 'Y', 'Z' }
local function axisName(qi, qj, qk, qr, x, y, z)
    local best, bd = '?', -1
    for n = 1, 3 do
        local u = UNIT[n]
        local ax, ay, az = V.qrot(qi, qj, qk, qr, u[1], u[2], u[3])
        local d = V.dot(ax, ay, az, x, y, z)
        if math.abs(d) > bd then best, bd = (d < 0 and '-' or '+') .. AXIS_NAMES[n], math.abs(d) end
    end
    return best
end

local function lookInto(dev)
    if not (dev and dev.port and S.pl) then return nil end
    local p, I = dev.port, K.INTO
    if p.guide then return p.guide end
    local hx, hy, hz = M.G.head(S.pl)
    if hx == nil then return nil end
    local lx, ly, lz, ln = V.norm(p[1] - hx, p[2] - hy, p[3] - hz)
    if ln < 0.05 then return nil end
    local ax, ay, az, an = V.norm(p[1] - hx, p[2] - hy, 0)
    local got
    if an >= I.level * ln then
        got = { ax, ay, az, how = 0, why = 'level from the head' }
    else
        got = { lx, ly, lz, how = 0, why = 'the line from the head (the port under or over it)' }
    end
    got.id = dev.id
    local dx, dy, dz, di, dj, dk, dr = M.G.devicePose(dev.entity)
    if dx ~= nil then
        got.frame = { di, dj, dk, dr }
        local fx, fy, fz, fd = nearestAxis(di, dj, dk, dr, got[1], got[2], got[3])
        if fx ~= nil and fd >= I.side then
            got[1], got[2], got[3] = fx, fy, fz
            got.how = 1
            got.why = string.format('the terminal\'s own axis, %.0f deg from %s', degrees(fd), got.why)
        end
        local ox, oy, oz = V.into(dx, dy, dz, di, dj, dk, dr, p[1], p[2], p[3])
        got.where = string.format('the port\'s point at x %.3f, y %.3f, z %.3f m in the terminal\'s own frame', ox, oy, oz)
        if p[4] ~= nil then
            local sx, sy, sz = V.qrot(p[4], p[5], p[6], p[7], 0, 1, 0)
            local ux, uy, uz = V.qrot(p[4], p[5], p[6], p[7], 0, 0, 1)
            got.where = string.format('%s; its slot\'s +Y along the terminal\'s %s, its +Z along %s', got.where,
                                      axisName(di, dj, dk, dr, sx, sy, sz), axisName(di, dj, dk, dr, ux, uy, uz))
        end
        local side = sideSlot(dev.tag)
        if side ~= nil then
            local by = 'by its slot\'s name'
            if math.abs(ox) >= I.mid then
                local pside = ox > 0 and 1 or -1
                by = (pside == side) and 'by its point and its slot\'s name' or 'by its point, not its slot\'s name'
                side = pside
            end
            local wx, wy, wz = V.qrot(di, dj, dk, dr, -side, 0, 0)
            got.why = string.format('the port on the terminal\'s %s side (%s), into it along its own %s axis, %.0f deg from '
                                    .. 'the line from the head', side > 0 and 'right' or 'left', by,
                                    side > 0 and '-X' or '+X', degrees(V.dot(wx, wy, wz, lx, ly, lz)))
            got[1], got[2], got[3] = wx, wy, wz
            got.how, got.side = 1, side
        end
    elseif p[4] ~= nil then
        got.frame = { p[4], p[5], p[6], p[7] }
    end
    local ix, iy, iz = got[1], got[2], got[3]
    local hit, nrm = M.G.ray(p[1] - ix * I.before, p[2] - iy * I.before, p[3] - iz * I.before,
                             p[1] + ix * I.behind, p[2] + iy * I.behind, p[3] + iz * I.behind)
    if hit and nrm then
        local nx, ny, nz, nl = V.norm(nrm[1], nrm[2], nrm[3])
        local c = nl > 0.5 and V.dot(-nx, -ny, -nz, ix, iy, iz) or -1
        local s = V.dot(hit[1] - p[1], hit[2] - p[2], hit[3] - p[3], ix, iy, iz)
        if c >= I.square then
            got.how, got.face = got.how + 2, s
            got.why = string.format('%s; a face square to it %.3f m past the port\'s point', got.why, s)
        elseif c >= I.slant and s <= I.deep then
            got[1], got[2], got[3] = -nx, -ny, -nz
            got.how = 2
            got.face = V.dot(hit[1] - p[1], hit[2] - p[2], hit[3] - p[3], -nx, -ny, -nz)
            got.why = string.format('into the slanted face at the port, %.0f deg from %s', degrees(c), got.why)
        else
            got.why = string.format('%s; the surface %.3f m past the port\'s point faces another way (%.0f deg): not taken',
                                    got.why, s, degrees(c))
        end
    else
        got.why = got.why .. '; no surface found on it'
    end
    return got
end
M._lookInto = lookInto

local function inserted(p, look, qi, qj, qk, qr)
    local ix, iy, iz = look[1], look[2], look[3]
    local face = look.face
    if face == nil or face > K.INTO.deep or face < -K.INTO.before then face = 0 end
    look.at = face
    local depth = face + K.INSERT - K.PLUG_TIP
    return p[1] + ix * depth, p[2] + iy * depth, p[3] + iz * depth, qi, qj, qk, qr, look
end

local function seatPose(dev)
    local p = dev.port
    -- Socket roll is fixed by the flat opening, independent of head and wrist rotation.
    if p.guide then
        local f = p.guide.frame
        return inserted(p, p.guide, f[1], f[2], f[3], f[4])
    end
    local wx, wy, wz, wi, wj, wk, wr = plugWorld()
    local yx, yy, yz = V.qrot(wi, wj, wk, wr, 0, 1, 0)
    local look = lookInto(dev)
    if look == nil and S.into and S.into.id == dev.id then look = S.into end
    if look == nil then
        look = { yx, yy, yz, how = -1, why = 'the way the plug came (the head has no place)',
                 frame = p[4] ~= nil and { p[4], p[5], p[6], p[7] } or nil }
    end
    local ix, iy, iz = look[1], look[2], look[3]
    local ti, tj, tk, tr = turnOnto(yx, yy, yz, ix, iy, iz)
    local qi, qj, qk, qr = V.qnorm(V.qmul(ti, tj, tk, tr, wi, wj, wk, wr))
    local f = look.frame
    if f then
        local xx, xy, xz = V.qrot(qi, qj, qk, qr, 1, 0, 0)
        local cx, cy, cz = nearestAxis(f[1], f[2], f[3], f[4], xx, xy, xz, ix, iy, iz)
        if cx ~= nil then
            local d = V.dot(cx, cy, cz, ix, iy, iz)
            local n
            cx, cy, cz, n = V.norm(cx - d * ix, cy - d * iy, cz - d * iz)
            if n > 0.5 then
                local zx, zy, zz = V.cross(cx, cy, cz, ix, iy, iz)
                qi, qj, qk, qr = V.qbasis(cx, cy, cz, ix, iy, iz, zx, zy, zz)
            end
        end
    end
    return inserted(p, look, qi, qj, qk, qr)
end
M.seatPose = seatPose

local function grab(pl)
    local P = S.plug
    local s, g = K.HOLD.seat, K.HOLD.grasp
    local sx, sy, sz, si, sj, sk, sr = s[1], s[2], s[3], s[4], s[5], s[6], s[7]
    local R = S.F.R
    P.seat = { sx, sy, sz, si, sj, sk, sr }
    local wx, wy, wz, wi, wj, wk, wr = toWorld(R, sx, sy, sz, si, sj, sk, sr)
    plugTo('right', wx, wy, wz, wi, wj, wk, wr)
    if P.owner == 'right' then M.G.setLocal(P.root, sx, sy, sz, si, sj, sk, sr) end
    plugShow(true, not M.G.weaponOut(pl, S.now))
    graspStart(g[1], g[2], g[3], g[4], g[5], g[6], g[7])
    M.G.haptic(K.HAPTIC.pull, 2)
    M.G.haptic(K.HAPTIC.pullPort, 1)
    S.letGo, S.tickAt = nil, S.now
    S.held, S.paid = true, nil
    S.inMark = nil                                -- r52: how near the terminal's port the last tick was (haptics)
    S.came = false                                -- r52: not yet brought to the terminal's port (tried)
    enter('carry', 'the trigger at the port')
end

-- On low targets the avatar can reach its arm limit before the controller
-- reaches the socket. Only correct the tip inside the existing approach zone.
local function tipDistance(tx, ty, tz, port, palm)
    local x, y, z = tx - port[1], ty - port[2], tz - port[3]
    local d = V.len(x, y, z)
    if d <= K.SNAP or d >= K.APPROACH or not palm then return d end
    local rx, ry, rz = M.G.rawRight()
    if not rx then return d end
    local dx, dy, dz = rx - palm[1], ry - palm[2], rz - palm[3]
    if V.len(dx, dy, dz) > K.APPROACH then return d end
    return math.min(d, V.len(x + dx, y + dy, z + dz))
end
M._tipDistance = tipDistance

local function seat()
    local dev = S.dev
    local wx, wy, wz, wi, wj, wk, wr = plugWorld()
    local tx, ty, tz, ti, tj, tk, tr, look = seatPose(dev)
    graspStop()
    plugTo('world', wx, wy, wz, wi, wj, wk, wr)
    S.seatAnim = { from = { wx, wy, wz, wi, wj, wk, wr }, to = { tx, ty, tz, ti, tj, tk, tr }, t = 0 }
    M.G.haptic(K.HAPTIC.seat, 2)
    M.G.pulse(1, K.SEAT_PORT[1], K.SEAT_PORT[2])
    note('into %s (its slot %s): %s; the tip %.3f m past the port\'s point', tostring(S.devName), tostring(dev.tag),
         tostring(look.why), (look.at or 0) + K.INSERT)
    enter('seat', 'at the terminal\'s port')
end

local function connect(pl)
    local dev = S.dev
    local d = M.G.jackIn(dev.entity, pl)
    if d <= 0 then
        say(nil, 'the game would not connect to %s after all', tostring(S.devName))
        retract('the game would not connect', 'deny')
        return
    end
    S.conn = { duration = d, t = 0, bar = M.G.barShow(pl, dev.entity), done = false, doneAt = nil,
               quest = M.G.questLink(dev.entity) }
    S.humAt, S.humK = S.now, 1
    enter('connecting', string.format('%.2f s%s', d, S.conn.quest and ', a quest\'s own jack-in' or ''))
end


local function gameJackIn(pl, why)
    local A = S.arm
    S.arm = nil
    if A == nil then return end
    armFails = armFails + 1
    local ok = M.G.vanilla(A.entity, pl)
    M.G.log('X at a terminal, and the link cannot be shown (%s): %s%s', why,
            ok and 'the game\'s own jack-in instead' or 'the game would not jack in either',
            armFails >= K.ARM_FAILS and '; X is the game\'s own from now on, until the game is restarted' or '')
    S.dev = nil
    if S.state == 'idle' or S.state == 'ready' then enter('cool', 'the game\'s own jack-in') end
end

local function armedBy(pl)
    local dev = M.G.armed(pl)
    if dev == nil then return end
    local st = S.state
    if st ~= 'idle' and st ~= 'ready' and st ~= 'cool' then
        note('X at a terminal with the link out (%s): nothing changes', st)
        return
    end
    S.arm = { id = dev.id, entity = dev.entity, at = S.now, shown = (st == 'ready') }
    poses(pl)
    local item = armedItem(pl)
    if item == nil then
        gameJackIn(pl, 'the hand cannot reach its port, or the game no longer offers its jack-in')
        return
    end
    if st ~= 'cool' then
        S.dev, S.devName = item, M.G.deviceName(item.entity)
        S.scanAt = S.now
    end
    M.G.haptic(K.HAPTIC.wake, 1)
    M.G.pulse(1, K.ARM_CUE[1], K.ARM_CUE[2])
    note('X at %s: the link is the hand\'s (its port %.2f m from the wrist\'s)', M.G.deviceName(item.entity), item.d)
end


local function haptics(dt)
    local st = S.state
    if st == 'carry' and S.dev and S.F.P then
        local wx, wy, wz, wi, wj, wk, wr = plugWorld()
        if wx then
            local bx, by, bz = backOf(wx, wy, wz, wi, wj, wk, wr)
            local span = dist({ bx, by, bz }, S.F.P)
            local O = K.PAYOUT
            if S.paid == nil then S.paid = span end
            if span >= S.paid + O.step then
                S.paid = span
                M.G.pulse(1, O.left, O.ms)
            elseif span <= S.paid - O.step then
                S.paid = span
            end
            local tx, ty, tz = tipOf(wx, wy, wz, wi, wj, wk, wr)
            local d = dist({ tx, ty, tz }, S.dev.port)
            local A = K.APPROACH_TICK
            if d >= K.APPROACH then
                S.inMark = K.APPROACH + A.step
            elseif S.inMark == nil then
                S.inMark = d
            elseif d <= S.inMark - A.step then
                S.inMark = d
                local f = V.clamp((d - K.SNAP) / (K.APPROACH - K.SNAP), 0, 1)
                M.G.pulse(2, A.amp_near + (A.amp_far - A.amp_near) * f, A.ms)
            elseif d >= S.inMark + A.step then
                S.inMark = d
            end
            local T = K.TENSION
            local f = (span / K.MAX_LENGTH - T.from) / (1 - T.from)
            if f > 0 then
                f = math.min(1, f)
                if S.now - (S.tugAt or -1e9) >= T.every_far + (T.every_near - T.every_far) * f then
                    S.tugAt = S.now
                    local a = T.amp_from + (T.amp_to - T.amp_from) * f
                    M.G.pulse(1, a, T.ms)
                    M.G.pulse(2, a, T.ms)
                end
            end
        end
    elseif st == 'connecting' and S.conn and not S.conn.done then
        local H = K.HUM
        local every = H.every[S.humK]
        if S.now - S.humAt >= every then
            S.humAt, S.humK = S.now, 3 - S.humK
            local f = V.clamp(S.conn.t / S.conn.duration, 0, 1)
            local a = H.from + (H.to - H.from) * f
            M.G.pulse(1, a, H.ms)
            M.G.pulse(2, a * H.right, H.ms)
        end
    elseif st == 'retract' then
        local R = K.REEL
        if S.now - S.reelAt >= R.every then
            S.reelAt = S.now
            M.G.pulse(1, R.amp, R.ms)
        end
    end
end

local function step(pl, dt)
    local F, st = S.F, S.state
    local trig = M.G.trigger()
    local blocked = M.G.blocked()
    local rightBusy = (st == 'ready' or st == 'carry') and M.G.holds(pl, 2) or false

    if S.arm and blocked then S.arm.at = S.arm.at + dt end

    if S.held and st ~= 'carry' and trig ~= nil and trig < K.LET_GO then
        S.held = false
        M.G.haptic(K.HAPTIC.let, 2)
    end

    if st ~= 'idle' and st ~= 'ready' and not blocked and S.now - S.markAt >= K.SCAN then
        S.markAt = S.now
        prompt(pl, trig)
        if S.hide or S.flip then mark(pl) end
    end

    if (st == 'idle' or st == 'ready') and S.now - S.scanAt >= K.SCAN then
        S.scanAt = S.now
        if not blocked then
            prompt(pl, trig)
            held()
        end
        local found = (not blocked) and scan(pl) or nil
        if S.arm then
            local a = (S.now - S.arm.at <= K.ARM_HOLD) and armedItem(pl) or nil
            if a == nil then
                S.arm = nil
            elseif not blocked then
                found = a
            end
        end
        if found then
            if not S.dev or S.dev.id ~= found.id then
                S.devName = M.G.deviceName(found.entity)
                note('terminal: %s, its port (%s) %.2f m from the wrist\'s', S.devName, tostring(found.tag), found.d)
                S.into = lookInto(found)
                if S.into then note('the way into it from here: %s', S.into.why) end
                if S.into and S.into.where then note('the terminal\'s port (%s): %s', tostring(found.tag), S.into.where) end
            end
            S.dev = found
        else
            S.dev = nil
        end
    end

    if st == 'idle' then
        if S.dev and F.L then
            local okL, okP = linkEntity(), plugEntity()
            if okL and okP then
                M.G.haptic(K.HAPTIC.wake, 1)
                S.armed, S.near = false, false
                enter('ready', 'a terminal near')
            end
        elseif S.dev then
            say('noleft', 'a terminal is near, but the left hand\'s slot (%s) has no place in the world: no port to show', K.LEFT_SLOT)
        elseif F.L and S.seenAt ~= nil and S.now - S.seenAt <= K.SEEN_FOR then
            linkEntity()
            plugEntity()
        end
        if S.state == 'idle' and S.arm and not S.arm.shown and not blocked and S.now - S.arm.at >= K.ARM_WAIT then
            gameJackIn(pl, (not F.L) and 'the left hand has no place in the world'
                           or (not S.link.ready) and 'the cable has not come into the world'
                           or 'the plug has not come into the world')
        end
        if S.state == 'idle' and S.dev and S.hide and not blocked then
            S.waitFrom = S.waitFrom or S.now
            if S.now - S.waitFrom >= K.ARM_WAIT and armFails < K.ARM_FAILS then
                armFails = K.ARM_FAILS
                M.G.log('a terminal in reach and the link has not shown for %.0f s (%s): the game\'s own "Jack In" prompt is back until it does',
                        K.ARM_WAIT, (not F.L) and 'the left hand has no place in the world'
                                    or (not S.link.ready) and 'the cable has not come into the world'
                                    or 'the plug has not come into the world')
            end
        else
            S.waitFrom = nil
        end
    elseif st == 'ready' then
        if not S.dev then
            S.near = false
            enter('idle', 'no terminal near')
        else
            local near = false
            if F.P and not rightBusy and not blocked and not M.G.shardHolds(2) then
                local d = handTo(F.P)
                near = d ~= nil and d < (S.near and K.GRAB_OUT or K.GRAB_IN)
            end
            if near and not S.near then
                M.G.haptic(K.HAPTIC.reach, 2)
                M.G.haptic(K.HAPTIC.reachPort, 1)
            end
            S.near = near
            if trig ~= nil then
                if trig < K.FREE then S.armed = true end
                if near and S.armed and trig >= K.ARM and F.R and linkEntity() and plugEntity() then
                    S.armed = false
                    grab(pl)
                end
            end
        end
    elseif st == 'carry' then
        local let = trig == nil or trig < K.LET_GO
        if let then S.letGo = S.letGo or S.now else S.letGo = nil end
        plugFollow()
        local wx, wy, wz, wi, wj, wk, wr = plugWorld()
        if wx == nil then
            retract('the right hand is not tracked', nil)
        elseif S.letGo and S.now - S.letGo >= K.LET_GO_HOLD then
            retract('the trigger let go', nil)
        elseif rightBusy then
            retract('the right hand took something else', nil)
        elseif not S.dev or not M.G.alive(S.dev.entity) then
            retract('the terminal is gone', 'deny')
        else
            local bx, by, bz = backOf(wx, wy, wz, wi, wj, wk, wr)
            if F.P and dist({ bx, by, bz }, F.P) > K.MAX_LENGTH then
                retract('the cable pulled out of the hand', 'deny')
            else
                local tx, ty, tz = tipOf(wx, wy, wz, wi, wj, wk, wr)
                local d = tipDistance(tx, ty, tz, S.dev.port, F.trackedPalm)
                if d < K.APPROACH then S.came = true end
                if d <= K.SNAP then seat() end
            end
        end
    elseif st == 'seat' then
        local A = S.seatAnim
        A.t = math.min(1, A.t + dt / K.SEAT_TIME)
        local u = V.smooth(A.t)
        local f, t = A.from, A.to
        local qi, qj, qk, qr = V.qslerp(f[4], f[5], f[6], f[7], t[4], t[5], t[6], t[7], u)
        local x, y, z = f[1] + (t[1] - f[1]) * u, f[2] + (t[2] - f[2]) * u, f[3] + (t[3] - f[3]) * u
        S.plug.world = { x, y, z, qi, qj, qk, qr }
        M.G.setWorld(S.plug.e, x, y, z, qi, qj, qk, qr)
        if A.t >= 1 then connect(pl) end
    elseif st == 'connecting' or st == 'connected' then
        local C2 = S.conn
        local alive = S.dev and M.G.alive(S.dev.entity)
        local s = alive and M.G.status(S.dev.entity) or -1
        C2.t = C2.t + dt
        if s == 1 or s == 2 then C2.started = true end
        if st == 'connecting' then
            if s == 2 and not C2.done then
                C2.done, C2.doneAt = true, S.now
                bar(1.0)
                M.G.pulse(1, K.DONE.left[1], K.DONE.left[2])
                M.G.pulse(2, K.DONE.right[1], K.DONE.right[2])
            elseif not C2.done then
                bar(math.min(K.BAR_HOLD, C2.t / C2.duration))
            end
            if C2.done and S.now - C2.doneAt >= K.BAR_DONE then
                barDown(1.0)
                enter('connected', 'the game connected')
            elseif s == -1 then
                retract('the terminal is gone', 'pop')
            elseif s == 0 and not C2.started then
                if C2.t >= K.START_WAIT then
                    say(nil, 'the game did not take the connection to %s (a takedown, a status effect?)', tostring(S.devName))
                    retract('the game did not start the connection', 'deny')
                end
            elseif s == 0 or s == 3 then
                retract('the game disconnected before it connected', 'pop')
            elseif F.P and dist(F.P, S.dev.port) > K.MAX_LENGTH and not C2.aborted then
                C2.aborted = true
                if M.G.abort(S.dev.entity) then M.G.haptic(K.HAPTIC.deny, 3) end
            end
        else
            if s == 0 or s == 3 or s == -1 then
                retract(s == -1 and 'the terminal is gone' or 'the minigame is over', 'pop')
            elseif F.P and dist(F.P, S.dev.port) > K.TORN then
                retract('the cable pulled out of the terminal', 'pop')
            end
        end
    elseif st == 'retract' then
        local R = S.ret
        R.t = R.t + dt
        local u = math.min(1, R.t / R.dur)
        local x, y, z, qi, qj, qk, qr = retractPose(R, u)
        if S.F.PL then
            local PL = S.F.PL
            local lx, ly, lz, li, lj, lk, lr = toWorld(PL, x, y, z, qi, qj, qk, qr)
            S.plug.retLocal = { lx, ly, lz, li, lj, lk, lr }
            if S.plug.owner == 'left' then M.G.setLocal(S.plug.root, lx, ly, lz, li, lj, lk, lr) else plugFollow() end
        end
        if u >= 1 then
            plugShow(false)
            cableOff()
            M.G.haptic(K.HAPTIC.dock, 1)
            S.ret = nil
            enter('cool', 'docked')
        end
    elseif st == 'cool' then
        if S.now - S.since >= (S.coolFor or K.COOL) then
            S.coolFor = nil
            S.dev = nil
            S.scanAt = -1e9
            enter('idle', 'cooled')
        end
    end
end

local function draw()
    local st = S.state
    rootFrame()
    local look = nil
    if st == 'ready' then look = S.near and K.GLOW_STEADY or K.GLOW_PULSE
    elseif st == 'carry' or st == 'seat' or st == 'connecting' or st == 'connected' or st == 'retract' then look = K.GLOW_STEADY end
    glow(look)
    local world = S.pl ~= nil and not M.G.weaponOut(S.pl, S.now)
    if st == 'carry' then
        plugShow(true, world)
    elseif st == 'seat' or st == 'connecting' or st == 'connected' then
        plugShow(true, true)
    elseif st == 'retract' and S.ret then
        local R = S.ret
        if R.port then
            local wx, wy, wz, wi, wj, wk, wr = plugWorld()
            local tx, ty, tz = nil, nil, nil
            if wx then tx, ty, tz = tipOf(wx, wy, wz, wi, wj, wk, wr) end
            if tx == nil or dist({ tx, ty, tz }, R.port) > K.CLEAR then R.port = nil end
        end
        plugShow(true, world or R.port ~= nil)
    end
    if st == 'carry' or st == 'seat' or st == 'connecting' or st == 'connected' or st == 'retract' then
        local wx, wy, wz, wi, wj, wk, wr = plugWorld()
        if wx then
            local bx, by, bz = backOf(wx, wy, wz, wi, wj, wk, wr)
            local tx, ty, tz = V.qrot(wi, wj, wk, wr, 0, -1, 0)
            if st == 'carry' then
                local c = K.HOLD.cable
                tx, ty, tz = V.qrot(wi, wj, wk, wr, c[1], c[2], c[3])
            end
            cable(bx, by, bz, tx, ty, tz)
        else
            cableOff()
        end
    else
        cableOff()
        cableSum()                                    -- r53
    end
    if st == 'connecting' then M.G.hud(1 + 2)
    elseif st == 'carry' or st == 'seat' or (st == 'ready' and S.near) then M.G.hud(2) end
end


function M.lost(why)
    if S.conn then barDown(0) end
    if S.grasp.side then M.G.graspClear(S.grasp.side) end
    if S.dev and S.conn then M.G.release(S.dev.entity) end
    for _, p in ipairs(S.pending) do M.G.release(p.dev) end
    despawn()
    if why then note('let go: %s', why) end
    S = fresh()
end

function M.tick(dt)
    dt = math.max(0, math.min(0.1, dt or 0.016))
    local pl = M.G.player()
    if pl == nil then
        if S.state ~= 'idle' or S.link.id or S.plug.id then M.lost('no player (a load, the main menu)') end
        S.beats = nil
        return
    end
    local key = M.G.playerKey(pl)
    local beats, armed = M.G.beat(pl, armFails < K.ARM_FAILS)
    if S.key ~= nil and (S.key ~= key or (beats ~= nil and S.beats ~= nil and beats <= S.beats)) then
        M.lost('a new player (a save loaded)')
    end
    S.key, S.pl, S.beats = key, pl, beats
    local able = armFails < K.ARM_FAILS
    if S.able ~= nil and S.able ~= able then S.turn = true end
    S.able = able
    S.now = S.now + dt
    if armed then armedBy(pl) end
    local seen = S.seenAt ~= nil and S.now - S.seenAt <= K.SEEN_FOR
    local quiet = S.state == 'idle' and S.dev == nil and S.now - S.scanAt < K.SCAN and S.grasp.side == nil
                  and not (seen and not (S.link.ready and S.plug.ready))
    if not quiet then
        poses(pl)
        step(pl, dt)
        graspFrame(dt)
        haptics(dt)
        draw()
    end
    settle()
    if S.dev or S.arm or S.state ~= 'idle' or (S.seenAt ~= nil and S.now - S.seenAt <= K.SEEN_FOR) then S.usedAt = S.now end
    if S.state == 'idle' and (S.link.id or S.plug.id) then
        if S.now - (S.usedAt or 0) > K.DESPAWN_AFTER then despawn() end
    end
end

function M.holds(hand)
    if hand ~= 2 then return false end
    local st = S.state
    return st == 'carry' or st == 'seat' or (st == 'ready' and S.near)
end

function M.state() return S.state end
function M._S() return S end
function M._plugWorld() return plugWorld() end   -- the tests: where the link has the plug

function M.init()
    M.G.deleteTagged()
end

return M
