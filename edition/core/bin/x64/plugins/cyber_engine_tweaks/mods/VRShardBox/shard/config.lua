local K = {}

K.BOX_ENT = 'base\\vrport\\shard\\vrp_shard_box.ent'     -- "root" (draws nothing), "box", "boxw", "inner" bound to root
K.CHIP_ENT = 'base\\vrport\\shard\\vrp_shard_chip.ent'   -- "root" (draws nothing), "chip", "chipw" bound to root
K.TAG = 'VRShardBox'                                      -- what the spawn system knows them all by

K.BOX_HALF = { 0.025, 0.035, 0.007 }
K.CHIP_IN_BOX = { 0.0, 0.053, 0.0041 }

K.CHIP_MESH_PATH = 'base\\environment\\decoration\\electronics\\hardware\\shard\\shard_a.mesh'
K.CHIP_LOOK = 'default'
K.CHIP_MESH = { 0.0, 0.0, 0.0003, 0.0, 0.0, 0.0, 1.0 }
K.CHIP_HALF = { 0.011, 0.0232, 0.002 }
K.CHIP_TIP = 0.0232
K.CHIP_HEAD = 0.016

K.LEFT_HOLD, K.RIGHT_HOLD = 'WeaponLeft', 'WeaponRight'
K.LEFT_BONE_SLOT = 'LeftHand'                  -- r51: the left hand's own bone (the palm is laid out in its frame)
K.BONE_LEFT_HAND, K.BONE_RIGHT_HAND = 23, 24
K.PALM_AT = { { 0.0396, 0.0039, -0.0124 }, { -0.0396, -0.0039, 0.0124 } }
K.PALM_OUT = { { 0.0775, -0.0077, -0.9970 }, { -0.0775, 0.0077, 0.9970 } }

K.BOX_SEAT = { 0.003711, -0.004876, -0.005322, -0.4685709, -0.5626257, -0.4120294, -0.5423333 }

K.EAR_SIDE, K.EAR_BACK, K.EAR_DROP, K.FACE = 0.075, 0.07, 0.06, 0.03
K.PORT_NEAR, K.PORT_LEAVE = 0.14, 0.18
K.INSERT = 0.016                               -- its contacts this far into the neck once it is in
K.SEAT_TIME = 0.12                             -- s it slides in
K.MIN_HOLD = 0.35                              -- s in the hand before a press at the neck puts it in

K.RIGHT_TRIGGER_SLOT, K.LEFT_GRIP_SLOT = 160, 155
K.ARM, K.FREE = 0.70, 0.40

K.GRAB_IN, K.GRAB_OUT = 0.12, 0.17
K.PINCH_OFF_R = { -0.055, 0.024, 0.023 }

K.LINK_PORT = { at = { 0.0221, 0.0110, -0.0201 }, reach = 0.13 }

K.POLL = 0.25                                  -- s between asking the game how many shards are waiting
K.SPAWN_WAIT, K.SPAWN_TRIES = 4.0, 3
K.FIRST_AFTER = 0.30                           -- s after the shard was taken before its box comes (the loot's arc)

K.LOAD_TIME, K.BAR_DONE = 2.4, 0.35

K.GRASP_IN, K.GRASP_OUT = 0.10, 0.16

K.HAPTIC = {
    box = 1,             -- the box comes into the left hand: the belt's light tick (r51; until r50 the menu's hover, 21)
    reach = 1,           -- the right hand comes to the shard (in the box, in the neck): the belt's light tick
    pull = 2,            -- the shard pulled out of the box or the neck: the grenade pin's snap, the right hand
    pullBox = 3,         -- ...and the box let go of it, the left hand: the pin felt through the grenade (r51; 21)
    let = 1,             -- r51: the trigger let go after the shard was taken out of its box: the right hand
    port = 12,           -- the shard at a port of the neck (the data shard's SHARD_PULSE)
    press = 13,          -- a press there (SHARD_PRESS)
    click = 2,           -- in (SHARD_CLICK)
    deny = 13,           -- the game had no shard after all
    go = 1,              -- a box or a shard leaving the hand, thrown
    press_throw = 1,     -- the grip squeezed on the empty box: the belt's tick (r51; until r50 the menu's click, 20)
}
K.HUM = { every = { 0.10, 0.14 }, ms = 16, from = 0.18, to = 0.45 }   -- the load running, the right hand
K.DONE = { 0.70, 50 }                          -- loaded: both hands

K.BODY = {
    box = { name = 'box', centre = { 0.0, 0.004, 0.0 }, long = { 0.0, 1.0, 0.0 }, thin = { 0.0, 0.0, 1.0 },
            probe = 0.008, arm = 0.032, flat = 0.007, inertia = 0.00058, bounce = 0.25, friction = 0.45, drag = 0.03 },
    chip = { name = 'shard', centre = { 0.0, 0.0, 0.0 }, long = { 0.0, 1.0, 0.0 }, thin = { 0.0, 0.0, 1.0 },
             probe = 0.004, arm = 0.019, flat = 0.002, inertia = 0.00018, bounce = 0.30, friction = 0.40, drag = 0.06 },
}
K.KEEP, K.LIFE, K.FAR = 8, 120.0, 40.0          -- at most KEEP lie about; each goes after LIFE s, or FAR m from V

K.DEBUG_SLOT = 156
K.MENU_SLOT = 81                               -- a menu over the game
K.WHEEL_SLOT = 163                             -- the hands on the steering wheel

do
    local ok, got = pcall(require, 'shard/chip_measured')
    if ok and type(got) == 'table' then
        for k, v in pairs(got) do
            if k == 'BODY_CHIP' and type(v) == 'table' then
                for kk, vv in pairs(v) do K.BODY.chip[kk] = vv end
            elseif K[k] ~= nil then
                K[k] = v
            end
        end
        K.MEASURED = true
    end
end

return K
