local K = {}

K.LINK_ENT = 'base\\vrport\\link\\vrp_link_port.ent'   -- "root" (draws nothing), "glow", "s01".."s40" bound to root
K.PLUG_ENT = 'base\\vrport\\link\\vrp_link_plug.ent'   -- "root" (draws nothing), "plug" and "plugw" bound to root
K.TAG = 'VRLinkPort'                                    -- what the spawn system knows both by
K.GLOW_PULSE, K.GLOW_STEADY = 'vrp_glow', 'vrp_glow_ghost'   -- the glow's appearances, as the reload's glow has them
K.SEGMENTS = 40                                -- the cable's pieces: 40 x 4.4 cm + 0.6, 1.77 m (MAX_LENGTH and its sag)

K.LEFT_SLOT, K.RIGHT_SLOT = 'LeftHand', 'WeaponRight'
K.BONE_LEFT_FOREARM, K.BONE_LEFT_HAND, K.BONE_RIGHT_HAND = 20, 23, 24

K.PORT = { back = -0.0221, depth = 0.0178, side = -0.0111, lift = 0.0015,
           at = { 0.0221, 0.0110, -0.0201 }, out = { 0.0, 0.17, -0.985 }, dock = 45 }
K.PALM_OUT = { 0.0775, -0.0077, -0.9970 }
K.PALM_OUT_R = { -0.0775, 0.0077, 0.9970 }
K.PALM_AT_R = { -0.0396, -0.0039, 0.0124 }

K.SCAN, K.SCAN_RANGE = 0.25, 3.0
K.READY_IN, K.READY_OUT, K.NEARER_BY = 1.5, 2.0, 0.3

K.GRAB_IN, K.GRAB_OUT = 0.13, 0.19
K.PINCH_OFF_R = { -0.055, 0.024, 0.023 }
K.ARM, K.FREE = 0.70, 0.40
K.LET_GO, K.LET_GO_HOLD = 0.25, 0.12

K.PLUG_HALF = { 0.0065, 0.021, 0.0045 }
K.PLUG_TIP = 0.021
K.INSERT = 0.012                              -- r51 (0.006): its blade, 13 mm, into the terminal to its lit ring
K.HOLD = {
    seat = { -0.001025, 0.021409, -0.003321, -0.0262493, -0.2421893, -0.0562398, 0.9682419 },
    grasp = { -0.001511, 0.017440, -0.003227, -0.0262493, -0.2421893, -0.0562398, 0.9682419 },
    half = { 0.0065, 0.008, 0.0045 },
    cable = { -0.3505, -0.4506, -0.8211 },
}
K.CLEAR = 0.012                               -- reeling out of the terminal: drawn with the world until its tip is
K.GRASP_IN, K.GRASP_OUT = 0.10, 0.16           -- s, the fingers closing on it and opening off it

K.APPROACH, K.SNAP, K.SEAT_TIME = 0.24, 0.14, 0.12

K.INTO = { before = 0.20, behind = 0.25, level = 0.26, side = 0.64, square = 0.906, slant = 0.50, deep = 0.08,
           mid = 0.02 }

K.MAX_LENGTH, K.TIGHT_FROM = 1.6, 0.75
K.TORN = 2.6                                   -- connected (the minigame up): a span this long pulls the plug out

K.BAR_HOLD, K.BAR_DONE = 0.97, 0.35
K.START_WAIT = 1.0                             -- s for the game to take the connection (CONNECTING) before it is a no
K.PENDING_MAX = 300                            -- s a terminal the hand connected stays the hand's at most, waiting to be

K.RETRACT_SPEED, K.RETRACT_MIN, K.RETRACT_MAX = 1.8, 0.22, 0.70
K.COOL = 1.0
K.COOL_FREE = 0.30                             -- r51: after a plug let go before it was in a terminal (to take it again)
K.DESPAWN_AFTER = 15.0
K.SEEN_FOR = 1.0                               -- r51: s a terminal a scan saw counts as in sight (4 scans)

K.ARM_HOLD, K.ARM_RANGE, K.ARM_WAIT, K.ARM_FAILS = 20.0, 4.0, 6.0, 3
K.ARM_CUE = { 0.80, 60 }

K.PROMPT_TRIES = 3

K.LOG_MAX = 300

K.HAPTIC = {
    wake = 1,            -- the port starts to glow: the belt's light tick, the left wrist
    reach = 1,           -- the right hand comes to the port: the same tick, the right hand
    reachPort = 1,       -- ...and in the left wrist (r51; until r50 the menu's hover, 21)
    pull = 2,            -- the plug pulled out of the wrist: the grenade pin's snap, the right hand
    pullPort = 3,        -- ...and through the wrist (the pin felt through the grenade)
    seat = 12,           -- the plug seated in the terminal: the blade's short knock, the right hand
    deny = 13,           -- the game would not connect after all, or the cable pulled out of the hand: a sharp ping
    dock = 12,           -- the plug back in the wrist: the short knock, the left wrist (r51; until r50 the menu's click, 20)
    let = 1,             -- r51: the trigger let go of the plug (in the terminal, or on its way back): the right hand
}
K.APPROACH_TICK = { step = 0.02, amp_far = 0.35, amp_near = 0.85, ms = 18 }   -- r52: m nearer between ticks, amplitudes
K.PAYOUT = { step = 0.04, left = 0.45, ms = 16 }   -- r51: the cable paying out while carried; r52: the left wrist only
K.SEAT_PORT = { 0.60, 30 }                     -- the left wrist as the plug seats
K.HUM = { every = { 0.09, 0.13 }, ms = 16, from = 0.20, to = 0.50, right = 0.5 }   -- data through the cable while it connects
K.DONE = { left = { 0.80, 50 }, right = { 0.60, 50 } }                        -- connected
K.POP = { 0.70, 28 }                           -- the plug out of the terminal (the minigame over)
K.REEL = { every = 0.035, ms = 28, amp = 0.25 } -- the cable reeling in, the left wrist
K.TENSION = { from = 0.85, every_far = 0.16, every_near = 0.07, amp_from = 0.20, amp_to = 0.60, ms = 20 }

K.DEBUG_SLOT = 156
K.MENU_SLOT = 81                               -- a menu over the game (mouth.lua's blocked)
K.RIGHT_TRIGGER_SLOT = 160

return K
