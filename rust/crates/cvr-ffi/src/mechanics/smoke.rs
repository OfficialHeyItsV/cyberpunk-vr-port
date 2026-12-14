//! mods/redscript/CyberpunkVRPort_Smoking, the gesture half (the input bridge is mechanics.rs's `smoking`): a vanilla
//! cigarette (Items.cigarette_i_stick) in one hand and a lighter (Items.apparel_lighter_a) in the other -- left-handed
//! the other way round -- each hand's grip curled around its prop by the plugin's poses.
//!
//! The lighter's trigger strikes it (spark, then the held flame); the flame held on the cigarette's tip (6.5 cm along
//! its forward) within 8 cm for 1.5 s lights it, and the lighter goes. A grip at the lips (the plugin's hand-to-mouth
//! distance under 0.22 m, each grip by its own hand) puts the cigarette into the mouth -- Splinter, the WeaponRight1
//! leaf the plugin pins to the lips, both hands free -- or takes it out into that hand when it is free. Lit, the hand
//! at the mouth draws (ember, the inhale) and leaving it exhales (smoke at the mouth, the exhale); in the mouth it puffs
//! every 5 s by itself, the exhale 1.5 s after each draw. It burns 0.005 a second, three times that at the mouth, and
//! goes out at 0.4 of its length. A weapon, a gadget or a consumable taken into a hand ends it (only the lighter is put
//! away while the cigarette is in the mouth).
//!
//! The PlayerPuppet fields of the script are this state, kept per player; its delay callbacks (VRSmokePuffCallback,
//! VRSmokeExhaleCallback) are timers of the tick. Its console's slot experiments (VRSmokeTestSlot and the pins) are
//! not carried over.
//!
//! SMK-01 (ours, r36 to r38: our vrport_smoking.reds and mouth.lua), in place of three things said above: the lighter
//! STAYS in its hand once the cigarette is lit, its flame by its own trigger, until it is thrown, a weapon is drawn or
//! the cigarette goes out; the grip at the lips no longer moves the cigarette -- the TRIGGER of a hand at the mouth does
//! (mouth_tick), with a pulse as the hand comes, on the press and on the let-go; in the mouth it draws every 17 to 23 s,
//! each draw burning 0.02. Taken out lit it is breathed out at once, moved lit its glow and smoke start again on the
//! entity in the new slot, and the draw from the hand goes by the hand that holds it.
use super::belt::{h, m, native, st, tdb, transactions};
use super::lobby_rtti::{self as rt, A};
use crate::script_call::Value;
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

const CIG: &str = "Items.cigarette_i_stick";
const LIGHTER: &str = "Items.apparel_lighter_a";
const RIGHT: &str = "AttachmentSlots.WeaponRight";
const LEFT: &str = "AttachmentSlots.WeaponLeft";
const MOUTH: &str = "AttachmentSlots.Splinter";
/// The test slot the script's console could move the cigarette to (its default, AttachmentSlots.Head), cleared too.
const HEAD: &str = "AttachmentSlots.Head";
const EXHALE_AFTER: f64 = 1.5;
// SMK-01 (ours, r38): in the mouth, a draw and a breath out "every 20 seconds or so" -- 17 to 23 s apart (it was every
// 5 s) -- and each draw burns it down a little, the slow burn going on between.
const PUFF_MIN: f64 = 17.0;
const PUFF_MAX: f64 = 23.0;
const DRAW_BURN: f64 = 0.02;
// SMK-01 (our r38 mouth.lua): THE MOUTH is the hand within MOUTH_NEAR_IN of the head (the plugin's controller-to-headset
// distance: about 0.17 m at the lips, 0.4 at the chest, 0.6 with the arm down), and stays it out to MOUTH_NEAR_OUT; a
// press begun there and let go further out than MOUTH_CALL_OFF does nothing. The trigger: pressed past MOUTH_ARM, let go
// below MOUTH_FREE. The pulses (VRHapticEvent): 1 the belt's light tick, 20 the VR menu's click.
const MOUTH_NEAR_IN: f64 = 0.22;
const MOUTH_NEAR_OUT: f64 = 0.30;
const MOUTH_CALL_OFF: f64 = 0.50;
const MOUTH_ARM: f64 = 0.70;
const MOUTH_FREE: f64 = 0.40;
const PULSE_NEAR: i32 = 1;
const PULSE_PRESS: i32 = 20;
const PULSE_LET: i32 = 20;
/// What is done at the mouth, logged per session.
const MOUTH_TOLD: u32 = 12;
const SIDE: [&str; 2] = ["left", "right"];

#[derive(Clone, Copy, PartialEq)]
enum Timer {
    Puff,
    Exhale,
}

/// SMK-01 (our r38 mouth.lua): what a hand at the mouth can do there -- put the cigarette in (it holds it), or take it
/// out (it is empty and the cigarette is in the mouth).
#[derive(Clone, Copy, PartialEq)]
enum Role {
    In,
    Out,
}
/// SMK-01: one hand at the mouth: there now, ticked once for this visit, its trigger let go since the last press, and
/// the press under way (begun at the mouth, not yet let go) with what it will do.
#[derive(Default, Clone, Copy)]
struct MouthHand {
    near: bool,
    buzzed: bool,
    ready: bool,
    held: Option<Role>,
}

#[derive(Default)]
struct Smoke {
    owner: usize,
    has: bool,
    lit: bool,
    mouth: bool,
    /// 1.0 full .. 0.0 spent.
    len: f64,
    /// Guards stale puffs and exhales.
    token: i32,
    igniting: bool,
    was_mouth: bool,
    light_progress: f64,
    cig_base: f64,
    cig_base_known: bool,
    light_cd: f64,
    last_light: f64,
    last_mouth: f64,
    last_mouth_l: f64,
    cig_id: [u64; 2],
    left_handed: bool,
    /// Where the cigarette is: 0 WeaponRight, 1 Splinter (the mouth), 2 WeaponLeft.
    cig_slot: i32,
    timers: Vec<(f64, Timer, i32)>,
    // SMK-01 (ours, r38): the exhale's own pose, set once (Smoke::tick).
    exhale_aimed: bool,
    // SMK-01 (ours, r36 to r38; our vrport_smoking.reds's fields of the same names):
    /// The lighter is in its hand. It stays there once the cigarette is lit, until its grip throws it, a weapon is
    /// drawn, or the cigarette is put out.
    has_lighter: bool,
    /// Taken out of the mouth lit, it was breathed out then: the hand leaving the mouth with it does not again.
    skip_exhale: bool,
    /// Seconds until the lit cigarette's lasting glow and smoke start again on the entity in its new slot (a slot move
    /// can put a new entity there; the old one's are stopped before the move). Below 0: nothing to do.
    fx_wait: f64,
    /// What waits on that entity too: a draw (put into the mouth lit) and a breath out (taken out of it lit).
    fx_draw: bool,
    fx_breath: bool,
    /// The trigger at the mouth (our r38 mouth.lua): each hand (0 the left, 1 the right), and what it has done.
    mouth_hands: [MouthHand; 2],
    mouth_done: u32,
}
// SAFETY: the state is used on the game's main thread only (the mechanics' tick, the script hooks).
unsafe impl Send for Smoke {}
static SMOKE: Mutex<Option<Smoke>> = Mutex::new(None);

fn with<T>(pl: &Handle, f: impl FnOnce(&mut Smoke) -> T) -> T {
    let mut g = SMOKE.lock().unwrap_or_else(|p| p.into_inner());
    let owner = pl.instance as usize;
    if g.as_ref().is_none_or(|s| s.owner != owner) {
        *g = Some(Smoke { owner, len: 1.0, last_light: 999.0, ..Smoke::default() });
    }
    f(g.as_mut().expect("the smoke's state"))
}
fn set(native_name: &str, on: bool) {
    native::<i32>(native_name, &[Value::Int32(i32::from(on))]);
}
fn cig_slot_name(s: i32) -> &'static str {
    match s {
        1 => MOUTH,
        2 => LEFT,
        _ => RIGHT,
    }
}
fn item_in(pl: &Handle, slot: &str) -> Handle {
    h(&transactions(), "GetItemInSlot", &[Value::Handle(pl), tdb(slot)])
}
/// VRSmokeRemoveProp (main's 0.2.3): ONLY THE SMOKING PROPS COME OFF A SLOT. A cigarette in the mouth leaves both hands
/// free, and a weapon drawn meanwhile sits in WeaponRight: burnt out, the old removal took WeaponRight / WeaponLeft off
/// with the TransactionSystem -- the weapon with them, behind the EquipmentSystem's back, which still had it active, so
/// no draw, holster or swap went through again. Every removal here takes the item off only when it is the cigarette or
/// the lighter.
fn remove(pl: &Handle, slot: &str, from_inventory: bool) {
    let item = item_in(pl, slot);
    if item.is_null() {
        return;
    }
    let id = rt::call(&item, "GetItemID", &[]).map(|o| {
        // SAFETY: an ItemID's leading TweakDBID.
        unsafe { *(o.as_ptr() as *const u64) }
    });
    let prop = [CIG, LIGHTER].iter().any(|n| id == Some(red4ext_abi::tweakdbid::from_name(n)));
    if prop {
        let _ = m::<bool>(&transactions(), "RemoveItemFromSlot", &[Value::Handle(pl), tdb(slot), Value::Bool(from_inventory)]);
    }
}
fn add(pl: &Handle, slot: &str, id: &[u64; 2]) -> bool {
    m::<bool>(&transactions(), "AddItemToSlot", &[Value::Handle(pl), tdb(slot), Value::Ptr(id.as_ptr().cast()), Value::Bool(true)]).unwrap_or(false)
}
/// AddItemToSlot(.., true, null, RPl_Scene, false, true): the placement slots ignored (Splinter is none of the cig's).
fn add_anywhere(pl: &Handle, slot: &str, id: &[u64; 2]) -> bool {
    let null = Handle::null();
    let plane = rt::enum_value("ERenderingPlane", "RPl_Scene");
    rt::call(
        &transactions(),
        "AddItemToSlot",
        &[A::H(pl), A::Name(red4ext_abi::tweakdbid::from_name(slot)), A::P(id.as_ptr().cast()), A::B(true), A::H(&null), A::N(plane), A::B(false), A::B(true)],
    )
    .is_some_and(|o| rt::Val::of(&o).bool())
}
fn effect(obj: &Handle, name: &str, start: bool, persist: bool) {
    let n = A::Name(CName::hashed(name).0);
    if start {
        rt::static_call("GameObjectEffectHelper", "StartEffectEvent", &[A::H(obj), n, A::B(persist)]);
    } else {
        rt::static_call("GameObjectEffectHelper", "StopEffectEvent", &[A::H(obj), n]);
    }
}
fn sound(obj: &Handle, name: &str) {
    rt::static_call("GameObject", "PlaySound", &[A::H(obj), A::Name(CName::hashed(name).0)]);
}
fn world_pos(o: &Handle) -> Option<[f64; 3]> {
    m::<[f32; 4]>(o, "GetWorldPosition", &[]).ok().map(super::belt::f3)
}
// ---------------------------------------------------------------- SMK-01 (ours, r36 to r38)
/// The TweakDBID of an item object (its ItemID's leading one).
fn tdbid_of(o: &Handle) -> Option<u64> {
    if o.is_null() {
        return None;
    }
    rt::call(o, "GetItemID", &[]).map(|r| {
        // SAFETY: an ItemID's leading TweakDBID.
        unsafe { *(r.as_ptr() as *const u64) }
    })
}
/// A pulse on one hand (side 0 the left, 1 the right): VRHapticEvent, mask 1 the left hand, 2 the right. The throw's
/// too (smoke_toss.rs).
pub(super) fn haptic(kind: i32, side: usize) {
    native::<()>("VRHapticEvent", &[Value::Int32(kind), Value::Int32(if side == 0 { 1 } else { 2 })]);
}
/// Nothing at the mouth before the game, in a pause, or with a menu or the world map up (shared slot [81]).
fn blocked() -> bool {
    let rh = super::requests_handler().ok().filter(|r| !r.is_null());
    rh.is_some_and(|r| m::<bool>(&r, "IsPreGame", &[]) == Ok(true) || m::<bool>(&r, "IsGamePaused", &[]) == Ok(true))
        || super::belt::shared(81) > 0.5
}
/// The next draw in the mouth: 17 to 23 s on, by the game's RandRangeF as the script had it (20 s without it).
fn puff_delay() -> f64 {
    rt::global_call("RandRangeF", &[A::N(PUFF_MIN), A::N(PUFF_MAX)])
        .and_then(|o| rt::Val::of(&o).num())
        .filter(|d| (PUFF_MIN..=PUFF_MAX).contains(d))
        .unwrap_or(0.5 * (PUFF_MIN + PUFF_MAX))
}
/// VRSmokeHandFree: that hand (0 the left, 1 the right) has nothing in its weapon slot -- a hand with a weapon in it does
/// not take the cigarette out of the mouth.
fn hand_free(pl: &Handle, side: usize) -> bool {
    item_in(pl, if side == 0 { LEFT } else { RIGHT }).is_null()
}
/// mouth.lua's roleOf: what this hand could do at the mouth -- In, it holds the cigarette; Out, it is empty and the
/// cigarette is in the mouth. Nothing for the lighter's hand (held 2: its trigger is its flame) or a hand with a weapon.
fn mouth_role(pl: &Handle, side: usize, held: [i32; 2], in_mouth: bool) -> Option<Role> {
    if !in_mouth {
        return (held[side] == 1).then_some(Role::In);
    }
    if held[side] != 0 || !hand_free(pl, side) {
        return None;
    }
    Some(Role::Out)
}

impl Smoke {
    fn cig(&self, pl: &Handle) -> Handle {
        item_in(pl, cig_slot_name(self.cig_slot))
    }
    fn lighter_slot(&self) -> &'static str {
        if self.left_handed {
            RIGHT
        } else {
            LEFT
        }
    }
    fn lighter(&self, pl: &Handle) -> Handle {
        // SMK-01 (ours, r36: VRSmokeLighter): what is in the lighter's slot only when it is the lighter -- the lighter now
        // stays in its hand through every state, and the slot may hold something else
        let item = item_in(pl, self.lighter_slot());
        if tdbid_of(&item) == Some(red4ext_abi::tweakdbid::from_name(LIGHTER)) {
            item
        } else {
            Handle::null()
        }
    }
    /// SMK-01 (ours, r36: VRSmokeHeldLighter): the lighter while a hand holds it, else nothing.
    fn held_lighter(&self, pl: &Handle) -> Handle {
        if self.has_lighter {
            self.lighter(pl)
        } else {
            Handle::null()
        }
    }
    /// The lighter left the hand holding it: that hand lets go.
    fn release_lighter_hand(&self) {
        if self.left_handed {
            set("SetVRSmokeFingers", false);
            set("SetVRSmokeRightLighter", false);
        } else {
            set("SetVRSmokeFingersL", false);
        }
    }
    fn spawn(&mut self, pl: &Handle) {
        let ts = transactions();
        let Some(cig) = st::<[u64; 2]>("ItemID", "FromTDBID", &[tdb(CIG)]) else { return };
        let Some(lt) = st::<[u64; 2]>("ItemID", "FromTDBID", &[tdb(LIGHTER)]) else { return };
        self.cig_id = cig;
        // SMK-01 (ours, r36): the last cigarette thrown away, its lighter still in a hand -- that lighter is kept, and the
        // hands with it (taken off and given again in one frame, the slot could still be taken)
        let keep_lighter = self.has_lighter && !self.lighter(pl).is_null();
        if !keep_lighter {
            self.left_handed = native::<bool>("VRLeftHanded", &[]).unwrap_or(false);
        }
        // it starts in the hand that does not hold the lighter
        self.cig_slot = if self.left_handed { 2 } else { 0 };
        rt::call(&ts, "GiveItem", &[A::H(pl), A::P(cig.as_ptr().cast()), A::N(1.0)]);
        add(pl, cig_slot_name(self.cig_slot), &cig);
        if !keep_lighter {
            rt::call(&ts, "GiveItem", &[A::H(pl), A::P(lt.as_ptr().cast()), A::N(1.0)]);
            add(pl, self.lighter_slot(), &lt);
        }
        self.has_lighter = true;
        self.igniting = false;
        self.light_progress = 0.0;
        self.was_mouth = false;
        self.skip_exhale = false;
        self.fx_wait = -1.0;
        self.fx_draw = false;
        self.fx_breath = false;
        if keep_lighter {
            log!("[Smoke] a cigarette in hand, the lighter kept in the other (from Rust)\n");
        }
        self.has = true;
        self.lit = false;
        self.mouth = false;
        self.len = 1.0;
        // the authored full length, forced: a re-spawned mesh can still carry the last burned-down scale
        self.cig_base = 1.3;
        self.cig_base_known = true;
        set("SetVRSmokeRightLighter", self.left_handed);
        set("SetVRSmokeLeftCig", self.left_handed);
        set("SetVRSmokeFingers", true);
        set("SetVRSmokeFingersL", true);
        log!("[Smoke] cigarette and lighter in hand, left-handed {} (from Rust)\n", self.left_handed);
    }
    fn extinguish(&mut self, pl: &Handle) {
        self.token += 1;
        // SMK-01 (ours, r36): the lighter may still be in its hand, its flame on
        self.douse(pl);
        let cig = self.cig(pl);
        if !cig.is_null() {
            effect(&cig, "smoke_trail", false, false);
            effect(&cig, "ember_passive", false, false);
        }
        for slot in [RIGHT, LEFT, MOUTH, HEAD] {
            remove(pl, slot, true);
        }
        self.cig_slot = 0;
        self.has = false;
        self.lit = false;
        self.mouth = false;
        self.len = 1.0;
        self.cig_base_known = false;
        // SMK-01 (ours, r36 to r38): the lighter went with it (the removals above)
        self.has_lighter = false;
        self.igniting = false;
        self.light_progress = 0.0;
        self.was_mouth = false;
        self.skip_exhale = false;
        self.fx_wait = -1.0;
        self.fx_draw = false;
        self.fx_breath = false;
        for n in ["SetVRSmokeMouthAnchor", "SetVRSmokeFingers", "SetVRSmokeFingersL", "SetVRSmokeLeftCig", "SetVRSmokeRightLighter"] {
            set(n, false);
        }
        log!("[Smoke] put out (from Rust)\n");
    }
    /// The lighter's spark (the flint you press for), then its held flame.
    fn ignite(&self, pl: &Handle) {
        let lt = self.lighter(pl);
        if lt.is_null() {
            return;
        }
        effect(&lt, "ignition", true, false);
        effect(&lt, "ignition_loop", true, true);
        sound(&lt, "cmn_generic_item_lighter");
    }
    fn douse(&self, pl: &Handle) {
        let lt = self.lighter(pl);
        if !lt.is_null() {
            effect(&lt, "ignition_loop", false, false);
            effect(&lt, "ignition", false, false);
        }
    }
    /// The flame caught on the tip: the ember and the smoke on. SMK-01 (ours, r36): the lighter stays in its hand, its
    /// flame on while its trigger is held (it went here, doused).
    fn light(&mut self, pl: &Handle) {
        if !self.has || self.lit {
            return;
        }
        let cig = self.cig(pl);
        if cig.is_null() {
            return;
        }
        self.lit = true;
        effect(&cig, "ember", true, false);
        effect(&cig, "ember_passive", true, true);
        effect(&cig, "smoke_trail", true, true);
        sound(&cig, "cmn_generic_male_inhale_smoking");
        self.fx_wait = -1.0;
        log!("[Smoke] lit (from Rust)\n");
        // SMK-01 (ours, r38): lit in the mouth, the draw that lit it is breathed out, then the draws every 17 to 23 s
        if self.mouth {
            self.schedule(Timer::Exhale, EXHALE_AFTER, self.token);
            self.schedule_puff();
        }
    }
    fn inhale(&self, pl: &Handle) {
        if !self.lit {
            return;
        }
        let cig = self.cig(pl);
        if !cig.is_null() {
            effect(&cig, "ember", true, false);
            sound(&cig, "cmn_generic_male_inhale_smoking");
            if let Some(o) = rt::global_call("NeuralwareVRPatch.NeuralwareVRSmokeDraw", &[A::H(pl)]) {
                let given = rt::Val::of(&o).num().unwrap_or(0.0);
                cvr_host::vlog!("[Smoke] a draw: the Neuralware add-on gave {given:.1} neural capacity back (NEU-01) (from Rust)\n");
            }
        }
    }
    fn exhale(&self, pl: &Handle) {
        if !self.lit {
            return;
        }
        let cig = self.cig(pl);
        if !cig.is_null() {
            self.mouth_puff(pl);
            sound(&cig, "cmn_generic_male_exhale_smoking");
        }
    }
    /// VRSmokeMouthPuff: the exhale's smoke (the cigarette's ResourceLibrary "mouth_smoke") spawned at the plugin's
    /// HMD-tracked mouth pose.
    fn mouth_puff(&self, pl: &Handle) {
        let cig = self.cig(pl);
        let lib = super::lobby_ink::child(&cig, "FindComponentByName", &[Value::U64(CName::hashed("ResourceLibrary").0)]);
        let r = (|| -> Result<String, &str> {
            let fx = rt::call(&lib, "GetResource", &[A::Name(CName::hashed("mouth_smoke").0)]).ok_or("no ResourceLibrary")?;
            if !rt::static_call("FxResource", "IsValid", &[A::P(fx.as_ptr().cast())]).is_some_and(|o| rt::Val::of(&o).bool()) {
                return Err("no mouth_smoke resource");
            }
            let p = native::<[f32; 4]>("VRSmokeMouthWorldPos", &[]).filter(|p| p[3] >= 0.5).ok_or("no mouth pose")?;
            let q = native::<[f32; 4]>("VRSmokeMouthWorldRot", &[]).map_or([0.0, 0.0, 0.0, 1.0], super::belt::f4);
            let xf = super::reload_core::world_bytes(super::belt::f3(p), q);
            let fx_system = super::game_system("GetFxSystem");
            let made = rt::call(&fx_system, "SpawnEffect", &[A::P(fx.as_ptr().cast()), A::P(xf.as_ptr().cast())])
                .is_some_and(|o| !rt::Val::of(&o).handle().is_null());
            Ok(format!("spawned at ({:.2}, {:.2}, {:.2}), an instance {made}", p[0], p[1], p[2]))
        })();
        static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log!("[Smoke] the mouth's smoke: {} (from Rust)\n", r.unwrap_or_else(|e| format!("not spawned ({e})")));
        }
    }
    /// VRSmokeStickToggle: into the mouth from the hand holding it, or out into the hand whose trigger did it
    /// (0 right, 2 left) when that hand is free. SMK-01 (ours, r38): true when it moved (mouth_tick pulses on it); a lit
    /// one's lasting glow and smoke go with it (fx_before_move), and its draw or breath out waits for the entity there.
    fn stick_toggle(&mut self, pl: &Handle, dest: i32) -> bool {
        if !self.has {
            return false;
        }
        if self.mouth {
            if dest == 2 {
                if !item_in(pl, LEFT).is_null() {
                    return false;
                }
                self.fx_before_move(pl);
                remove(pl, MOUTH, false);
                set("SetVRSmokeLeftCig", true);
                add(pl, LEFT, &self.cig_id);
                set("SetVRSmokeFingersL", true);
                self.cig_slot = 2;
            } else {
                if !item_in(pl, RIGHT).is_null() {
                    return false;
                }
                self.fx_before_move(pl);
                remove(pl, MOUTH, false);
                add(pl, RIGHT, &self.cig_id);
                set("SetVRSmokeFingers", true);
                self.cig_slot = 0;
            }
            set("SetVRSmokeMouthAnchor", false);
            self.mouth = false;
            self.token += 1;
            // SMK-01 (ours, r38): "If taking the cigarette out, the player will exhale smoke as well": as soon as it is
            // in the hand (tick: the entity there is a new one, a frame or more after this), and not again when the
            // hand leaves the mouth with it, which takes no draw from it while it is still there either. Taken out
            // unlit there is nothing to breathe out.
            self.was_mouth = self.lit;
            self.fx_draw = false;
            self.fx_breath = self.lit;
            self.skip_exhale = self.lit;
            log!("[Smoke] out of the mouth into the {} hand (from Rust)\n", if dest == 2 { "left" } else { "right" });
            true
        } else {
            self.fx_before_move(pl);
            remove(pl, cig_slot_name(self.cig_slot), false);
            add_anywhere(pl, MOUTH, &self.cig_id);
            if self.cig_slot == 2 {
                set("SetVRSmokeFingersL", false);
                set("SetVRSmokeLeftCig", false);
            } else {
                set("SetVRSmokeFingers", false);
            }
            self.cig_slot = 1;
            set("SetVRSmokeMouthAnchor", true);
            self.mouth = true;
            self.skip_exhale = false;
            self.fx_breath = false;
            self.fx_draw = false;
            log!("[Smoke] into the mouth (from Rust)\n");
            if self.lit {
                // SMK-01 (ours, r38): brought to the mouth lit it has already drawn on arrival (tick): that draw is
                // breathed out, not a second; otherwise it draws once it is in the mouth (tick: a new entity, a frame
                // or more after this)
                self.fx_draw = !self.was_mouth;
                self.schedule(Timer::Exhale, EXHALE_AFTER, self.token);
                self.schedule_puff();
            }
            self.was_mouth = false;
            true
        }
    }
    /// SMK-01 (ours, r38: VRSmokeFxBeforeMove): a lit cigarette's lasting glow and smoke, before it changes slot: the
    /// smoke's loop is broken (what is in the air drifts on) and the glow put out, both started again on whatever entity
    /// is in the new slot (tick) -- the slot can hold a new one, and what was on the old one would have stayed behind.
    fn fx_before_move(&mut self, pl: &Handle) {
        if !self.lit {
            return;
        }
        let cig = self.cig(pl);
        if !cig.is_null() {
            rt::static_call("GameObjectEffectHelper", "BreakEffectLoopEvent", &[A::H(&cig), A::Name(CName::hashed("smoke_trail").0)]);
            effect(&cig, "ember_passive", false, false);
        }
        self.fx_wait = 0.1;
    }
    /// SMK-01 (ours, r38: VRSmokeSchedulePuff): the next draw in the mouth, 17 to 23 s on.
    fn schedule_puff(&mut self) {
        self.schedule(Timer::Puff, puff_delay(), self.token);
    }
    /// SMK-01 (ours, r36: VRSmokeHeldIn): what a hand holds of the two (0 the left, 1 the right): 1 the cigarette, 2 the
    /// lighter, 0 neither.
    fn held_in(&self, side: usize) -> i32 {
        if self.has && ((side == 0 && self.cig_slot == 2) || (side == 1 && self.cig_slot == 0)) {
            return 1;
        }
        if self.has_lighter && ((side == 0 && !self.left_handed) || (side == 1 && self.left_handed)) {
            return 2;
        }
        0
    }
    /// SMK-01 (our r38 mouth.lua M.tick): THE TRIGGER AT THE MOUTH, after the tick. trig: the triggers (0..1, the left
    /// and the right), None with no input this frame (a press under way is called off). The answer: which hands'
    /// triggers are the mouth's this frame (0 the left, 1 the right) -- a press begun at the mouth and not yet let go --
    /// so that a throw arms nothing with them.
    fn mouth_tick(&mut self, pl: &Handle, trig: Option<[f64; 2]>) -> [bool; 2] {
        let mut owned = [false; 2];
        let has = self.has;
        let in_mouth = has && self.mouth;
        let held = if has { [self.held_in(0), self.held_in(1)] } else { [0, 0] };
        let stop = trig.is_none() || blocked();
        for side in 0..2 {
            let mut h = self.mouth_hands[side];
            let d = if side == 0 { self.last_mouth_l } else { self.last_mouth };
            let dist = if has && !d.is_nan() { d } else { 999.0 };
            h.near = dist < if h.near { MOUTH_NEAR_OUT } else { MOUTH_NEAR_IN };
            let role = if has && !stop { mouth_role(pl, side, held, in_mouth) } else { None };
            // the tick: once each time a hand that can do something comes to the mouth (a hand that has just put the
            // cigarette in, and could take it out again, is not ticked again until it has been away)
            if !h.near {
                h.buzzed = false;
            } else if role.is_some() && !h.buzzed {
                h.buzzed = true;
                haptic(PULSE_NEAR, side);
            }
            match trig.map(|t| t[side]).filter(|t| !stop && !t.is_nan()) {
                None => {
                    if h.held.is_some() && self.mouth_done < MOUTH_TOLD {
                        let why = if trig.is_none() { "no input" } else { "a menu or a pause" };
                        log!("[SmokeMouth] {} hand: called off ({why}) (from Rust)\n", SIDE[side]);
                    }
                    h.held = None;
                    h.ready = false;
                }
                Some(t) => {
                    if let Some(was) = h.held {
                        owned[side] = true;
                        if t < MOUTH_FREE {
                            h.held = None;
                            h.ready = true;
                            if dist > MOUTH_CALL_OFF {
                                if self.mouth_done < MOUTH_TOLD {
                                    log!("[SmokeMouth] {} hand: let go {dist:.2} m from the head, called off (from Rust)\n", SIDE[side]);
                                }
                            } else if role != Some(was) {
                                if self.mouth_done < MOUTH_TOLD {
                                    log!("[SmokeMouth] {} hand: called off, the cigarette is no longer where it was (from Rust)\n", SIDE[side]);
                                }
                            } else if self.stick_toggle(pl, if side == 1 { 0 } else { 2 }) {
                                haptic(PULSE_LET, side);
                                self.mouth_done += 1;
                                if self.mouth_done <= MOUTH_TOLD {
                                    let what = if was == Role::In { "into the mouth, from the" } else { "out of the mouth, into the" };
                                    log!("[SmokeMouth] {what} {} hand (from Rust)\n", SIDE[side]);
                                }
                            } else if self.mouth_done < MOUTH_TOLD {
                                let what = if was == Role::In { "in" } else { "out" };
                                log!("[SmokeMouth] {} hand: the game side said no ({what}) (from Rust)\n", SIDE[side]);
                            }
                        }
                    } else if t < MOUTH_FREE {
                        h.ready = true;
                    } else if t >= MOUTH_ARM && h.ready {
                        // this press is spent, the mouth's or not
                        h.ready = false;
                        if role.is_some() && h.near {
                            h.held = role;
                            owned[side] = true;
                            haptic(PULSE_PRESS, side);
                        }
                    }
                }
            }
            self.mouth_hands[side] = h;
        }
        owned
    }
    fn schedule(&mut self, t: Timer, after: f64, token: i32) {
        self.timers.push((after, t, token));
    }
    fn auto_puff(&mut self, pl: &Handle, token: i32) {
        if !self.mouth || !self.lit || token != self.token {
            return;
        }
        self.inhale(pl);
        // SMK-01 (ours, r38): a draw burns it down a little (the tick's slow burn goes on between), the next 17 to 23 s on
        self.len -= DRAW_BURN;
        self.schedule(Timer::Exhale, EXHALE_AFTER, token);
        if self.lit && self.mouth {
            self.schedule_puff();
        }
    }
    fn auto_exhale(&self, pl: &Handle, token: i32) {
        if !self.mouth || !self.lit || token != self.token {
            return;
        }
        let cig = self.cig(pl);
        if !cig.is_null() {
            self.mouth_puff(pl);
            sound(&cig, "cmn_generic_male_exhale_smoking");
        }
    }
    /// VRSmokeFreeHands: with the cigarette in the mouth only the lighter, if a hand still holds it, is put away.
    fn free_hands(&mut self, pl: &Handle) {
        // SMK-01 (ours, r36): no hand holds it after this
        self.has_lighter = false;
        self.igniting = false;
        let lighter = self.lighter(pl);
        if lighter.is_null() {
            return;
        }
        let id = rt::call(&lighter, "GetItemID", &[]).map(|o| {
            // SAFETY: an ItemID's leading TweakDBID.
            unsafe { *(o.as_ptr() as *const u64) }
        });
        if id == Some(red4ext_abi::tweakdbid::from_name(LIGHTER)) {
            effect(&lighter, "ignition_loop", false, false);
            remove(pl, self.lighter_slot(), true);
            self.release_lighter_hand();
        }
    }

    /// VRSmokeTick: the gestures, once a frame.
    fn tick(&mut self, pl: &Handle, lt: f64, rtrig: f64, dt: f64) {
        // SMK-01 (our r38): THE BREATH OUT, FORWARD ("the smoke is being exhaled off to the side, bring the trajectory
        // of the smoke a little more forward"). The exhale (d_cigarette_smoke_exhaust_fpp) blows along its own +X, its
        // puffs starting 0.10 and 0.15 m down its own Z; spawned in the view's frame (x right, y forward, z up)
        // unturned, it blew to the right, from the chin. Turned 90 degrees about the view's up (+X onto forward) and 8
        // degrees down, from 6 cm in front of the eyes and 1 cm up, it comes out of the mouth and goes forward. The
        // plugin keeps it (SetVRSmokeSmokeOffset: angles pitch about x, yaw about y, roll about z).
        if !self.exhale_aimed {
            self.exhale_aimed = true;
            let aim = [0.0f32, 0.06, 0.01, -8.0, 0.0, 90.0].map(Value::Float);
            let done = native::<i32>("SetVRSmokeSmokeOffset", &aim).is_some();
            static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
                if done {
                    log!("[Smoke] the breath out aimed forward from the mouth (from Rust)\n");
                } else {
                    log!("[Smoke] the breath out could not be aimed: no SetVRSmokeSmokeOffset (from Rust)\n");
                }
            }
        }
        // the timers first (the script's delay callbacks)
        let mut due = Vec::new();
        self.timers.retain_mut(|(t, kind, token)| {
            *t -= dt;
            if *t <= 0.0 {
                due.push((*kind, *token));
                false
            } else {
                true
            }
        });
        for (kind, token) in due {
            match kind {
                Timer::Puff => self.auto_puff(pl, token),
                Timer::Exhale => self.auto_exhale(pl, token),
            }
        }
        // SMK-01 (ours, r36): the cigarette thrown away, the lighter can still be in its hand
        if !self.has && !self.has_lighter {
            self.igniting = false;
            self.was_mouth = false;
            return;
        }
        self.light_cd -= dt;
        // SMK-01 (ours, r36): THE LIGHTER'S FLAME, for as long as a hand holds it: its own hand's trigger, before the
        // cigarette is lit and after
        let lighter = self.held_lighter(pl);
        if !lighter.is_null() {
            let t = if self.left_handed { rtrig } else { lt };
            if t >= 0.95 && !self.igniting {
                self.ignite(pl);
                self.igniting = true;
            } else if t < 0.85 && self.igniting {
                self.douse(pl);
                self.igniting = false;
            }
        } else {
            self.igniting = false;
        }
        // the cigarette thrown away and the lighter still in its hand: nothing else to do
        if !self.has {
            self.was_mouth = false;
            self.light_progress = 0.0;
            return;
        }
        let cig = self.cig(pl);
        if cig.is_null() {
            return;
        }
        // SMK-01 (ours, r38): moved to another slot lit, its lasting glow and smoke again on the entity there now
        // (fx_before_move), and the draw (put into the mouth) or the breath out (taken out of it) that waited for it
        if self.fx_wait >= 0.0 {
            self.fx_wait -= dt;
            if self.fx_wait < 0.0 && self.lit {
                effect(&cig, "ember_passive", true, true);
                effect(&cig, "smoke_trail", true, true);
                if self.fx_draw {
                    self.inhale(pl);
                }
                if self.fx_breath {
                    self.exhale(pl);
                }
            }
            if self.fx_wait < 0.0 {
                self.fx_draw = false;
                self.fx_breath = false;
            }
        }
        // the burn-down: the authored full length (learned once) times what is left
        if !self.cig_base_known {
            let b = native::<f32>("GetVRSmokeCigVisualScaleY", &[Value::Handle(&cig)]).map_or(0.0, f64::from);
            if b > 0.01 {
                self.cig_base = b;
                self.cig_base_known = true;
            }
        }
        if self.cig_base_known {
            native::<i32>("SetVRSmokeCigVisualScale", &[Value::Handle(&cig), Value::Float((self.cig_base * self.len) as f32)]);
        }
        let fwd = m::<[f32; 4]>(&cig, "GetWorldForward", &[]).ok().map(super::belt::f3).unwrap_or([0.0; 3]);
        let tip = world_pos(&cig).map(|p| [p[0] + fwd[0] * 0.065, p[1] + fwd[1] * 0.065, p[2] + fwd[2] * 0.065]);
        // hand at the lips ~0.17, chest ~0.4, arm down ~0.6 (the plugin's HMD-local distance, per hand)
        self.last_mouth = native::<f32>("VRSmokeMouthDist", &[]).map_or(999.0, f64::from);
        self.last_mouth_l = native::<f32>("VRSmokeMouthDistL", &[]).map_or(999.0, f64::from);
        self.last_light = 999.0;
        if let (Some(t), Some(l)) = (tip, world_pos(&lighter)) {
            self.last_light = super::belt::dist(t, l);
        }
        // SMK-01 (ours, r38): the grip at the lips no longer moves the cigarette in and out of the mouth; the trigger
        // there does (mouth_tick)
        if !self.lit {
            // the flame has to heat the tip for 1.5 s; pulled off, it starts again (SMK-01: lit, the flame stays on
            // until its trigger lets go of it)
            if self.igniting && self.last_light < 0.08 {
                self.light_progress += dt;
                if self.light_progress >= 1.5 && self.light_cd <= 0.0 {
                    self.light(pl);
                    self.light_progress = 0.0;
                    self.light_cd = 0.5;
                }
            } else {
                self.light_progress = 0.0;
            }
        } else {
            // SMK-01 (ours, r38): A DRAW FROM THE HAND holding it (it was always the right hand's distance, so one in the
            // left hand drew whenever the right passed the face); in the mouth no hand draws, its draws are the timed
            // ones (auto_puff). Hysteresis: held at the mouth to 0.30, entered under 0.22
            let hand = if self.cig_slot == 2 { self.last_mouth_l } else { self.last_mouth };
            let at_mouth = !self.mouth && hand < if self.was_mouth { 0.30 } else { 0.22 };
            if at_mouth && !self.was_mouth {
                self.inhale(pl);
            } else if !at_mouth && self.was_mouth {
                // taken out of the mouth, it was breathed out then (stick_toggle)
                if self.skip_exhale {
                    self.skip_exhale = false;
                } else {
                    self.exhale(pl);
                }
            }
            self.was_mouth = at_mouth;
            // ~2 min passive, three times faster drawing; out at 0.4 (a stub remains)
            self.len -= (if at_mouth { 0.015 } else { 0.005 }) * dt;
            if self.len <= 0.4 {
                self.extinguish(pl);
            }
        }
    }
}

// ---------------------------------------------------------------- the callers'
/// VRSmokeHasCig.
pub(super) fn has_cig(pl: &Handle) -> bool {
    !pl.is_null() && with(pl, |s| s.has)
}
/// True ONLY when smoking physically occupies THIS hand (`left`: true = Left hand, false = Right hand)
/// or THIS hand is gripping at the lips (< 0.22 m) to pull a mouth-held cigarette out.
/// - Cigarette in the SAME hand grabbing a holster -> `true` (blocked, cigarette is NOT moved).
/// - Cigarette in the MOUTH (away from lips) or in the OTHER hand -> `false` (free hand can grab holsters!).
pub(super) fn hand_owns_grip(pl: &Handle, left: bool) -> bool {
    if pl.is_null() {
        return false;
    }
    with(pl, |s| {
        if !s.has {
            return false;
        }
        // Cigarette is physically in THIS hand -> forbid holster grab with this hand (leave cig alone).
        if !s.mouth && ((left && s.cig_slot == 2) || (!left && s.cig_slot == 0)) {
            return true;
        }
        // Unlit lighter is physically in THIS hand -> this hand is occupied.
        let lighter_in_this = left != s.left_handed;
        if !s.lit && lighter_in_this && !s.lighter(pl).is_null() {
            return true;
        }
        // Cigarette is in the mouth -> only claim grip right at the lips (< 0.22 m) when this hand is empty.
        if s.mouth {
            let live_dist = native::<f32>(if left { "VRSmokeMouthDistL" } else { "VRSmokeMouthDist" }, &[])
                .map_or(999.0, f64::from);
            let slot = if left { LEFT } else { RIGHT };
            if live_dist < 0.22 && item_in(pl, slot).is_null() {
                return true;
            }
        }
        false
    })
}
/// VRSmokeToggle: spawned, or put out.
pub(super) fn toggle(pl: &Handle) {
    if !pl.is_null() {
        with(pl, |s| if s.has { s.extinguish(pl) } else { s.spawn(pl) });
    }
}
/// Development command (`smoke [toggle|mouth|left|right|light|off|state]`): drive and inspect smoke state live.
pub(super) fn dev(rest: &str) -> String {
    let pl = super::belt::player();
    if pl.is_null() {
        return "no player".into();
    }
    match rest.trim() {
        "toggle" => toggle(&pl),
        "on" => with(&pl, |s| {
            if !s.has {
                s.spawn(&pl);
            }
        }),
        "off" => with(&pl, |s| {
            if s.has {
                s.extinguish(&pl);
            }
        }),
        "light" => with(&pl, |s| {
            if !s.has {
                s.spawn(&pl);
            }
            if !s.lit {
                s.light(&pl);
            }
        }),
        "mouth" => with(&pl, |s| {
            if !s.has {
                s.spawn(&pl);
            }
            if !s.lit {
                s.light(&pl);
            }
            if !s.mouth {
                let src = if s.cig_slot == 2 { 2 } else { 0 };
                s.stick_toggle(&pl, src);
            }
        }),
        "left" => with(&pl, |s| {
            if !s.has {
                s.spawn(&pl);
            }
            if !s.lit {
                s.light(&pl);
            }
            if !s.mouth && s.cig_slot != 2 {
                s.stick_toggle(&pl, 0);
            }
            if s.mouth {
                s.stick_toggle(&pl, 2);
            }
        }),
        "right" => with(&pl, |s| {
            if !s.has {
                s.spawn(&pl);
            }
            if !s.lit {
                s.light(&pl);
            }
            if !s.mouth && s.cig_slot != 0 {
                s.stick_toggle(&pl, 2);
            }
            if s.mouth {
                s.stick_toggle(&pl, 0);
            }
        }),
        _ => {}
    }
    let owns_l = hand_owns_grip(&pl, true);
    let owns_r = hand_owns_grip(&pl, false);
    with(&pl, |s| {
        format!(
            "has={} lit={} mouth={} cig_slot={} owns_grip=(L:{},R:{}) slots=(R:{},L:{},M:{})",
            s.has,
            s.lit,
            s.mouth,
            s.cig_slot,
            owns_l,
            owns_r,
            !item_in(&pl, RIGHT).is_null(),
            !item_in(&pl, LEFT).is_null(),
            !item_in(&pl, MOUTH).is_null()
        )
    })
}
/// The bridge's tick: (lit, the tip-to-lighter distance, the right and left hand-to-mouth distances) for its log.
/// SMK-01: and which hands' triggers are the mouth's this frame (0 the left, 1 the right), for the throw.
pub(super) fn tick(pl: &Handle, lt: f64, rtrig: f64, dt: f64) -> (bool, f64, f64, f64, [bool; 2]) {
    with(pl, |s| {
        s.tick(pl, lt, rtrig, dt);
        // SMK-01 (our r38 init.lua): then the trigger at the mouth, seeing the cigarette where the tick left it
        let owned = s.mouth_tick(pl, Some([lt, rtrig]));
        (s.lit, s.last_light, s.last_mouth, s.last_mouth_l, owned)
    })
}
/// SMK-01 (our r38 init.lua): the triggers refused this frame (not 0..1): a press under way at the mouth is called off.
pub(super) fn no_input(pl: &Handle) {
    with(pl, |s| s.mouth_tick(pl, None));
}
/// SMK-01 (our r38 mouth.lua M.lost): no player (a save loading, the main menu): nothing under way at the mouth, and a
/// fresh press wanted.
pub(super) fn lost() {
    let mut g = SMOKE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(s) = g.as_mut() {
        s.mouth_hands = Default::default();
        s.mouth_done = 0;
    }
}
// ---------------------------------------------------------------- SMK-01 (ours, r36: the throw's, smoke_toss.rs)
/// VRSmokeHeldIn of both hands (0 the left, 1 the right): 1 the cigarette, 2 the lighter, 0 neither.
pub(super) fn held(pl: &Handle) -> [i32; 2] {
    if pl.is_null() {
        return [0, 0];
    }
    with(pl, |s| [s.held_in(0), s.held_in(1)])
}
/// VRSmokeIsLit.
pub(super) fn is_lit(pl: &Handle) -> bool {
    !pl.is_null() && with(pl, |s| s.lit)
}
/// VRSmokeHeldObject: the prop in that hand's weapon slot (0 the left, 1 the right), the cigarette or the lighter, else
/// nothing -- where the thrown copy starts.
pub(super) fn held_object(pl: &Handle, side: usize) -> Handle {
    let item = item_in(pl, if side == 0 { LEFT } else { RIGHT });
    let prop = tdbid_of(&item).is_some_and(|id| [CIG, LIGHTER].iter().any(|n| id == red4ext_abi::tweakdbid::from_name(n)));
    if prop {
        item
    } else {
        Handle::null()
    }
}
/// VRSmokeTossCig: the cigarette off its hand and let go of, for a throw (what flies is a copy, smoke_toss.rs); one in
/// the mouth is in no hand, and is not thrown. True when it went.
pub(super) fn toss_cig(pl: &Handle) -> bool {
    with(pl, |s| {
        if !s.has || s.cig_slot == 1 {
            return false;
        }
        let slot = s.cig_slot;
        let cig = s.cig(pl);
        if !cig.is_null() {
            effect(&cig, "smoke_trail", false, false);
            effect(&cig, "ember_passive", false, false);
        }
        remove(pl, cig_slot_name(slot), true);
        if slot == 2 {
            set("SetVRSmokeFingersL", false);
            set("SetVRSmokeLeftCig", false);
        } else {
            set("SetVRSmokeFingers", false);
        }
        s.token += 1;
        s.has = false;
        s.lit = false;
        s.mouth = false;
        s.was_mouth = false;
        s.len = 1.0;
        s.light_progress = 0.0;
        s.cig_slot = 0;
        s.cig_base_known = false;
        s.skip_exhale = false;
        s.fx_wait = -1.0;
        s.fx_draw = false;
        s.fx_breath = false;
        set("SetVRSmokeMouthAnchor", false);
        true
    })
}
/// VRSmokeTossLighter: the lighter, its flame put out, off its hand and let go of, for a throw. True when it went.
pub(super) fn toss_lighter(pl: &Handle) -> bool {
    with(pl, |s| {
        if !s.has_lighter {
            return false;
        }
        s.douse(pl);
        remove(pl, s.lighter_slot(), true);
        s.release_lighter_hand();
        s.has_lighter = false;
        s.igniting = false;
        s.light_progress = 0.0;
        true
    })
}
/// EquipmentSystemPlayerData.OnEquipmentSystemWeaponManipulationRequest, before the request: a weapon, a gadget or a
/// consumable taken into a hand, or the weapons put away, ends the smoke (the end of a left-hand action does not);
/// with the cigarette in the mouth only the lighter goes.
fn weapon_request(call: &mut crate::script_hooks::Call) {
    let data = call.this();
    let pl = rt::field(&data, "m_owner").map(|v| v.handle()).unwrap_or_else(Handle::null);
    // SMK-01 (ours, r36): the cigarette thrown away, the lighter still in its hand goes too
    if !super::menu_rt::is_a(&pl, "PlayerPuppet") || !with(&pl, |s| s.has || s.has_lighter) {
        return;
    }
    let req = call.arg_handle(0);
    let action = rt::field(&req, "requestType").and_then(|v| v.num()).unwrap_or(-1.0);
    let spares = ["Undefined", "UnequipConsumable", "UnequipGadget", "UnequipLeftHandCyberware"];
    if spares.iter().any(|a| action == rt::enum_value("EquipmentManipulationAction", a)) {
        return;
    }
    let draw_left = super::left_handed::left_handed();
    with(&pl, |s| {
        if !s.has || s.mouth {
            s.free_hands(&pl);
        } else if (s.cig_slot == 2 && !draw_left) || (s.cig_slot == 0 && draw_left) {
            // Cigarette is in the OTHER hand — keep smoking in that hand; only drop lighter if it occupied the drawing hand.
            let draw_slot = if draw_left { LEFT } else { RIGHT };
            if s.lighter_slot() == draw_slot {
                remove(&pl, draw_slot, true);
                s.release_lighter_hand();
            }
        } else {
            s.extinguish(&pl);
        }
    });
}
pub(super) const HOOKS: [(&str, &str, crate::script_hooks::Kind, crate::script_hooks::HookFn); 1] =
    [("EquipmentSystemPlayerData", "OnEquipmentSystemWeaponManipulationRequest", crate::script_hooks::Kind::Before, weapon_request)];

/// A development check (CVR_SMOKE_TEST, inherited by the game from the probe session): 45 s into the loaded save the
/// cigarette and lighter are spawned, at 48 s the cigarette goes into the mouth, at 50 s it is lit (as the flame would
/// light it), at 58 s -- past one auto-puff -- it comes out into the right hand, at 61 s a weapon is requested (the
/// hook ends the smoke when the equipment system handles it), at 64 s the state is logged.
pub(super) fn self_test(dt: f64) {
    thread_local! {
        static T: std::cell::Cell<(f64, u32, usize)> = const { std::cell::Cell::new((0.0, 0, 0)) };
    }
    // the switch read once, at the first tick (it is inherited at launch: set it before the game starts); this runs
    // every frame, and each read took the environment's lock and scanned its block for nothing
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("CVR_SMOKE_TEST").is_some()) {
        return;
    }
    let pl = super::belt::player();
    let (t, step, first) = T.with(|c| c.get());
    if pl.is_null() || step >= 6 {
        return;
    }
    let p = pl.instance as usize;
    let first = if first == 0 { p } else { first };
    if p == first || native::<bool>("VRLobbyActive", &[]) == Some(true) {
        T.with(|c| c.set((t, step, first)));
        return;
    }
    let t = t + dt;
    let state = |s: &Smoke| format!("has={} lit={} mouth={} slot={} len={:.3} token={} timers={}", s.has, s.lit, s.mouth, s.cig_slot, s.len, s.token, s.timers.len());
    let mut next = step;
    match step {
        0 if t > 45.0 => {
            toggle(&pl);
            let held = (!item_in(&pl, RIGHT).is_null(), !item_in(&pl, LEFT).is_null());
            log!("[Smoke] self-test spawned: {} ; right hand {} left hand {} (from Rust)\n", with(&pl, |s| state(s)), held.0, held.1);
            next = 1;
        }
        1 if t > 48.0 => {
            log!("[Smoke] self-test 3 s after the spawn: right hand {} left hand {} (from Rust)\n", !item_in(&pl, RIGHT).is_null(), !item_in(&pl, LEFT).is_null());
            with(&pl, |s| s.stick_toggle(&pl, 0));
            log!("[Smoke] self-test in the mouth: {} ; Splinter {} (from Rust)\n", with(&pl, |s| state(s)), !item_in(&pl, MOUTH).is_null());
            next = 2;
        }
        2 if t > 50.0 => {
            log!("[Smoke] self-test 2 s in the mouth: Splinter {} right hand {} (from Rust)\n", !item_in(&pl, MOUTH).is_null(), !item_in(&pl, RIGHT).is_null());
            with(&pl, |s| s.light(&pl));
            log!("[Smoke] self-test lit: {} ; lighter {} (from Rust)\n", with(&pl, |s| state(s)), !with(&pl, |s| s.lighter(&pl)).is_null());
            next = 3;
        }
        3 if t > 58.0 => {
            with(&pl, |s| s.stick_toggle(&pl, 0));
            log!("[Smoke] self-test out of the mouth: {} ; right hand {} (from Rust)\n", with(&pl, |s| state(s)), !item_in(&pl, RIGHT).is_null());
            next = 4;
        }
        4 if t > 61.0 => {
            log!("[Smoke] self-test 3 s out of the mouth: right hand {} Splinter {} (from Rust)\n", !item_in(&pl, RIGHT).is_null(), !item_in(&pl, MOUTH).is_null());
            super::holster::equip_request(&pl, "RequestWeaponSlot1");
            log!("[Smoke] self-test weapon requested: {} (from Rust)\n", with(&pl, |s| state(s)));
            next = 5;
        }
        5 if t > 64.0 => {
            // the request is handled by the equipment system later: the hook ended the smoke there, or not
            log!("[Smoke] self-test after the weapon request: {} (from Rust)\n", with(&pl, |s| state(s)));
            if with(&pl, |s| s.has) {
                toggle(&pl);
            }
            log!("[Smoke] self-test done (from Rust)\n");
            next = 6;
        }
        _ => {}
    }
    T.with(|c| c.set((t, next, first)));
}
