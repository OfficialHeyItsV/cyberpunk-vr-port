-- Run the production bridge against lexical mocks, without live game writes.
return function(source)
    local events, data, writes, profiles, messages = {}, {}, {}, {}, {}
    local state, current, rejectProfile = 4, "carA", false
    local fields = { "turnUpdateInputSlowChangeSpeed", "turnUpdateInputFastChangeSpeed",
                     "wheelTurnMaxAddPerSecond", "wheelTurnMaxSubPerSecond" }
    local function id(name) return { hash = name, length = #name } end
    local ids = { carA = id("carA"), carB = id("carB"), modelA = id("modelA"), modelB = id("modelB") }
    data.carA_vehDriveModelData = ids.modelA; data.carB_vehDriveModelData = ids.modelB
    for _, model in ipairs({"modelA", "modelB"}) do
        for i, field in ipairs(fields) do data[model .. "_" .. field] = i end
    end
    local db = {
        GetFlat = function(_, field) return data[field] end,
        SetFlat = function(_, field, value)
                writes[#writes + 1] = { field, value }; data[field] = value; return true
        end,
    }
    local settings = { GetVar = function(_, path, name)
        assert(path == "/controls")
        return { GetValue = function() return name == "Axis_DeadzoneInnerFix" and .35 or .9 end }
    end }
    local vehicle = { GetRecordID = function() return ids[current] end }
    local player = { GetMountedVehicle = function() return vehicle end }
    local oldGame, oldSlot = Game, GetVRSharedSlot
    GetVRSharedSlot = function() return 0 end
    local game = {
        GetSystemRequestsHandler = function() return nil end,
        GetVRWheelControlState = function() return state end,
        GetSettingsSystem = function() return settings end,
        GetPlayer = function() return player end,
        SetVRWheelGamepadProfile = function(inner, outer)
            profiles[#profiles + 1] = { inner, outer }; return not rejectProfile
        end,
    }
    Game = game -- vehicle_hands is loaded through require and sees the globals
    local init = assert(loadstring("return function(registerForEvent, Game, TweakDB, TweakDBID, print)\n" .. source .. "\nend"))()
    init(function(name, callback) events[name] = callback end, game, db,
        { new = function(parent, suffix) return parent.hash .. "_" .. suffix:sub(2) end },
        function(message) messages[#messages + 1] = message end)
    local function tick() events.onUpdate(.02) end
    local function original(model)
        for i, field in ipairs(fields) do assert(data[model .. "_" .. field] == i, "native rate not restored") end
    end
    tick(); assert(#writes == 0 and #profiles == 1, "idle driver changed steering rates")
    assert(profiles[1][1] == .35 and profiles[1][2] == .9, "profile does not match user range")
    -- Steering now belongs to the live vehicle physics owner. The Lua bridge must
    -- never edit a shared drive model, even on a grab, model change or shutdown.
    for _, value in ipairs({5, 4, 7}) do state = value; tick(); original("modelA") end
    current = "carB"
    for i = 1, 20 do tick() end
    assert(#profiles == 1, "steady grip resubmitted the profile every frame")
    for i = 1, 5 do tick() end
    assert(#profiles == 2, "active driver did not refresh the profile")
    original("modelB")
    data.modelB_turnUpdateInputSlowChangeSpeed = 17
    state = 0; tick()
    state = 5; rejectProfile = true; tick(); tick()
    assert(#messages == 1, "failed profile reported incorrectly")
    rejectProfile = false; tick()
    assert(#profiles == 5, "failed profile was not retried")
    events.onShutdown()
    Game, GetVRSharedSlot = oldGame, oldSlot
    assert(data.modelB_turnUpdateInputSlowChangeSpeed == 17, "external edit overwritten")
    assert(#writes == 0, "bridge mutated shared vehicle steering")
    return { ok = true, writes = #writes, profileReads = #profiles }
end
