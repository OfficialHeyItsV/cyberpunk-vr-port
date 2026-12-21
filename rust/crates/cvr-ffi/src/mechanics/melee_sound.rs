//! Melee sound for the 2.50 edition.
//!
//! Four slots, each a file in cyberpunkvrport\lua\CyberpunkVRPort_MeleeSounds\: blade_flesh, blade_metal, blunt_flesh
//! and blunt_metal, as .mp3, .ogg or .wav (port_sound; MP3 through Windows' Media Foundation). A slot may have up to
//! five more takes, NAME_2 .. NAME_6, picked at random and never the same twice running. A blade is a knife, a short
//! blade, a machete, a katana, a sword, an axe, a chainsword, Mantis Blades or the Monowire; anything else (a club, a
//! hammer, fists, Gorilla Arms) is blunt. Metal is a machine (gamedataNPCType Android, Drone, Mech, Cerberus, Chimera,
//! Spiderbot, Device); without a metal file the slot's flesh one sounds. The sound plays on a hit the game confirmed
//! (its damage dealt: melee.rs confirm_hit), never on a swing through the air or a blocked one, louder the harder the
//! blow (cvr_settings::melee_force::hit_loudness), at F10 > Controls > PHYSICAL MELEE's volume (r73, MEL-09: up to
//! twice the file's own level, at its level by default). The files are decoded
//! once, on a worker thread at the first frame (and again when the panel asks), so a hit never waits on a decode.
use super::lobby_rtti as rt;
use super::menu_rt as r;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use cvr_settings::melee_force as mf;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

const EXTS: [&str; 3] = ["mp3", "ogg", "wav"];
const TAKES: usize = 6;
/// The machines (gamedataNPCType) a hit on sounds as metal.
const METAL: [&str; 7] = ["Android", "Drone", "Mech", "Cerberus", "Chimera", "Spiderbot", "Device"];

#[derive(Default)]
struct Bank {
    files: [Vec<String>; 4],
    last: [usize; 4],
    seed: u64,
    lines: u32,
    /// MEL-13: the game's sounds by event (its takes in order), the last take of each, and the lines told
    game: std::collections::HashMap<String, (Vec<String>, usize)>,
    game_lines: u32,
}
impl Bank {
    /// xorshift: a take of `n` at random, never `last` again when there are more
    fn pick(&mut self, n: usize, last: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let mut i = (self.seed % n as u64) as usize;
        if n > 1 && i == last {
            i = (i + 1) % n;
        }
        i
    }
}
/// MEL-13: the game's sound files under the folder's game\ (relative, as port_sound takes them), by event, each event's
/// takes in order (the take without a number first).
fn game_candidates() -> Vec<(String, Vec<String>)> {
    let sub = format!("{}\\{}", mf::HIT_SOUND_DIR, mf::GAME_SOUND_SUBDIR);
    let dir = cvr_host::paths::dir(cvr_host::paths::Folder::Lua).join(&sub);
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut takes: std::collections::BTreeMap<String, Vec<(u32, String)>> = std::collections::BTreeMap::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let ext = name.rsplit_once('.').map(|(_, x)| x.to_ascii_lowercase()).unwrap_or_default();
        if !EXTS.contains(&ext.as_str()) || !e.path().is_file() {
            continue;
        }
        if let Some((event, take)) = mf::game_sound_event(&name) {
            takes.entry(event).or_default().push((take, format!("{sub}\\{name}")));
        }
    }
    takes
        .into_iter()
        .map(|(event, mut t)| {
            t.sort();
            t.dedup_by_key(|(n, _)| *n);
            (event, t.into_iter().map(|(_, f)| f).collect())
        })
        .collect()
}
static BANK: Mutex<Option<Bank>> = Mutex::new(None);
static STARTED: AtomicBool = AtomicBool::new(false);
static SCANNING: AtomicBool = AtomicBool::new(false);

/// A slot's files under the Lua folder (relative, as port_sound takes them): each take's first extension found.
fn candidates(slot: usize) -> Vec<String> {
    let dir = cvr_host::paths::dir(cvr_host::paths::Folder::Lua);
    let base = mf::HIT_SLOTS[slot];
    let mut found = Vec::new();
    for take in 1..=TAKES {
        let name = if take == 1 { base.to_string() } else { format!("{base}_{take}") };
        if let Some(rel) = EXTS.iter().map(|e| format!("{}\\{name}.{e}", mf::HIT_SOUND_DIR)).find(|rel| dir.join(rel).is_file()) {
            found.push(rel);
        }
    }
    found
}
/// The folder looked at and each file decoded, on a worker thread.
fn scan() {
    if SCANNING.swap(true, Relaxed) {
        return;
    }
    let spawned = std::thread::Builder::new().name("cvr-melee-sounds".into()).spawn(|| {
        let mut files: [Vec<String>; 4] = Default::default();
        let mut bad = Vec::new();
        for (slot, list) in files.iter_mut().enumerate() {
            for f in candidates(slot) {
                if cvr_rig::vrik::port_sound::preload(&f) {
                    list.push(f);
                } else {
                    bad.push(f);
                }
            }
        }
        let counts = [0, 1, 2, 3].map(|i| files[i].len() as u32);
        mf::publish_slot_files(counts);
        // MEL-13: the game's own sounds
        let mut game = std::collections::HashMap::new();
        let mut game_files = 0u32;
        for (event, list) in game_candidates() {
            let mut ok = Vec::new();
            for f in list {
                if cvr_rig::vrik::port_sound::preload(&f) {
                    ok.push(f);
                } else {
                    bad.push(f);
                }
            }
            if !ok.is_empty() {
                game_files += ok.len() as u32;
                game.insert(event, (ok, usize::MAX));
            }
        }
        mf::publish_game_files(game.len() as u32, game_files);
        cvr_host::log!(
            "[melee-sound] the game's own melee sounds at your volume (MEL-13): {} sounds in {game_files} files from {}\\{}\n",
            game.len(),
            cvr_host::paths::dir(cvr_host::paths::Folder::Lua).join(mf::HIT_SOUND_DIR).display(),
            mf::GAME_SOUND_SUBDIR
        );
        let dir = cvr_host::paths::dir(cvr_host::paths::Folder::Lua).join(mf::HIT_SOUND_DIR);
        cvr_host::log!(
            "[melee-sound] hit sounds (MEL-07) from {}: {}{}\n",
            dir.display(),
            mf::HIT_SLOTS.iter().zip(counts).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "),
            if bad.is_empty() { String::new() } else { format!("; not playable: {}", bad.join(", ")) }
        );
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
        *BANK.lock().unwrap_or_else(|p| p.into_inner()) = Some(Bank { files, last: [usize::MAX; 4], seed, lines: 0, game, game_lines: 0 });
        SCANNING.store(false, Relaxed);
    });
    if spawned.is_err() {
        SCANNING.store(false, Relaxed);
    }
}
/// Every frame (melee_force::tick): the folder looked at once, and again when the panel asks.
pub(super) fn tick() {
    let first = !STARTED.swap(true, Relaxed);
    if first || mf::take_rescan() {
        scan();
    }
}
fn with_bank<T>(f: impl FnOnce(&mut Bank) -> T) -> Option<T> {
    BANK.lock().unwrap_or_else(|p| p.into_inner()).as_mut().map(f)
}
/// MEL-13 (r76): the game's sound `event` played from its files at `volume` (0 .. 4) times the game's own level and at
/// its pitch (mf::game_sound_level), a take at random -- and, for an event the game plays as two sets at once, a take of
/// its second set (EVENT_layer2) with it: None when MEL-13 is off or the event has no file (the caller plays it through
/// the game as before), else whether a voice played it. MEL-39 (r113): `hit` an impact (it may end an older whoosh's or
/// hit's voice), else a whoosh (at most a share of the voices).
pub(super) fn play_game(event: &str, volume: f32, hit: bool) -> Option<bool> {
    if !mf::game_sounds_on() {
        return None;
    }
    let volume = volume.clamp(0.0, mf::HIT_VOLUME_MAX);
    let claim = if hit { cvr_rig::vrik::port_sound::ONCE_HIT } else { cvr_rig::vrik::port_sound::ONCE_SWING };
    let played = play_set(event, volume, claim)?;
    let _ = play_set(&format!("{event}{}", mf::GAME_SOUND_LAYER), volume, claim);
    mf::publish_game_sound(event, played || volume <= 0.0);
    Some(played)
}
/// MEL-13: a take of one set of the game's sounds (an event's, or its second set's) at `volume` times its level and
/// pitch: None without a file for it.
fn play_set(set: &str, volume: f32, claim: u8) -> Option<bool> {
    let file = with_bank(|b| {
        let (n, last) = b.game.get(set).map(|(l, last)| (l.len(), *last))?;
        if n == 0 {
            return None;
        }
        let i = b.pick(n, last);
        let (list, last) = b.game.get_mut(set)?;
        *last = i;
        list.get(i).cloned()
    })??;
    let (gain, ratio) = mf::game_sound_level(set);
    Some(volume > 0.0 && cvr_rig::vrik::port_sound::play_loaded_claim(&file, volume * gain, ratio, claim))
}
/// melee.rs confirm_hit: the struck person's hit by `weapon`, its force (None: unknown, the force that staggers).
/// MEL-40 (r113): false only when a sound was due and no voice played it.
pub(super) fn hit(weapon: &Handle, npc: &Handle, force: Option<f64>) -> bool {
    impact(weapon, npc, force, None)
}

// Protected combo contacts bypass DamageSystem's normal confirm_hit. Reuse
// its preloaded takes, volume and priority without replaying normal hits.
pub(super) fn impact(
    weapon: &Handle,
    npc: &Handle,
    force: Option<f64>,
    combo_thrust: Option<bool>,
) -> bool {
    if !mf::hit_sounds_on() || npc.is_null() {
        return true;
    }
    let item_type = super::melee_force::kind_of(weapon);
    // A deployed cyberarm can lack a conventional weapon entity.
    let item_type = if combo_thrust.is_some() && item_type.is_empty() {
        "Cyb_MantisBlades"
    } else {
        item_type
    };
    let blade = mf::blade_kind(item_type);
    let t = rt::num(npc, "GetNPCType", &[]);
    let metal = t.is_some_and(|t| METAL.iter().any(|m| t == r::ev("gamedataNPCType", m)));
    let stagger = f64::from(mf::stagger_force());
    let volume = mf::hit_loudness(force.unwrap_or(stagger), stagger, mf::hit_volume());
    let want = mf::hit_slot(blade, metal);
    let picked = {
        let mut g = BANK.lock().unwrap_or_else(|p| p.into_inner());
        let Some(b) = g.as_mut() else { return true };
        // a machine without a metal file: the slot's flesh one
        let slot = if b.files[want].is_empty() && metal { mf::hit_slot(blade, false) } else { want };
        let n = b.files[slot].len();
        if n == 0 {
            None
        } else {
            // a take at random, never the same twice running
            let i = b.pick(n, b.last[slot]);
            b.last[slot] = i;
            Some(b.files[slot][i].clone())
        }
    };
    let Some(file) = picked else {
        mf::publish_hit_sound(want, false);
        let force_v = force.unwrap_or(stagger);
        let heavy = force_v >= 1.6 * stagger;
        let event = mf::game_hit_event(item_type, metal, heavy, combo_thrust.unwrap_or(false));
        let mut sounded = true;
        let played = play_game(event, volume, true);
        if combo_thrust.is_some() {
            if super::melee::melee_trace_on() {
                cvr_host::log!("[gesture] impact={event} volume={volume:.2} voice={played:?}\n");
            }
            if volume > 0.0 && played != Some(true) {
                super::vr_perks::play_sound_on(npc, event);
            }
        }
        if let Some(played) = played {
            sounded = played || volume <= 0.0;
            // LOG-02 (r101): a hit's sound only with the launcher's DEBUG; one not played always. MEL-39 (r113): the
            // first 20 lines told counted, not the first 20 hits (a fight's later failures were never told)
            if !played || cvr_host::log::verbose() {
                let line = with_bank(|b| {
                    b.game_lines += 1;
                    b.game_lines <= 20
                });
                if line == Some(true) {
                    let (taken, refused) = cvr_rig::vrik::port_sound::once_counts();
                    cvr_host::log!(
                        "[melee-sound] hit: the game's {event} at {volume:.2}{} (MEL-13; voices taken {taken}, refused {refused} this launch, MEL-39)\n",
                        if played { "" } else { ": not played (no free voice)" }
                    );
                }
            }
        }
        return sounded;
    };
    // MEL-39 (r113): a hit's impact claims a voice before whooshes and older hits
    let played = volume > 0.0 && cvr_rig::vrik::port_sound::play_loaded_claim(&file, volume.clamp(0.0, 4.0), 1.0, cvr_rig::vrik::port_sound::ONCE_HIT);
    mf::publish_hit_sound(want, played);
    let line = (!played || cvr_host::log::verbose())
        && with_bank(|b| {
            b.lines += 1;
            b.lines <= 20
        }) == Some(true);
    if line {
        cvr_host::log!(
            "[melee-sound] hit: {} on {} -> {file} at {volume:.2}{} (MEL-07)\n",
            if blade { "a blade" } else { "a blunt weapon" },
            if metal { "metal" } else { "flesh" },
            if played { "" } else { ": not played (no free voice, or the sound is off)" }
        );
    }
    played || volume <= 0.0
}
