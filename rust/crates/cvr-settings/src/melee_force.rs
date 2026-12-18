//! Melee force for the 2.50 edition.
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

pub const FULL_SPEED_DEFAULT: f32 = 5.0;
pub const FULL_SPEED_MIN: f32 = 3.0;
pub const FULL_SPEED_MAX: f32 = 8.0;
pub const STAGGER_DEFAULT: f32 = 4.5;
pub const STAGGER_MIN: f32 = 2.5;
pub const STAGGER_MAX: f32 = 9.0;
pub const PUSH_DEFAULT: f32 = 0.25;
pub const PUSH_MIN: f32 = 0.0;
pub const PUSH_MAX: f32 = 3.0;
/// MEL-02: the hand's speed (m/s) from which a stroke that meets a body carries through it.
pub const PASS_SPEED_DEFAULT: f32 = 3.5;
pub const PASS_SPEED_MIN: f32 = 1.5;
pub const PASS_SPEED_MAX: f32 = 8.0;
/// MEL-03: the struck part's reaction strength, times.
pub const FLINCH_DEFAULT: f32 = 1.0;
pub const FLINCH_MIN: f32 = 0.0;
pub const FLINCH_MAX: f32 = 2.0;
pub const STRIKE_SPEED_DEFAULT: f32 = 2.0;
pub const STRIKE_SPEED_MIN: f32 = 0.5;
pub const STRIKE_SPEED_MAX: f32 = 5.0;
/// MEL-07 (r72): the hit sounds' loudness (the port's own sounds: the game's volume sliders do not reach them). MEL-09
/// (r73): up to twice the file's own level, at its own level by default (r72: at most the file's, 0.8 of it at first).
pub const HIT_VOLUME_DEFAULT: f32 = 1.0;
pub const HIT_VOLUME_MIN: f32 = 0.0;
pub const HIT_VOLUME_MAX: f32 = 4.0;
/// MEL-13 (r76): the swing sounds' loudness (the game's own whooshes, played by the port from their files).
pub const SWING_VOLUME_DEFAULT: f32 = 1.0;
pub const SWING_VOLUME_MIN: f32 = 0.0;
pub const SWING_VOLUME_MAX: f32 = 4.0;
pub const PULSE_STRENGTH_DEFAULT: f32 = 1.0;
pub const PULSE_STRENGTH_MIN: f32 = 0.25;
pub const PULSE_STRENGTH_MAX: f32 = 2.0;
/// MEL-25 (r82): how far a weapon pressed on someone moves the part it presses, times.
pub const NUDGE_DEFAULT: f32 = 1.0;
pub const NUDGE_MIN: f32 = 0.0;
pub const NUDGE_MAX: f32 = 2.0;
/// MEL-24 (r82): how far a Mantis blade reaches to bodies past its visible tip (VRCyberwarePoint 2, the posed blade04
/// joint and its section's measured 14.37 cm), m. 0: the tip itself.
pub const MANTIS_TIP_DEFAULT: f32 = 0.0;
pub const MANTIS_TIP_MIN: f32 = 0.0;
pub const MANTIS_TIP_MAX: f32 = 0.15;
/// MEL-24 (r82): how much bigger than the measured blade its boxes are on every side, m. 0: the blade as measured.
pub const MANTIS_PAD_DEFAULT: f32 = 0.0;
pub const MANTIS_PAD_MIN: f32 = 0.0;
pub const MANTIS_PAD_MAX: f32 = 0.03;
/// MEL-24 (r82): the Mantis Blades' meshes as measured (WolvenKit, the port's mantisblade meshes ma and wa; the
/// Mantis thread's r81 step 2), from the line from the hinge (VRCyberwarePoint 0) through blade05 (1), towards the
/// blade's back (VRCyberwarePoint 3 is 10 cm from the hinge that way): the housing, the first 26 cm from the hinge,
/// runs -1.5 to +5.2 cm and is 3 cm thick; the middle section 0 to 5.6 cm, 1.2 cm thick; the last 28 cm 0.6 to 3.2
/// cm, 0.7 cm thick. Boxes over the housing from -1.5 to +5.7 cm and 3 cm thick, and beyond it, to the visible tip,
/// from -0.7 to +5.7 cm and 1.6 cm thick, hold all of it (each section: from, to, half its thickness). Without the tip
/// (no point 2), it is 2.1 cm past blade05.
pub const MANTIS_HOUSING: f32 = 0.26;
pub const MANTIS_SECTIONS: [(f32, f32, f32); 2] = [(-0.015, 0.057, 0.015), (-0.007, 0.057, 0.008)];
pub const MANTIS_TIP_PAST_LAST: f32 = 0.021;
/// MEL-03: how long the struck part's push lasts (s), and how soon it is at its furthest.
pub const FLINCH_SECS: f64 = 0.45;
pub const FLINCH_PEAK: f64 = 0.07;
/// The least share of the weapon's damage a stroke deals (a tap).
pub const DAMAGE_FLOOR: f64 = 0.25;
/// The most (a stroke 3 m/s faster than the full-damage speed, and faster).
pub const DAMAGE_CAP: f64 = 1.6;
/// Both hands on the weapon put this much more force into a stroke.
pub const TWO_HANDS: f64 = 1.2;

static DAMAGE: AtomicBool = AtomicBool::new(true);
static REACTION: AtomicBool = AtomicBool::new(true);
static PUSH: AtomicBool = AtomicBool::new(true);
static PULSE: AtomicBool = AtomicBool::new(true);
/// MEL-02: a melee weapon in the hand stops on people (cvr-rig's physhands/melee.rs, cvr-ffi's melee_collide.rs).
static COLLIDE: AtomicBool = AtomicBool::new(true);
/// MEL-02: a fast stroke that meets a body catches on it a moment, then carries through.
static PASS: AtomicBool = AtomicBool::new(true);
/// MEL-03: the struck part of a living body is pushed along the stroke (cvr-ffi's melee_flinch.rs, cvr-rig's npc_grip).
static FLINCH: AtomicBool = AtomicBool::new(true);
/// MEL-04: a blunt stroke's (or a fist's) hit keeps only the hit shape the weapon crossed (blade/hooks.rs).
static ACCURATE: AtomicBool = AtomicBool::new(true);
/// MEL-05: a touch slower than the strike speed does not strike.
static STRIKE: AtomicBool = AtomicBool::new(true);
/// MEL-06: the stagger (and the impact, the knockdown) goes along the blow.
static ALONG: AtomicBool = AtomicBool::new(true);
/// MEL-07: a hit's own sound.
static HIT_SOUNDS: AtomicBool = AtomicBool::new(true);
/// MEL-08: a hit whose attack the game handed back as another object is matched to its stroke by the person struck.
static BY_PERSON: AtomicBool = AtomicBool::new(true);
/// MEL-09: the game's hit sound played a second time, on V, so it is heard over the fight.
static GAME_SOUND_LOUD: AtomicBool = AtomicBool::new(true);
/// MEL-11 (r76): the people near the hands are solid while a melee weapon is in hand (cvr-ffi hand_collision, which
/// left them out with anything but empty hands or a gun, so MEL-02's weapon never met a body).
static PEOPLE_SOLID: AtomicBool = AtomicBool::new(true);
/// MEL-12 (r76): a stroke strikes at the arm's speed: a short stroke against a body is judged by the hand's own travel
/// (not the blade's tip, which a turn of the wrist moves fast), and a blade pushed tip first goes in only at the strike
/// speed (slower, it stops on the body).
static ARM_STRIKE: AtomicBool = AtomicBool::new(true);
/// MEL-13 (r76): the game's own melee sounds (its swings' whooshes and its weapons' impacts) played by the port from
/// their files (CyberpunkVRPort_MeleeSounds\game\<the game's event>.wav, taken from the game's own sound archive), at
/// this section's volumes; a sound without its file plays through the game as before.
static GAME_SOUNDS: AtomicBool = AtomicBool::new(true);
static DOWNED: AtomicBool = AtomicBool::new(true);
static CORPSES: AtomicBool = AtomicBool::new(true);
static MANTIS_COLLIDE: AtomicBool = AtomicBool::new(true);
static CORPSE_STEADY: AtomicBool = AtomicBool::new(true);
static MANTIS_HOLD: AtomicBool = AtomicBool::new(true);
static NUDGE: AtomicBool = AtomicBool::new(true);
static NUDGE_SCALE: AtomicU32 = AtomicU32::new(NUDGE_DEFAULT.to_bits());
static MANTIS_TIP: AtomicU32 = AtomicU32::new(MANTIS_TIP_DEFAULT.to_bits());
static MANTIS_PAD: AtomicU32 = AtomicU32::new(MANTIS_PAD_DEFAULT.to_bits());
static SWING_VOLUME: AtomicU32 = AtomicU32::new(SWING_VOLUME_DEFAULT.to_bits());
static PULSE_STRENGTH: AtomicU32 = AtomicU32::new(PULSE_STRENGTH_DEFAULT.to_bits());
static STRIKE_SPEED: AtomicU32 = AtomicU32::new(STRIKE_SPEED_DEFAULT.to_bits());
static HIT_VOLUME: AtomicU32 = AtomicU32::new(HIT_VOLUME_DEFAULT.to_bits());
static PASS_SPEED: AtomicU32 = AtomicU32::new(PASS_SPEED_DEFAULT.to_bits());
static FLINCH_SCALE: AtomicU32 = AtomicU32::new(FLINCH_DEFAULT.to_bits());
static FULL_SPEED: AtomicU32 = AtomicU32::new(FULL_SPEED_DEFAULT.to_bits());
static STAGGER: AtomicU32 = AtomicU32::new(STAGGER_DEFAULT.to_bits());
static PUSH_SCALE: AtomicU32 = AtomicU32::new(PUSH_DEFAULT.to_bits());

/// A stroke's damage follows its speed.
pub fn damage_on() -> bool {
    DAMAGE.load(Relaxed)
}
pub fn set_damage(on: bool) {
    DAMAGE.store(on, Relaxed);
}
/// The person's reaction follows the stroke's force.
pub fn reaction_on() -> bool {
    REACTION.load(Relaxed)
}
pub fn set_reaction(on: bool) {
    REACTION.store(on, Relaxed);
}
/// A killed body and a ragdoll the stroke goes through are pushed along it.
pub fn push_on() -> bool {
    PUSH.load(Relaxed)
}
pub fn set_push(on: bool) {
    PUSH.store(on, Relaxed);
}
/// The hit's pulse in the hand follows the stroke's force.
pub fn pulse_on() -> bool {
    PULSE.load(Relaxed)
}
pub fn set_pulse(on: bool) {
    PULSE.store(on, Relaxed);
}
pub fn collide_on() -> bool {
    COLLIDE.load(Relaxed)
}
pub fn set_collide(on: bool) {
    COLLIDE.store(on, Relaxed);
}
pub fn pass_on() -> bool {
    PASS.load(Relaxed)
}
pub fn set_pass(on: bool) {
    PASS.store(on, Relaxed);
}
pub fn flinch_on() -> bool {
    FLINCH.load(Relaxed)
}
pub fn set_flinch(on: bool) {
    FLINCH.store(on, Relaxed);
}
pub fn accurate_on() -> bool {
    ACCURATE.load(Relaxed)
}
pub fn set_accurate(on: bool) {
    ACCURATE.store(on, Relaxed);
}
pub fn strike_on() -> bool {
    STRIKE.load(Relaxed)
}
pub fn set_strike(on: bool) {
    STRIKE.store(on, Relaxed);
}
pub fn along_on() -> bool {
    ALONG.load(Relaxed)
}
pub fn set_along(on: bool) {
    ALONG.store(on, Relaxed);
}
pub fn hit_sounds_on() -> bool {
    HIT_SOUNDS.load(Relaxed)
}
pub fn set_hit_sounds(on: bool) {
    HIT_SOUNDS.store(on, Relaxed);
}
pub fn by_person_on() -> bool {
    BY_PERSON.load(Relaxed)
}
pub fn set_by_person(on: bool) {
    BY_PERSON.store(on, Relaxed);
}
pub fn game_sound_loud_on() -> bool {
    GAME_SOUND_LOUD.load(Relaxed)
}
pub fn set_game_sound_loud(on: bool) {
    GAME_SOUND_LOUD.store(on, Relaxed);
}
pub fn people_solid_on() -> bool {
    PEOPLE_SOLID.load(Relaxed)
}
pub fn set_people_solid(on: bool) {
    PEOPLE_SOLID.store(on, Relaxed);
}
pub fn arm_strike_on() -> bool {
    ARM_STRIKE.load(Relaxed)
}
pub fn set_arm_strike(on: bool) {
    ARM_STRIKE.store(on, Relaxed);
}
pub fn game_sounds_on() -> bool {
    GAME_SOUNDS.load(Relaxed)
}
pub fn set_game_sounds(on: bool) {
    GAME_SOUNDS.store(on, Relaxed);
}
pub fn downed_on() -> bool {
    DOWNED.load(Relaxed)
}
pub fn set_downed(on: bool) {
    DOWNED.store(on, Relaxed);
}
pub fn corpses_on() -> bool {
    CORPSES.load(Relaxed)
}
pub fn set_corpses(on: bool) {
    CORPSES.store(on, Relaxed);
}
pub fn mantis_collide_on() -> bool {
    MANTIS_COLLIDE.load(Relaxed)
}
pub fn set_mantis_collide(on: bool) {
    MANTIS_COLLIDE.store(on, Relaxed);
}
pub fn corpse_steady_on() -> bool {
    CORPSE_STEADY.load(Relaxed)
}
pub fn set_corpse_steady(on: bool) {
    CORPSE_STEADY.store(on, Relaxed);
}
pub fn mantis_hold_on() -> bool {
    MANTIS_HOLD.load(Relaxed)
}
pub fn set_mantis_hold(on: bool) {
    MANTIS_HOLD.store(on, Relaxed);
}
pub fn nudge_on() -> bool {
    NUDGE.load(Relaxed)
}
pub fn set_nudge(on: bool) {
    NUDGE.store(on, Relaxed);
}
fn get(a: &AtomicU32, min: f32, max: f32, default: f32) -> f32 {
    let v = f32::from_bits(a.load(Relaxed));
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        default
    }
}
fn set(a: &AtomicU32, v: f32, min: f32, max: f32) {
    if v.is_finite() {
        a.store(v.clamp(min, max).to_bits(), Relaxed);
    }
}
/// The stroke speed (m/s) that deals the weapon's full damage.
pub fn full_speed() -> f32 {
    get(&FULL_SPEED, FULL_SPEED_MIN, FULL_SPEED_MAX, FULL_SPEED_DEFAULT)
}
pub fn set_full_speed(v: f32) {
    set(&FULL_SPEED, v, FULL_SPEED_MIN, FULL_SPEED_MAX);
}
/// The force that staggers (the game's stagger); 0.55 of it is the game's impact, 1.6 times it a knockdown.
pub fn stagger_force() -> f32 {
    get(&STAGGER, STAGGER_MIN, STAGGER_MAX, STAGGER_DEFAULT)
}
pub fn set_stagger_force(v: f32) {
    set(&STAGGER, v, STAGGER_MIN, STAGGER_MAX);
}
/// The pushes' strength, times.
pub fn push_scale() -> f32 {
    get(&PUSH_SCALE, PUSH_MIN, PUSH_MAX, PUSH_DEFAULT)
}
pub fn set_push_scale(v: f32) {
    set(&PUSH_SCALE, v, PUSH_MIN, PUSH_MAX);
}
/// The hand's speed from which a stroke carries through a body (MEL-02).
pub fn pass_speed() -> f32 {
    get(&PASS_SPEED, PASS_SPEED_MIN, PASS_SPEED_MAX, PASS_SPEED_DEFAULT)
}
pub fn set_pass_speed(v: f32) {
    set(&PASS_SPEED, v, PASS_SPEED_MIN, PASS_SPEED_MAX);
}
/// The least stroke speed that strikes (MEL-05).
pub fn strike_speed() -> f32 {
    get(&STRIKE_SPEED, STRIKE_SPEED_MIN, STRIKE_SPEED_MAX, STRIKE_SPEED_DEFAULT)
}
pub fn set_strike_speed(v: f32) {
    set(&STRIKE_SPEED, v, STRIKE_SPEED_MIN, STRIKE_SPEED_MAX);
}
/// The hit sounds' loudness (MEL-07).
pub fn hit_volume() -> f32 {
    get(&HIT_VOLUME, HIT_VOLUME_MIN, HIT_VOLUME_MAX, HIT_VOLUME_DEFAULT)
}
pub fn set_hit_volume(v: f32) {
    set(&HIT_VOLUME, v, HIT_VOLUME_MIN, HIT_VOLUME_MAX);
}
/// The swing sounds' loudness (MEL-13).
pub fn swing_volume() -> f32 {
    get(&SWING_VOLUME, SWING_VOLUME_MIN, SWING_VOLUME_MAX, SWING_VOLUME_DEFAULT)
}
pub fn set_swing_volume(v: f32) {
    set(&SWING_VOLUME, v, SWING_VOLUME_MIN, SWING_VOLUME_MAX);
}
/// The hit vibration's strength, times (MEL-09).
pub fn pulse_strength() -> f32 {
    get(&PULSE_STRENGTH, PULSE_STRENGTH_MIN, PULSE_STRENGTH_MAX, PULSE_STRENGTH_DEFAULT)
}
pub fn set_pulse_strength(v: f32) {
    set(&PULSE_STRENGTH, v, PULSE_STRENGTH_MIN, PULSE_STRENGTH_MAX);
}
/// The struck part's reaction strength, times (MEL-03).
pub fn flinch_scale() -> f32 {
    get(&FLINCH_SCALE, FLINCH_MIN, FLINCH_MAX, FLINCH_DEFAULT)
}
pub fn set_flinch_scale(v: f32) {
    set(&FLINCH_SCALE, v, FLINCH_MIN, FLINCH_MAX);
}
/// How far a pressed part moves, times (MEL-25).
pub fn nudge_scale() -> f32 {
    get(&NUDGE_SCALE, NUDGE_MIN, NUDGE_MAX, NUDGE_DEFAULT)
}
pub fn set_nudge_scale(v: f32) {
    set(&NUDGE_SCALE, v, NUDGE_MIN, NUDGE_MAX);
}
/// How far a Mantis blade reaches past its last joint, m (MEL-24).
pub fn mantis_tip() -> f32 {
    get(&MANTIS_TIP, MANTIS_TIP_MIN, MANTIS_TIP_MAX, MANTIS_TIP_DEFAULT)
}
pub fn set_mantis_tip(v: f32) {
    set(&MANTIS_TIP, v, MANTIS_TIP_MIN, MANTIS_TIP_MAX);
}
/// How wide a Mantis blade is to bodies, m (MEL-24).
pub fn mantis_pad() -> f32 {
    get(&MANTIS_PAD, MANTIS_PAD_MIN, MANTIS_PAD_MAX, MANTIS_PAD_DEFAULT)
}
pub fn set_mantis_pad(v: f32) {
    set(&MANTIS_PAD, v, MANTIS_PAD_MIN, MANTIS_PAD_MAX);
}

// ---------------------------------------------------------------- MEL-14: the section saved
/// MEL-14 (r76): the file this section is kept in, under the plugin's config folder (cyberpunkvrport\config). Written by
/// the port when a value changes (cvr-ffi melee_force.rs), read at the first frame. vrport.ini is not touched.
pub const SAVED_FILE: &str = "physical_melee.ini";
type Switch = (&'static str, fn() -> bool, fn(bool));
type Slider = (&'static str, fn() -> f32, fn(f32), f32);
const SWITCHES: [Switch; 22] = [
    ("damage", damage_on, set_damage),
    ("reaction", reaction_on, set_reaction),
    ("push", push_on, set_push),
    ("pulse", pulse_on, set_pulse),
    ("collide", collide_on, set_collide),
    ("pass", pass_on, set_pass),
    ("flinch", flinch_on, set_flinch),
    ("accurate", accurate_on, set_accurate),
    ("strike", strike_on, set_strike),
    ("along", along_on, set_along),
    ("hit_sounds", hit_sounds_on, set_hit_sounds),
    ("by_person", by_person_on, set_by_person),
    ("game_sound_loud", game_sound_loud_on, set_game_sound_loud),
    ("people_solid", people_solid_on, set_people_solid),
    ("arm_strike", arm_strike_on, set_arm_strike),
    ("game_sounds", game_sounds_on, set_game_sounds),
    ("downed", downed_on, set_downed),
    ("corpses", corpses_on, set_corpses),
    ("mantis_collide", mantis_collide_on, set_mantis_collide),
    ("corpse_steady", corpse_steady_on, set_corpse_steady),
    ("mantis_hold", mantis_hold_on, set_mantis_hold),
    ("nudge", nudge_on, set_nudge),
];
const SLIDERS: [Slider; 12] = [
    ("full_speed", full_speed, set_full_speed, FULL_SPEED_DEFAULT),
    ("stagger_force", stagger_force, set_stagger_force, STAGGER_DEFAULT),
    ("push_strength", push_scale, set_push_scale, PUSH_DEFAULT),
    ("pass_speed", pass_speed, set_pass_speed, PASS_SPEED_DEFAULT),
    ("strike_speed", strike_speed, set_strike_speed, STRIKE_SPEED_DEFAULT),
    ("hit_volume", hit_volume, set_hit_volume, HIT_VOLUME_DEFAULT),
    ("swing_volume", swing_volume, set_swing_volume, SWING_VOLUME_DEFAULT),
    ("pulse_strength", pulse_strength, set_pulse_strength, PULSE_STRENGTH_DEFAULT),
    ("flinch_scale", flinch_scale, set_flinch_scale, FLINCH_DEFAULT),
    ("nudge_scale", nudge_scale, set_nudge_scale, NUDGE_DEFAULT),
    ("mantis_tip", mantis_tip, set_mantis_tip, MANTIS_TIP_DEFAULT),
    ("mantis_pad", mantis_pad, set_mantis_pad, MANTIS_PAD_DEFAULT),
];
/// MEL-14: the section as its file holds it (key=value lines).
pub fn saved_text() -> String {
    let mut t = String::from("; F10 > Controls > PHYSICAL MELEE, written by the port when a value changes (MEL-14). Delete this file for the defaults.\n");
    for (k, get, _) in SWITCHES {
        t.push_str(&format!("{k}={}\n", u8::from(get())));
    }
    for (k, get, _, _) in SLIDERS {
        t.push_str(&format!("{k}={:.3}\n", get()));
    }
    t
}
pub const R76_PUSH_KEY: &str = "push_scale";
/// One value a saved file sets: a switch or a slider, by its place in SWITCHES or SLIDERS.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SavedValue {
    Switch(usize, bool),
    Slider(usize, f32),
}
/// The file's key=value lines (blank lines and comments left out).
fn saved_lines(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            return None;
        }
        line.split_once('=').map(|(k, v)| (k.trim(), v.trim()))
    })
}
/// MEL-14: the values a file sets (an unknown key, a bad value or a comment left alone); MEL-15: r76's push halved.
fn saved_values(text: &str) -> Vec<SavedValue> {
    let mut out = Vec::new();
    let mut r76_push = None;
    for (k, v) in saved_lines(text) {
        if let Some(i) = SWITCHES.iter().position(|(name, _, _)| *name == k) {
            match v {
                "1" | "true" | "on" => out.push(SavedValue::Switch(i, true)),
                "0" | "false" | "off" => out.push(SavedValue::Switch(i, false)),
                _ => {}
            }
        } else if let Some(i) = SLIDERS.iter().position(|(name, _, _, _)| *name == k) {
            if let Ok(x) = v.parse::<f32>() {
                if x.is_finite() {
                    out.push(SavedValue::Slider(i, x));
                }
            }
        } else if k == R76_PUSH_KEY {
            if let Ok(x) = v.parse::<f32>() {
                if x.is_finite() {
                    r76_push = Some(x * 0.5);
                }
            }
        }
    }
    if let (Some(x), Some(i)) = (r76_push, SLIDERS.iter().position(|(name, _, _, _)| *name == "push_strength")) {
        if !out.iter().any(|v| matches!(v, SavedValue::Slider(j, _) if *j == i)) {
            out.push(SavedValue::Slider(i, x));
        }
    }
    out
}
/// MEL-15: the file is r76's (its push under R76_PUSH_KEY, none under push_strength), so its push was taken halved.
pub fn r76_push_halved(text: &str) -> bool {
    let keys: Vec<&str> = saved_lines(text).map(|(k, _)| k).collect();
    keys.contains(&R76_PUSH_KEY) && !keys.contains(&"push_strength")
}
/// MEL-14: the file's values taken in (each slider clamped to its range; an unknown key, a bad value or a comment left
/// alone): how many were taken.
pub fn apply_saved(text: &str) -> usize {
    let values = saved_values(text);
    for v in &values {
        match *v {
            SavedValue::Switch(i, on) => (SWITCHES[i].2)(on),
            SavedValue::Slider(i, x) => (SLIDERS[i].2)(x),
        }
    }
    values.len()
}
/// MEL-14: every switch on and every slider at its default (the panel's button).
pub fn reset_defaults() {
    for (_, _, set) in SWITCHES {
        set(true);
    }
    for (_, _, set, d) in SLIDERS {
        set(d);
    }
}

// ---------------------------------------------------------------- the rules
/// The share of the weapon's damage a stroke of `speed` m/s deals: in proportion up to `full` (never under a quarter),
/// then 0.2 more per m/s, at most 1.6. Replaces the old step (x1.5 from 6 m/s) while the switch is on.
pub fn damage_factor(speed: f64, full: f64) -> f64 {
    let full = if full.is_finite() && full > 0.5 { full } else { f64::from(FULL_SPEED_DEFAULT) };
    if !speed.is_finite() || speed <= 0.0 {
        return DAMAGE_FLOOR;
    }
    if speed <= full {
        (speed / full).max(DAMAGE_FLOOR)
    } else {
        (1.0 + 0.2 * (speed - full)).min(DAMAGE_CAP)
    }
}
/// Only recognized, physically tracked melee weapons enter the new curve.
/// Leave katana tuning and non-melee uses (e.g. a firearm bash) intact.
pub fn linear_melee(kind: &str) -> bool {
    !matches!(kind, "" | "Wea_Katana")
}

/// The full-speed slider remains the 1x point. Preserve Gorilla Arms'
/// existing 4/6 calibration. The input ceiling matches the attack ticket.
pub fn swing_factor(kind: &str, speed: f64, full: f64) -> f64 {
    if !linear_melee(kind) {
        return damage_factor(speed, full);
    }
    let base = if full.is_finite() && full > 0.5 { full } else { f64::from(FULL_SPEED_DEFAULT) };
    let reference = if kind == "Cyb_StrongArms" { base * (4.0 / 6.0) } else { base };
    if speed.is_finite() { speed.clamp(0.0, 30.0) / reference } else { 0.0 }
}

/// The weight a weapon puts behind a stroke, by its item type (gamedataItemType's member name); 1 for any other.
pub fn weight(item_type: &str) -> f64 {
    match item_type {
        "Wea_Knife" => 0.70,
        "Wea_ShortBlade" => 0.75,
        "Wea_Machete" => 0.95,
        "Wea_Katana" | "Wea_Sword" | "Wea_LongBlade" | "Cyb_MantisBlades" | "Wea_Melee" => 1.0,
        "Wea_Axe" | "Wea_Chainsword" => 1.15,
        "Wea_OneHandedClub" => 1.20,
        "Wea_TwoHandedClub" => 1.45,
        "Wea_Hammer" => 1.80,
        "Wea_Fists" => 0.85,
        "Cyb_StrongArms" => 1.60,
        "Cyb_NanoWires" => 0.60,
        _ => 1.0,
    }
}
/// A stroke's force: its speed times the weapon's weight, 1.2 times with both hands on it.
pub fn force(speed: f64, weight: f64, two_hands: bool) -> f64 {
    let s = if speed.is_finite() { speed.clamp(0.0, 30.0) } else { 0.0 };
    let w = if weight.is_finite() { weight.clamp(0.1, 5.0) } else { 1.0 };
    s * w * if two_hands { TWO_HANDS } else { 1.0 }
}
/// The reaction a force asks the game for: 0 a flinch (Twitch), 1 the game's impact, 2 a stagger, 3 a knockdown.
pub fn level(force: f64, stagger: f64) -> i32 {
    let s = if stagger.is_finite() && stagger > 0.1 { stagger } else { f64::from(STAGGER_DEFAULT) };
    if force >= 1.6 * s {
        3
    } else if force >= s {
        2
    } else if force >= 0.55 * s {
        1
    } else {
        0
    }
}
pub fn level_name(level: i32) -> &'static str {
    match level {
        0 => "a flinch",
        1 => "an impact",
        2 => "a stagger",
        3 => "a knockdown",
        _ => "the game's own",
    }
}
/// The attack's reaction severity (AttackData's hitReactionMin / Max) for a level: a light stroke gets exactly its
/// level; a strong one (the trigger held) never less than its record gives, its open maximum (-1) kept.
pub fn severity(level: i32, stock_min: i32, stock_max: i32, light: bool) -> (i32, i32) {
    let level = level.clamp(0, 3);
    if light {
        (level, level)
    } else {
        (stock_min.max(level), if stock_max < 0 { -1 } else { stock_max.max(level) })
    }
}
/// A killing blow's push (the impulse along the stroke): force x 2 x the push strength (0.5 by default from r73, 0.25 from r77).
pub fn kill_impulse(force: f64, scale: f64) -> f64 {
    (force * 2.0 * scale).clamp(0.0, 150.0)
}
/// A stroke through a ragdoll: speed x weight x 1.5 x the push strength (0.5 by default from r73, 0.25 from r77).
pub fn touch_impulse(speed: f64, weight: f64, scale: f64) -> f64 {
    (speed * weight * 1.5 * scale).clamp(0.0, 150.0)
}
/// MEL-05: whether a stroke of `speed` m/s that touches a person strikes them: at the least speed `least` or faster.
pub fn strikes(speed: f64, least: f64) -> bool {
    if !(least.is_finite() && least > 0.0) {
        return true;
    }
    speed.is_finite() && speed >= least
}
/// MEL-12 (r76): the hand's speed (m/s) from which a blade pushed tip first is a thrust that goes in (`base`, r71's 0.8,
/// or the strike speed `least` when that is more): a slower push stops on the body. `arm` is MEL-12's switch, `strike`
/// MEL-05's.
pub fn thrust_least(base: f64, least: f64, arm: bool, strike: bool) -> f64 {
    if arm && strike && least.is_finite() && least > base {
        least
    } else {
        base
    }
}
/// MEL-12 (r76): a short stroke's speed against a body -- the blade's own motion (`blade`, its tip's when that moved
/// more), no faster than the hand's own travel (`hand`): a turn of the wrist swings a katana's tip fast with the hand
/// still. `arm` is MEL-12's switch; off, the blade's as before.
pub fn short_stroke_speed(blade: f64, hand: f64, arm: bool) -> f64 {
    let b = if blade.is_finite() { blade.max(0.0) } else { 0.0 };
    if !arm {
        return b;
    }
    let h = if hand.is_finite() { hand.max(0.0) } else { 0.0 };
    b.min(h)
}
/// MEL-06: gamedataMeleeAttackDirection's members, by value: the way a melee attack record's swing goes, as the attacker
/// sees it. The game turns a struck person's reaction by it (HitReactionComponent.SetAnimVariation).
pub const DIRECTIONS: [&str; 9] =
    ["Center", "DownToUp", "LeftDownToRightUp", "LeftToRight", "LeftUpToRightDown", "RightDownToLeftUp", "RightToLeft", "RightUpToLeftDown", "UpToDown"];
/// MEL-06: the way a stroke went as the attacker sees it, a gamedataMeleeAttackDirection: `motion` the stroke's travel,
/// `toward` the attacker's look at the struck person (both in the world, z up; `toward`'s height is left out). A stroke
/// mostly along the look (at least `thrust` of it) is a thrust (Center); else the nearest of the eight ways across.
/// None when either is too short to tell.
pub fn stroke_direction(motion: [f64; 3], toward: [f64; 3], thrust: f64) -> Option<i32> {
    let m = (motion[0] * motion[0] + motion[1] * motion[1] + motion[2] * motion[2]).sqrt();
    let t = (toward[0] * toward[0] + toward[1] * toward[1]).sqrt();
    if !(m.is_finite() && t.is_finite()) || m < 1e-6 || t < 1e-6 {
        return None;
    }
    let (fx, fy) = (toward[0] / t, toward[1] / t);
    // the attacker's right, z up: the look turned a quarter clockwise seen from above
    let (rx, ry) = (fy, -fx);
    let along = (motion[0] * fx + motion[1] * fy) / m;
    if along.abs() >= thrust {
        return Some(0);
    }
    let x = (motion[0] * rx + motion[1] * ry) / m;
    let y = motion[2] / m;
    if x.abs() < 1e-6 && y.abs() < 1e-6 {
        return Some(0);
    }
    let a = y.atan2(x).to_degrees();
    Some(match a {
        a if (-22.5..22.5).contains(&a) => 3,    // LeftToRight
        a if (22.5..67.5).contains(&a) => 2,     // LeftDownToRightUp
        a if (67.5..112.5).contains(&a) => 1,    // DownToUp
        a if (112.5..157.5).contains(&a) => 5,   // RightDownToLeftUp
        a if (-67.5..-22.5).contains(&a) => 4,   // LeftUpToRightDown
        a if (-112.5..-67.5).contains(&a) => 8,  // UpToDown
        a if (-157.5..-112.5).contains(&a) => 7, // RightUpToLeftDown
        _ => 6,                                  // RightToLeft
    })
}
/// MEL-06: what the game's reaction takes from a melee hit (HitReactionComponent.StoreHitData's arguments): the
/// quadrant the attack comes from (1..4), the struck zone (EHitReactionZone) and the animation's variation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anim {
    pub quadrant: i32,
    pub zone: i32,
    pub variation: i32,
}
/// EHitReactionZone's members the game's turn reads.
const HEAD: i32 = 0;
const CHEST_LEFT: i32 = 1;
const CHEST_RIGHT: i32 = 4;
const ABDOMEN: i32 = 7;
const LEG_LEFT: i32 = 8;
const LEG_RIGHT: i32 = 9;
/// The game's two turns of the quadrant: A one back (the swings from the left), B one forward (from the right).
fn turn_a(q: i32) -> i32 {
    match q {
        1 => 4,
        2 => 1,
        3 => 2,
        4 => 3,
        _ => 3,
    }
}
fn turn_b(q: i32) -> i32 {
    match q {
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 1,
        _ => 1,
    }
}
/// The game's left / right split of a zone by the quadrant: `left` for 1 and 2, `right` for 3 and 4.
fn split(q: i32, left: i32, right: i32) -> i32 {
    if q == 1 || q == 2 {
        left
    } else {
        right
    }
}
/// MEL-06: HitReactionComponent.SetAnimVariation's turn for a melee hit of a record swinging `d`
/// (gamedataMeleeAttackDirection): the quadrant `q0` the two facings give, the struck zone `zone0`, the reaction alive
/// (anything but a twitch or a death: the variation is the direction's band of three plus `offset`) or a death (the
/// variation kept: `offset`), a knockdown, a heavy hit (a death's). None for a direction it does not know.
pub fn anim_for(d: i32, q0: i32, zone0: i32, alive: bool, knockdown: bool, heavy: bool, offset: i32) -> Option<Anim> {
    let (mut q, mut zone) = (q0, zone0);
    if alive {
        match d {
            0 => {}
            1 => {
                if zone == LEG_LEFT || zone == LEG_RIGHT {
                    zone = HEAD;
                }
            }
            2 | 3 | 4 => {
                q = turn_a(q);
                if d == 3 && zone == ABDOMEN {
                    q = turn_a(q);
                }
                if d == 4 && knockdown {
                    zone = split(q, LEG_LEFT, LEG_RIGHT);
                }
                if zone == ABDOMEN {
                    zone = split(q, CHEST_LEFT, CHEST_RIGHT);
                }
            }
            5 | 6 | 7 => {
                q = turn_b(q);
                if d == 6 && zone == ABDOMEN {
                    q = turn_b(q);
                }
                if d == 7 && knockdown {
                    zone = split(q, LEG_RIGHT, LEG_LEFT);
                }
                if zone == ABDOMEN {
                    zone = split(q, CHEST_RIGHT, CHEST_LEFT);
                }
            }
            8 => {
                if knockdown {
                    zone = split(q, LEG_LEFT, LEG_RIGHT);
                }
            }
            _ => return None,
        }
        return Some(Anim { quadrant: q, zone, variation: 3 * d + offset });
    }
    match d {
        0 | 1 => {}
        8 => {
            if knockdown || heavy {
                zone = split(q, LEG_LEFT, LEG_RIGHT);
            }
        }
        2 | 3 | 4 => {
            q = turn_a(q);
            if d == 3 && zone == ABDOMEN {
                q = turn_a(q);
            }
            if d == 4 && (knockdown || heavy) {
                zone = split(q, LEG_LEFT, LEG_RIGHT);
            }
            if zone == ABDOMEN {
                zone = split(q, CHEST_LEFT, CHEST_RIGHT);
            }
        }
        5 | 6 | 7 => {
            q = turn_b(q);
            if d == 6 && zone == ABDOMEN {
                q = turn_b(q);
            }
            if d == 7 && (knockdown || heavy) {
                zone = split(q, LEG_RIGHT, LEG_LEFT);
            }
            if zone == ABDOMEN {
                zone = split(q, CHEST_RIGHT, CHEST_LEFT);
            }
        }
        _ => return None,
    }
    Some(Anim { quadrant: q, zone, variation: offset })
}
/// MEL-06: the game's reaction `given` (StoreHitData's quadrant, zone and variation, from a record swinging `from`) as
/// it would be for a swing going `to`. The quadrant before the turn and (when `zone0` is None) the struck zone are
/// found from `given` itself: only an answer every reading of it agrees on is given; None when `given` is not what the
/// game's rule gives for `from` (the rule is not the one this knows: the reaction is left as the game made it).
pub fn redirect(from: i32, to: i32, given: Anim, zone0: Option<i32>, alive: bool, knockdown: bool, heavy: bool) -> Option<Anim> {
    if !(0..=8).contains(&from) || !(0..=8).contains(&to) {
        return None;
    }
    let offset = if alive { given.variation - 3 * from } else { given.variation };
    if alive && !(0..=2).contains(&offset) {
        return None;
    }
    let zones: Vec<i32> = match zone0 {
        Some(z) if (0..=10).contains(&z) => vec![z],
        _ => (0..=10).collect(),
    };
    let mut answer: Option<Anim> = None;
    for q0 in 1..=4 {
        for &z0 in &zones {
            if anim_for(from, q0, z0, alive, knockdown, heavy, offset) != Some(given) {
                continue;
            }
            let a = anim_for(to, q0, z0, alive, knockdown, heavy, offset)?;
            match answer {
                Some(b) if b != a => return None,
                _ => answer = Some(a),
            }
        }
    }
    answer
}
/// MEL-07: the hit sounds' slots, in their file names: a blade's or a blunt weapon's (a club, a hammer, a fist,
/// Gorilla Arms) hit on flesh or on metal (a robot, a drone, a mech).
pub const HIT_SLOTS: [&str; 4] = ["blade_flesh", "blade_metal", "blunt_flesh", "blunt_metal"];
/// The folder the hit sounds are read from, under the plugin's Lua mods folder (cyberpunkvrport\lua).
pub const HIT_SOUND_DIR: &str = "CyberpunkVRPort_MeleeSounds";
/// MEL-13 (r76): the game's own melee sounds, each file named as the game's sound event it is (and its other takes
/// NAME_2 .. NAME_8), in this folder under HIT_SOUND_DIR.
pub const GAME_SOUND_SUBDIR: &str = "game";
/// MEL-13: the game's impact sound for a hit by a weapon of `item_type` (gamedataItemType's member name), on metal (a
/// machine) or flesh, heavy (a knockdown's force or more) or not, and a stab (a blade thrust tip first) or not.
pub fn game_hit_event(item_type: &str, metal: bool, heavy: bool, stab: bool) -> &'static str {
    match item_type {
        "Wea_Katana" | "Wea_Sword" | "Wea_LongBlade" => match (metal, heavy, stab) {
            (true, false, _) => "w_cyb_mantis_impact_metal",
            (true, true, _) => "w_cyb_mantis_impact_metal_heavy",
            (false, _, true) => "w_melee_katana_hit_stab",
            (false, true, false) => "w_melee_katana_impact_power",
            (false, false, false) => "w_melee_katana_impact_flesh",
        },
        "Wea_Knife" | "Wea_ShortBlade" | "Wea_Machete" | "Wea_Axe" | "Cyb_NanoWires" => match (metal, heavy, stab) {
            (true, false, _) => "w_cyb_mantis_impact_metal",
            (true, true, _) => "w_cyb_mantis_impact_metal_heavy",
            (false, _, true) => "w_melee_blade_stab",
            (false, true, false) => "w_melee_blade_slash",
            (false, false, false) => "w_melee_blade_cut",
        },
        "Cyb_MantisBlades" => match (metal, heavy) {
            (true, false) => "w_cyb_mantis_impact_metal",
            (true, true) => "w_cyb_mantis_impact_metal_heavy",
            (false, true) => "w_cyb_mantis_impact_flesh_heavy",
            (false, false) => "w_cyb_mantis_impact_flesh",
        },
        "Wea_Chainsword" => "w_melee_cut_o_matic_hit",
        "Wea_Hammer" => {
            if heavy {
                "w_melee_sledgehammer_impact_heavy"
            } else {
                "w_melee_sledgehammer_impact"
            }
        }
        "Wea_Fists" | "Cyb_StrongArms" => {
            if heavy {
                "w_melee_fist_hit_body_heavy"
            } else {
                "w_melee_fist_hit_body_normal"
            }
        }
        // a club, a bat, a pipe, any other melee weapon
        _ => {
            if heavy {
                "w_melee_blunt_impact_hammer"
            } else {
                "w_melee_blunt_impact_base"
            }
        }
    }
}
/// MEL-13: a game sound file's event: its name without the extension and without a take's "_N" (2 .. 8); None for a
/// name that is not a game event's (w_ or the like, letters, digits and underscores).
pub fn game_sound_event(file_name: &str) -> Option<(String, u32)> {
    let stem = file_name.rsplit_once('.').map_or(file_name, |(a, _)| a).to_ascii_lowercase();
    if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || !stem.starts_with("w_") {
        return None;
    }
    if let Some((base, n)) = stem.rsplit_once('_') {
        if let Ok(take) = n.parse::<u32>() {
            if (2..=8).contains(&take) && n.len() == 1 {
                return Some((base.to_string(), take));
            }
        }
    }
    Some((stem, 1))
}
/// MEL-13: an event the game plays as two sets of sounds at once (a katana's flesh hit: one of 8 and one of 6 together;
/// a knife's ring) has its second set in files named EVENT_layer2 (and its takes EVENT_layer2_N): one take of each
/// plays, together.
pub const GAME_SOUND_LAYER: &str = "_layer2";
const GAME_SOUND_LEVELS: [(&str, f32, f32); 32] = [
    ("w_melee_blade_slash", -8.0, 0.0),
    ("w_melee_blade_stab", -4.0, 0.0),
    ("w_melee_blunt_impact_base", 2.0, 0.0),
    ("w_melee_blunt_impact_hammer", 0.0, -560.0),
    ("w_melee_sledgehammer_impact", 0.0, 200.0),
    ("w_melee_sledgehammer_impact_heavy", 0.0, -50.0),
    ("w_melee_fist_hit_body_normal", -7.0, 0.0),
    ("w_cyb_mantis_impact_flesh", -5.0, 0.0),
    ("w_cyb_mantis_impact_flesh_heavy", -5.0, 0.0),
    ("w_cyb_mantis_impact_metal", -4.0, 0.0),
    ("w_cyb_mantis_impact_metal_heavy", -5.0, 0.0),
    ("w_melee_cut_o_matic_hit", -12.0, 400.0),
    ("w_melee_katana_whoosh", -6.0, 0.0),
    ("w_melee_blade_whoosh_fast", 9.0, 0.0),
    ("w_melee_blade_whoosh_normal", 5.0, 0.0),
    ("w_melee_detail_knife_ring", 5.0, 0.0),
    ("w_melee_detail_knife_ring_layer2", -4.0, -610.0),
    ("w_melee_detail_tomahawk", -14.0, 0.0),
    ("w_melee_cut_o_matic_whoosh", -11.0, 0.0),
    ("w_melee_cut_o_matic_whoosh_fast", -11.0, 500.0),
    ("w_melee_sledgehammer_whoosh", -3.0, 0.0),
    ("w_melee_sledgehammer_whoosh_fast", -3.0, 200.0),
    ("w_melee_sledgehammer_detail_ring", -10.0, 0.0),
    ("w_melee_sledgehammer_detail_ring_sharp", -9.0, 0.0),
    ("w_melee_blunt_whoosh_fast", 1.0, -80.0),
    ("w_melee_blunt_whoosh_low", 2.0, 0.0),
    ("w_cyb_mantis_whoosh", -13.0, 0.0),
    ("w_cyb_mantis_whoosh_fast", 0.0, -50.0),
    ("w_cyb_mantis_whoosh_heavy", -17.0, 0.0),
    ("w_cyb_mantis_whoosh_ring", 5.0, 0.0),
    ("w_cyb_nano_wire_whoosh", -7.0, 0.0),
    ("w_cyb_nano_wire_whoosh_swirl", -3.0, 0.0),
];
/// MEL-13: a set's gain (10^(dB/20)) and frequency ratio (2^(cents/1200)), so its file plays as the game plays it.
pub fn game_sound_level(set: &str) -> (f32, f32) {
    let (db, cents) = GAME_SOUND_LEVELS.iter().find(|(n, _, _)| *n == set).map_or((0.0, 0.0), |&(_, d, c)| (d, c));
    (10f32.powf(db / 20.0), 2f32.powf(cents / 1200.0))
}
/// MEL-07: whether a weapon (its gamedataItemType member name) cuts: its hits sound as a blade's.
pub fn blade_kind(item_type: &str) -> bool {
    matches!(
        item_type,
        "Wea_Knife" | "Wea_ShortBlade" | "Wea_Machete" | "Wea_Katana" | "Wea_Sword" | "Wea_LongBlade" | "Wea_Axe" | "Wea_Chainsword" | "Cyb_MantisBlades" | "Cyb_NanoWires"
    )
}
/// MEL-07: whether a person (its gamedataNPCType member name) is a machine: the hit sounds on metal.
pub fn metal_npc(npc_type: &str) -> bool {
    matches!(npc_type, "Android" | "Drone" | "Mech" | "Cerberus" | "Chimera" | "Spiderbot" | "Device")
}
/// MEL-07: the slot of a hit (an index into HIT_SLOTS).
pub fn hit_slot(blade: bool, metal: bool) -> usize {
    usize::from(!blade) * 2 + usize::from(metal)
}
/// MEL-07: a hit's loudness: the volume slider's, half of it for a tap, all of it from the force that staggers (MEL-09:
/// up to twice the file's level).
pub fn hit_loudness(force: f64, stagger: f64, volume: f32) -> f32 {
    let s = if stagger.is_finite() && stagger > 0.1 { stagger } else { f64::from(STAGGER_DEFAULT) };
    let f = if force.is_finite() { force.max(0.0) } else { 0.0 };
    let v = if volume.is_finite() { volume.clamp(HIT_VOLUME_MIN, HIT_VOLUME_MAX) } else { HIT_VOLUME_DEFAULT };
    (v as f64 * (0.5 + 0.5 * f / s).clamp(0.5, 1.0)) as f32
}
/// MEL-02: how long (s) a stroke of `speed` that meets a body is caught on it before it carries through -- None when
/// it is slower than `pass` (it stops there). 90 ms at the carry-through speed, shorter the faster, 40 ms at twice it.
pub fn catch_secs(speed: f64, pass: f64) -> Option<f64> {
    let pass = if pass.is_finite() && pass > 0.5 { pass } else { f64::from(PASS_SPEED_DEFAULT) };
    if !(speed.is_finite() && speed >= pass) {
        return None;
    }
    Some((0.09 - 0.05 * (speed / pass - 1.0)).clamp(0.04, 0.09))
}
/// MEL-03: the body parts a struck part is pushed as (cvr-rig npc_grip's parts): 0 left arm, 1 right arm, 2 left leg,
/// 3 right leg, 4 head, 5 chest.
pub const PART_NAMES: [&str; 6] = ["left arm", "right arm", "left leg", "right leg", "head", "chest"];
/// MEL-03: how far (m) the struck part is pushed at most by a stroke of `force`: a part's own reach (an arm 0.2 m, the
/// head and the chest 0.11 m, a leg 0.08 m), a third of it for a tap, all of it for a knockdown's force, times the
/// strength. 0 for an unknown part.
pub fn flinch_reach(force: f64, stagger: f64, part: usize, scale: f64) -> f64 {
    let most = match part {
        0 | 1 => 0.20,
        2 | 3 => 0.08,
        4 | 5 => 0.11,
        _ => return 0.0,
    };
    let s = if stagger.is_finite() && stagger > 0.1 { stagger } else { f64::from(STAGGER_DEFAULT) };
    let f = if force.is_finite() { force.max(0.0) } else { 0.0 };
    let scale = if scale.is_finite() { scale.clamp(0.0, f64::from(FLINCH_MAX)) } else { 1.0 };
    most * (0.2 + 0.5 * f / s).clamp(0.33, 1.0) * scale
}
/// Recoil on an upright NPC. The initial velocity is proportional to
/// weighted speed. Beyond the joint's travel, a quicker onset carries the
/// extra impulse without dragging a limb past its anatomical limit.
pub fn linear_recoil(force: f64, stagger: f64, part: usize, scale: f64) -> (f64, f64) {
    let reference = if stagger.is_finite() && stagger > 0.1 { stagger } else { f64::from(STAGGER_DEFAULT) };
    let demand = if force.is_finite() { 0.7 * force.max(0.0) / reference } else { 0.0 };
    let limit = flinch_reach(2.0 * reference, reference, part, scale);
    (limit * demand.min(1.0), demand.max(1.0))
}

pub fn recoil_curve(t: f64, onset: f64) -> f64 {
    if t > 0.0 && t < FLINCH_PEAK && onset > 1.0 && onset.is_finite() {
        // Same peak and release times, initial slope scaled by onset.
        return flinch_curve(t * onset / (1.0 + (onset - 1.0) * t / FLINCH_PEAK));
    }
    flinch_curve(t)
}

/// MEL-03: the push's share at `t` seconds after the hit: up at once, furthest at FLINCH_PEAK, back by FLINCH_SECS.
pub fn flinch_curve(t: f64) -> f64 {
    if !(t.is_finite() && t > 0.0 && t < FLINCH_SECS) {
        return 0.0;
    }
    let x = t / FLINCH_PEAK;
    x * (1.0 - x).exp()
}
// ---------------------------------------------------------------- r82
/// MEL-25 (r82): how much of a press a part gives way to, and how far at most (m): an arm 0.9 of it up to 25 cm, a leg
/// half of it up to 10 cm, the head 0.8 of it up to 15 cm, the chest 0.3 of it up to 7 cm (npc_grip's parts, PART_NAMES).
pub const NUDGE_PARTS: [(f64, f64); 6] = [(0.9, 0.25), (0.9, 0.25), (0.5, 0.10), (0.5, 0.10), (0.8, 0.15), (0.3, 0.07)];
/// MEL-25 (r82): where a pressed part is moved to (m, the world's way), from the press -- how far the controller is
/// past where the weapon is held (`press`, the hand's lag) -- and where the part is moved now (`moved`): the part's
/// share of both (so a part that gives way lets the weapon follow it on), at most its own reach, times the strength.
/// Zero for an unknown part or a strength of 0.
pub fn nudge_target(part: usize, press: [f64; 3], moved: [f64; 3], scale: f64) -> [f64; 3] {
    let Some(&(share, most)) = NUDGE_PARTS.get(part) else { return [0.0; 3] };
    let scale = if scale.is_finite() { scale.clamp(0.0, f64::from(NUDGE_MAX)) } else { 1.0 };
    if scale <= 0.0 || !press.iter().chain(moved.iter()).all(|v| v.is_finite()) {
        return [0.0; 3];
    }
    let t = [0, 1, 2].map(|k| share * (press[k] + moved[k]));
    let most = most * scale;
    let n = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
    if n > most {
        t.map(|v| v * most / n)
    } else {
        t
    }
}
/// MEL-25: the part eased toward its target over `dt` s -- quickly while pressed (60 ms), back slowly (0.25 s).
pub fn nudge_ease(now: [f64; 3], target: [f64; 3], dt: f64, pressed: bool) -> [f64; 3] {
    let tau = if pressed { 0.06 } else { 0.25 };
    let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
    let w = 1.0 - (-dt / tau).exp();
    [0, 1, 2].map(|k| now[k] + (target[k] - now[k]) * w)
}
/// MEL-24 (r82): a Mantis blade's tip: its last joint carried on along the blade (from its hinge) by `margin` m.
pub fn blade_tip(hinge: [f32; 3], last: [f32; 3], margin: f32) -> [f32; 3] {
    let d = [last[0] - hinge[0], last[1] - hinge[1], last[2] - hinge[2]];
    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !(n.is_finite() && n > 1e-4 && margin.is_finite() && margin > 0.0) {
        return last;
    }
    [0, 1, 2].map(|k| last[k] + d[k] * margin / n)
}
/// MEL-24 (r82): a Mantis blade's boxes, `reach` m from its hinge to its tip, in its own frame (+Y along the blade from
/// its hinge, +Z towards its back), `pad` m bigger on every side, as melee_boxes gives a weapon's ([min x, max x, min y,
/// max y, min z, max z]): from 2 cm out, the housing and then the blade beyond, a box every 12 cm or less of each.
pub fn mantis_boxes(reach: f32, pad: f32) -> Vec<[f32; 6]> {
    if !(reach.is_finite() && reach > 0.05) {
        return Vec::new();
    }
    let pad = if pad.is_finite() { pad.clamp(MANTIS_PAD_MIN, MANTIS_PAD_MAX) } else { 0.0 };
    let split = MANTIS_HOUSING.min(reach);
    let mut out = Vec::new();
    for ((from, to), (low, high, half)) in [(0.02f32, split), (split, reach + pad)].into_iter().zip(MANTIS_SECTIONS) {
        if to - from < 0.005 {
            continue;
        }
        let n = (((to - from) / 0.12).ceil() as usize).clamp(1, 6);
        for i in 0..n {
            let t0 = from + (to - from) * i as f32 / n as f32;
            let t1 = from + (to - from) * (i + 1) as f32 / n as f32;
            out.push([-half - pad, half + pad, t0, t1, low - pad, high + pad]);
        }
    }
    out
}
/// MEL-24 (r82): the measured blade's up (towards its back, VRCyberwarePoint 3 from the hinge 0) square to its line
/// (`along`, unit), unit; None when it is not one (no point 3, or along the blade).
pub fn blade_back(hinge: [f32; 3], back: [f32; 3], along: [f32; 3]) -> Option<[f32; 3]> {
    let d = [back[0] - hinge[0], back[1] - hinge[1], back[2] - hinge[2]];
    let k = d[0] * along[0] + d[1] * along[1] + d[2] * along[2];
    let u = [d[0] - along[0] * k, d[1] - along[1] * k, d[2] - along[2] * k];
    let n = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    // 10 cm from the hinge, square to the blade within ~30 degrees
    (n.is_finite() && (0.04..=0.2).contains(&n) && k.abs() <= 0.6 * n).then(|| u.map(|v| v / n))
}
/// MEL-21 (r82): the length a blade's boxes are laid to: while it touches a body (`touching`) never shorter than they
/// were (`kept`); else the blade's own; and changed only by 2 cm or more (whole centimetres), so the boxes do not grow
/// and shrink with every frame's slide. `kept` <= 0: none yet.
pub fn blade_box_reach(kept: f32, reach: f32, touching: bool) -> f32 {
    if !(reach.is_finite() && reach > 0.0) {
        return kept;
    }
    let want = if touching && kept > 0.0 { kept.max(reach) } else { reach };
    if kept > 0.0 && (want - kept).abs() < 0.02 {
        return kept;
    }
    (want * 100.0).round() / 100.0
}

/// The hit's pulse: amplitude and length, both growing with the force, times the strength (MEL-09, r73). At strength 1:
/// 0.45 to 1 and 60 to 180 ms (r71: 0.3 to 1 and 30 to 100 ms) -- a katana's average blow of force 7.7 is at full
/// amplitude either way (with the haptics gain of 1.25), so it is felt longer (137 ms, was 92); a light one of force 2
/// stronger (0.63 for 80 ms, was 0.46 for 46). The strength scales the amplitude (at most full) and the length (half as
/// much: 2 makes the average blow 205 ms, 0.5 makes it 103 ms).
pub fn pulse(force: f64, strength: f64) -> (f32, i32) {
    let f = if force.is_finite() { force.max(0.0) } else { 0.0 };
    let s = if strength.is_finite() { strength.clamp(f64::from(PULSE_STRENGTH_MIN), f64::from(PULSE_STRENGTH_MAX)) } else { 1.0 };
    let amplitude = ((0.45 + 0.09 * f).clamp(0.45, 1.0) * s).clamp(0.05, 1.0);
    let ms = ((60.0 + 10.0 * f).clamp(60.0, 180.0) * (0.5 + 0.5 * s)).round().clamp(20.0, 360.0);
    (amplitude as f32, ms as i32)
}
/// MEL-10 (r73): how long (s) after a blow that took a body down that body takes no push from a stroke through it: the
/// blow's own push is the one it gets (r71/r72 pushed it twice, the stroke going on through the falling body first).
pub const BLOWN_SECS: f64 = 1.0;

// ---------------------------------------------------------------- the panel's readout
#[derive(Clone, Copy, Default)]
pub struct LastHit {
    pub weapon: &'static str,
    pub speed: f32,
    pub force: f32,
    pub two_hands: bool,
    pub damage: f32,
    pub asked: i32,
    pub given: i32,
    pub push: f32,
}
/// MEL-02: the last stroke that met a body -- the hand's speed, and whether it carried through (else it stopped).
#[derive(Clone, Copy, Default)]
pub struct LastContact {
    pub speed: f32,
    pub carried: bool,
    pub caught_ms: f32,
}
static CONTACT: Mutex<Option<LastContact>> = Mutex::new(None);
pub fn publish_contact(c: LastContact) {
    *CONTACT.lock().unwrap_or_else(|p| p.into_inner()) = Some(c);
}
pub fn last_contact() -> Option<LastContact> {
    *CONTACT.lock().unwrap_or_else(|p| p.into_inner())
}
/// MEL-05: the touches too slow to strike this session, and the last one's speed.
static SLOW: AtomicU64 = AtomicU64::new(0);
static SLOW_LAST: AtomicU32 = AtomicU32::new(0);
pub fn publish_too_slow(speed: f32) {
    SLOW.fetch_add(1, Relaxed);
    SLOW_LAST.store(speed.to_bits(), Relaxed);
}
pub fn too_slow() -> (u64, f32) {
    (SLOW.load(Relaxed), f32::from_bits(SLOW_LAST.load(Relaxed)))
}
/// MEL-06: the last blow's real way (gamedataMeleeAttackDirection), its record's, and whether the reaction was turned.
static REDIRECT: Mutex<Option<(i32, i32, bool)>> = Mutex::new(None);
pub fn publish_redirect(stroke: i32, record: i32, turned: bool) {
    *REDIRECT.lock().unwrap_or_else(|p| p.into_inner()) = Some((stroke, record, turned));
}
pub fn last_redirect() -> Option<(i32, i32, bool)> {
    *REDIRECT.lock().unwrap_or_else(|p| p.into_inner())
}
/// A direction's name ("?" for another value).
pub fn direction_name(d: i32) -> &'static str {
    usize::try_from(d).ok().and_then(|i| DIRECTIONS.get(i)).copied().unwrap_or("?")
}
/// MEL-07: how many sound files each slot has (published by the scan), and the last hit's slot and whether it sounded.
static SLOT_FILES: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static SCANNED: AtomicBool = AtomicBool::new(false);
pub fn publish_slot_files(counts: [u32; 4]) {
    for (a, n) in SLOT_FILES.iter().zip(counts) {
        a.store(n, Relaxed);
    }
    SCANNED.store(true, Relaxed);
}
/// The files each slot has, once the folder was looked at (None before).
pub fn slot_files() -> Option<[u32; 4]> {
    SCANNED.load(Relaxed).then(|| [0, 1, 2, 3].map(|i| SLOT_FILES[i].load(Relaxed)))
}
/// MEL-13: the game's sounds found in their folder (events, files), once looked at.
static GAME_FILES: AtomicU64 = AtomicU64::new(u64::MAX);
pub fn publish_game_files(events: u32, files: u32) {
    GAME_FILES.store((u64::from(events) << 32) | u64::from(files), Relaxed);
}
pub fn game_files() -> Option<(u32, u32)> {
    let v = GAME_FILES.load(Relaxed);
    (v != u64::MAX).then_some(((v >> 32) as u32, v as u32))
}
/// MEL-13: the last sound of the game's played by the port (its event, and whether it played).
static GAME_PLAYED: Mutex<Option<(String, bool)>> = Mutex::new(None);
pub fn publish_game_sound(event: &str, played: bool) {
    *GAME_PLAYED.lock().unwrap_or_else(|p| p.into_inner()) = Some((event.to_string(), played));
}
pub fn last_game_sound() -> Option<(String, bool)> {
    GAME_PLAYED.lock().unwrap_or_else(|p| p.into_inner()).clone()
}
static RESCAN: AtomicBool = AtomicBool::new(false);
/// The panel asks for the folder to be looked at again.
pub fn ask_rescan() {
    RESCAN.store(true, Relaxed);
}
pub fn take_rescan() -> bool {
    RESCAN.swap(false, Relaxed)
}
static SOUNDED: Mutex<Option<(usize, bool)>> = Mutex::new(None);
pub fn publish_hit_sound(slot: usize, played: bool) {
    *SOUNDED.lock().unwrap_or_else(|p| p.into_inner()) = Some((slot, played));
}
pub fn last_hit_sound() -> Option<(usize, bool)> {
    *SOUNDED.lock().unwrap_or_else(|p| p.into_inner())
}
/// MEL-03: the last struck part (its name) and how far it was pushed (m).
static FLINCHED: Mutex<Option<(&'static str, f32)>> = Mutex::new(None);
pub fn publish_flinch(part: &'static str, reach: f32) {
    *FLINCHED.lock().unwrap_or_else(|p| p.into_inner()) = Some((part, reach));
}
pub fn last_flinch() -> Option<(&'static str, f32)> {
    *FLINCHED.lock().unwrap_or_else(|p| p.into_inner())
}
static LAST: Mutex<Option<LastHit>> = Mutex::new(None);
static HITS: AtomicU64 = AtomicU64::new(0);
static PUSHES: AtomicU64 = AtomicU64::new(0);
pub fn publish(hit: LastHit) {
    *LAST.lock().unwrap_or_else(|p| p.into_inner()) = Some(hit);
    HITS.fetch_add(1, Relaxed);
}
/// The last hit's reaction as the game gave it (the level, or -1 for another kind).
pub fn publish_given(given: i32) {
    if let Some(h) = LAST.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
        h.given = given;
    }
}
pub fn publish_push(impulse: f32, of_last_hit: bool) {
    PUSHES.fetch_add(1, Relaxed);
    if of_last_hit {
        if let Some(h) = LAST.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            h.push = impulse;
        }
    }
}
pub fn last_hit() -> Option<LastHit> {
    *LAST.lock().unwrap_or_else(|p| p.into_inner())
}
/// The session's hits and pushes.
pub fn counts() -> (u64, u64) {
    (HITS.load(Relaxed), PUSHES.load(Relaxed))
}
/// MEL-08 (r73): how the session's hits found their stroke (for its sound and vibration): 0 by the stroke's own attack,
/// 1 by the stroke's attack on another person it met, 2 by the person struck (the game handed the attack back as
/// another object), 3 none (no stroke open on them: not heard or felt).
static FEEDBACK: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
pub fn publish_feedback(how: usize) {
    if let Some(a) = FEEDBACK.get(how) {
        a.fetch_add(1, Relaxed);
    }
}
pub fn feedback_counts() -> [u64; 4] {
    [0, 1, 2, 3].map(|i| FEEDBACK[i].load(Relaxed))
}
/// MEL-10 (r73): the strokes through a falling body that its own blow pushes, not pushed a second time.
static UNDOUBLED: AtomicU64 = AtomicU64::new(0);
pub fn publish_undoubled() {
    UNDOUBLED.fetch_add(1, Relaxed);
}
pub fn undoubled() -> u64 {
    UNDOUBLED.load(Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damage_follows_speed() {
        assert_eq!(damage_factor(0.0, 5.0), DAMAGE_FLOOR);
        assert_eq!(damage_factor(1.0, 5.0), DAMAGE_FLOOR);
        assert!((damage_factor(3.0, 5.0) - 0.6).abs() < 1e-9);
        assert!((damage_factor(5.0, 5.0) - 1.0).abs() < 1e-9);
        assert!((damage_factor(7.5, 5.0) - 1.5).abs() < 1e-9);
        assert_eq!(damage_factor(8.0, 5.0), DAMAGE_CAP);
        assert_eq!(damage_factor(30.0, 5.0), DAMAGE_CAP);
        assert_eq!(damage_factor(f64::NAN, 5.0), DAMAGE_FLOOR);
        // monotonic
        let mut last = 0.0;
        for i in 0..200 {
            let f = damage_factor(f64::from(i) * 0.05, 5.0);
            assert!(f >= last);
            last = f;
        }
    }
    #[test]
    fn force_and_levels() {
        // a katana at 4, 5 and 7.2 m/s: an impact, a stagger, a knockdown
        assert_eq!(level(force(4.0, weight("Wea_Katana"), false), 4.5), 1);
        assert_eq!(level(force(5.0, weight("Wea_Katana"), false), 4.5), 2);
        assert_eq!(level(force(7.2, weight("Wea_Katana"), false), 4.5), 3);
        // a knife's slow stroke: a flinch
        assert_eq!(level(force(3.0, weight("Wea_Knife"), false), 4.5), 0);
        // a sledgehammer: a stagger at 2.5 m/s, a knockdown at 4
        assert_eq!(level(force(2.5, weight("Wea_Hammer"), false), 4.5), 2);
        assert_eq!(level(force(4.0, weight("Wea_Hammer"), false), 4.5), 3);
        // both hands: more force
        assert!(force(5.0, 1.0, true) > force(5.0, 1.0, false));
        assert_eq!(weight("Wea_Handgun"), 1.0);
        assert_eq!(level(f64::NAN, 4.5), 0);
    }
    #[test]
    fn severity_rules() {
        assert_eq!(severity(2, 0, 1, true), (2, 2));
        assert_eq!(severity(0, 1, 2, true), (0, 0));
        assert_eq!(severity(1, 2, 3, false), (2, 3));
        assert_eq!(severity(3, 1, 2, false), (3, 3));
        assert_eq!(severity(2, 0, -1, false), (2, -1));
        assert_eq!(severity(9, 0, 0, true), (3, 3));
    }
    #[test]
    fn pushes_and_pulse() {
        assert!((kill_impulse(6.0, 1.0) - 12.0).abs() < 1e-9);
        assert_eq!(kill_impulse(6.0, 0.0), 0.0);
        assert!((touch_impulse(5.0, 1.2, 1.0) - 9.0).abs() < 1e-9);
        assert_eq!(pulse(0.0, 1.0), (0.45, 60));
        assert_eq!(pulse(100.0, 1.0), (1.0, 180));
        let (a, ms) = pulse(2.0, 1.0);
        assert!((a - 0.63).abs() < 1e-6 && ms == 80);
        // his average katana blow: full amplitude, 137 ms
        assert_eq!(pulse(7.7, 1.0), (1.0, 137));
        // stronger for every force than r71's (0.3 + 0.08 f, 30 + 8 f ms)
        for i in 0..200 {
            let f = f64::from(i) * 0.1;
            let (a, ms) = pulse(f, 1.0);
            assert!(f64::from(a) >= (0.30 + 0.08 * f).min(1.0) - 1e-6 && f64::from(ms) >= (30.0 + 8.0 * f).min(100.0).round());
        }
        // the strength: twice (amplitude capped), half, NaN as 1, out of range clamped
        assert_eq!(pulse(2.0, 2.0), (1.0, 120));
        assert_eq!(pulse(7.7, 0.5), (0.5, 103));
        assert_eq!(pulse(2.0, f64::NAN), pulse(2.0, 1.0));
        assert_eq!(pulse(2.0, 9.0), pulse(2.0, 2.0));
        assert_eq!(pulse(f64::NAN, 1.0), (0.45, 60));
        // MEL-10: the push at r73's strength is half of r71's; MEL-15: the default half of that again
        assert!((kill_impulse(6.0, 0.5) - 6.0).abs() < 1e-9);
        assert!((touch_impulse(5.0, 1.2, 0.5) - 4.5).abs() < 1e-9);
        assert!((kill_impulse(6.0, f64::from(PUSH_DEFAULT)) - 3.0).abs() < 1e-9);
        assert!((touch_impulse(5.0, 1.2, f64::from(PUSH_DEFAULT)) - 2.25).abs() < 1e-9);
    }
    #[test]
    fn carry_through() {
        // slower than the carry-through speed: it stops on the body
        assert_eq!(catch_secs(3.0, 3.5), None);
        assert_eq!(catch_secs(f64::NAN, 3.5), None);
        // at it: caught 90 ms; at twice it and faster: 40 ms
        assert!((catch_secs(3.5, 3.5).unwrap() - 0.09).abs() < 1e-9);
        assert!((catch_secs(7.0, 3.5).unwrap() - 0.04).abs() < 1e-9);
        assert!((catch_secs(20.0, 3.5).unwrap() - 0.04).abs() < 1e-9);
        let mid = catch_secs(5.25, 3.5).unwrap();
        assert!(mid < 0.09 && mid > 0.04);
    }
    #[test]
    fn flinch_rules() {
        // an arm moves furthest, a leg least; harder strokes further; nothing at strength 0 or for no part
        let arm = flinch_reach(4.5, 4.5, 1, 1.0);
        let leg = flinch_reach(4.5, 4.5, 2, 1.0);
        let chest = flinch_reach(4.5, 4.5, 5, 1.0);
        assert!(arm > chest && chest > leg && leg > 0.0);
        assert!((arm - 0.2 * 0.7).abs() < 1e-9);
        assert!(flinch_reach(1.0, 4.5, 5, 1.0) < chest);
        assert!((flinch_reach(100.0, 4.5, 0, 1.0) - 0.20).abs() < 1e-9);
        assert!((flinch_reach(0.0, 4.5, 4, 1.0) - 0.11 * 0.33).abs() < 1e-9);
        assert_eq!(flinch_reach(5.0, 4.5, 3, 0.0), 0.0);
        assert_eq!(flinch_reach(5.0, 4.5, 6, 1.0), 0.0);
        assert!((flinch_reach(100.0, 4.5, 0, 2.0) - 0.40).abs() < 1e-9);
        // the curve: 0 at the hit, 1 at its peak, back near 0 at its end, never past 1
        assert_eq!(flinch_curve(0.0), 0.0);
        assert!((flinch_curve(FLINCH_PEAK) - 1.0).abs() < 1e-9);
        assert!(flinch_curve(FLINCH_SECS - 0.001) < 0.03);
        assert_eq!(flinch_curve(FLINCH_SECS), 0.0);
        assert!(flinch_curve(0.02) > 0.4);
        for i in 1..450 {
            let v = flinch_curve(f64::from(i) * 0.001);
            assert!((0.0..=1.0 + 1e-9).contains(&v));
        }
    }
    #[test]
    fn strike_speed_rule() {
        // r71's log: a 0.6 m/s touch struck; at the default it only touches, a 3.6 m/s stroke still strikes
        let least = f64::from(STRIKE_SPEED_DEFAULT);
        assert!(!strikes(0.6, least));
        assert!(!strikes(1.99, least));
        assert!(strikes(2.0, least));
        assert!(strikes(3.6, least));
        assert!(!strikes(f64::NAN, least));
        // no least speed: everything strikes
        assert!(strikes(0.1, 0.0));
        assert!(strikes(0.1, f64::NAN));
    }
    #[test]
    fn saved_text_round_trip() {
        // parsing alone (no global is changed here: other tests read them in parallel)
        let t = saved_text();
        assert!(t.contains("hit_volume=") && t.contains("swing_volume=") && t.contains("people_solid=") && t.contains("arm_strike="));
        assert_eq!(t.lines().filter(|l| l.contains('=') && !l.starts_with(';')).count(), SWITCHES.len() + SLIDERS.len());
        assert_eq!(apply_saved("; a comment\nnot a line\nunknown=1\npush=maybe\nfull_speed=x\n"), 0);
        // MEL-15: r76's push key read halved; push_strength (r77's) as it is, and it wins over r76's
        let push = SLIDERS.iter().position(|(name, _, _, _)| *name == "push_strength").unwrap();
        assert!(t.contains("push_strength=") && !t.contains("push_scale="));
        assert_eq!(saved_values("push_scale=0.500\r\n"), vec![SavedValue::Slider(push, 0.25)]);
        assert_eq!(saved_values("push_scale=1.2\n"), vec![SavedValue::Slider(push, 0.6)]);
        assert_eq!(saved_values("push_strength=0.400\n"), vec![SavedValue::Slider(push, 0.4)]);
        assert_eq!(saved_values("push_scale=0.5\npush_strength=0.4\n"), vec![SavedValue::Slider(push, 0.4)]);
        assert_eq!(saved_values("push_strength=0.4\npush_scale=0.5\n"), vec![SavedValue::Slider(push, 0.4)]);
        assert_eq!(saved_values("push_scale=x\n"), vec![]);
        assert!(r76_push_halved("; r76\ndamage=1\npush_scale=0.500\n"));
        assert!(!r76_push_halved("push_scale=0.5\npush_strength=0.25\n"));
        assert!(!r76_push_halved(&t));
        // MEL-16: its switch is kept with the others
        let downed = SWITCHES.iter().position(|(name, _, _)| *name == "downed").unwrap();
        assert!(t.contains("downed="));
        assert_eq!(saved_values("downed=0\n"), vec![SavedValue::Switch(downed, false)]);
        // MEL-17: so is the dead bodies' switch
        let corpses = SWITCHES.iter().position(|(name, _, _)| *name == "corpses").unwrap();
        assert!(t.contains("corpses="));
        assert_eq!(saved_values("corpses=0\n"), vec![SavedValue::Switch(corpses, false)]);
        // MEL-18: so is the Mantis Blades' switch
        let mantis = SWITCHES.iter().position(|(name, _, _)| *name == "mantis_collide").unwrap();
        assert!(t.contains("mantis_collide="));
        assert_eq!(saved_values("mantis_collide=0\n"), vec![SavedValue::Switch(mantis, false)]);
        // r82: MEL-21, MEL-23 and MEL-25's switches, MEL-24 and MEL-25's sliders
        for k in ["corpse_steady", "mantis_hold", "nudge"] {
            let i = SWITCHES.iter().position(|(name, _, _)| *name == k).unwrap();
            assert!(t.contains(&format!("{k}=")));
            assert_eq!(saved_values(&format!("{k}=0\n")), vec![SavedValue::Switch(i, false)]);
        }
        for k in ["nudge_scale", "mantis_tip", "mantis_pad"] {
            let i = SLIDERS.iter().position(|(name, _, _, _)| *name == k).unwrap();
            assert!(t.contains(&format!("{k}=")));
            assert_eq!(saved_values(&format!("{k}=0.05\n")), vec![SavedValue::Slider(i, 0.05)]);
        }
    }
    #[test]
    fn r82_rules() {
        // MEL-25: the head gives 0.8 of the press (and of where it is moved), up to 15 cm; the chest 0.3, up to 7 cm
        let t = nudge_target(4, [0.05, 0.0, 0.0], [0.0; 3], 1.0);
        assert!((t[0] - 0.04).abs() < 1e-9 && t[1] == 0.0);
        let t = nudge_target(4, [0.5, 0.0, 0.0], [0.0; 3], 1.0);
        assert!((t[0] - 0.15).abs() < 1e-9);
        let t = nudge_target(5, [0.1, 0.0, 0.0], [0.0; 3], 1.0);
        assert!((t[0] - 0.03).abs() < 1e-9);
        assert!((nudge_target(5, [1.0, 0.0, 0.0], [0.0; 3], 1.0)[0] - 0.07).abs() < 1e-9);
        // the strength scales the reach; 0 or an unknown part moves nothing
        assert!((nudge_target(4, [0.5, 0.0, 0.0], [0.0; 3], 2.0)[0] - 0.30).abs() < 1e-9);
        assert_eq!(nudge_target(4, [0.5, 0.0, 0.0], [0.0; 3], 0.0), [0.0; 3]);
        assert_eq!(nudge_target(9, [0.5, 0.0, 0.0], [0.0; 3], 1.0), [0.0; 3]);
        assert_eq!(nudge_target(0, [f64::NAN, 0.0, 0.0], [0.0; 3], 1.0), [0.0; 3]);
        // a part that gave way: its share of the press and of where it is, so it settles and does not run away
        let mut moved = [0.0f64; 3];
        for _ in 0..200 {
            let press = [0.04 - 0.5 * moved[0], 0.0, 0.0];
            moved = nudge_ease(moved, nudge_target(0, press, moved, 1.0), 0.011, true);
        }
        assert!(moved[0] > 0.03 && moved[0] <= 0.25);
        // eased: quick while pressed, slow back
        let a = nudge_ease([0.0; 3], [0.1, 0.0, 0.0], 0.06, true);
        let b = nudge_ease([0.1, 0.0, 0.0], [0.0; 3], 0.06, false);
        assert!(a[0] > 0.06 && b[0] > 0.07);
        // MEL-24: the tip carried on along the blade
        let tip = blade_tip([0.0, 0.0, 0.0], [0.0, 0.5, 0.0], 0.1);
        assert!((tip[1] - 0.6).abs() < 1e-6 && tip[0] == 0.0);
        assert_eq!(blade_tip([0.0; 3], [0.0; 3], 0.1), [0.0; 3]);
        assert_eq!(blade_tip([0.0; 3], [0.0, 0.5, 0.0], 0.0), [0.0, 0.5, 0.0]);
        // MEL-24: the measured blade, 59 cm to its tip: the housing's 2 boxes 3 cm thick, then 3 boxes 1.6 cm thick,
        // from 1.5 (housing) or 0.7 cm below its line to 5.7 cm above, ending at the tip, the visible blade all inside
        let b = mantis_boxes(0.59, 0.0);
        assert_eq!(b.len(), 5);
        assert!(b[..2].iter().all(|x| (x[0] + 0.015).abs() < 1e-6 && (x[1] - 0.015).abs() < 1e-6));
        assert!(b[2..].iter().all(|x| (x[0] + 0.008).abs() < 1e-6 && (x[1] - 0.008).abs() < 1e-6));
        assert!(b[..2].iter().all(|x| (x[4] + 0.015).abs() < 1e-6) && b[2..].iter().all(|x| (x[4] + 0.007).abs() < 1e-6));
        assert!(b.iter().all(|x| (x[5] - 0.057).abs() < 1e-6));
        assert!((b[0][2] - 0.02).abs() < 1e-6 && (b[1][3] - 0.26).abs() < 1e-6 && (b[2][2] - 0.26).abs() < 1e-6);
        assert!((b[4][3] - 0.59).abs() < 1e-6);
        for w in b.windows(2) {
            assert!((w[0][3] - w[1][2]).abs() < 1e-6);
        }
        // its sections, as measured (from the line towards the back; thickness): all inside the boxes
        for (y, lo, hi, thick) in [(0.1f32, -0.015f32, 0.052f32, 0.03f32), (0.3, 0.0, 0.056, 0.012), (0.55, 0.006, 0.032, 0.007)] {
            let x = b.iter().find(|x| x[2] <= y && y <= x[3]).unwrap();
            assert!(x[4] <= lo && hi <= x[5] && x[0] <= -thick / 2.0 && thick / 2.0 <= x[1]);
        }
        // padded: bigger on every side and past the tip; a short blade: the housing only
        let p = mantis_boxes(0.59, 0.01);
        assert!((p[0][0] + 0.025).abs() < 1e-6 && (p[0][4] + 0.025).abs() < 1e-6 && (p[2][4] + 0.017).abs() < 1e-6 && (p[4][3] - 0.60).abs() < 1e-6);
        let s = mantis_boxes(0.2, 0.0);
        assert!(s.len() == 2 && s.iter().all(|x| (x[1] - 0.015).abs() < 1e-6) && (s[1][3] - 0.2).abs() < 1e-6);
        assert!(mantis_boxes(0.04, 0.0).is_empty() && mantis_boxes(f32::NAN, 0.0).is_empty());
        assert!(mantis_boxes(1.5, 0.03).len() <= 14);
        // its back: square to the line, unit; none along the blade or missing
        let up = blade_back([0.0; 3], [0.0, 0.01, 0.1], [0.0, 1.0, 0.0]).unwrap();
        assert!(up[0].abs() < 1e-6 && up[1].abs() < 1e-6 && (up[2] - 1.0).abs() < 1e-6);
        assert!(blade_back([0.0; 3], [0.0, 0.1, 0.0], [0.0, 1.0, 0.0]).is_none());
        assert!(blade_back([0.0; 3], [0.0; 3], [0.0, 1.0, 0.0]).is_none());
        assert!(blade_back([0.0; 3], [f32::NAN, 0.0, 0.1], [0.0, 1.0, 0.0]).is_none());
        // MEL-21: the boxes keep their length while touching, follow it otherwise, by 2 cm or more
        assert_eq!(blade_box_reach(0.0, 0.567, false), 0.57);
        assert_eq!(blade_box_reach(0.57, 0.40, true), 0.57);
        assert_eq!(blade_box_reach(0.57, 0.40, false), 0.40);
        assert_eq!(blade_box_reach(0.57, 0.561, false), 0.57);
        assert_eq!(blade_box_reach(0.57, 0.60, true), 0.60);
        assert_eq!(blade_box_reach(0.57, f32::NAN, false), 0.57);
    }
    #[test]
    fn game_sound_rules() {
        assert_eq!(game_hit_event("Wea_Katana", false, false, false), "w_melee_katana_impact_flesh");
        assert_eq!(game_hit_event("Wea_Katana", false, true, false), "w_melee_katana_impact_power");
        assert_eq!(game_hit_event("Wea_Katana", false, false, true), "w_melee_katana_hit_stab");
        assert_eq!(game_hit_event("Wea_Katana", true, false, false), "w_cyb_mantis_impact_metal");
        assert_eq!(game_hit_event("Cyb_MantisBlades", false, true, false), "w_cyb_mantis_impact_flesh_heavy");
        assert_eq!(game_hit_event("Wea_Hammer", false, false, false), "w_melee_sledgehammer_impact");
        assert_eq!(game_hit_event("Wea_OneHandedClub", false, false, false), "w_melee_blunt_impact_base");
        assert_eq!(game_hit_event("", false, true, false), "w_melee_blunt_impact_hammer");
        assert_eq!(game_hit_event("Wea_Fists", false, false, false), "w_melee_fist_hit_body_normal");
        assert_eq!(game_sound_event("w_melee_katana_impact_flesh.wav"), Some(("w_melee_katana_impact_flesh".into(), 1)));
        assert_eq!(game_sound_event("w_melee_katana_impact_flesh_3.wav"), Some(("w_melee_katana_impact_flesh".into(), 3)));
        assert_eq!(game_sound_event("W_Melee_Katana_Whoosh.OGG"), Some(("w_melee_katana_whoosh".into(), 1)));
        // a number that is part of the name, not a take
        assert_eq!(game_sound_event("w_melee_001__katana_a.wav"), Some(("w_melee_001__katana_a".into(), 1)));
        assert_eq!(game_sound_event("w_x_12.wav"), Some(("w_x_12".into(), 1)));
        assert_eq!(game_sound_event("readme.txt"), None);
        assert_eq!(game_sound_event("w bad.wav"), None);
        // the bank's levels: a fast blade whoosh 9 dB up, a sledgehammer's fast whoosh 200 cents up, the knife's second
        // ring set, an unlisted set as it is
        let (g, r) = game_sound_level("w_melee_blade_whoosh_fast");
        assert!((g - 2.818_383).abs() < 1e-4 && r == 1.0);
        let (g, r) = game_sound_level("w_melee_sledgehammer_whoosh_fast");
        assert!((g - 0.707_946).abs() < 1e-4 && (r - 1.122_462).abs() < 1e-5);
        let (g, r) = game_sound_level(&format!("w_melee_detail_knife_ring{GAME_SOUND_LAYER}"));
        assert!((g - 0.630_957).abs() < 1e-4 && (r - 0.703_035).abs() < 1e-4);
        assert_eq!(game_sound_level("w_melee_katana_impact_flesh"), (1.0, 1.0));
        assert_eq!(game_sound_event("w_melee_katana_impact_flesh_layer2_3.wav"), Some(("w_melee_katana_impact_flesh_layer2".into(), 3)));
        assert!(GAME_SOUND_LEVELS.iter().all(|(n, d, c)| n.starts_with("w_") && d.abs() <= 24.0 && c.abs() <= 1200.0));
        // the swing volume, 0 to four times
        set_swing_volume(-1.0);
        assert_eq!(swing_volume(), 0.0);
        set_swing_volume(SWING_VOLUME_DEFAULT);
    }
    #[test]
    fn arm_strike_rules() {
        // MEL-12: r74's log had a katana's slow pushes at 0.8 to 1.1 m/s taken for thrusts (they went in)
        let least = f64::from(STRIKE_SPEED_DEFAULT);
        assert_eq!(thrust_least(0.8, least, true, true), least);
        assert_eq!(thrust_least(0.8, least, false, true), 0.8);
        assert_eq!(thrust_least(0.8, least, true, false), 0.8);
        assert_eq!(thrust_least(0.8, 0.5, true, true), 0.8);
        assert_eq!(thrust_least(0.8, f64::NAN, true, true), 0.8);
        // a wrist flick: the tip at 4 m/s, the hand at 0.6: the arm's speed, too slow to strike
        assert_eq!(short_stroke_speed(4.0, 0.6, true), 0.6);
        assert!(!strikes(short_stroke_speed(4.0, 0.6, true), least));
        // an arm's stroke strikes as before
        assert_eq!(short_stroke_speed(3.0, 3.4, true), 3.0);
        assert!(strikes(short_stroke_speed(3.0, 3.4, true), least));
        // off: the blade's as before
        assert_eq!(short_stroke_speed(4.0, 0.6, false), 4.0);
        assert_eq!(short_stroke_speed(f64::NAN, 1.0, true), 0.0);
        assert_eq!(short_stroke_speed(2.0, f64::NAN, true), 0.0);
    }
    #[test]
    fn stroke_directions() {
        // the attacker looks north (+y): their right is east (+x), up is +z
        let north = [0.0, 1.0, 0.0];
        assert_eq!(stroke_direction([1.0, 0.0, 0.0], north, 0.8), Some(3)); // LeftToRight
        assert_eq!(stroke_direction([-1.0, 0.0, 0.0], north, 0.8), Some(6)); // RightToLeft
        assert_eq!(stroke_direction([0.0, 0.0, -1.0], north, 0.8), Some(8)); // UpToDown
        assert_eq!(stroke_direction([0.0, 0.0, 1.0], north, 0.8), Some(1)); // DownToUp
        assert_eq!(stroke_direction([0.7, 0.0, -0.7], north, 0.8), Some(4)); // LeftUpToRightDown
        assert_eq!(stroke_direction([-0.7, 0.0, -0.7], north, 0.8), Some(7)); // RightUpToLeftDown
        assert_eq!(stroke_direction([0.7, 0.0, 0.7], north, 0.8), Some(2)); // LeftDownToRightUp
        assert_eq!(stroke_direction([-0.7, 0.0, 0.7], north, 0.8), Some(5)); // RightDownToLeftUp
        assert_eq!(stroke_direction([0.1, 1.0, 0.0], north, 0.8), Some(0)); // a thrust
        // a sideways stroke going a little forward is still sideways; the look's height is left out
        assert_eq!(stroke_direction([1.0, 0.5, 0.0], [0.0, 1.0, -0.5], 0.8), Some(3));
        // looking east: a stroke to the south goes to the attacker's right
        assert_eq!(stroke_direction([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], 0.8), Some(3));
        assert_eq!(stroke_direction([0.0; 3], north, 0.8), None);
        assert_eq!(stroke_direction([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.8), None);
        assert_eq!(direction_name(3), "LeftToRight");
        assert_eq!(direction_name(9), "?");
    }
    #[test]
    fn the_games_turn() {
        // facing each other (4), a LeftToRight record turns once back (A): 3; its band 9..11
        let a = anim_for(3, 4, 2, true, false, false, 1).unwrap();
        assert_eq!(a, Anim { quadrant: 3, zone: 2, variation: 10 });
        // RightToLeft turns once forward (B): 1; its band 18..20
        assert_eq!(anim_for(6, 4, 2, true, false, false, 1).unwrap(), Anim { quadrant: 1, zone: 2, variation: 19 });
        // the abdomen: LeftToRight turns twice and splits the chest by the turned quadrant
        assert_eq!(anim_for(3, 4, 7, true, false, false, 0).unwrap(), Anim { quadrant: 2, zone: 1, variation: 9 });
        assert_eq!(anim_for(6, 4, 7, true, false, false, 0).unwrap(), Anim { quadrant: 2, zone: 4, variation: 18 });
        // straight ones do not turn; DownToUp makes a leg the head; a knockdown from above takes the legs
        assert_eq!(anim_for(0, 4, 8, true, false, false, 2).unwrap(), Anim { quadrant: 4, zone: 8, variation: 2 });
        assert_eq!(anim_for(1, 4, 9, true, false, false, 0).unwrap(), Anim { quadrant: 4, zone: 0, variation: 3 });
        assert_eq!(anim_for(8, 1, 5, true, true, false, 0).unwrap(), Anim { quadrant: 1, zone: 8, variation: 24 });
        // a death keeps its variation
        assert_eq!(anim_for(6, 4, 2, false, false, false, 2).unwrap(), Anim { quadrant: 1, zone: 2, variation: 2 });
        assert_eq!(anim_for(9, 4, 2, true, false, false, 0), None);
    }
    #[test]
    fn redirect_mirrors_the_turn() {
        for q0 in 1..=4 {
            for zone in [0, 2, 5, 8, 9] {
                for offset in 0..=2 {
                    let given = anim_for(6, q0, zone, true, false, false, offset).unwrap();
                    let want = anim_for(3, q0, zone, true, false, false, offset).unwrap();
                    assert_eq!(redirect(6, 3, given, Some(zone), true, false, false), Some(want));
                    // the zone found from the reaction alone when it is not known
                    assert_eq!(redirect(6, 3, given, None, true, false, false), Some(want));
                }
            }
        }
        // the abdomen's chest split mirrors too
        let given = anim_for(6, 4, 7, true, false, false, 1).unwrap();
        assert_eq!(redirect(6, 3, given, Some(7), true, false, false), anim_for(3, 4, 7, true, false, false, 1));
        // the same way: nothing changes
        let given = anim_for(3, 2, 5, true, false, false, 0).unwrap();
        assert_eq!(redirect(3, 3, given, Some(5), true, false, false), Some(given));
        // a reaction the rule does not give for the record (a variation outside its band): left alone
        assert_eq!(redirect(6, 3, Anim { quadrant: 1, zone: 2, variation: 4 }, Some(2), true, false, false), None);
        // a death: the quadrant turns, the variation stays
        let given = anim_for(6, 4, 2, false, false, false, 2).unwrap();
        assert_eq!(redirect(6, 3, given, Some(2), false, false, false), Some(Anim { quadrant: 3, zone: 2, variation: 2 }));
        // DownToUp's head could have been a leg: unknown zone, no single answer, left alone
        let given = anim_for(1, 4, 8, true, false, false, 0).unwrap();
        assert_eq!(redirect(1, 3, given, None, true, false, false), None);
        assert!(redirect(1, 3, given, Some(8), true, false, false).is_some());
    }
    #[test]
    fn hit_sound_rules() {
        assert!(blade_kind("Wea_Katana") && blade_kind("Cyb_MantisBlades") && blade_kind("Wea_Axe"));
        assert!(!blade_kind("Wea_Hammer") && !blade_kind("Wea_Fists") && !blade_kind("Cyb_StrongArms") && !blade_kind(""));
        assert!(metal_npc("Android") && metal_npc("Drone") && metal_npc("Mech"));
        assert!(!metal_npc("Human") && !metal_npc(""));
        assert_eq!(HIT_SLOTS[hit_slot(true, false)], "blade_flesh");
        assert_eq!(HIT_SLOTS[hit_slot(true, true)], "blade_metal");
        assert_eq!(HIT_SLOTS[hit_slot(false, false)], "blunt_flesh");
        assert_eq!(HIT_SLOTS[hit_slot(false, true)], "blunt_metal");
        assert!((hit_loudness(0.0, 4.5, 0.8) - 0.4).abs() < 1e-6);
        assert!((hit_loudness(4.5, 4.5, 0.8) - 0.8).abs() < 1e-6);
        assert!((hit_loudness(20.0, 4.5, 0.8) - 0.8).abs() < 1e-6);
        assert_eq!(hit_loudness(5.0, 4.5, 0.0), 0.0);
        // MEL-09: up to twice the file's level
        assert!((hit_loudness(20.0, 4.5, 2.0) - 2.0).abs() < 1e-6);
        assert!((hit_loudness(0.0, 4.5, 2.0) - 1.0).abs() < 1e-6);
        // MEL-13 (r76): up to four times
        assert!((hit_loudness(20.0, 4.5, 3.0) - 3.0).abs() < 1e-6);
        assert!((hit_loudness(20.0, 4.5, 5.0) - 4.0).abs() < 1e-6);
        assert!((hit_loudness(20.0, 4.5, HIT_VOLUME_DEFAULT) - 1.0).abs() < 1e-6);
    }
    #[test]
    fn feedback_counts_count() {
        let before = feedback_counts();
        publish_feedback(0);
        publish_feedback(2);
        publish_feedback(2);
        publish_feedback(9);
        let after = feedback_counts();
        assert_eq!([after[0] - before[0], after[1] - before[1], after[2] - before[2], after[3] - before[3]], [1, 0, 2, 0]);
        let u = undoubled();
        publish_undoubled();
        assert_eq!(undoubled(), u + 1);
    }
    #[test]
    fn sliders_clamp() {
        set_full_speed(100.0);
        assert_eq!(full_speed(), FULL_SPEED_MAX);
        set_full_speed(f32::NAN);
        assert_eq!(full_speed(), FULL_SPEED_MAX);
        set_full_speed(FULL_SPEED_DEFAULT);
        set_stagger_force(0.0);
        assert_eq!(stagger_force(), STAGGER_MIN);
        set_stagger_force(STAGGER_DEFAULT);
        set_push_scale(-1.0);
        assert_eq!(push_scale(), PUSH_MIN);
        set_push_scale(PUSH_DEFAULT);
        set_pass_speed(0.0);
        assert_eq!(pass_speed(), PASS_SPEED_MIN);
        set_pass_speed(PASS_SPEED_DEFAULT);
        set_flinch_scale(9.0);
        assert_eq!(flinch_scale(), FLINCH_MAX);
        set_flinch_scale(FLINCH_DEFAULT);
        set_strike_speed(0.0);
        assert_eq!(strike_speed(), STRIKE_SPEED_MIN);
        set_strike_speed(STRIKE_SPEED_DEFAULT);
        set_hit_volume(5.0);
        assert_eq!(hit_volume(), HIT_VOLUME_MAX);
        set_hit_volume(HIT_VOLUME_DEFAULT);
        set_pulse_strength(9.0);
        assert_eq!(pulse_strength(), PULSE_STRENGTH_MAX);
        set_pulse_strength(0.0);
        assert_eq!(pulse_strength(), PULSE_STRENGTH_MIN);
        set_pulse_strength(f32::NAN);
        assert_eq!(pulse_strength(), PULSE_STRENGTH_MIN);
        set_pulse_strength(PULSE_STRENGTH_DEFAULT);
        assert_eq!(pulse_strength(), 1.0);
        assert_eq!(push_scale(), 0.25);
        assert!(by_person_on() && game_sound_loud_on() && downed_on() && corpses_on() && mantis_collide_on());
        assert!(corpse_steady_on() && mantis_hold_on() && nudge_on());
        assert_eq!((nudge_scale(), mantis_tip(), mantis_pad()), (NUDGE_DEFAULT, MANTIS_TIP_DEFAULT, MANTIS_PAD_DEFAULT));
    }
}
