-- Run from the repository root with Lua 5.1+.
package.path = 'edition/core/bin/x64/plugins/cyber_engine_tweaks/mods/VRShardBox/?.lua;' .. package.path
local unpack = table.unpack or unpack
local M = require('shard/shard')
local K = require('shard/config')
local F = M.Fly
local dt, trigger, grip, menu, pending, serial, count, nextID, fail
local left, right, ticks, deleted, taken
local function noop() end
local G = setmetatable({
    player = function() return 1 end, playerKey = function() return 1 end,
    adopt = function() return 0 end, strays = function() return '' end,
    pending = function() return pending end, name = function() return 'Probe' end,
    case = function() return serial == 1 and 'message' or 'money' end,
    ticket = function() return serial end,
    apply = function(_, ticket)
        assert(ticket == serial and pending > 0)
        pending, count, serial = pending - 1, count + 1, serial + 1
        return true
    end,
    head = function() return 0, 0, 1.7, 0, 1 end,
    playerPose = function() return 0, 0, 0, 0, 0, 0, 1 end,
    slots = function() return true end,
    slotPose = function(_, name)
        local h = name == K.LEFT_HOLD and left or name == K.RIGHT_HOLD and right
        if h then return h[1], h[2], h[3], 0, 0, 0, 1 end
    end,
    palm = function(hand)
        local h = hand == 1 and left or right
        return h[1], h[2], math.max(h[3], 0.72) -- arm solve clamps the hand above the floor
    end,
    raw = function(hand) return unpack(hand == 1 and left or right, 1, 3) end,
    spawn = function() nextID = nextID + 1; return nextID end,
    spawned = function(id) return id end, find = function(_, name) return name end,
    delete = function(id) assert(not deleted[id]); deleted[id] = true end,
    alive = function(id) return not deleted[id] end,
    attach = function(id) assert(not deleted[id]); return not fail end,
    blocked = function() return menu end, holds = function(_, h) return taken == h end,
    pulse = function(hand, amp, ms)
        assert(ms <= 70 and amp > 0 and amp <= 1)
        ticks[hand] = ticks[hand] + 1
    end,
    trigger = function() return trigger end, gripLeft = function() return grip end,
}, { __index = function() return noop end })
M.G, F.G = G, G
local function frame(n)
    for _ = 1, n or 1 do M.tick(dt) end
end
local function check(state)
    assert(M.state() == state, 'expected ' .. state .. ', saw ' .. M.state())
end
local function edge(hand, state)
    local before = ticks[hand]
    frame()
    check(state)
    assert(ticks[hand] == before + 1, state .. ' needs one pulse on hand ' .. hand)
end
local function start(hz)
    M.lost()
    dt, trigger, grip, menu, pending, serial, count, nextID = 1/hz, 0, false, false, 1, 1, 0, 0
    left, right, ticks, deleted = {-.2,.4,1}, {.3,.4,1}, {0,0}, {}
    frame(hz)
    check('box')
end
local function take()
    right = {M._chipWorld()}
    edge(2, 'box')
    local n = ticks[2]
    frame(10)
    assert(ticks[2] == n)
    trigger = 1; edge(2, 'carry')
    trigger = 0; edge(2, 'carry')
end
local function insert()
    right = M._S().F.ports[2]
    edge(2, 'carry')
    trigger = 1; edge(2, 'carry')
    trigger = 0; edge(2, 'seat')
    right = {.25,.35,1}
end
local function dropBox(state)
    grip = true; edge(1, state)
    assert(M.holds(1))
    grip = false; edge(1, state == 'box' and 'idle' or state)
    assert(not M.holds(1))
end
local function dropChip()
    trigger = 0; edge(2, 'kept')
    trigger = nil; frame(); check('kept')
    trigger = 1; frame(); check('kept') -- tracking resumed with trigger already down
    trigger = 0; frame()
    trigger = 1; edge(2, 'toss')
    trigger = nil; frame(); check('toss')
    trigger = 0; edge(2, 'idle')
    local n = ticks[2]
    frame()
    assert(ticks[2] == n, 'a release cannot also be a fresh approach')
end
local function body(def)
    for _, b in ipairs(F.bodies()) do if b.def == def then return b end end
    error('missing ' .. def.name)
end
local function retrieveBox(state)
    local b = body(K.BODY.box)
    left = b.c
    frame(2)
    grip = true; edge(1, state)
    assert(M._S().box.id == b.id)
    grip = false; edge(1, state)
    left = {-.2,.4,1}
    frame()
    assert(M.holds(1))
end
for _, hz in ipairs({30, 72, 120, 144}) do
    start(hz)
    assert(M._S().box.path:match('_message%.ent$'))
    dropBox('box')
    frame(2*hz); check('idle')
    retrieveBox('box')
    take()
    dropBox('carry')
    insert()
    frame(hz)
    check('load')
    local n = ticks[2]
    frame(hz)
    assert(count == 0 and ticks[2] == n)
    frame(2*hz); check('spent')
    assert(count == 1)
    right = {M._chipWorld()}
    edge(2, 'spent')
    trigger = 1; edge(2, 'out')
    right = {.2,.4,1}
    frame(3)
    dropChip()
    frame(2*hz)
    local b = body(K.BODY.chip)
    right = b.c
    taken = 2; frame(2)
    trigger = 1; frame(); check('idle')
    trigger, taken = 0, nil; frame()
    fail, trigger = true, 1; frame(); check('idle')
    fail, trigger = false, 0; frame()
    trigger = 1; edge(2, 'out')
    assert(M._S().chip.id == b.id)
    dropChip()
    retrieveBox('idle')
    assert(M._S().box.empty)
    dropBox('idle')
    frame(math.ceil((K.LIFE+1)*hz))
    assert(F.count() == 0 and count == 1 and deleted[1] and deleted[2])
    start(hz)
    take()
    insert()
    serial = serial+1 -- first reward spent externally, next must not be redeemed
    frame(4*hz)
    assert(count == 0)
    right = {M._chipWorld()}
    edge(2, 'spent')
    trigger = 1; edge(2, 'out')
    right = {.2,.4,1}
    dropChip()
    frame(hz); check('box')
    assert(M._S().box.path:match('_money%.ent$'))
    start(hz)
    dropBox('box')
    frame(math.ceil((K.LIFE+2)*hz))
    check('box')
    assert(F.count() == 0 and count == 0 and pending == 1)
end
M.lost()
-- A very short sweep can miss a thin floor. The vertical survey still sees it.
-- A real drop beyond a ledge must remain open.
local function groundTest(kind, hz, ledge)
    local def = K.BODY[kind]
    G.ray = function(x, _, _, _, _, z2)
        if z2 < -1 then
            return {x, 0, ledge and x > .25 and -5 or 0}, {0, 0, 1}
        end
    end
    F.launch(101, 101, def, nil, {.4, 0, 1.3, 0, 0, 0, 1})
    local b = F.bodies()[1]
    for _ = 1, hz*2 do F.tick(1/hz, false, 0, 0, 0, false) end
    if ledge then
        assert(b.c[3] < -1, 'held up over a ledge')
    else
        assert(b.settled and math.abs(b.c[3] - def.flat) < .001, 'missed the measured floor')
    end
    F.clear()
    deleted[101] = nil
end
for _, hz in ipairs({30, 72, 90, 120, 144}) do
    for _, kind in ipairs({'box', 'chip'}) do
        groundTest(kind, hz, false)
        groundTest(kind, hz, true)
    end
end
print('shard handling passed')
