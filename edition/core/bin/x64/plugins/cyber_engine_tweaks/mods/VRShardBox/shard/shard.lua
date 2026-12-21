local K = require('shard/config')
local V = require('shard/vec')
local G = require('shard/game')
local Fly = require('shard/fly')

local M = {}
M.G = G          -- the tests put their own game here
M.Fly = Fly
Fly.G = G

local THUMB = {}
for hand = 1, 2 do
    local N, A = K.PALM_OUT[hand], K.PALM_AT[hand]
    local d = V.dot(A[1], A[2], A[3], N[1], N[2], N[3])
    local fx, fy, fz = V.norm(A[1] - d * N[1], A[2] - d * N[2], A[3] - d * N[3])
    if hand == 2 then
        THUMB[hand] = { V.norm(V.cross(fx, fy, fz, N[1], N[2], N[3])) }
    else
        THUMB[hand] = { V.norm(V.cross(N[1], N[2], N[3], fx, fy, fz)) }
    end
end
M.THUMB = THUMB

local S

local function freshBox()
    return { id = nil, e = nil, root = nil, comp = nil, compW = nil, inner = nil, ready = false, attached = false,
             seat = nil, empty = false, shown = nil, innerOn = false, gripReady = false, A = nil, spawnAt = nil,
             tries = 0 }
end
local function freshChip()
    return { id = nil, e = nil, root = nil, comp = nil, compW = nil, ready = false, owner = nil, seat = nil,
             shown = nil, A = nil, spawnAt = nil, tries = 0, neck = nil }
end

local function fresh()
    return {
        state = 'idle', since = 0, now = 0, key = nil, pl = nil, beats = nil,
        pending = 0, pollAt = -1e9, pendingSince = nil, name = '',
        box = freshBox(), chip = freshChip(),
        trig = 0, armed = false, near = false, atPort = false, portSide = nil, pressAtPort = false,
        seatAnim = nil, load = nil, ticket = 0,
        grasp = { [0] = { blend = 0, target = 0, on = false }, [1] = { blend = 0, target = 0, on = false } },
        leftLost = nil, rightLost = nil,
        plane = nil, heldTrig = false,          -- r51
        off = false, adopted = false, said = {}, given = 0,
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

local LOG_MAX, logged = 300, 0
local function note(fmt, ...)
    if logged >= LOG_MAX then
        if M.G.debug(S.now) then M.G.log(fmt, ...) end
        return
    end
    logged = logged + 1
    M.G.log(fmt, ...)
    if logged == LOG_MAX then M.G.log('%d lines written: from here on only with the debug switch', logged) end
end

local function enter(state, why)
    note('%s -> %s (%s)', S.state, state, why or '')
    S.state, S.since = state, S.now
end


local function dist3(a, b) return V.len(a[1] - b[1], a[2] - b[2], a[3] - b[3]) end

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

local function ports(F)
    local H = F.head
    if not H then return nil end
    local fx, fy = H[4], H[5]
    local rx, ry = fy, -fx
    local out = {}
    for i, s in ipairs({ -1, 1 }) do
        local px = H[1] + rx * s * K.EAR_SIDE - fx * K.EAR_BACK
        local py = H[2] + ry * s * K.EAR_SIDE - fy * K.EAR_BACK
        local pz = H[3] - K.EAR_DROP
        local qi, qj, qk, qr = V.frameYZ(rx * s, ry * s, 0, fx, fy, 0)
        out[i] = { px, py, pz, qi, qj, qk, qr, side = s < 0 and 'left' or 'right' }
    end
    return out
end
M.ports = ports

local function neckLocal()
    return 0, K.CHIP_TIP - K.INSERT, 0, 0, 0, 0, 1
end

local function poses(pl)
    local F = S.F
    F.slots = M.G.slots(pl)
    F.L = { M.G.slotPose(F.slots, K.LEFT_HOLD) }
    F.R = { M.G.slotPose(F.slots, K.RIGHT_HOLD) }
    if F.L[1] == nil then F.L = nil end
    if F.R[1] == nil then F.R = nil end
    if Fly.count() > 0 and not S.box.attached then
        F.palmL = { M.G.palm(1) }
        if not F.palmL[1] then F.palmL = F.L end
    end
    F.palmR = { M.G.palm(2) }
    if F.palmR[1] == nil then F.palmR = F.R and { F.R[1], F.R[2], F.R[3] } or nil end
    F.head = { M.G.head(pl) }
    if F.head[1] == nil then F.head = nil end
    F.ports = ports(F)
    F.P = { M.G.playerPose(pl) }
    if F.P[1] == nil then F.P = nil end
    F.LB = { M.G.slotPose(F.slots, K.LEFT_BONE_SLOT) }
    if F.LB[1] == nil then F.LB = nil end
    F.pinchR = nil
    if F.palmR and F.P then
        local _, _, _, hi, hj, hk, hr = M.G.bone(K.BONE_RIGHT_HAND)
        if hi then
            local P, o = F.P, K.PINCH_OFF_R
            local wi, wj, wk, wr = V.qmul(P[4], P[5], P[6], P[7], hi, hj, hk, hr)
            local ox, oy, oz = V.qrot(wi, wj, wk, wr, o[1], o[2], o[3])
            F.pinchR = { F.palmR[1] + ox, F.palmR[2] + oy, F.palmR[3] + oz }
        end
    end
end

local function handTo(a, b)
    local F = S.F
    local best = nil
    for n = 1, 2 do
        local h = (n == 1) and F.palmR or F.pinchR
        if h then
            local d = dist3(h, a)
            if b then d = math.min(d, dist3(h, b)) end
            if best == nil or d < best then best = d end
        end
    end
    return best
end
M._handTo = handTo

local function linkNearer(d)
    local LB, O = S.F.LB, K.LINK_PORT
    if not LB then return M.G.linkHolds(2) end
    local dp = handTo({ V.apply(LB[1], LB[2], LB[3], LB[4], LB[5], LB[6], LB[7], O.at[1], O.at[2], O.at[3]) })
    return dp ~= nil and dp < O.reach and dp < d
end
M._linkNearer = linkNearer

local function seatIn(pl, hand, H, axis)
    local sx, sy, sz, si, sj, sk, sr = M.G.graspSeat(hand - 1, H[1], H[2], H[3])
    if sx == nil then sx, sy, sz, si, sj, sk, sr = 0, 0, 0, 0, 0, 0, 1 end
    local hold = hand == 1 and S.F.L or S.F.R
    local _, _, _, hi, hj, hk, hr = M.G.bone(hand == 1 and K.BONE_LEFT_HAND or K.BONE_RIGHT_HAND)
    local ppx, _, _, pli, plj, plk, plr = M.G.playerPose(pl)
    if hi and ppx and hold then
        local wi, wj, wk, wr = V.qmul(pli, plj, plk, plr, hi, hj, hk, hr)
        local T = THUMB[hand]
        local tx, ty, tz = V.qrot(wi, wj, wk, wr, T[1], T[2], T[3])
        local _, _, _, qi, qj, qk, qr = toWorld(hold, sx, sy, sz, si, sj, sk, sr)
        local yx, yy, yz = V.qrot(qi, qj, qk, qr, 0, axis, 0)
        if V.dot(yx, yy, yz, tx, ty, tz) < 0 then
            si, sj, sk, sr = V.qmul(si, sj, sk, sr, 0, 0, 1, 0)   -- half a turn about its own Z
        end
    end
    return { sx, sy, sz, si, sj, sk, sr }
end

local function palmSeat()
    local s = K.BOX_SEAT
    say('boxseat', 'the box in the left hand: held at %.4f %.4f %.4f in the hold (K.BOX_SEAT)', s[1], s[2], s[3])
    return { s[1], s[2], s[3], s[4], s[5], s[6], s[7] }
end
M._palmSeat = palmSeat

local function boxWorld()
    local B, L = S.box, S.F.L
    if not (B.attached and B.seat and L) then return nil end
    local s = B.seat
    return toWorld(L, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
end

local function chipWorld()
    local C = S.chip
    if C.owner == 'right' and C.seat and S.F.R then
        local s = C.seat
        return toWorld(S.F.R, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
    end
    if C.owner == 'box' and C.seat and S.F.L then
        local s = C.seat
        return toWorld(S.F.L, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
    end
    if C.owner == 'neck' and C.neck then local n = C.neck; return n[1], n[2], n[3], n[4], n[5], n[6], n[7] end
    return nil
end
M._chipWorld, M._boxWorld = chipWorld, boxWorld

local function at(px, py, pz, qi, qj, qk, qr, x, y, z)
    return { V.apply(px, py, pz, qi, qj, qk, qr, x, y, z) }
end


local function partsOf(T, e, names)
    T.e = e
    T.root = M.G.find(e, 'root')
    T.comp = M.G.find(e, names[1])
    T.compW = M.G.find(e, names[2])
    if T.comp then M.G.prepare(T.comp) end
    if T.compW then M.G.prepare(T.compW, 'RPl_Scene') end
    if names[3] then
        T.inner = M.G.find(e, names[3])
        if T.inner then M.G.prepare(T.inner) end
    end
    T.ready = T.root ~= nil and T.comp ~= nil and (names[3] == nil or T.inner ~= nil)
    return T.ready
end

local function ensure(T, path, names, what)
    if T.ready and T.e and M.G.alive(T.e) then return true end
    if T.ready then
        T.ready, T.e, T.attached, T.owner, T.shown, T.innerOn = false, nil, false, nil, nil, false
        if T.id then M.G.delete(T.id); T.id = nil end
    end
    if T.id == nil then
        if T.tries >= K.SPAWN_TRIES then T.failed = true; return false end
        local P = S.F.P
        if not P then return false end
        T.tries = T.tries + 1
        T.id = M.G.spawn(path, P[1], P[2], P[3] - 0.5, P[4], P[5], P[6], P[7])
        T.spawnAt = S.now
        if T.id == nil then
            say('nospawn' .. what, 'the %s %s could not be spawned (is vrshardbox.archive there?)', what, path)
        end
        return false
    end
    local e = M.G.spawned(T.id)
    if e == nil then
        if S.now - (T.spawnAt or S.now) > K.SPAWN_WAIT then
            say('wait' .. what, 'the %s has not come into the world after %.0f s: spawned again', what, K.SPAWN_WAIT)
            M.G.delete(T.id); T.id = nil
        end
        return false
    end
    if not partsOf(T, e, names) then
        say('parts' .. what, 'the %s entity lacks its parts (%s)', what, table.concat(names, ', '))
        T.failed = true
        return false
    end
    T.tries = 0
    return true
end

local function boxReady(kind)
    local B = S.box
    if not B.path then
        B.kind = kind
        B.path = kind ~= '' and K.BOX_ENT:gsub('%.ent$', '_' .. kind .. '.ent') or K.BOX_ENT
    end
    return ensure(B, B.path, { 'box', 'boxw', 'inner' }, 'box')
end
local function chipReady() return ensure(S.chip, K.CHIP_ENT, { 'chip', 'chipw' }, 'shard') end

local function show(T, want)
    if not T.comp then return end
    if want == 'w' and not T.compW then want = 'h' end
    if T.shown == want then return end
    if want then M.G.toggle(want == 'w' and T.compW or T.comp, true) end
    if T.shown then M.G.toggle(T.shown == 'w' and T.compW or T.comp, false) end
    T.shown = want
end

local function innerShow(on)
    local B = S.box
    if not B.inner or B.innerOn == on then return end
    if on then
        local c, m = K.CHIP_IN_BOX, K.CHIP_MESH
        M.G.setLocal(B.inner, c[1] + m[1], c[2] + m[2], c[3] + m[3], m[4], m[5], m[6], m[7])
    end
    M.G.toggle(B.inner, on)
    B.innerOn = on
end

local function despawnBox()
    local B = S.box
    if B.e and B.attached then M.G.detach(B.e) end
    if B.id then M.G.delete(B.id) end
    S.box = freshBox()
end

local function despawnChip()
    local C = S.chip
    if C.e and (C.owner == 'right' or C.owner == 'box') then M.G.detach(C.e) end
    if C.id then M.G.delete(C.id) end
    S.chip = freshChip()
end

local function chipInBox()
    local C, B, L = S.chip, S.box, S.F.L
    if not (C.ready and C.e and C.root and B.attached and B.seat and L and S.F.slots) then
        innerShow(true)
        return false
    end
    if C.owner == 'box' then return true end
    local s, c = B.seat, K.CHIP_IN_BOX
    local lx, ly, lz = V.apply(s[1], s[2], s[3], s[4], s[5], s[6], s[7], c[1], c[2], c[3])
    local wx, wy, wz, wi, wj, wk, wr = toWorld(L, lx, ly, lz, s[4], s[5], s[6], s[7])
    if C.owner == 'right' then M.G.detach(C.e) end
    C.owner = nil
    M.G.setWorld(C.e, wx, wy, wz, wi, wj, wk, wr)
    if not M.G.attach(C.e, S.F.slots, K.LEFT_HOLD) then
        say('chipbox', 'the shard could not be hung on the left hand beside its box (%s): the box\'s own piece stands in for it',
            K.LEFT_HOLD)
        show(C, nil)
        innerShow(true)
        return false
    end
    C.owner, C.seat = 'box', { lx, ly, lz, s[4], s[5], s[6], s[7] }
    M.G.setLocal(C.root, lx, ly, lz, s[4], s[5], s[6], s[7])
    innerShow(false)
    show(C, S.plane or 'h')
    return true
end

local function chipAway()
    local C = S.chip
    if C.owner ~= 'box' then return end
    if C.e then M.G.detach(C.e) end
    C.owner, C.seat = nil, nil
    show(C, nil)
end

local function planes()
    local want = S.plane
    if want == nil then return end
    local B, C = S.box, S.chip
    if B.attached and B.shown then show(B, want) end
    if C.owner and C.shown then show(C, want) end
end


local function graspStart(side, H, s)
    local g = S.grasp[side]
    M.G.graspBlend(side, g.blend)
    if M.G.graspSet(side, H[1], H[2], H[3], s[1], s[2], s[3], s[4], s[5], s[6], s[7]) then
        g.on, g.target = true, 1
    else
        M.G.graspClear(side)
        g.on, g.blend, g.target = false, 0, 0
    end
end

local function graspStop(side) S.grasp[side].target = 0 end

local function graspFrame(dt)
    for side = 0, 1 do
        local g = S.grasp[side]
        if g.on then
            local rate = g.target > g.blend and (1 / K.GRASP_IN) or (1 / K.GRASP_OUT)
            if g.blend < g.target then g.blend = math.min(g.target, g.blend + rate * dt)
            else g.blend = math.max(g.target, g.blend - rate * dt) end
            if g.blend <= 0.001 and g.target == 0 then
                M.G.graspClear(side)
                g.on, g.blend = false, 0
            else
                M.G.graspBlend(side, g.blend)
            end
        end
    end
end


local function pulse(hand)
    M.G.pulse(hand, K.TICK[1], K.TICK[2])
end

local function boxIn(pl, recovered)
    local B = S.box
    if not B.attached then
        local L = S.F.L
        B.seat = palmSeat() or seatIn(pl, 1, K.BOX_HALF, 1)
        local s = B.seat
        local wx, wy, wz, wi, wj, wk, wr = toWorld(L, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
        M.G.setWorld(B.e, wx, wy, wz, wi, wj, wk, wr)
        if not M.G.attach(B.e, S.F.slots, K.LEFT_HOLD) then
            say('boxattach', 'the box could not be hung on the left hand (%s)', K.LEFT_HOLD)
            return false
        end
        B.attached = true
        M.G.setLocal(B.root, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
        show(B, S.plane or 'h')
        graspStart(0, K.BOX_HALF, s)
    end
    B.gripReady, B.A, B.recovering = false, nil, recovered
    pulse(1)
    if recovered and B.empty then return true end
    B.empty = false
    chipInBox()
    S.ticket, S.name = M.G.ticket(pl), M.G.name(pl)
    S.armed, S.near = false, false
    enter('box', string.format('%d shard(s) waiting: %s', S.pending, S.name))
    return true
end

local function pull(pl, fromBox)
    local C, B = S.chip, S.box
    local s = seatIn(pl, 2, K.CHIP_HALF, -1)
    local R = S.F.R
    local wx, wy, wz, wi, wj, wk, wr = toWorld(R, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
    if C.owner == 'box' then
        M.G.detach(C.e)
        C.owner, C.seat = nil, nil
    end
    M.G.setWorld(C.e, wx, wy, wz, wi, wj, wk, wr)
    if not M.G.attach(C.e, S.F.slots, K.RIGHT_HOLD) then
        say('chipattach', 'the shard could not be hung on the right hand (%s)', K.RIGHT_HOLD)
        chipInBox()                 -- r51: back where it stood
        return false
    end
    C.owner, C.seat = 'right', s
    M.G.setLocal(C.root, s[1], s[2], s[3], s[4], s[5], s[6], s[7])
    show(C, S.plane or 'h')
    graspStart(1, K.CHIP_HALF, s)
    pulse(2)
    return true
end

local function backToBox(why)
    local C, B = S.chip, S.box
    graspStop(1)
    if not (B.attached and chipInBox()) then
        if C.e and C.owner == 'right' then M.G.detach(C.e) end
        C.owner, C.seat = nil, nil
        show(C, nil)
    end
    if B.attached then
        B.empty = false
        B.gripReady, B.A = false, nil
        S.armed, S.near = false, false
        enter('box', why .. ': the shard back in its box')
    else
        enter('idle', why .. ': the shard put away')
    end
end

local function boxAway(why)
    graspStop(0)
    chipAway()
    despawnBox()
    if S.state == 'box' then enter('idle', why .. ': the box put away') else dbg('the box put away: %s', why) end
end

local function letGo(T, hand, def, A, pose)
    graspStop(hand - 1)
    if T.e and (T.attached or T.owner == 'right') then M.G.detach(T.e) end
    show(T, 'w')
    T.attached, T.owner, T.A, T.seat, T.neck = false, nil, nil, nil, nil
    T.justReleased = true
    local sp = Fly.launch(T.e, T.id, def, A, pose, T)
    if A then pulse(hand) end
    dbg('the %s %s at %.1f m/s', def.name, A and 'thrown' or 'dropped', sp)
end

local function throwBox(A, why)
    local B = S.box
    local pose = { boxWorld() }
    if not B.empty then
        chipAway()
        M.G.prepare(B.inner, 'RPl_Scene')
        innerShow(true)
        S.waitBox = B
        enter('idle', 'unopened box put down')
    end
    letGo(B, 1, K.BODY.box, A, pose[1] and pose or nil)
    S.box = freshBox()
    dbg('the box gone: %s', why)
end

local function throwChip(A, why)
    local C = S.chip
    local pose = { chipWorld() }
    letGo(C, 2, K.BODY.chip, A, pose[1] and pose or nil)
    S.chip = freshChip()
    S.armed, S.near = false, false
    enter('idle', why)
end

local function insert(pi)
    local C = S.chip
    local wx, wy, wz, wi, wj, wk, wr = chipWorld()
    graspStop(1)
    if C.e and C.owner == 'right' then M.G.detach(C.e) end
    C.owner = 'neck'
    local P = S.F.ports[pi]
    S.portIndex = pi
    S.seatAnim = { from = { toLocal(P, wx, wy, wz, wi, wj, wk, wr) }, t = 0 }
    C.neck = { wx, wy, wz, wi, wj, wk, wr }
    M.G.setWorld(C.e, wx, wy, wz, wi, wj, wk, wr)
    pulse(2)
    enter('seat', string.format('in at the %s port', P.side))
end

local function neckFrame(dt)
    local C = S.chip
    if C.owner ~= 'neck' or not S.F.ports or not S.portIndex then return end
    local P = S.F.ports[S.portIndex]
    local tx, ty, tz, ti, tj, tk, tr = neckLocal()
    local A = S.seatAnim
    local x, y, z, qi, qj, qk, qr = tx, ty, tz, ti, tj, tk, tr
    if A then
        A.t = math.min(1, A.t + dt / K.SEAT_TIME)
        local u = V.smooth(A.t)
        local f = A.from
        qi, qj, qk, qr = V.qslerp(f[4], f[5], f[6], f[7], ti, tj, tk, tr, u)
        x, y, z = f[1] + (tx - f[1]) * u, f[2] + (ty - f[2]) * u, f[3] + (tz - f[3]) * u
    end
    local wx, wy, wz, wi, wj, wk, wr = toWorld(P, x, y, z, qi, qj, qk, qr)
    C.neck = { wx, wy, wz, wi, wj, wk, wr }
    M.G.setWorld(C.e, wx, wy, wz, wi, wj, wk, wr)
end

local function takeSpent(pl, body)
    local previous = S.chip
    if body then S.chip = body.item end
    if not pull(pl, false) then
        S.chip = previous
        return false
    end
    if body then Fly.reclaim(body) end
    S.chip.A = Fly.tracker()
    S.portIndex, S.seatAnim, S.near = nil, nil, false
    enter('out', body and 'picked up spent shard' or 'pulled out of the neck')
    return true
end

local function track(A, wx, wy, wz, wi, wj, wk, wr)
    local P = S.F.P
    if not (A and wx and P) then return end
    Fly.track(A, Fly._S.clock, { wx, wy, wz }, { wi, wj, wk, wr }, { P[1], P[2], P[3] }, { P[4], P[5], P[6], P[7] })
end


local function pressed(trig)
    if trig == nil then return false end
    if trig < K.FREE then S.armed = true end
    if S.armed and trig >= K.ARM then
        S.armed = false
        return true
    end
    return false
end

local function boxGrip(pl, grip, block)
    local B = S.box
    if not B.attached then return end
    if block or not S.F.L then B.A, B.gripReady = nil, false; return end
    if B.recovering then
        if grip == false then
            B.recovering, B.gripReady = false, true
            pulse(1)
        end
        return
    end
    local wx, wy, wz, wi, wj, wk, wr = boxWorld()
    if B.A then
        track(B.A, wx, wy, wz, wi, wj, wk, wr)
        if grip == false then throwBox(B.A, 'thrown') end
        return
    end
    if grip == false then B.gripReady = true; return end
    if grip == true and B.gripReady and not block then
        B.gripReady = false
        B.A = Fly.tracker()
        track(B.A, wx, wy, wz, wi, wj, wk, wr)
        pulse(1)
    end
end

-- Keep the original drop's identity, expiry and contents until attachment succeeds.
local function closest(def, previous)
    local best, distance = nil, K.GRAB_OUT
    local x, y, z = M.G.raw(def == K.BODY.box and 1 or 2)
    for _, body in ipairs(Fly.bodies()) do
        if body.def == def and body.item then
            local d
            if def == K.BODY.box then
                if S.F.palmL then d = dist3(S.F.palmL, body.c) end
            else
                d = handTo(body.c)
            end
            if x then
                local c = body.c
                d = math.min(d or math.huge, V.len(x - c[1], y - c[2], z - c[3]))
            end
            -- Release happens inside the pickup radius. Re-arm its pulse on exit.
            if d and d >= K.GRAB_OUT then body.item.justReleased = nil end
            if d and d < distance and (d < K.GRAB_IN or previous == body) and M.G.alive(body.e) then
                best, distance = body, d
            end
        end
    end
    return best
end

local function pickup(pl, grip, press, leftFree, rightFree)
    local box, chip
    if leftFree and not S.box.id and S.F.L and not M.G.holds(pl, 1, true) then
        box = closest(K.BODY.box, S.nearBox)
    end
    if rightFree and S.state == 'idle' and not S.chip.id and S.F.R and not M.G.holds(pl, 2, true) then
        chip = closest(K.BODY.chip, S.nearChip)
    end
    if box and not S.nearBox and not box.item.justReleased then pulse(1) end
    if chip and not S.nearChip and not chip.item.justReleased then pulse(2) end
    S.nearBox, S.nearChip = box, chip
    if box and grip and S.gripFree then
        S.box = box.item
        if boxIn(pl, true) then
            Fly.reclaim(box)
            if S.waitBox == S.box then S.waitBox = nil end
            S.nearBox = nil
        else
            S.box = freshBox()
        end
    end
    if chip and press and S.state == 'idle' and takeSpent(pl, chip) then S.nearChip = nil end
end

local function step(pl, dt)
    local F, st = S.F, S.state
    local blocked = M.G.blocked()
    local trig = not blocked and F.R and M.G.trigger() or nil
    if trig == nil then S.armed, S.pressAtPort = false, false end
    local press = pressed(trig)
    local mounted = M.G.mounted(pl)

    if S.heldTrig and trig ~= nil and trig < K.FREE then
        S.heldTrig = false
        if st == 'carry' then pulse(2) end
    end

    local leftBusy = M.G.holds(pl, 1, false) or M.G.onWheel(1)
    local rightBusy = M.G.holds(pl, 2, false) or M.G.onWheel(2)
    local linkHas = M.G.linkHolds(2)
    local rightTaken = rightBusy or linkHas
    local linkWaits = M.G.linkState() == 'ready'
    local boxTaken = rightBusy or (linkHas and not linkWaits)
    if F.L then S.leftLost = nil else S.leftLost = S.leftLost or S.now end
    if F.R then S.rightLost = nil else S.rightLost = S.rightLost or S.now end
    local leftGone = S.leftLost ~= nil and S.now - S.leftLost > 1.0
    local rightGone = S.rightLost ~= nil and S.now - S.rightLost > 1.0

    if S.box.attached then
        if S.box.empty then
            if leftBusy or leftGone then throwBox(nil, 'the left hand took something else') end
        elseif leftBusy or leftGone or mounted then
            boxAway(mounted and 'V in a vehicle' or 'the left hand took something else')
        end
    end
    local grip = nil
    if not blocked then grip = M.G.gripLeft() end
    if S.waitBox and not S.waitBox.id then S.waitBox = nil end
    if Fly.count() > 0 then
        pickup(pl, grip, press, not (blocked or mounted or leftBusy), not (blocked or mounted or rightTaken))
    else
        S.nearBox, S.nearChip = nil, nil
    end
    S.gripFree = grip == false and not mounted
    boxGrip(pl, grip, blocked or mounted)
    if S.state ~= st then return end

    if st == 'idle' then
        S.near = false
        local B = S.box
        local wait = S.pendingSince and S.now - S.pendingSince >= K.FIRST_AFTER
        if S.pending > 0 and wait and not S.waitBox and not blocked and not mounted and not S.off and F.L and F.P then
            -- Reuse an empty case only when the next item has the same artwork.
            local kind = M.G.case(pl)
            if not kind or kind == '' then return end
            if B.kind and B.kind ~= kind then
                despawnBox()
                B = S.box
            end
            if B.attached and B.empty then
                if chipReady() then boxIn(pl) end
            elseif not B.attached and not leftBusy and not M.G.holds(pl, 1, true) then
                local okB, okC = boxReady(kind), chipReady()
                if okB and okC then boxIn(pl) end
            end
            if S.box.failed or S.chip.failed then
                S.off = true
                local n = M.G.stop(pl)
                say('off', 'the box or the shard cannot be shown (vrshardbox.archive?): every shard is given '
                    .. 'as the game gives it from now on (%d given now)', n or 0)
                despawnBox(); despawnChip()
            end
        end
    elseif st == 'box' then
        if S.pending <= 0 then
            boxAway('the game holds no shard any more (used from the backpack, sold, dropped)')
        elseif not S.box.attached then
            chipAway()
            enter('idle', 'no box')
        else
            local C = S.chip
            if C.owner == 'box' and not (C.e and M.G.alive(C.e)) then C.owner, C.seat = nil, nil end
            if C.owner ~= 'box' and not S.box.innerOn and chipReady() then chipInBox() end
            local bx, by, bz, bi, bj, bk, br = boxWorld()
            local near = false
            if bx and not boxTaken and not blocked and not mounted then
                local c = K.CHIP_IN_BOX
                local head = at(bx, by, bz, bi, bj, bk, br, c[1], c[2] + K.CHIP_HEAD, c[3])
                local d = handTo(head, at(bx, by, bz, bi, bj, bk, br, c[1], c[2], c[3]))
                near = d ~= nil and d < (S.near and K.GRAB_OUT or K.GRAB_IN)
                if near and linkWaits and linkNearer(d) then near = false end
            end
            if near and not S.near then pulse(2) end
            S.near = near
            if near and press and F.R and chipReady() then
                if pull(pl, true) then
                    S.box.empty = true
                        innerShow(false)
                    pulse(1)
                    S.heldTrig = true
                    S.near, S.atPort, S.pressAtPort = false, false, false
                    enter('carry', 'pulled out of the box')
                end
            end
        end
    elseif st == 'carry' then
        if rightBusy or rightGone then
            backToBox(rightGone and 'the right hand is not tracked' or 'the right hand took something else')
        else
            local wx, wy, wz = chipWorld()
            local best, bestD = nil, 1e9
            if wx and F.ports and F.head then
                local H = F.head
                local ahead = (wx - H[1]) * H[4] + (wy - H[2]) * H[5]
                if ahead < K.FACE then
                    for i, P in ipairs(F.ports) do
                        local d = dist3({ wx, wy, wz }, P)
                        if d < bestD then best, bestD = i, d end
                    end
                end
            end
            local atPort = best ~= nil and bestD < (S.atPort and K.PORT_LEAVE or K.PORT_NEAR)
            if atPort and not S.atPort then pulse(2) end
            if not atPort or mounted then S.pressAtPort = false end
            S.atPort = atPort
            if atPort and press and not mounted and not S.heldTrig then
                S.pressAtPort = true
                pulse(2)
            elseif S.pressAtPort and trig ~= nil and trig < K.FREE and atPort then
                S.pressAtPort = false
                insert(best)
            end
        end
    elseif st == 'seat' then
        if S.seatAnim and S.seatAnim.t >= 1 then
            S.seatAnim = nil
            local name = S.name ~= '' and S.name or 'Shard'
            S.load = { t = 0, bar = M.G.barShow(pl, name), done = false, doneAt = nil, given = false }
            enter('load', 'loading ' .. name)
        end
    elseif st == 'load' then
        local L = S.load
        if not L.done then
            L.t = L.t + dt
            if L.bar then M.G.barProgress(pl, math.min(0.97, L.t / K.LOAD_TIME)) end
            if L.t >= K.LOAD_TIME then
                L.done, L.doneAt = true, S.now
                L.given = S.ticket == M.G.ticket(pl) and M.G.apply(pl, S.ticket)
                if L.given then
                    S.given = S.given + 1
                    S.pending = math.max(0, S.pending - 1)     -- not offered again before the next poll says so
                    if L.bar then M.G.barProgress(pl, 1.0) end
                    M.G.pulse(1, K.DONE[1], K.DONE[2])
                    M.G.pulse(2, K.DONE[1], K.DONE[2])
                    note('given: %s', S.name)
                else
                    say(nil, 'the game had no shard to give after all (%s)', S.name)
                    pulse(2)
                end
            end
        elseif S.now - L.doneAt >= K.BAR_DONE then
            if L.bar then M.G.barHide(pl, L.given and 1.0 or 0.0) end
            S.load = nil
            S.armed, S.near = false, false
            enter('spent', L.given and 'loaded' or 'loaded nothing')
        end
    elseif st == 'spent' then
        local wx, wy, wz, wi, wj, wk, wr = chipWorld()
        local near = false
        if wx and not rightTaken and not blocked then
            local d = handTo(at(wx, wy, wz, wi, wj, wk, wr, 0, K.CHIP_HEAD, 0), { wx, wy, wz })
            near = d ~= nil and d < (S.near and K.GRAB_OUT or K.GRAB_IN)
        end
        if near and not S.near then pulse(2) end
        S.near = near
        if near and press and F.R then takeSpent(pl) end
    elseif st == 'out' or st == 'kept' or st == 'toss' then
        local C = S.chip
        if rightBusy or rightGone then
            throwChip(nil, 'dropped: the right hand took something else')
        elseif not blocked then
            local wx, wy, wz, wi, wj, wk, wr = chipWorld()
            track(C.A, wx, wy, wz, wi, wj, wk, wr)
            local free = trig ~= nil and trig < K.FREE
            if st == 'out' then
                if free then
                    pulse(2)
                    enter('kept', 'the trigger released: the shard stays in the hand')
                end
            elseif st == 'kept' then
                if press then
                    pulse(2)
                    enter('toss', 'the trigger pressed with the shard in the hand')
                end
            elseif free then
                throwChip(C.A, 'thrown')
            end
        end
    end
end

function M.lost(why)
    if S.load and S.load.bar and S.pl then M.G.barHide(S.pl, 0) end
    for side = 0, 1 do if S.grasp[side].on then M.G.graspClear(side) end end
    despawnBox()
    despawnChip()
    Fly.clear()
    if why then note('let go: %s', why) end
    local off = S.off
    S = fresh()
    S.off = off
end

local lastPlayer = nil      -- kept through M.lost: the player the game holds the shards on

function M.stop()
    local pl = lastPlayer
    pcall(function() pl = M.G.player() or pl end)
    if pl then M.G.stop(pl) end
    M.lost('stopped')
    S.off = true
end

function M.tick(dt)
    dt = math.max(0, math.min(0.1, dt or 0.016))
    local pl = M.G.player()
    if pl == nil then
        if S.state ~= 'idle' or S.box.id or S.chip.id or Fly.count() > 0 then M.lost('no player (a load, the main menu)') end
        S.key, lastPlayer = nil, nil
        S.beats = nil
        return
    end
    local key = M.G.playerKey(pl)
    if S.key ~= nil and S.key ~= key then M.lost('a new player (a save loaded)') end
    if S.key ~= key then S.adopted = false end
    S.key, S.pl = key, pl
    lastPlayer = pl
    local paused = M.G.paused()
    if not paused then S.now = S.now + dt end
    if not S.off then
        local lacks = M.G.lacks()
        if lacks then
            S.off = true
            local n = M.G.stop(pl)
            say('off', 'the plugin has no %s: the box and the shard cannot be shown, and every shard is given as the '
                .. 'game gives it from now on (%d given now)', lacks, n or 0)
        end
    end
    if not S.off then
        local _, beats = M.G.beat(pl)
        if beats ~= nil and S.beats ~= nil and beats <= S.beats then
            M.lost('a new player (a save loaded)')
            S.key, S.pl = key, pl
        end
        S.beats = beats
        if not S.adopted then
            S.adopted = true
            local n = M.G.adopt(pl)
            if n > 0 then say(nil, '%d shard(s) left unslotted in the inventory (a save) are held for the hand again', n) end
            local strays = M.G.strays(pl)
            if strays ~= '' then
                say(nil, 'shard items in the inventory that were never held for the hand are left as they are: %s', strays)
            end
        end
    end
    if S.now - S.pollAt >= K.POLL or S.now < S.pollAt then
        S.pollAt = S.now
        local n = S.off and 0 or M.G.pending(pl)
        if n > 0 and S.pending <= 0 then S.pendingSince = S.now end
        if n <= 0 then S.pendingSince = nil end
        S.pending = math.max(n, 0)
    end
    local quiet = S.state == 'idle' and S.pending <= 0 and not S.box.attached and not S.grasp[0].on
                  and not S.grasp[1].on and Fly.count() == 0
    if not quiet then
        poses(pl)
        S.plane = M.G.plane(pl, S.now)          -- r51: how the hands are drawn now
        if not paused then step(pl, dt) end
        planes()
        neckFrame(paused and 0 or dt)
        graspFrame(paused and 0 or dt)
        if S.state == 'load' then M.G.hud(1 + 2)
        elseif S.state == 'carry' or S.state == 'out' or S.state == 'kept' or S.state == 'toss' then M.G.hud(2) end
        local P = S.F.P
        Fly.tick(dt, paused, P and P[1], P and P[2], P and P[3], M.G.mounted(pl))
    end
end

function M.holds(hand)
    if hand == 1 then return S.box.attached or S.nearBox ~= nil end
    local st = S.state
    return S.nearChip ~= nil or st == 'carry' or st == 'seat' or st == 'out' or st == 'kept' or st == 'toss'
           or ((st == 'box' or st == 'spent') and S.near)
end

function M.state() return S.off and 'off' or S.state end
function M._S() return S end

function M.init()
    M.G.deleteTagged()
end

return M
