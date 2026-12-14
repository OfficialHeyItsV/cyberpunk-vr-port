local M = require('shard/shard')

local inited = false
local errors, errorsSince, off = 0, 0, false
local clock = 0

local function init()
    if inited then return end
    inited = true
    pcall(M.init)
end

registerForEvent('onInit', function()
    init()
    M.G.log('ready')
end)

local function update(dt)
    if off then return end
    init()
    clock = clock + (dt or 0)
    local ok, err = pcall(M.tick, dt)
    if ok then return end
    if clock - errorsSince > 10 then errors, errorsSince = 0, clock end
    errors = errors + 1
    M.G.fail('error: %s', tostring(err))
    pcall(M.lost, 'an error')
    if errors >= 5 then
        off = true
        pcall(M.stop)
        M.G.fail('five errors within ten seconds: the shard is off until the game is restarted, and every shard is given at once')
    end
end

local function claims()
    for hand = 1, 2 do
        local ok, yes = pcall(M.holds, hand)
        pcall(M.G.claim, hand, not off and ok and yes == true)
    end
end

registerForEvent('onUpdate', function(dt)
    update(dt)
    claims()
end)

registerForEvent('onShutdown', function()
    pcall(M.lost, 'shutdown')
    claims()
end)

return {
    holds = function(hand)
        if off then return false end
        local ok, yes = pcall(M.holds, hand)
        return ok and yes == true
    end,
    state = function() return off and 'off' or M.state() end,
}
