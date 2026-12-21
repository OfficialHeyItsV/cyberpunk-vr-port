local K = require('shard/config')
local V = require('shard/vec')

local G = {}
local told = {}

function G.log(fmt, ...)
    if not (G.loud and G.loud()) then return end     -- LOG-03: only with the port's DEBUG (G.loud)
    local ok, msg = pcall(string.format, fmt, ...)
    msg = ok and msg or tostring(fmt)
    pcall(function() spdlog.info('[VRShard] ' .. msg) end)
end

function G.fail(fmt, ...)
    local ok, msg = pcall(string.format, fmt, ...)
    msg = ok and msg or tostring(fmt)
    pcall(function() spdlog.info('[VRShard] ' .. msg) end)
end

local function once(key, fmt, ...)
    if told[key] then return end
    told[key] = true
    G.fail(fmt, ...)     -- LOG-03: what is missing is written with DEBUG off too
end
G.once = once

local NATIVE = {
    GetVRSharedSlot  = function() return Game.GetVRSharedSlot end,
    SetVRHapticPulse = function() return Game.SetVRHapticPulse end,
    VRAttachToSlot   = function() return Game.VRAttachToSlot end,
    VRBoneModelPos   = function() return Game.VRBoneModelPos end,
    VRBoneModelRot   = function() return Game.VRBoneModelRot end,
    VRCamModelPos    = function() return Game.VRCamModelPos end,
    VRDetachFromSlot = function() return Game.VRDetachFromSlot end,
    VRGraspBlend     = function() return Game.VRGraspBlend end,
    VRGraspClear     = function() return Game.VRGraspClear end,
    VRGraspSeat      = function() return Game.VRGraspSeat end,
    VRGraspSet       = function() return Game.VRGraspSet end,
    VRHandClaim      = function() return Game.VRHandClaim end,        -- r59 (RCH-01): s5's claim on a hand
    VRHandHolds      = function() return Game.VRHandHolds end,
    VRLinkHud        = function() return Game.VRLinkHud end,
    VRHandRawWorld   = function() return Game.VRHandRawWorld end,
    VRPalmWorldPos   = function() return Game.VRPalmWorldPos end,
}
local known = {}
local function has(name)
    if known[name] ~= nil then return known[name] end
    local get = NATIVE[name]
    if get == nil then return false end
    local ok, f = pcall(get)
    known[name] = ok and type(f) == 'function'
    return known[name]
end

function G.lacks()
    if not has('GetVRSharedSlot') then return 'GetVRSharedSlot' end
    if not has('VRAttachToSlot') then return 'VRAttachToSlot' end
    return nil
end


local dbgAt, dbg = -1, false
function G.debug(now)
    if now - dbgAt > 0.25 or now < dbgAt then
        dbgAt = now
        local ok, v = false, nil
        if has('GetVRSharedSlot') then ok, v = pcall(Game.GetVRSharedSlot, K.DEBUG_SLOT) end
        dbg = ok and type(v) == 'number' and v > 0.5
    end
    return dbg
end

function G.loud()
    local ok, v = false, nil
    if has('GetVRSharedSlot') then ok, v = pcall(Game.GetVRSharedSlot, K.DEBUG_SLOT) end
    return ok and type(v) == 'number' and v > 0.5
end

function G.paused()
    local ok, p = pcall(function()
        local r = Game.GetSystemRequestsHandler()
        return r:IsPreGame() or r:IsGamePaused()
    end)
    return ok and p == true
end

function G.blocked()
    if G.paused() then return true end
    if has('GetVRSharedSlot') then
        local okM, v = pcall(Game.GetVRSharedSlot, K.MENU_SLOT)
        if okM and type(v) == 'number' and v > 0.5 then return true end
    end
    return false
end

function G.trigger()
    if not has('GetVRSharedSlot') then return nil end
    local ok, v = pcall(Game.GetVRSharedSlot, K.RIGHT_TRIGGER_SLOT)
    if not ok or type(v) ~= 'number' or not (v >= 0.0 and v <= 1.0) then return nil end
    return v
end

function G.gripLeft()
    if not has('GetVRSharedSlot') then return nil end
    local ok, v = pcall(Game.GetVRSharedSlot, K.LEFT_GRIP_SLOT)
    if not ok or type(v) ~= 'number' or not (v >= 0.0 and v <= 1.0) then return nil end
    return v > 0.5
end

function G.mounted(pl)
    local ok, yes = pcall(function() return Game.GetMountedVehicle(pl) ~= nil end)
    return ok and yes == true
end

function G.onWheel(hand)
    if not has('GetVRSharedSlot') then return false end
    local ok, v = pcall(Game.GetVRSharedSlot, K.WHEEL_SLOT)
    if not ok or type(v) ~= 'number' then return false end
    local m = math.floor(v + 0.5)
    if hand == 2 then return m % 2 == 1 end
    return math.floor(m / 2) % 2 == 1
end

local linkMod = nil
function G.linkHolds(hand)
    if linkMod == nil then
        local ok, m = pcall(function() return GetMod('VRLink') end)      -- r59: the link add-on's new name
        if not ok or type(m) ~= 'table' or type(m.holds) ~= 'function' then return false end
        linkMod = m
    end
    local ok, yes = pcall(linkMod.holds, hand)
    return ok and yes == true
end


function G.linkState()
    if linkMod == nil then G.linkHolds(2) end
    if linkMod == nil or type(linkMod.state) ~= 'function' then return nil end
    local ok, st = pcall(linkMod.state)
    if ok and type(st) == 'string' then return st end
    return nil
end

function G.player()
    local pl = nil
    pcall(function() pl = Game.GetPlayer() end)
    if pl == nil then return nil end
    local ok, yes = pcall(function() return IsDefined(pl) end)
    if not (ok and yes) then return nil end
    return pl
end

function G.playerKey(pl)
    local key = nil
    pcall(function() key = tostring(pl:GetEntityID().hash) end)
    return key or 'player'
end

local SLOTS_CN = nil
local scanned, scannedFor, scannedAt = nil, nil, -1e9
function G.slots(pl)
    SLOTS_CN = SLOTS_CN or CName.new('ItemAttachmentSlots')
    local c = nil
    pcall(function() c = pl:FindComponentByName(SLOTS_CN) end)
    if c ~= nil then return c end
    local key, now = G.playerKey(pl), os.clock()     -- r50: tostring(pl) is another one on every call
    if scannedFor == key and now - scannedAt < 1.0 then return scanned end
    scanned, scannedFor, scannedAt = nil, key, now
    pcall(function()
        local cs = Game.VREntityComponents(pl)
        for i = 1, #cs do
            if tostring(cs[i]:GetName()):find('ItemAttachmentSlots') then scanned = cs[i]; break end
        end
    end)
    local say = scanned and G.log or G.fail
    if not told.slotscan then told.slotscan = true; say('the player\'s ItemAttachmentSlots: not by its name; %s among its components',
         scanned and 'found' or 'not found either')
    end
    return scanned
end

local slotCN = {}
function G.slotPose(slots, name)
    if slots == nil then return nil end
    local cn = slotCN[name]
    if not cn then cn = CName.new(name); slotCN[name] = cn end
    local ok, found, tr = pcall(function() return slots:GetSlotTransform(cn) end)
    if not (ok and found and tr) then return nil end
    local p, q = WorldPosition.ToVector4(tr.Position), tr.Orientation
    return p.x, p.y, p.z, q.i, q.j, q.k, q.r
end

function G.playerPose(pl)
    local ok, p, q = pcall(function() return pl:GetWorldPosition(), pl:GetWorldOrientation() end)
    if not (ok and p and q) then return nil end
    return p.x, p.y, p.z, q.i, q.j, q.k, q.r
end

function G.bone(idx)
    if not (has('VRBoneModelPos') and has('VRBoneModelRot')) then return nil end
    local ok, p, q = pcall(function() return Game.VRBoneModelPos(idx), Game.VRBoneModelRot(idx) end)
    if not (ok and p and q) then return nil end
    if p.w ~= nil and p.w < 0.5 and p.x == 0 and p.y == 0 and p.z == 0 then return nil end
    return p.x, p.y, p.z, q.i, q.j, q.k, q.r
end

function G.palm(hand)
    if not has('VRPalmWorldPos') then return nil end
    local ok, p = pcall(Game.VRPalmWorldPos, hand - 1)
    if not (ok and p) then return nil end
    if p.w ~= nil and p.w < 0.5 then return nil end
    return p.x, p.y, p.z
end

-- A tracked controller can reach the floor even when the arm solve limits the palm.
function G.raw(hand)
    if not has('VRHandRawWorld') then return nil end
    local ok, p = pcall(Game.VRHandRawWorld, hand - 1)
    if ok and p and p.w >= 0.5 then return p.x, p.y, p.z end
end

function G.head(pl)
    local hx, hy, hz = nil, nil, nil
    if has('VRCamModelPos') then
        pcall(function()
            local c = Game.VRCamModelPos()
            if c ~= nil and c.w >= 0.5 then
                local p, q = pl:GetWorldPosition(), pl:GetWorldOrientation()
                local x, y, z = V.qrot(q.i, q.j, q.k, q.r, c.x, c.y, c.z)
                hx, hy, hz = p.x + x, p.y + y, p.z + z
            end
        end)
    end
    local fx, fy = nil, nil
    pcall(function()
        local cam = Game.GetCameraSystem()
        local f = cam:GetActiveCameraForward()
        fx, fy = f.x, f.y
        if hx == nil then
            local a, b = cam:GetActiveCameraWorldTransform()
            local tr = (a == nil or type(a) == 'boolean') and b or a
            hx, hy, hz = tr.position.x, tr.position.y, tr.position.z
        end
    end)
    if fx == nil or fx ~= fx or (fx * fx + fy * fy) < 0.04 then
        pcall(function()
            local w = pl:GetWorldForward()
            fx, fy = w.x, w.y
        end)
    end
    if hx == nil or hx ~= hx or fx == nil then return nil end
    local n = math.sqrt(fx * fx + fy * fy)
    if n < 1e-3 then return nil end
    return hx, hy, hz, fx / n, fy / n
end

local claimed = { false, false }
function G.claim(hand, on)
    if on then
        claimed[hand] = has('VRHandClaim') and pcall(Game.VRHandClaim, hand - 1, true) or false
    elseif claimed[hand] then
        claimed[hand] = false
        if not G.linkHolds(hand) then pcall(Game.VRHandClaim, hand - 1, false) end
    end
end

local weaponSlots = nil
function G.holds(pl, hand, port)
    if port and has('VRHandHolds') and not claimed[hand] then
        local ok, yes = pcall(Game.VRHandHolds, hand - 1)
        if ok and yes == true then return true end
    end
    weaponSlots = weaponSlots or { TweakDBID.new('AttachmentSlots.WeaponLeft'), TweakDBID.new('AttachmentSlots.WeaponRight') }
    local item = nil
    pcall(function() item = Game.GetTransactionSystem():GetItemInSlot(pl, weaponSlots[hand]) end)
    if item == nil then return false end
    local free = false
    pcall(function()
        local id = item:GetItemID()
        free = WeaponObject.IsOfType(id, gamedataItemType.Wea_Fists) or WeaponObject.IsOfType(id, gamedataItemType.Cyb_StrongArms)
    end)
    return not free
end

local planeAt, planeIs = nil, 'w'
function G.plane(pl, now)
    if planeAt ~= nil and now >= planeAt and now - planeAt < 0.2 then return planeIs end
    planeAt = now
    weaponSlots = weaponSlots or { TweakDBID.new('AttachmentSlots.WeaponLeft'), TweakDBID.new('AttachmentSlots.WeaponRight') }
    local yes = false
    pcall(function()
        local ts = Game.GetTransactionSystem()
        yes = IsDefined(ts:GetItemInSlot(pl, weaponSlots[1])) or IsDefined(ts:GetItemInSlot(pl, weaponSlots[2]))
    end)
    planeIs = (yes == true) and 'h' or 'w'
    return planeIs
end


function G.beat(pl)
    local n = nil
    local ok, err = pcall(function() n = pl:VRShardBeat() end)
    if not ok then once('noreds', 'the player does not answer VRShardBeat (vrport_shard.reds not compiled?): %s', tostring(err)) end
    return ok, (type(n) == 'number') and n or nil
end

function G.strays(pl)
    local ok, s = pcall(function() return pl:VRShardStrays() end)
    if not ok or type(s) ~= 'string' then return '' end
    return s
end

function G.pending(pl)
    local ok, n = pcall(function() return pl:VRShardPending() end)
    if not ok or type(n) ~= 'number' then return -1 end
    return n
end

function G.name(pl)
    local ok, s = pcall(function() return pl:VRShardName() end)
    if not ok or type(s) ~= 'string' then return '' end
    return s
end

function G.case(pl)
    return pl:VRShardCase()
end

function G.ticket(pl)
    return pl:VRShardTicket()
end

function G.apply(pl, ticket)
    local ok, yes = pcall(function() return pl:VRShardLoad(ticket) end)
    if not ok then G.fail('VRShardLoad failed: %s', tostring(yes)) end
    return ok and yes == true
end

function G.stop(pl)
    local ok, n = pcall(function() return pl:VRShardStop() end)
    return ok and n or 0
end

function G.adopt(pl)
    local ok, n = pcall(function() return pl:VRShardAdopt() end)
    return ok and type(n) == 'number' and n or 0
end


function G.barShow(pl, header)
    local ok, yes = pcall(function() return pl:VRShardBarShow(header) end)
    return ok and yes == true
end
function G.barProgress(pl, p) pcall(function() pl:VRShardBarProgress(p) end) end
function G.barHide(pl, p) pcall(function() pl:VRShardBarHide(p) end) end

function G.hud(mode)
    if not has('VRLinkHud') then return false end
    return pcall(Game.VRLinkHud, mode)
end


function G.spawn(path, px, py, pz, qi, qj, qk, qr)
    local ok, id = pcall(function()
        return Game.VRSpawnTemplate(path, CName.new(''), Vector4.new(px, py, pz, 1), Quaternion.new(qi, qj, qk, qr),
                                    { CName.new(K.TAG) })
    end)
    if not ok then G.fail('spawn of %s failed: %s', path, tostring(id)); return nil end
    if id == nil then return nil end
    local none = false
    pcall(function() none = id.hash == 0 end)
    if none then return nil end
    return id
end

function G.alive(e)
    local ok, yes = pcall(function() return IsDefined(e) and e:IsAttached() end)
    return ok and yes == true
end

function G.spawned(id)
    local e = nil
    pcall(function() e = Game.VRSpawnedEntity(id) end)
    if e == nil then pcall(function() e = Game.FindEntityByID(id) end) end
    if e ~= nil and G.alive(e) then return e end
    return nil
end

function G.delete(id) if id ~= nil then pcall(function() Game.VRSpawnDelete(id) end) end end
function G.deleteTagged() pcall(function() Game.VRSpawnDeleteTagged(CName.new(K.TAG)) end) end

local compCN = {}
function G.find(e, name)
    local cn = compCN[name]
    if not cn then cn = CName.new(name); compCN[name] = cn end
    local c = nil
    pcall(function() c = e:FindComponentByName(cn) end)
    return c
end

function G.attach(e, slots, slot)
    if not has('VRAttachToSlot') then once('noattach', 'no VRAttachToSlot: the box and the shard cannot hang from the hands'); return false end
    local ok, done = pcall(Game.VRAttachToSlot, e, slots, CName.new(slot))
    return ok and done == true
end

function G.detach(e)
    if not has('VRDetachFromSlot') then return false end
    local ok, done = pcall(Game.VRDetachFromSlot, e)
    return ok and done == true
end

function G.setLocal(c, px, py, pz, qi, qj, qk, qr)
    return pcall(function() c:SetLocalTransform(Vector4.new(px, py, pz, 1), Quaternion.new(qi, qj, qk, qr)) end)
end

function G.setWorld(e, px, py, pz, qi, qj, qk, qr)
    return pcall(function()
        local tr = WorldTransform.new()
        tr:SetPosition(Vector4.new(px, py, pz, 1.0))
        tr:SetOrientation(Quaternion.new(qi, qj, qk, qr))
        Game.VREntitySetWorldTransform(e, tr)
    end)
end

function G.toggle(c, on) pcall(function() c:Toggle(on) end) end

function G.prepare(c, plane)
    local nm = plane or 'RPl_Weapon'
    if not pcall(function() c.renderingPlane = Enum.new('ERenderingPlane', nm) end) then
        pcall(function() c.renderingPlane = nm end)
    end
    pcall(function() c.forceLODLevel = 0 end)
end


function G.graspSeat(side, hx, hy, hz, px, py, pz, qi, qj, qk, qr)
    if not has('VRGraspSeat') then return nil end
    local ok, t = pcall(Game.VRGraspSeat, side, 0, hx, hy, hz, Vector4.new(px or 0, py or 0, pz or 0, 1),
                        Quaternion.new(qi or 0, qj or 0, qk or 0, qr or 1))
    if not (ok and t ~= nil) then return nil end
    local p, q = t.position, t.orientation
    if p == nil or q == nil or (p.w ~= nil and p.w < 0.5) then return nil end
    return p.x, p.y, p.z, q.i, q.j, q.k, q.r
end

function G.graspSet(side, hx, hy, hz, px, py, pz, qi, qj, qk, qr)
    if not (has('VRGraspSet') and has('VRGraspBlend')) then return false end
    local ok, done = pcall(Game.VRGraspSet, side, 0, hx, hy, hz, Vector4.new(px, py, pz, 1), Quaternion.new(qi, qj, qk, qr))
    return ok and done ~= false
end

function G.graspBlend(side, b) if has('VRGraspBlend') then pcall(Game.VRGraspBlend, side, b) end end
function G.graspClear(side) if has('VRGraspClear') then pcall(Game.VRGraspClear, side) end end


function G.pulse(hand, amp, ms)
    if has('SetVRHapticPulse') then pcall(Game.SetVRHapticPulse, hand - 1, V.clamp(amp, 0, 1), math.floor(ms + 0.5)) end
end


local RAY_PRESETS = { 'Bullet', 'Camera', 'Sight Blocker' }
local RAY_PICK, RAY_SYS = 1, nil
function G.ray(x1, y1, z1, x2, y2, z2)
    if RAY_SYS == nil then
        local ok, s = pcall(function() return Game.GetSpatialQueriesSystem() end)
        RAY_SYS = (ok and s) or false
    end
    if not RAY_SYS then return nil end
    local a = Vector4.new(x1, y1, z1, 1.0)
    local b = Vector4.new(x2, y2, z2, 1.0)
    for n = 1, #RAY_PRESETS do
        local i = ((RAY_PICK - 2 + n) % #RAY_PRESETS) + 1
        local ok, hit, tr = pcall(function()
            local r1, r2 = RAY_SYS:SyncRaycastByQueryPreset(a, b, RAY_PRESETS[i], true)
            return r1, r2
        end)
        if ok and hit and tr then
            RAY_PICK = i
            local mat = ''
            pcall(function() mat = tostring(tr.material.value or tr.material) end)
            return { tr.position.x, tr.position.y, tr.position.z }, { tr.normal.x, tr.normal.y, tr.normal.z }, mat
        end
    end
    return nil
end

return G
