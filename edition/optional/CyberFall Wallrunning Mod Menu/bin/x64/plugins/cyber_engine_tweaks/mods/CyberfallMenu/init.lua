
local defaults = {
  kickHeight = 100,
  kickPush = 100,
  fallGravity = 100,
}

local flats = {
  kickHeight = "CyberfallMenu.kickHeight",
  kickPush = "CyberfallMenu.kickPush",
  fallGravity = "CyberfallMenu.fallGravity",
}

local settings = {}
for key, value in pairs(defaults) do
  settings[key] = value
end

local function load()
  local file = io.open("settings.json", "r")
  if not file then
    return
  end
  local ok, saved = pcall(json.decode, file:read("*a"))
  file:close()
  if ok and type(saved) == "table" then
    for key in pairs(defaults) do
      if type(saved[key]) == type(defaults[key]) then
        settings[key] = saved[key]
      end
    end
  end
end

local function save()
  local file = io.open("settings.json", "w+")
  if file then
    file:write(json.encode(settings))
    file:close()
  end
end

local warned = false

local function setFlat(flat, value)
  local done = TweakDB:SetFlat(flat, value)
  return done
end

local function getFlat(flat)
  local value = TweakDB:GetFlat(flat)
  return value
end

local function apply()
  for key, flat in pairs(flats) do
    local ok, done = pcall(setFlat, flat, settings[key] / 100)
    if (not ok or done == false) and not warned then
      warned = true
      print("[CyberfallMenu] could not set " .. flat .. ": " .. tostring(done))
    end
  end
end

local portSlot = nil
local function debugOn()
  if portSlot == nil then
    local ok, f = pcall(function() return Game.GetVRSharedSlot end)
    portSlot = ok and type(f) == "function" and f or false
  end
  if not portSlot then
    return false
  end
  local ok, v = pcall(portSlot, 156)
  return ok and type(v) == "number" and v > 0.5
end

local function report()
  if not debugOn() then
    return
  end
  local shown = {}
  for _, key in ipairs({ "kickHeight", "kickPush", "fallGravity" }) do
    local ok, value = pcall(getFlat, flats[key])
    if ok and type(value) == "number" then
      value = string.format("%.2f", value)
    else
      value = "unread"
    end
    shown[#shown + 1] = key .. " " .. string.format("%.0f", settings[key]) .. "% (TweakDB " .. value .. ")"
  end
  print("[CyberfallMenu] " .. table.concat(shown, ", "))
end

local function setter(key)
  return function(value)
    settings[key] = value
    save()
    apply()
    report()
  end
end

local function menu()
  local ui = GetMod("nativeSettings")
  if not ui then
    print("[CyberfallMenu] Native Settings UI is not installed, so there is no menu")
    return
  end
  local tab = "/Cyberfall"
  local section = tab .. "/walljump"
  if not ui.pathExists(tab) then
    ui.addTab(tab, "Cyberfall")
  end
  if ui.pathExists(section) then
    ui.removeSubcategory(section)
  end
  ui.addSubcategory(section, "Wall jump")

  ui.addRangeFloat(section, "Wall jump height", "How high jumping off a wall sends you. 100% is Cyberfall's own. Lower it if wall jumps send you too high.",
    0, 200, 5, "%.0f%%", settings.kickHeight, defaults.kickHeight, setter("kickHeight"))
  ui.addRangeFloat(section, "Wall jump push", "How hard jumping off a wall pushes you away from it and the way you look. 100% is Cyberfall's own.",
    0, 200, 5, "%.0f%%", settings.kickPush, defaults.kickPush, setter("kickPush"))
  ui.addRangeFloat(section, "Fall speed after a wall jump", "Gravity from a wall jump until you land, dash, double jump or grab a wall. 100% is the game's. Raise it if wall jumps feel floaty.",
    10, 300, 5, "%.0f%%", settings.fallGravity, defaults.fallGravity, setter("fallGravity"))
end

registerForEvent("onInit", function()
  load()
  apply()
  report()
  menu()
  Observe("PlayerPuppet", "OnGameAttached", function()
    apply()
  end)
end)
