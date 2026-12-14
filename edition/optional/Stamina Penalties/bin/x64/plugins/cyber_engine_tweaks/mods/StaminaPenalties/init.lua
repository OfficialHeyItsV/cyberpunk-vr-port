
local StaminaPenalties = { version = "sp3" }

local defaults = {
  enabled = true,
  blockSprint = true,
  jumpCut = 70,          -- percent of jump height taken away
  speedCut = 50,         -- percent of movement speed taken away
  recoverAt = 25,        -- stamina percent at which the penalty ends
  wallRunDrain = true,
  wallRunDrainRate = 20, -- stamina per second while wall-running
  noWeaponStamina = true, -- sp2: shooting and melee attacks use no stamina (on by default)
}

local limits = {
  jumpCut = { 0, 90 },
  speedCut = { 0, 90 },
  recoverAt = { 0, 100 },
  wallRunDrainRate = { 0, 60 },
}

local flats = {
  { "enabled", "StaminaPenalties.enabled", 1 },
  { "blockSprint", "StaminaPenalties.blockSprint", 1 },
  { "jumpCut", "StaminaPenalties.jumpCut", 100 },
  { "speedCut", "StaminaPenalties.speedCut", 100 },
  { "recoverAt", "StaminaPenalties.recoverAt", 1 },
  { "wallRunDrain", "StaminaPenalties.wallRunDrain", 1 },
  { "wallRunDrainRate", "StaminaPenalties.wallRunDrainRate", 1 },
  { "noWeaponStamina", "StaminaPenalties.noWeaponStamina", 1 },
}

local settings = {}
for key, value in pairs(defaults) do
  settings[key] = value
end

local function clamp(key, value)
  local range = limits[key]
  if range then
    if value < range[1] then
      return range[1]
    end
    if value > range[2] then
      return range[2]
    end
  end
  return value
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
        settings[key] = type(saved[key]) == "number" and clamp(key, saved[key]) or saved[key]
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

local function setFlat(flat, value)
  local done = TweakDB:SetFlat(flat, value)
  return done
end

local function getFlat(flat)
  local value = TweakDB:GetFlat(flat)
  return value
end

local warned = false

local function apply()
  for _, f in ipairs(flats) do
    local value = settings[f[1]]
    if type(value) == "number" then
      value = value / f[3]
    end
    local ok, done = pcall(setFlat, f[2], value)
    if not ok and not warned then
      warned = true
      print("[StaminaPenalties] could not set " .. f[2] .. ": " .. tostring(done))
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
  for _, f in ipairs(flats) do
    local ok, value = pcall(getFlat, f[2])
    shown[#shown + 1] = f[1] .. " " .. tostring(settings[f[1]]) .. " (TweakDB " .. (ok and tostring(value) or "unread") .. ")"
  end
  print("[StaminaPenalties] " .. table.concat(shown, ", "))
end

local dirty = false
local sinceChange = 0

local function changed(key, value)
  settings[key] = value
  apply()
  dirty = true
  sinceChange = 0
end

local function toggle(UI, key, label, tooltip)
  local value, didChange = UI.ToggleButton(label, settings[key] == true, tooltip)
  if didChange then
    changed(key, value == true)
  end
end

local function toggleInverted(UI, key, label, tooltip)
  local value, didChange = UI.ToggleButton(label, settings[key] ~= true, tooltip)
  if didChange then
    changed(key, value ~= true)
  end
end

local function slider(UI, key, label, step, tooltip)
  local range = limits[key]
  local value, didChange = UI.StepSliderFloat(label, settings[key], range[1], range[2], step, tooltip, defaults[key])
  if didChange and type(value) == "number" then
    value = clamp(key, math.floor(value / step + 0.5) * step)
    if value ~= settings[key] then
      changed(key, value)
    end
  end
end

function StaminaPenalties.DrawReflexSection(UI)
  ImGui.Spacing()
  ImGui.TextDisabled("Stamina Penalties (add-on)")
  ImGui.Separator()
  do
    toggle(UI, "enabled", "Zero-Stamina Penalty",
      "When stamina hits zero: no sprinting, lower jumps and slower movement, until stamina refills to Penalty Ends At.")
    toggleInverted(UI, "blockSprint", "Sprint At Zero (Slowed)",
      "On: V can still sprint while the penalty lasts, slowed by Move Speed Cut %. Off: no sprinting or crouch-sprinting while it lasts.")
    slider(UI, "jumpCut", "Jump Height Cut %", 1,
      "How much lower V jumps while the penalty lasts. 70 = 70% lower. 0 = jumps are not changed.")
    slider(UI, "speedCut", "Move Speed Cut %", 1,
      "How much slower V moves while the penalty lasts. 50 = half speed. 0 = speed is not changed.")
    slider(UI, "recoverAt", "Penalty Ends At %", 1,
      "Stamina (percent of full) at which the penalty ends. 0 = as soon as stamina starts to refill.")
    toggle(UI, "wallRunDrain", "Wall-Run Drain",
      "Wall-running (Cyberfall) uses stamina. Stamina does not refill while on a wall.")
    slider(UI, "wallRunDrainRate", "Wall-Run Drain / Sec", 1,
      "Stamina used per second of wall-running. Full stamina is 100.")
    toggle(UI, "noWeaponStamina", "No Weapon Stamina",
      "Shooting and melee attacks (swings, gun bashes, body slams) use no stamina. Blocking, dodging and leap attacks keep their costs.")
  end
end

registerForEvent("onInit", function()
  load()
  apply()
  report()
  Observe("PlayerPuppet", "OnGameAttached", function()
    apply()
  end)
end)

registerForEvent("onUpdate", function(delta)
  if dirty then
    sinceChange = sinceChange + (delta or 0)
    if sinceChange >= 0.5 then
      dirty = false
      save()
      report()
    end
  end
end)

registerForEvent("onOverlayClose", function()
  if dirty then
    dirty = false
    save()
    report()
  end
end)

return StaminaPenalties
