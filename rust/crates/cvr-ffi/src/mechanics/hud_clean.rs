//! HUD-01: THE CLEAN HUD (xr_hud_clean; F10 > HUD), formerly our fork's include/Runtimes/HudClean.hpp and the Beta
//! Patch's mods/cet/CyberpunkVRPort_Stereo/modules/hud_clean.lua. A flat sheet of everything, always, is what makes the
//! HUD feel like a monitor strapped to the face. With this on, the panel shows only what matters now:
//!   Hide      what VR replaces: the button hints and input prompts, the crouch indicator (the player is the one
//!             crouching), the quick slots and consumables (the belt, the holsters and the weapon wheel) and the stamina
//!             bar (the left forearm's readout has it).
//!   Relevant  what the game would leave up all the time (health, ammo, the minimap, the quest tracker, the cooldowns):
//!             it fades in while it matters -- what the Lua reported, measured here five times a second -- or when the
//!             eyes rest on where it sits (cvr-xr hud_quad.rs clean_gaze), and fades out again.
//!   Keep      everything else: the game already shows those only for their moment.
//! In a vehicle the minimap and its quest text are not touched. If the measure stops, every Relevant element stays up.
use super::belt::{h, m, player, tdb, transactions};
use crate::script_call::{enum_value, method_owned, Value};
use cvr_settings::hud_layout::{COUNT, ELEMENTS};
use red4ext_abi::cname::CName;
use std::sync::Mutex;

// What matters, a bit each (hud_clean.lua's): `hold` while the condition lasts, `pulse` for one change.
const HEALTH: u32 = 1;
const AMMO: u32 = 2;
const MAP: u32 = 4;
const QUEST: u32 = 8;
const BUFFS: u32 = 16;
const CONSUMABLES: u32 = 32;
const SIGNALS: usize = 6;
/// A hold bit, not an element: the player is in a vehicle.
const IN_VEHICLE: u32 = 64;
/// hud_clean.lua: five times a second; health under 40 % out of combat; a change of half a percent; the buffs every
/// fifth time.
const PERIOD: f32 = 0.2;
const LOW_HEALTH: f32 = 40.0;
const HEALTH_STEP: f32 = 0.5;
const BUFF_EVERY: u32 = 5;
/// clean::Signals::kStaleMs: no report for this long and every Relevant element is up.
const STALE_MS: u64 = 1500;

/// How long a one-off change keeps its element up (clean::PulseMs).
fn pulse_ms(signal: u32) -> u64 {
    if signal == QUEST || signal == MAP {
        8000
    } else if signal == HEALTH {
        5000
    } else {
        4000
    }
}
fn signal_for(key: &str) -> u32 {
    match key {
        "health" => HEALTH,
        "ammo" => AMMO,
        "minimap" | "minimap_alternate" => MAP,
        "quest" => QUEST,
        "cooldown" => BUFFS,
        _ => 0,
    }
}
fn hidden(key: &str) -> bool {
    matches!(key, "hints" | "input_prompt" | "crouch" | "quick_slots" | "consumables" | "stamina")
}
/// clean::PromptEntry: a button prompt by the game's own entry name, for any the element list does not know (another
/// mod's, a patch's).
fn prompt_entry(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.contains("hint") || n.contains("button_prompt") || n.contains("input_prompt")
}

/// clean::Signals: what the measure last reported.
struct Signals {
    hold: u32,
    reported: u64,
    until: [u64; SIGNALS],
}
impl Signals {
    fn report(&mut self, hold: u32, pulse: u32, now: u64) {
        self.hold = hold;
        self.reported = now;
        for i in 0..SIGNALS {
            if pulse >> i & 1 != 0 {
                self.until[i] = now + pulse_ms(1 << i);
            }
        }
    }
    fn fresh(&self, now: u64) -> bool {
        self.reported != 0 && now >= self.reported && now - self.reported <= STALE_MS
    }
    fn relevant(&self, signal: u32, now: u64) -> bool {
        if !self.fresh(now) {
            return true; // no report: leave it up
        }
        let slot = signal.trailing_zeros() as usize;
        self.hold & signal != 0 || (slot < SIGNALS && now < self.until[slot])
    }
    fn in_vehicle(&self, now: u64) -> bool {
        self.fresh(now) && self.hold & IN_VEHICLE != 0
    }
}

/// clean::Fader: one element's visibility. The eyes reveal it after a short rest on it, so a passing glance does not
/// flash it; it lingers a moment after they leave.
#[derive(Clone, Copy)]
struct Fader {
    value: f32,
    last: u64,
    gaze_since: u64,
    linger_until: u64,
}
impl Fader {
    const DWELL_MS: u64 = 180;
    const LINGER_MS: u64 = 1500;
    const IN_MS: f32 = 150.0;
    const OUT_MS: f32 = 450.0;
    const NEW: Fader = Fader { value: 1.0, last: 0, gaze_since: 0, linger_until: 0 };
    fn step(&mut self, relevant: bool, gaze_on: bool, now: u64) -> f32 {
        let dt = if self.last != 0 && now >= self.last { (now - self.last).min(100) as f32 } else { 0.0 };
        self.last = now;
        if gaze_on {
            if self.gaze_since == 0 {
                self.gaze_since = now;
            }
            if now - self.gaze_since >= Self::DWELL_MS {
                self.linger_until = now + Self::LINGER_MS;
            }
        } else {
            self.gaze_since = 0;
        }
        self.value = if relevant || now < self.linger_until {
            (self.value + dt / Self::IN_MS).min(1.0)
        } else {
            (self.value - dt / Self::OUT_MS).max(0.0)
        };
        self.value * self.value * (3.0 - 2.0 * self.value)
    }
}

struct Clean {
    signals: Signals,
    faders: [Fader; COUNT],
    /// Entry names the element list does not know: whether each is a button prompt (the name pool asked once).
    prompts: Vec<(u64, bool)>,
    // The measure's own state (hud_clean.lua's locals).
    elapsed: f32,
    ticks: u32,
    last_health: Option<f32>,
    last_quest: Option<i32>,
    last_buffs: Option<u32>,
}
static CLEAN: Mutex<Clean> = Mutex::new(Clean {
    signals: Signals { hold: 0, reported: 0, until: [0; SIGNALS] },
    faders: [Fader::NEW; COUNT],
    prompts: Vec::new(),
    elapsed: 0.0,
    ticks: 0,
    last_health: None,
    last_quest: None,
    last_buffs: None,
});
fn clean() -> std::sync::MutexGuard<'static, Clean> {
    CLEAN.lock().unwrap_or_else(|p| p.into_inner())
}

/// hud_clean.lua measure(): which always-on elements matter now; None without a player.
fn measure(c: &mut Clean) -> Option<(u32, u32)> {
    let p = player();
    if p.is_null() {
        return None;
    }
    let (mut hold, mut pulse) = (0u32, 0u32);
    let entity = m::<u64>(&p, "GetEntityID", &[]).unwrap_or(0);
    let combat = m::<bool>(&p, "IsInCombat", &[]) == Ok(true);
    if combat {
        hold |= HEALTH | CONSUMABLES;
    }
    let pools = super::game_system("GetStatPoolsSystem");
    let id = [entity, 0];
    let health = enum_value("gamedataStatPoolType", "Health")
        .and_then(|ty| m::<f32>(&pools, "GetStatPoolValue", &[Value::Ptr(id.as_ptr().cast()), Value::U64(ty as u64), Value::Bool(true)]).ok());
    if let Some(health) = health {
        if health < LOW_HEALTH && !combat {
            hold |= HEALTH;
        }
        if c.last_health.is_some_and(|last| (health - last).abs() >= HEALTH_STEP) {
            pulse |= HEALTH;
        }
        c.last_health = Some(health);
    }
    if !h(&transactions(), "GetItemInSlot", &[Value::Handle(&p), tdb("AttachmentSlots.WeaponRight")]).is_null() {
        hold |= AMMO;
    }
    // In a vehicle the minimap and its quest text are left exactly as they are.
    // SAFETY: the player, held; the vehicle handle locked (the mounted-vehicle lookup's method, else its global).
    let vehicle = unsafe {
        crate::script_call::call_handle(p.instance, "GetMountedVehicle", &[])
            .or_else(|| crate::script_call::call_global_handle(core::ptr::null_mut(), "GetMountedVehicle;GameObject", &[Value::Handle(&p)]))
    };
    if vehicle.is_some_and(|v| !v.is_null()) {
        hold |= IN_VEHICLE;
    }
    let journal = super::game_system("GetJournalManager");
    if !journal.is_null() {
        let entry = h(&journal, "GetTrackedEntry", &[]);
        let quest = if entry.is_null() { Ok(0) } else { m::<i32>(&journal, "GetEntryHash", &[Value::Handle(&entry)]) };
        if let Ok(quest) = quest {
            if c.last_quest.is_some_and(|last| last != quest) {
                pulse |= QUEST | MAP;
            }
            c.last_quest = Some(quest);
        }
    }
    c.ticks += 1;
    if c.ticks >= BUFF_EVERY {
        c.ticks = 0;
        let system = super::game_system("GetStatusEffectSystem");
        // SAFETY: the system, held; the array result owned while read.
        if let Some(list) = (!system.is_null()).then(|| unsafe { method_owned(system.instance, "GetAppliedEffects", &[Value::U64(entity)]) }).flatten() {
            // SAFETY: a DynArray: entries, capacity, size.
            let size = unsafe { *(list.as_ptr().add(0x0C) as *const u32) };
            if c.last_buffs.is_some_and(|last| last != size) {
                pulse |= BUFFS;
            }
            c.last_buffs = Some(size);
        }
    }
    Some((hold, pulse))
}

/// The mechanic's tick: with the clean HUD on, the measure five times a second (hud_clean.lua M.tick).
pub(in crate::mechanics) fn tick(dt: f32) {
    if cvr_settings::hud_layout::hud_clean() == 0 {
        return;
    }
    let mut c = clean();
    c.elapsed += dt.max(0.0);
    if c.elapsed < PERIOD {
        return;
    }
    c.elapsed = 0.0;
    if let Some((hold, pulse)) = measure(&mut c) {
        // SAFETY: a plain Win32 query.
        let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
        c.signals.report(hold, pulse, now);
    }
}

/// The HUD natives' walk, once a frame: with the clean HUD off every element's fader is reset (all up when it comes
/// back on); whether the player is in a vehicle (the projected map or the measure's report).
pub(crate) fn frame(on: bool, projected_map: bool, now: u64) -> bool {
    let mut c = clean();
    if !on {
        c.faders = [Fader::NEW; COUNT];
        return projected_map;
    }
    projected_map || c.signals.in_vehicle(now)
}

/// HUD-01: how much of one HUD entry the clean HUD shows (clean::ElementOpacity, src/Natives/HudPanel.cpp CleanOpacity):
/// `index` its element (-1 for one the list does not know), `rect` where it sits on the canvas (pixels), the eyes'
/// point on the main panel from cvr-xr (none without one).
pub(crate) fn opacity(index: i32, name: u64, rect: [f32; 4], canvas: [f32; 2], in_vehicle: bool, gaze: Option<(f32, f32)>, now: u64) -> f32 {
    let mut c = clean();
    if !(0..COUNT as i32).contains(&index) {
        // A button prompt the element list does not know: none on the panel.
        let prompt = match c.prompts.iter().find(|(n, _)| *n == name) {
            Some(&(_, prompt)) => prompt,
            None => {
                let prompt = prompt_entry(CName(name).text());
                c.prompts.push((name, prompt));
                prompt
            }
        };
        return if prompt { 0.0 } else { 1.0 };
    }
    let i = index as usize;
    let key = ELEMENTS[i].key;
    if hidden(key) {
        return 0.0;
    }
    let signal = signal_for(key);
    if signal == 0 {
        return 1.0;
    }
    if in_vehicle && (signal == MAP || signal == QUEST) {
        c.faders[i] = Fader::NEW;
        return 1.0;
    }
    // clean::GazeHits: the eyes on the element's rectangle, with a margin for the tracker's accuracy.
    let gaze_on = gaze.is_some_and(|(u, v)| {
        let (x, y, margin) = (u * canvas[0], v * canvas[1], 0.025 * canvas[1]);
        x >= rect[0] - margin && x <= rect[0] + rect[2] + margin && y >= rect[1] - margin && y <= rect[1] + rect[3] + margin
    });
    let relevant = c.signals.relevant(signal, now);
    c.faders[i].step(relevant, gaze_on, now)
}
