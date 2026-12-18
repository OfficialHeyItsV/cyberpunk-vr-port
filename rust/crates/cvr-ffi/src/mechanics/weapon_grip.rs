//! mods/cet/CyberpunkVRPort_Weapon's weapon_grip.lua (our r43, 2026-11-24): THE HAND ON THE WEAPON. Tells the rig what
//! each hand's weapon slot holds (cvr-rig vrik::weapon_grip::say, which r43's VRWeaponGrip native was), so that a hand
//! with a weapon in it keeps the weapon's own hold when finger tracking is on (its fist was the player's own fingers,
//! round the controller, drawn over the hold), and the index finger of a hand on a gun lies on that gun's trigger.
//!
//!   say(side, kind, x, y, z, travel)    side 0 the left hand's slot, 1 the right's
//!     kind 0  nothing to grip: an empty slot, fists, the arms' own cyberware
//!          1  a firearm, (x, y, z) the middle of its trigger's face in the weapon's own frame (x right, y along the
//!             barrel, z up; metres), travel how far the trigger goes back (0: the rig's setting)
//!          2  a firearm whose trigger is not known: the hold, the index finger left as the hold has it
//!          3  a melee weapon, or anything else held: the hold
//!     returns whether the rig's layer is on (config\weapongrip.ini enabled)
//!
//! The word is said again EVERY frame: the rig believes it for a second and a half of its own pose passes, so that a
//! mechanic that stops leaves the hands as they were before r43 and does not leave a finger crooked at a trigger that
//! is gone.
//!
//! WHERE A GUN'S TRIGGER IS: weapon_grip_triggers.json (r43's tools/trigger_points.json, byte for byte), measured on
//! every gun's model; read as r43's gen_triggers.py made weapon_triggers.lua of it: keyed by the mesh that carries the
//! trigger (w_handgun__arasaka_kenshin__base1_01) and by the gun (w_handgun__arasaka_kenshin). A gun's meshes are the
//! names of its components. They are not always there in the first moments of a draw: until its own mesh is found the
//! gun goes by any of its meshes, then by its record's friendlyName, and is asked about again every quarter of a
//! second, twenty times.
use super::belt::{comp_name, components, entity_hash, in_slot, item_id, m, player, st};
use super::lobby_rtti::{self as rt, Val, A};
use crate::script_call::Value;
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Mutex;

type J = serde_json::Value;

/// A record's friendlyName is the animation sets' name for the gun, which is not always the meshes': both go to the
/// family (gen_triggers.py's ALSO).
const ALSO: [(&str, &str); 1] = [("w_shotgun__constitutional_arms_tactician", "w_shotgun__constitutional_tactician")];
/// Not gripped: the hand is the weapon. (A name this game's enum does not have reads as its first value, a piece of
/// clothing, which no weapon is.)
const FREE: [&str; 5] = ["Wea_Fists", "Cyb_StrongArms", "Cyb_MantisBlades", "Cyb_NanoWires", "Cyb_Launcher"];
const NAME: [&str; 2] = ["left", "right"];
const SLOT: [&str; 2] = ["AttachmentSlots.WeaponLeft", "AttachmentSlots.WeaponRight"];
/// An item not settled is asked about again this often, this many times in all.
const RETRY_S: f64 = 0.25;
const RETRIES: u32 = 20;
/// The slots are looked at this often, or every so many frames. r44 (2026-11-24): EVERY frame (r43: every 50 ms, or
/// every sixth frame). From the frame it is told of a gun the rig turns the hand that holds it onto the rifles' line
/// (cvr-rig vrik/weapon_grip.rs), so a gun that was drawn and only said some frames later showed for those frames where
/// r43 had it, and then jumped.
const POLL_S: f64 = 0.0;
const POLL_FRAMES: u32 = 1;

/// weapon_triggers.lua as gen_triggers.py wrote it.
#[derive(Default)]
struct Table {
    mesh: BTreeMap<String, (f64, f64)>,
    family: BTreeMap<String, (f64, f64)>,
    /// a gun's name with its underscores taken out -> the gun, for a record's friendlyName
    plain: BTreeMap<String, String>,
    /// guns whose model has no trigger to lay a finger on
    none: BTreeSet<String>,
}

/// A point of the table that the rig will take: two numbers, within half a metre.
fn point(y: f64, z: f64) -> Option<(f64, f64)> {
    if y.is_nan() || z.is_nan() || y.abs() >= 0.5 || z.abs() >= 0.5 {
        return None;
    }
    Some((y, z))
}

struct Hand {
    id: Option<u64>,
    kind: i32,
    y: f64,
    z: f64,
    /// a point is set (the Lua's h.vec)
    vec: bool,
    settled: bool,
    tries: u32,
    wait: f64,
}
const HAND0: Hand = Hand { id: None, kind: 0, y: 0.0, z: 0.0, vec: false, settled: true, tries: 0, wait: 0.0 };

struct State {
    table: Option<Table>,
    /// One line per thing worth knowing, each said once a session: no more than 100 of what was found, 20 of what went
    /// wrong.
    told: HashSet<String>,
    facts: u32,
    faults: u32,
    hands: [Hand; 2],
    poll_clock: f64,
    poll_frames: u32,
    last_on: Option<bool>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn say_line(text: &str) {
    log!("[CyberpunkVRPort_Weapon] weapon grip: {text}\n");
}
impl State {
    fn tell(&mut self, key: String, text: impl FnOnce() -> String) {
        if self.told.contains(&key) || self.facts >= 100 {
            return;
        }
        self.told.insert(key);
        self.facts += 1;
        say_line(&text());
    }
    fn fault(&mut self, key: String, text: impl FnOnce() -> String) {
        if self.told.contains(&key) || self.faults >= 20 {
            return;
        }
        self.told.insert(key);
        self.faults += 1;
        say_line(&text());
    }
    fn fail(&mut self, place: &str, err: &str) {
        let text = format!("{place}: {err}");
        self.fault(format!("error|{text}"), || format!("{text}; the hand holds its weapon as before r43 while this lasts"));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// the table
// ---------------------------------------------------------------------------------------------------------------
fn plain_of(name: &str) -> String {
    name.replace('_', "").to_ascii_lowercase()
}
fn load_table(s: &mut State) -> Table {
    let mut t = Table::default();
    let d = match serde_json::from_str::<J>(include_str!("weapon_grip_triggers.json")) {
        Ok(J::Object(d)) => d,
        Ok(_) => {
            s.fault("table".into(), || "weapon_grip_triggers.json did not load, no trigger is known and guns get the hold only: not an object".into());
            return t;
        }
        Err(e) => {
            s.fault("table".into(), || format!("weapon_grip_triggers.json did not load, no trigger is known and guns get the hold only: {e}"));
            return t;
        }
    };
    for (fam, e) in &d {
        let bodies = e.get("bodies").and_then(J::as_array).map(Vec::as_slice).unwrap_or(&[]);
        if e.get("none").is_some_and(|v| v.as_bool() == Some(true)) || bodies.is_empty() {
            t.none.insert(fam.clone());
        } else {
            let yz = |b: &J| point(b.get("y").and_then(J::as_f64).unwrap_or(f64::NAN), b.get("z").and_then(J::as_f64).unwrap_or(f64::NAN));
            if let Some(p) = yz(&bodies[0]) {
                t.family.insert(fam.clone(), p);
            }
            for b in bodies {
                if let (Some(p), Some(mesh)) = (yz(b), b.get("mesh").and_then(J::as_str)) {
                    t.mesh.insert(format!("{fam}__{mesh}"), p);
                }
            }
        }
        t.plain.insert(plain_of(fam), fam.clone());
    }
    for (a, fam) in ALSO {
        if d.contains_key(fam) {
            t.plain.insert(plain_of(a), fam.to_string());
        }
    }
    t
}

// ---------------------------------------------------------------------------------------------------------------
// what a slot's item is
// ---------------------------------------------------------------------------------------------------------------
fn is_free(id: &[u64; 2]) -> bool {
    FREE.iter().any(|t| {
        rt::static_call("WeaponObject", "IsOfType", &[A::P(id.as_ptr().cast()), A::N(rt::enum_value("gamedataItemType", t))])
            .is_some_and(|o| Val::of(&o).bool())
    })
}
/// What the item is: 0 nothing to grip, 3 a melee weapon, 1 a firearm (the Lua's 'gun'); None when the game calls it
/// neither.
fn classify(item: &Handle) -> Result<Option<i32>, String> {
    let id = item_id(item).ok_or("GetItemID failed")?;
    if is_free(&id) {
        return Ok(Some(0));
    }
    if st::<bool>("WeaponObject", "IsMelee", &[Value::Ptr(id.as_ptr().cast())]) == Some(true) {
        return Ok(Some(3));
    }
    if m::<bool>(item, "IsRanged", &[]) == Ok(true) {
        return Ok(Some(1));
    }
    Ok(None)
}
/// The Lua pattern '^(w_[%w_]-__[%w_]-)__': the gun of a mesh's name (its first two parts).
fn family_of(name: &str) -> Option<&str> {
    let b = name.as_bytes();
    if !b.starts_with(b"w_") {
        return None;
    }
    let ok = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = 2;
    loop {
        if b[i..].starts_with(b"__") {
            let mut j = i + 2;
            loop {
                if b[j..].starts_with(b"__") {
                    return Some(&name[..j]);
                }
                if j < b.len() && ok(b[j]) {
                    j += 1;
                } else {
                    break;
                }
            }
        }
        if i < b.len() && ok(b[i]) {
            i += 1;
        } else {
            return None;
        }
    }
}
/// How a gun was found.
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// the mesh that carries the trigger is there: y, z are that body's
    Mesh,
    /// another of the gun's meshes is: y, z are the gun's
    Gun,
    /// by its record's names
    Record,
    /// the gun is one whose model has no trigger
    NoTrigger,
}
fn by(how: How) -> &'static str {
    match how {
        How::Mesh => "its own mesh",
        How::Gun => "another of its meshes",
        How::Record | How::NoTrigger => "its record",
    }
}
/// The gun by its own meshes: how it was found, its point, the name it was found by; and the meshes' names.
fn from_components(t: &Table, item: &Handle) -> (Option<(How, Option<(f64, f64)>, String)>, Vec<String>) {
    let mut names = Vec::new();
    let mut family: Option<String> = None;
    let mut exact: Option<((f64, f64), bool, String)> = None;
    for c in components(item) {
        let name = comp_name(&c);
        if !name.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("w_")) {
            continue;
        }
        let name = name.to_ascii_lowercase();
        if names.len() < 8 {
            names.push(name.clone());
        }
        if let Some(&p) = t.mesh.get(&name) {
            // a body that is switched off (another appearance's) loses to one that is drawn
            let drawn = m::<bool>(&c, "IsEnabled", &[]).unwrap_or(true);
            let better = match &exact {
                None => true,
                Some((_, on, n)) => (drawn && !on) || (drawn == *on && name < *n),
            };
            if better {
                exact = Some((p, drawn, name.clone()));
            }
        }
        if let Some(fam) = family_of(&name) {
            if (t.family.contains_key(fam) || t.none.contains(fam)) && family.as_deref().is_none_or(|f| fam < f) {
                family = Some(fam.to_string());
            }
        }
    }
    if let Some((p, _, n)) = exact {
        return (Some((How::Mesh, Some(p), n)), names);
    }
    match family {
        Some(f) if t.none.contains(&f) => (Some((How::NoTrigger, None, f)), names),
        Some(f) => {
            let p = t.family.get(&f).copied();
            (Some((How::Gun, p, f)), names)
        }
        None => (None, names),
    }
}
/// The gun by its record: the friendlyName is the animation sets' name for it (w_revolver_malorian_overture), the
/// table's with its underscores taken out. The longest name found in the record's two wins. Also the record's two
/// names for the log.
fn from_record(t: &Table, item: &Handle) -> (Option<(How, Option<(f64, f64)>, String)>, String) {
    let key = item_id(item).and_then(|i| super::weapon::tdbid_name(i[0]));
    let fname = key.as_ref().and_then(|k| super::weapon::flat_u64(&format!("{k}.friendlyName"))).map(|n| CName(n).text().to_string());
    let said = format!("{}, {}", key.as_deref().unwrap_or("nil"), fname.as_deref().unwrap_or("nil"));
    let low = format!("{} {}", key.as_deref().unwrap_or(""), fname.as_deref().unwrap_or("")).replace('_', "").to_ascii_lowercase();
    let mut best = 0;
    let mut family: Option<&String> = None;
    for (plain, fam) in &t.plain {
        if plain.len() >= 8 && (plain.len() > best || (plain.len() == best && family.is_some_and(|f| fam < f))) && low.contains(plain.as_str()) {
            (best, family) = (plain.len(), Some(fam));
        }
    }
    match family {
        Some(f) if t.none.contains(f) => (Some((How::NoTrigger, None, f.clone())), said),
        Some(f) => match t.family.get(f) {
            Some(&p) => (Some((How::Record, Some(p), f.clone())), said),
            None => (None, said),
        },
        None => (None, said),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// the two hands
// ---------------------------------------------------------------------------------------------------------------
fn set_point(h: &mut Hand, kind: i32, y: f64, z: f64) {
    (h.kind, h.y, h.z, h.vec) = (kind, y, z, true);
}
fn empty(h: &mut Hand) {
    (h.id, h.settled, h.tries, h.wait) = (None, true, 0, 0.0);
    set_point(h, 0, 0.0, 0.0);
}

/// What the item is and, for a firearm, where its trigger is. Called when the item appears in the slot and again while
/// it is not settled.
fn resolve(s: &mut State, side: usize, item: &Handle) -> Result<(), String> {
    s.hands[side].tries += 1;
    let class = classify(item)?;
    if class == Some(0) || class == Some(3) {
        let h = &mut s.hands[side];
        h.settled = true;
        let hammer = class == Some(3) && super::melee::weapon_is_type(item, "Wea_Hammer");
        set_point(h, if hammer { 4 } else { class.unwrap_or(0) }, 0.0, 0.0);
        return Ok(());
    }
    let t = s.table.take().unwrap_or_default();
    let (mut found, names) = from_components(&t, item);
    let mut record = None;
    if found.is_none() {
        let (f, said) = from_record(&t, item);
        (found, record) = (f, Some(said));
    }
    s.table = Some(t);
    match found {
        Some((How::NoTrigger, _, name)) => {
            let h = &mut s.hands[side];
            h.settled = true;
            set_point(h, 2, 0.0, 0.0);
            s.tell(format!("{side}|none|{name}"), || format!("{} hand: {name} has no trigger to lay a finger on; the hold only", NAME[side]));
            return Ok(());
        }
        Some((how, Some((y, z)), name)) => {
            // (a thing the game calls neither melee nor ranged, with a gun's meshes or record, is that gun)
            set_point(&mut s.hands[side], 1, y, z);
            let tag = match how {
                How::Mesh => "mesh",
                How::Gun => "gun",
                _ => "record",
            };
            s.tell(format!("{side}|{tag}|{name}|{y}|{z}"), || {
                format!("{} hand: {name}, trigger {:.1} mm along the barrel and {:.1} mm up (by {})", NAME[side], y * 1000.0, z * 1000.0, by(how))
            });
            let h = &mut s.hands[side];
            h.settled = how == How::Mesh || h.tries >= RETRIES;
        }
        _ => {
            let h = &mut s.hands[side];
            set_point(h, if class == Some(1) { 2 } else { 3 }, 0.0, 0.0);
            h.settled = h.tries >= RETRIES;
            if h.settled {
                let what = if class == Some(1) { "a firearm whose trigger is not known" } else { "a thing the game calls neither melee nor ranged" };
                let record = record.unwrap_or_else(|| "nil".into());
                let meshes = if names.is_empty() { "none".to_string() } else { names.join(", ") };
                s.tell(format!("{side}|unknown|{record}"), || format!("{} hand: {what} (record {record}; meshes {meshes}); the hold only", NAME[side]));
            }
        }
    }
    s.hands[side].wait = RETRY_S;
    Ok(())
}

fn poll_hand(s: &mut State, side: usize, pl: &Handle, dt: f64) -> Result<(), String> {
    let item = in_slot(pl, SLOT[side]);
    if item.is_null() {
        let h = &mut s.hands[side];
        if h.id.is_some() || !h.vec {
            empty(h);
        }
        return Ok(());
    }
    let id = entity_hash(&item).ok_or("GetEntityID failed")?;
    let h = &mut s.hands[side];
    if Some(id) != h.id {
        (h.id, h.tries, h.wait, h.settled) = (Some(id), 0, 0.0, false);
        resolve(s, side, &item)?;
    } else if !h.settled {
        h.wait -= dt;
        if h.wait <= 0.0 {
            resolve(s, side, &item)?;
        }
    }
    Ok(())
}

/// Every frame, after the weapon's own mechanics.
pub(in crate::mechanics) fn tick(dt: f32) {
    let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let s = guard.get_or_insert_with(|| State {
        table: None,
        told: HashSet::new(),
        facts: 0,
        faults: 0,
        hands: [HAND0, HAND0],
        poll_clock: POLL_S,
        poll_frames: POLL_FRAMES,
        last_on: None,
    });
    let dt = if f64::from(dt) >= 0.0 { f64::from(dt) } else { 0.0 };
    if s.table.is_none() {
        let t = load_table(s);
        s.table = Some(t);
    }
    s.poll_clock += dt;
    s.poll_frames += 1;
    if s.poll_clock >= POLL_S || s.poll_frames >= POLL_FRAMES {
        let since = s.poll_clock;
        (s.poll_clock, s.poll_frames) = (0.0, 0);
        let pl = player();
        if pl.is_null() {
            // no V (the menu, a loading screen): nothing in either hand
            empty(&mut s.hands[0]);
            empty(&mut s.hands[1]);
        } else {
            for side in 0..2 {
                if let Err(e) = poll_hand(s, side, &pl, since) {
                    // what the slot holds could not be read: nothing is said to be in it, and it is read again
                    empty(&mut s.hands[side]);
                    s.fail(&format!("reading the {} hand's slot", NAME[side]), &e);
                }
            }
        }
    }
    for side in 0..2 {
        let h = &mut s.hands[side];
        if !h.vec {
            set_point(h, 0, 0.0, 0.0);
        }
        let on = cvr_rig::vrik::weapon_grip::say(side as i32, h.kind, 0.0, h.y as f32, h.z as f32, 0.0);
        if Some(on) != s.last_on {
            s.last_on = Some(on);
            if on {
                say_line("the plugin holds weapons by their grips (config\\weapongrip.ini)");
            } else {
                say_line("the plugin's layer is switched off (config\\weapongrip.ini enabled=0): the hands hold weapons as before r43");
            }
        }
    }
}
