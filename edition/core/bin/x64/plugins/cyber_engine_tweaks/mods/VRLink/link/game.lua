local K = require('link/config')
local V = require('link/vec')

local G = {}
local told = {}

function G.log(fmt, ...)
    if not (G.loud and G.loud()) then return end     -- LOG-03: only with the port's DEBUG (G.loud)
    local ok, msg = pcall(string.format, fmt, ...)
    msg = ok and msg or tostring(fmt)
    pcall(function() spdlog.info('[VRLink] ' .. msg) end)
end

function G.fail(fmt, ...)
    local ok, msg = pcall(string.format, fmt, ...)
    msg = ok and msg or tostring(fmt)
    pcall(function() spdlog.info('[VRLink] ' .. msg) end)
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
    VRHapticEvent    = function() return Game.VRHapticEvent end,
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


local dbgAt, dbg = -1, false
function G.debug(now)
    if now - dbgAt > 0.25 then
        dbgAt = now
        dbg = has('GetVRSharedSlot') and Game.GetVRSharedSlot(K.DEBUG_SLOT) > 0.5 or false
    end
    return dbg
end

function G.loud()
    local ok, v = false, nil
    if has('GetVRSharedSlot') then ok, v = pcall(Game.GetVRSharedSlot, K.DEBUG_SLOT) end
    return ok and type(v) == 'number' and v > 0.5
end

function G.blocked()
    local ok, p = pcall(function()
        local r = Game.GetSystemRequestsHandler()
        return r:IsPreGame() or r:IsGamePaused()
    end)
    if ok and p == true then return true end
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

function G.beat(pl, able)
    local n = nil
    local ok, err = pcall(function() n = pl:VRLinkBeat(able == true) end)
    if not ok then once('nobeat', 'the player does not answer VRLinkBeat (vrport_link.reds of r50 not compiled?): %s', tostring(err)) end
    if type(n) ~= 'number' then return nil, false end
    if n < 0 then return -n, true end
    return n, false
end

function G.armed(pl)
    local e = nil
    pcall(function() e = pl:VRLinkArmed() end)
    if e == nil or not G.alive(e) then return nil end
    local id = nil
    pcall(function() id = tostring(e:GetEntityID().hash) end)
    if id == nil then return nil end
    return { id = id, entity = e }
end

function G.vanilla(dev, pl)
    local ok, yes = pcall(function() return dev:VRLinkVanilla(pl) end)
    if not ok then G.fail('VRLinkVanilla failed: %s', tostring(yes)) end
    return ok and yes == true
end


function G.promptShown(pl)
    local ok, yes = pcall(function() return pl:VRLinkPromptShown() end)
    if not ok then
        once('noprompt', 'the player does not answer VRLinkPromptShown (vrport_link.reds of r52 not compiled?): %s', tostring(yes))
        return true
    end
    return yes ~= false
end

function G.seen(dev) pcall(function() dev:VRLinkSeen() end) end

function G.refresh(dev) pcall(function() dev:VRLinkRefresh() end) end

function G.promptBack(dev, back) pcall(function() dev:VRLinkPromptBack(back == true) end) end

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
    if not (has('VRBoneModelPos') and has('VRBoneModelRot')) then
        once('nobones', 'no VRBoneModelPos/Rot: the port sits on the hand without the wrist bend taken out')
        return nil
    end
    local ok, p, q = pcall(function() return Game.VRBoneModelPos(idx), Game.VRBoneModelRot(idx) end)
    if not (ok and p and q) then return nil end
    if p.w ~= nil and p.w < 0.5 and p.x == 0 and p.y == 0 and p.z == 0 then return nil end
    return p.x, p.y, p.z, q.i, q.j, q.k, q.r
end

function G.rawRight()
    if not has('VRHandRawWorld') then return nil end
    local ok, p = pcall(Game.VRHandRawWorld, 1)
    if ok and p and p.w and p.w >= 0.5 then return p.x, p.y, p.z end
end

function G.palmRight()
    if not has('VRPalmWorldPos') then return nil end
    local ok, p = pcall(Game.VRPalmWorldPos, 1)
    if not (ok and p) then return nil end
    if p.w ~= nil and p.w < 0.5 then return nil end
    return p.x, p.y, p.z
end

local claimed = { false, false }
function G.claim(hand, on)
    if on then
        claimed[hand] = has('VRHandClaim') and pcall(Game.VRHandClaim, hand - 1, true) or false
    elseif claimed[hand] then
        claimed[hand] = false
        if not G.shardHolds(hand) then pcall(Game.VRHandClaim, hand - 1, false) end
    end
end

local weaponSlots = nil
function G.holds(pl, hand)
    if has('VRHandHolds') and not claimed[hand] then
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

local shardMod = nil
function G.shardHolds(hand)
    if shardMod == nil then
        local ok, m = pcall(function() return GetMod('VRShardBox') end)      -- r59: the shard add-on's new name
        if not ok or type(m) ~= 'table' or type(m.holds) ~= 'function' then return false end
        shardMod = m
    end
    local ok, yes = pcall(shardMod.holds, hand)
    return ok and yes == true
end

local outAt, out = nil, false
function G.weaponOut(pl, now)
    if outAt ~= nil and now >= outAt and now - outAt < 0.2 then return out end
    outAt = now
    weaponSlots = weaponSlots or { TweakDBID.new('AttachmentSlots.WeaponLeft'), TweakDBID.new('AttachmentSlots.WeaponRight') }
    local yes = false
    pcall(function()
        local ts = Game.GetTransactionSystem()
        yes = IsDefined(ts:GetItemInSlot(pl, weaponSlots[1])) or IsDefined(ts:GetItemInSlot(pl, weaponSlots[2]))
    end)
    out = yes == true
    return out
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
    if hx == nil then
        pcall(function()
            local a, b = Game.GetCameraSystem():GetActiveCameraWorldTransform()
            local tr = (a == nil or type(a) == 'boolean') and b or a
            hx, hy, hz = tr.position.x, tr.position.y, tr.position.z
        end)
    end
    if hx == nil or hx ~= hx then return nil end
    return hx, hy, hz
end

local RAY_PRESETS = { 'Sight Blocker', 'Bullet', 'Camera' }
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
            local okR, p, nrm = pcall(function()
                return { tr.position.x, tr.position.y, tr.position.z }, { tr.normal.x, tr.normal.y, tr.normal.z }
            end)
            if okR and p and nrm and p[1] == p[1] and nrm[1] == nrm[1] then
                RAY_PICK = i
                return p, nrm
            end
        end
    end
    return nil
end


function G.devices(pl, range)
    local list = {}
    pcall(function()
        local q = TSQ_ALL()
        q.maxDistance = range
        q.testedSet = TargetingSet.Complete
        q.ignoreInstigator = true
        local ok, parts = Game.GetTargetingSystem():GetTargetParts(pl, q)
        if not ok or parts == nil then return end
        local seen = {}
        for _, part in ipairs(parts) do
            local c = part:GetComponent()
            local e = c and c:GetEntity()
            if e ~= nil then
                local id = tostring(e:GetEntityID().hash)
                if not seen[id] then
                    seen[id] = true
                    if e:IsA('Device') then list[#list + 1] = { id = id, entity = e } end
                end
            end
        end
    end)
    return list
end

function G.alive(e)
    local ok, yes = pcall(function() return IsDefined(e) and e:IsAttached() end)
    return ok and yes == true
end

function G.canJackIn(dev)
    local ok, yes = pcall(function() return dev:VRLinkCanJackIn() end)
    if not ok then once('noreds', 'the device does not answer VRLinkCanJackIn (vrport_link.reds not compiled?): %s', tostring(yes)) end
    return ok and yes == true
end

-- IK slots are animation targets. For the modular sockets, measure the mouth
-- on the mesh itself. Offsets are millimeters along its two tangents and +Z.
-- A socket can be mounted on any face, even when its slot is named "Right".
local sockets = {
    access_point_socket_a_entropy = { -0.45, 0, 5.8 },
    access_point_socket_b_entropy = { -0.45, 3.1, 5.8 },
    access_point_socket_c_kitsch = { 0.05, 0, 5.8 },
    access_point_socket_d_kitsch = { 0.05, 3, 2.7 },
    access_point_socket_e_neomil = { 0, 0, 5.8 },
    access_point_socket_f_neomil = { 0, 3.7, 5.8 },
    access_point_socket_g_neokitsch = { 1.55, 0, 5.8 },
    access_point_socket_h_neokitsch = { 1.55, 3, 5.8 },
}
local aliases = {
    access_point_antenna_small = 'access_point_socke',
    access_point_antenna_small_access_point_entropy_a = 'access_point_socket_h_neokitsch',
    access_point_antenna_small_access_point_neomilitary_b = 'access_point_socket_f_neomil',
}
sockets.access_point_socke = sockets.access_point_socket_a_entropy

local function mount(dx, dy, dz, di, dj, dk, dr, x, y, z, ax, ay, az, ux, uy, uz)
    local px, py, pz = V.apply(dx, dy, dz, di, dj, dk, dr, x, y, z)
    local nx, ny, nz = V.qrot(di, dj, dk, dr, ax, ay, az)
    local tx, ty, tz = V.qrot(di, dj, dk, dr, ux, uy, uz)
    return px, py, pz, { nx, ny, nz, frame = { V.frameYZ(nx, ny, nz, tx, ty, tz) },
                         why = 'socket face', how = 3, face = 0 }
end

local function socket(dev, x, y, z)
    local dx, dy, dz, di, dj, dk, dr = G.devicePose(dev)
    if not dx then return end
    local ox, oy, oz = V.into(dx, dy, dz, di, dj, dk, dr, x, y, z)
    local app = dev:GetCurrentAppearanceName().value or ''
    -- The integrated routers share component names with other devices. Only
    -- override the known slot locations, within 2 mm of world rounding.
    if app == 'access_point_router_entropy' and G.find(dev, 'router_entropy_a')
        and V.len(ox + .12, oy - .10, oz + .65) < .002 then
        return mount(dx, dy, dz, di, dj, dk, dr, .0961, .021, -.6539, 0, 0, 1, 0, 1, 0)
    end
    if (app == 'default' or app == 'access_point_router_b' or app == 'access_point_arasaka_access_point_b')
        and G.find(dev, 'PhysicalMesh1278') then
        if V.len(ox + .05, oy + .03, oz - .03) < .002 then
            return mount(dx, dy, dz, di, dj, dk, dr, -.0495, -.0175, .0301, 0, 1, 0, 0, 0, 1)
        elseif V.len(ox - .0124, oy + .0259, oz) < .002 then
            return mount(dx, dy, dz, di, dj, dk, dr, .0141, -.0245, .0025, 0, 1, 0, 0, 0, 1)
        end
    end
    local name = aliases[app] or app:match('^access_point_(access_point_socket_.+)$')
    if not name then
        -- The large antenna names its H plate after an E plate.
        if app == 'default' and G.find(dev, 'antenna_ai_base') then
            name = 'access_point_socket_e_neomil'
        elseif app == 'default' and G.find(dev, 'PersonalLinkPort') then
            name = 'access_point_socket_f_neomil'
        else
            return
        end
    end
    local offset = sockets[name]
    if not offset then return end
    local part = G.find(dev, name)
    if not part then return end
    if name == 'access_point_socket_e_neomil' and app == 'default' then
        offset = sockets.access_point_socket_h_neokitsch
    end
    local p, q = part:GetLocalPosition(), part:GetLocalOrientation()
    local px, py, pz = V.apply(p.x, p.y, p.z, q.i, q.j, q.k, q.r,
                              offset[1] * .001, offset[2] * .001, offset[3] * .001)
    -- Ignore unrelated plates or custom placements. A stock plate is at most 36 mm wide.
    if V.len(px - ox, py - oy, pz - oz) > .018 then return end
    local nx, ny, nz = V.qrot(q.i, q.j, q.k, q.r, 0, 0, -1)
    local ux, uy, uz = V.qrot(q.i, q.j, q.k, q.r, 0, 1, 0)
    return mount(dx, dy, dz, di, dj, dk, dr, px, py, pz, nx, ny, nz, ux, uy, uz)
end


function G.port(dev, checkOnly)
    local ok, p, q, tag = pcall(function()
        if not dev:VRLinkPort() then return nil end
        return dev:VRLinkPortP(), dev:VRLinkPortQ(), dev:VRLinkPortTag()
    end)
    if not (ok and p and q) then return nil end
    if checkOnly then return p.x end
    local calibrated, x, y, z, guide = pcall(socket, dev, p.x, p.y, p.z)
    if not calibrated then once('socket', 'Using the native personal link slot: %s', tostring(x)) end
    if not guide then x, y, z = p.x, p.y, p.z end
    return x, y, z, q.i, q.j, q.k, q.r, tostring(tag and tag.value or tag), guide
end

function G.devicePose(dev)
    local ok, p, q = pcall(function() return dev:GetWorldPosition(), dev:GetWorldOrientation() end)
    if not (ok and p and q) then return nil end
    return p.x, p.y, p.z, q.i, q.j, q.k, q.r
end

function G.deviceName(dev)
    local ok, s = pcall(function() return dev:GetClassName().value end)
    return ok and s or '?'
end

function G.jackIn(dev, pl)
    local ok, d = pcall(function() return dev:VRLinkJackIn(pl) end)
    if not ok then G.fail('VRLinkJackIn failed: %s', tostring(d)); return 0 end
    return type(d) == 'number' and d or 0
end

function G.status(dev)
    local ok, s = pcall(function() return dev:VRLinkStatus() end)
    if not ok or type(s) ~= 'number' then return -1 end
    return s
end

function G.abort(dev)
    local ok, yes = pcall(function() return dev:VRLinkAbort() end)
    return ok and yes == true
end
function G.questLink(dev)
    local ok, yes = pcall(function() return dev:VRLinkQuest() end)
    return ok and yes == true
end
function G.release(dev) pcall(function() dev:VRLinkRelease() end) end


function G.barShow(pl, dev)
    local ok, yes = pcall(function() return pl:VRLinkBarShow(dev) end)
    return ok and yes == true
end
function G.barProgress(pl, p) pcall(function() pl:VRLinkBarProgress(p) end) end
function G.barHide(pl, p) pcall(function() pl:VRLinkBarHide(p) end) end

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
    if not has('VRAttachToSlot') then once('noattach', 'no VRAttachToSlot: the link cannot hang from the hands'); return false end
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

function G.look(c, name)
    return pcall(function() Game.VRComponentChangeAppearance(c, CName.new(name), true) end)
end

function G.prepare(c, plane)
    local nm = plane or 'RPl_Weapon'
    if not pcall(function() c.renderingPlane = Enum.new('ERenderingPlane', nm) end) then
        pcall(function() c.renderingPlane = nm end)
    end
    pcall(function() c.forceLODLevel = 0 end)
end

function G.setLength(c, k)
    if not pcall(function() c.visualScale = Vector3.new(1, k, 1) end) then return false end
    local y = nil
    pcall(function() y = c.visualScale.y end)
    return type(y) == 'number' and math.abs(y - k) <= 0.001 * math.max(1, k)
end

function G.canLength(c)
    local y = nil
    pcall(function() y = c.visualScale.y end)
    if type(y) ~= 'number' then return false end
    local half = G.setLength(c, 0.5)
    return G.setLength(c, 1) and half
end


function G.graspSeat(side, hx, hy, hz)
    if not has('VRGraspSeat') then return nil end
    local ok, t = pcall(Game.VRGraspSeat, side, 0, hx, hy, hz, Vector4.new(0, 0, 0, 1), Quaternion.new(0, 0, 0, 1))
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


function G.haptic(kind, mask)
    if has('VRHapticEvent') then pcall(Game.VRHapticEvent, kind, mask) end
end

function G.pulse(hand, amp, ms)
    if has('SetVRHapticPulse') then pcall(Game.SetVRHapticPulse, hand - 1, V.clamp(amp, 0, 1), math.floor(ms + 0.5)) end
end

return G
