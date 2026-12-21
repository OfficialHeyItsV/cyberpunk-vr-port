-- Run with Lua from the repository root, with no game or controller attached.
package.path = 'edition/core/bin/x64/plugins/cyber_engine_tweaks/mods/VRLink/?.lua;' .. package.path
local M = require('link/link')
local V = require('link/vec')
local K = require('link/config')

-- The original slot is an animation target. Measure the *visible* mouth from
-- the actual seated plug, without assuming the hand points along the socket.
local G = M.G
local S = M._S()
CName = { new = function(name) return name end }
local head = { 0, -0.7, 1.7 }
local origin = { 0, 0, 1.25 }
local unpack = table.unpack or unpack
S.pl = {}
S.plug.owner = 'world'
S.plug.world = { 0, -0.10, 1.26, 0, 0, 0, 1 }
local rotation = { 0, 0, 0, 1 }
local function apply(p)
    local x, y, z = V.qrot(rotation[1], rotation[2], rotation[3], rotation[4], p[1], p[2], p[3])
    return origin[1] + x, origin[2] + y, origin[3] + z
end
local function close(x, y, z, expected, label)
    local a, b, c = apply(expected)
    local err = V.len(x - a, y - b, z - c)
    assert(err < 0.0008, string.format('%s misses socket by %.2f mm', label, 1000 * err))
end
local function sample(name, tagged, slot, center, axis, appearance)
    local function point(x, y, z) return { x=x, y=y, z=z } end
    local e = {}
    local part = {
        GetLocalPosition = function() return point(unpack(appearance[3])) end,
        GetLocalOrientation = function()
            local q = appearance[4]
            return { i=q[1], j=q[2], k=q[3], r=q[4] }
        end,
    }
    function e:VRLinkPort() return true end
    function e:VRLinkPortP() return point(apply(slot)) end
    function e:VRLinkPortQ() return { i=0, j=0, k=0, r=1 } end
    function e:VRLinkPortTag() return { value = tagged } end
    function e:GetCurrentAppearanceName() return { value = appearance[1] } end
    function e:FindComponentByName(n)
        if n == appearance[2] or (name == 'tall mast' and n == 'antenna_ai_base')
           or (name == 'truck' and n == 'PersonalLinkPort') then return part end
    end
    function e:GetWorldPosition() return point(unpack(origin)) end
    function e:GetWorldOrientation()
        return { i=rotation[1], j=rotation[2], k=rotation[3], r=rotation[4] }
    end
    G.head = function() return unpack(head) end
    G.ray = function() error('known sockets must not snap onto nearby scenery') end
    assert(G.port(e, true) == apply(slot))
    local port = { G.port(e) }
    if not center then
        assert(port[9] == nil and port[8] == tagged, name .. ' should use its own slot')
        close(port[1], port[2], port[3], slot, name)
        return
    end
    assert(port[9], name .. ' did not identify its socket')
    port.guide = port[9]
    local dev = { id = name, entity = e, port = port, tag = tagged }
    local x, y, z, i, j, k, r = M.seatPose(dev)
    local a, b, c = V.apply(x, y, z, i, j, k, r, 0, K.PLUG_TIP - K.INSERT, 0)
    close(a, b, c, center, name)
    local dx, dy, dz = V.qrot(i, j, k, r, 0, 1, 0)
    local nx, ny, nz = V.qrot(rotation[1], rotation[2], rotation[3], rotation[4], unpack(axis))
    assert(V.dot(dx, dy, dz, nx, ny, nz) > 0.9999, name .. ' plug points the wrong way')
end

local function fixtures()
    local plain, side = 'personalLinkSlot', 'personalLinkSlotRight'
    local fixed = { 'default', 'PhysicalMesh1278' }
    sample('small mast', side, {.13,.075,1.32}, {.12955,.0708,1.32}, {0,-1,0},
           {'access_point_antenna_small', 'access_point_socke', {.13,.065,1.32}, {-.707107,0,0,.707107}})
    sample('entropy mast', side, {.18,.15,1.435}, {.183,.1428,1.43655}, {0,-1,0},
           {'access_point_antenna_small_access_point_entropy_a', 'access_point_socket_h_neokitsch',
            {.18,.137,1.435}, {.5,.5,.5,-.5}})
    sample('military mast', plain, {.16,.1,1.415}, {.1608,.1,1.4187}, {-1,0,0},
           {'access_point_antenna_small_access_point_neomilitary_b', 'access_point_socket_f_neomil',
            {.155,.1,1.415}, {.5,.5,.5,.5}})
    sample('tall mast', plain, {-2.1899,-1.041,1.5232}, {-2.1882,-1.04155,1.523}, {1,0,0},
           {'default', 'access_point_socket_e_neomil', {-2.1824,-1.04,1.52}, {-.5,.5,.5,-.5}})
    sample('truck', plain, {.03,-.04,-.21}, {.0297,-.0476,-.207}, {0,1,0},
           {'default','access_point_socket_f_neomil',{.0297,-.0418,-.2107},{.707107,0,0,.707107}})
    sample('wall router', plain, {-.05,-.03,.03}, {-.0495,-.0175,.0301}, {0,1,0}, fixed)
    sample('Arasaka', plain, {.0124,-.0259,0}, {.0141,-.0245,.0025}, {0,1,0}, fixed)
    sample('bottom router', 'personalLinkSlotBottom', {-.12,.1,-.65}, {.0961,.021,-.6539},
           {0,0,1}, {'access_point_router_entropy', 'router_entropy_a'})
    -- Housing-less devices, absent parts and unrelated nearby plates use the native slot.
    sample('loot container', 'personalLinkSlotBottom', {0,0,.9}, nil, nil, {'default'})
    sample('different router', plain, {0,.3,.2}, nil, nil, fixed)
    sample('missing plate', side, {.13,.075,1.32}, nil, nil, {'access_point_antenna_small'})
    sample('moved plate', side, {.13,.075,1.32}, nil, nil,
           {'access_point_antenna_small', 'access_point_socke', {.13,.2,1.32}, {0,0,0,1}})
    local plates = {
        a_entropy={.0058,.00045,0}, b_entropy={.0058,.00045,-.0031},
        c_kitsch={.0058,-.00005,0}, d_kitsch={.0027,-.00005,-.003},
        e_neomil={.0058,0,0}, f_neomil={.0058,0,-.0037},
        g_neokitsch={.0058,-.00155,0}, h_neokitsch={.0058,-.00155,-.003},
    }
    for plate,center in pairs(plates) do
        local part = 'access_point_socket_' .. plate
        sample(plate, plain, {.005,0,0}, center, {-1,0,0},
               {'access_point_'..part,part,{0,0,0},{-.5,.5,-.5,.5}})
    end
end

local missing = { VRLinkPort = function() return false end }
assert(G.port(missing) == nil and G.port(missing, true) == nil)
fixtures()
head = { 1, .2, .5 }
rotation = { .5, -.5, .5, .5 }
fixtures()
rotation = { V.qnorm(-.11, .43, .67, .9) }
head = { 0, -.5, 2.5 }
fixtures()

-- Two low sockets left the rendered plug short at full arm extension.
-- Reconstruct the tip from the controller-to-palm displacement only nearby.
local port = { 0, 0, 0 }
local palm = { .5, .5, .5 }
local raw
Game = { VRHandRawWorld = function(hand)
    assert(hand == 1)
    return raw
end }
local function reaches(x, y, z, dx, dy, dz, valid)
    raw = { x=.5+dx, y=.5+dy, z=.5+dz, w=valid }
    return M._tipDistance(x, y, z, port, palm) <= K.SNAP
end
assert(reaches(-.114, -.036, .101, .113, .036, -.101, 1))
assert(reaches(-.115, .012, .124, .115, -.012, -.124, 1))
assert(not reaches(-.17, 0, 0, -.1, 0, 0, 1)) -- pulling away
assert(not reaches(-.17, 0, 0, 0, .12, 0, 1)) -- sideways
assert(not reaches(-.17, 0, 0, .17, 0, 0, 0)) -- tracking loss
assert(not reaches(-.17, 0, 0, .29, 0, 0, 1)) -- implausible offset
assert(not reaches(-.25, 0, 0, .2, 0, 0, 1)) -- outside the approach zone
assert(M._tipDistance(-.17, 0, 0, port, nil) > K.SNAP)
assert(M._tipDistance(-K.SNAP, 0, 0, port, nil) <= K.SNAP)
