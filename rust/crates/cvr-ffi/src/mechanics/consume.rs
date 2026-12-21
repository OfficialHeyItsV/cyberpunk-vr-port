//! CON-01 to CON-06 (ours, r120): VR EATING AND DRINKING, AND THE HEALING ITEM AT THE NECK. (CON-07 is the script.)
//!
//! THE GAME'S SIDE is a script of ours (r6\scripts\VRConsume\VRConsume.reds, module VRConsume): what an item is, a bite
//! or sip of it by the game's own rules, the healing item by the game's own rules, what a vendor sold V and what a
//! scene gave V. Without it (the script taken out) nothing here does anything.
//!
//! WHAT IS HELD (CON-01) is no item in a slot: an entity of the game's own (the bottle item's template, spawned through
//! the port's spawn system under TAG, nothing of it in a save) whose one mesh is changed to the model the item's record
//! draws (consume_data.rs: 59 models for the 164 food and drink records, from the game's own archives), hung on the
//! hand's weapon slot where the port's grasp seats a thing of that size (cvr-rig grasp: a bottle, a can or a cup stands
//! through the fist; a hot dog or a wrap is a bar through it; a pouch stands on the palm between fingers and thumb; a
//! bowl, a tray, a burger lies on the palm), the fingers closed on it by the grasp, the hand claimed (hand_claim).
//!
//! AT THE MOUTH (CON-02): the top of an upright thing, or the nearest of anything else, within NEAR of the mouth (the
//! smoking's mouth point) is a bite or sip, three to an item, each one wanting the way back out past FAR and BITE_GAP
//! seconds. The first accepted portion runs the full game action once, including inventory and effects.
//! Later bites belong to that physical prop. Each change draws the next stage, using a game mesh
//! (the hot dog's half and piece, the burger's, the pizza's slice, the bowl half full and empty, the can and the tin
//! open, the cup empty), or a smaller drawing of it where the game has none. The liquid has its own volume
//! and fill appearance, sharing the pose of its vessel (CON-25). What is left of a container
//! stays in the hand; food goes with its last bite. A sound and a pulse for each.
//!
//! PUT AWAY AND THROWN AWAY (CON-04): the wheel's disc again, another item taken, or a weapon coming into that hand
//! puts it away. Only an unused seal or detached syringe is remembered by record. Squeeze grip on a carried item and release to set it
//! down or toss it with the motion at release (CON-22). CON-20: a fresh grip on it returns the same stage.
//! A started prop has already left inventory. Retiring it cannot charge a second unit.
//!
//! FROM A VENDOR AND IN A SCENE (CON-05): food or a drink bought from a person (a bar, a stall) is in V's hand when
//! the shop is closed; a drink or a meal a scene gives V (its effect put on V while no menu is up and it was no bite
//! of ours) is a drink or a bite in V's hand, its effect already V's: three sips for the look and the feel of it.
//! Both go to the hand that does not point (dialogue stays with the other), and no throw is begun while a prompt or a
//! dialogue's choices are up.
//!
//! THE HEALING ITEM (CON-06): the grip pressed with an empty hand at the front of the neck (NECK) takes V's inhaler or
//! injector into that hand until grip release. Trigger at the inhaler outlet,
//! or seat the healing injector against V and then press its rear button.
//! Both use VRConHealUse for charges and restrictions. No cyberware.
use super::belt::{f3, f4, m, native, qmul, qrot, Q, V3};
use super::consume_data::{self as data, Model, Stage};
use super::lobby_rtti::{self as rt, Val, A};
use super::lobby_spawn::{self as sp, add, mul, sub};
use crate::script_call::Value;
use cvr_host::consume as con;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use std::collections::HashMap;
use std::sync::Mutex;

const TAG: &str = "VRConsume";
/// The entity that is held: the game's bottle item, its one mesh ("VisualMesh", on its root) changed to the model.
const HOST: &str = "base\\gameplay\\items\\consumables\\alcohol\\base_alcohol_item.ent";
const HOST_LOOK: &str = "base_alcohol_item_generic_alcohol";
const HOST_MESH: &str = "VisualMesh";
const SLOTS: &str = "ItemAttachmentSlots";
const HAND_SLOT: [&str; 2] = ["WeaponLeft", "WeaponRight"];
const WEAPON_SLOT: [&str; 2] = ["AttachmentSlots.WeaponLeft", "AttachmentSlots.WeaponRight"];
const SIDE: [&str; 2] = ["left", "right"];
/// s a thing may take to come into the world and load its model before it is given up.
const LOAD_WAIT: f64 = 4.0;
const GRASP_IN: f64 = 0.12;
const GRASP_OUT: f64 = 0.18;
/// At the mouth and away again (m): an upright thing's top, anything else's nearest point.
const NEAR_UP: (f64, f64) = (0.115, 0.175);
const NEAR_BOX: (f64, f64) = (0.095, 0.155);
/// Trigger hysteresis for the two independent interaction hands.
const ARM: f64 = 0.70;
const FREE: f64 = 0.40;
/// A bottle's liquid after 0, 1, 2 and 3 sips (its height, of the full one).
const LEVELS: [f32; 4] = [1.0, 0.67, 0.34, 0.0];
/// The front of the neck from the eyes (m): back along the view to the head's middle, forward level from there, and
/// down; the hand's controller within NECK of it.
const NECK_BACK: f64 = 0.09;
const NECK_AHEAD: f64 = 0.11;
const NECK_DOWN: f64 = 0.17;
const NECK: f64 = 0.115;
/// Distance in metres from the tip of the mouthpiece to the tracked mouth.
const USE_NEAR: f64 = 0.115;
const USE_GAP: f64 = 0.8;
/// What a vendor sold or a scene gave is asked this often (s), and only with no menu up.
const ASK_EVERY: f64 = 0.4;
/// The script looked for again this often while it is not there (s).
const THERE_EVERY: f64 = 5.0;
/// Legacy events for putting away, flight and use. Explicit item pulses below use the player's
/// haptics settings, with a short cue for entry and a stronger confirmation on success.
const PULSE_TAKE: i32 = 20;
const PULSE_GO: i32 = 1;
const TOLD: u32 = 24;

const NO_STAGE: Stage = Stage { mesh: "", look: "", scale: 1.0, bite: [0.0; 3], min: [0.0; 3], max: [0.0; 3] };
/// The healing items: every inhaler record draws this mesh in this look (appearance medical_1), every injector that
/// one (injector___6); read from the game's archives with the food.
static INHALER: Model = Model {
    mesh: "base\\items\\quest\\q003__drug_inhaler\\q003__drug_inhaler_02.mesh",
    look: "medical",
    hold: con::UP,
    keeps: true,
    sip: true,
    stages: [NO_STAGE, NO_STAGE, NO_STAGE],
    fluid: 0,
    empty: "",
    min: [-0.0163, -0.0207, -0.0268],
    max: [0.0163, 0.0389, 0.0626],
    spout: None,
    grip: [0.0; 2],
};
static INJECTOR: Model = Model {
    mesh: "base\\items\\interactive\\medical\\int_medical_002__syringe\\int_medical_002__syringe_handle.mesh",
    look: "bounce_back",
    hold: con::BAR,
    keeps: true,
    sip: true,
    stages: [NO_STAGE, NO_STAGE, NO_STAGE],
    fluid: 0,
    empty: "",
    min: [-0.0216, -0.0158, -0.1088],
    max: [0.0216, 0.0591, 0.0437],
    spout: None,
    grip: [0.0; 2],
};

/// What is held: food, a drink, alcohol (VRConKind's 1, 2, 3), the healing item, a scene's drink or bite.
const FOOD: i32 = 1;
const ALCOHOL: i32 = 3;
const HEAL: i32 = 4;
const SCENE: i32 = 5;

/// One drawn entity: the host, its mesh component and what it was last asked to draw.
struct Prop {
    id: u64,
    entity: Handle,
    comp: Handle,
    mesh: &'static str,
    look: &'static str,
    /// The component's chunks drawn (its chunkMask) and its drawn size, and whether they wait to be written.
    mask: u64,
    scale: [f32; 3],
    dirty: bool,
    /// The model asked of the component; its load awaited; shown.
    asked: bool,
    pending: bool,
    shown: bool,
    attached: bool,
}
struct Held {
    syringe: bool,
    extracted: bool, // Independent unwrapped food, with its own bite and recovery state.
    opened: bool,
    portion: bool,
    served: u8,
    sushi_slot: u8,
    id: [u64; 2],
    tdbid: u64,
    kind: i32,
    model: &'static Model,
    hold: u8,
    bites: u8,
    /// All of it eaten or drunk: what is held is its container.
    done: bool,
    glass: Prop,
    liquid: Option<Prop>,
    since: f64,
    /// In the hand: the grasp's primitive as it is seated, and the thing's own origin in the slot.
    take: Option<con::Take>,
    local: Option<(V3, Q)>,
    mouth: con::Mouth,
    scale: f64,
    /// CON-08: the stage's bitten side and how far what is left reaches along it (consume_data.rs's `bite`), and
    /// the box of what is held now (a made stage's own, else the model's).
    cut: [f32; 3],
    bounds: ([f32; 3], [f32; 3]),
    /// Activation latch and recent motion through grip release.
    ready: bool,
    path: Option<super::smoke_toss::Path>,
    /// The healing item: last used at.
    used: f64,
    contact: Contact,
}
/// The fingers on a held thing: how far, and where to.
#[derive(Clone, Copy)]
struct Grasp {
    blend: f64,
    target: f64,
}
#[derive(Default)]
struct State {
    tap:Option<KegTap>,
    second: Option<Offhand>,
    loose: Vec<Offhand>,
    lid_bodies: HashMap<(&'static str,u64), &'static super::smoke_toss::Body>,
    input: Interaction,
    owner: usize,
    clock: f64,
    held: [Option<Held>; 2],
    grasp: [Option<Grasp>; 2],
    /// Only an opened, unused unit can be stowed. True denotes the removed kit syringe.
    opened: HashMap<u64, bool>,
    /// The grips last frame (a fresh press takes the healing item).
    grip: [bool; 2],
    dropped: Vec<Dropped>,
    next_heal: f64,
    ask_at: f64,
    world_poll: f64,
    stowing_for: Option<[u64; 2]>,
    /// The script is in the game, and when that was last asked.
    there: bool,
    there_at: Option<f64>,
    swept: bool,
    /// What a thrown thing flies as, by its model.
    bodies: HashMap<(usize, u8, bool, bool), &'static super::smoke_toss::Body>,
    told: u32,
}
// SAFETY: the state is used on the game's main thread only (the mechanics' tick, the wheel).
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn say(s: &mut State, text: &str) {
    if s.told < TOLD {
        s.told += 1;
        cvr_host::vlog!("[Consume] {text} (from Rust)\n");
    }
}
fn script(name: &str, args: &[A]) -> Option<crate::script_call::Owned> {
    rt::global_call(&format!("VRConsume.{name}"), args)
}
fn script_num(name: &str, args: &[A]) -> Option<f64> {
    script(name, args).and_then(|o| Val::of(&o).num())
}
fn script_item(name: &str, pl: &Handle) -> Option<[u64; 2]> {
    let o = script(name, &[A::H(pl)])?;
    // SAFETY: an ItemID result (16 bytes).
    let id = unsafe { *(o.as_ptr() as *const [u64; 2]) };
    (id[0] != 0).then_some(id)
}
fn item(id: &[u64; 2]) -> A<'_> {
    A::P(id.as_ptr().cast())
}
// The player FPP entity registers health_monitor on the camera. Only the
// successful use path plays it. Presentation alone never spends a charge.
fn health_monitor(pl: &Handle) {
    let fx = A::Name(CName::hashed("health_monitor").0);
    rt::static_call("GameObjectEffectHelper", "StartEffectEvent", &[A::H(pl),fx,A::B(false)]);
}
// This is the sound event from both player drug_inhale_01 animations.
// It only plays audio. The consumable record supplies its own status effects.
fn inhaler_audio(pl: &Handle) {
    let cue = A::Name(CName::hashed("it_inhaler_heal").0);
    rt::static_call("GameObject", "PlaySound", &[A::H(pl), cue]);
}
fn play_item_sound(clip: &'static str) -> bool {
    use cvr_rig::vrik::port_sound;
    port_sound::preload(clip) && port_sound::play_loaded(clip, 0.90)
}
/// The record of an item (its TweakDBID's hash and length).
fn record(id: &[u64; 2]) -> u64 {
    id[0] & 0xFF_FFFF_FFFF
}
// The headset runtime merges overlapping commands. Preserve separate button
// edges, including a quick tap immediately after entering a target.
thread_local! {
    static FEEDBACK: std::cell::RefCell<[PulseQueue;2]> = Default::default();
}
fn pulse(side: usize, amplitude: f32, ms: i32) {
    FEEDBACK.with(|q|q.borrow_mut()[side].add(amplitude,ms));
}
fn output_feedback(dt:f64, blocked:bool) {
    for side in 0..2 {
        if let Some((amplitude,ms))=FEEDBACK.with(|q|q.borrow_mut()[side].advance(dt,blocked)) {
            native::<()>("SetVRHapticPulse", &[Value::Int32(side as i32), Value::Float(amplitude), Value::Int32(ms)]);
        }
    }
}
fn blocked() -> bool {
    let rh = super::requests_handler().ok().filter(|r| !r.is_null());
    rh.is_some_and(|r| m::<bool>(&r, "IsPreGame", &[]) == Ok(true) || m::<bool>(&r, "IsGamePaused", &[]) == Ok(true)) || super::belt::shared(81) > 0.5
}
fn is_type(id: &[u64; 2], ty: &str) -> bool {
    rt::static_call("WeaponObject", "IsOfType", &[A::P(id.as_ptr().cast()), A::N(super::menu_rt::ev("gamedataItemType", ty))]).is_some_and(|o| Val::of(&o).bool())
}
/// An arm implant can occupy a weapon slot without filling the palm.
/// Only the heel-of-hand medical props can share that attachment. Other items
/// retain the ordinary slot policy. A real weapon still owns its own hand.
fn slot_busy_for(pl: &Handle, side: usize, medical: bool) -> bool {
    slot_item_busy(&super::belt::in_slot(pl, WEAPON_SLOT[side]), medical)
}
/// Both heal gestures must classify the actual slot item the same way. An
/// unresolved weapon record is still a held object until its type is known.
pub(super) fn slot_item_busy(it: &Handle, medical: bool) -> bool {
    if it.is_null() { return false; }
    super::belt::item_id(it).is_none_or(|id| {
        !(is_type(&id, "Wea_Fists") || is_type(&id, "Cyb_StrongArms") ||
            (medical && ["Cyb_MantisBlades", "Cyb_NanoWires", "Cyb_Launcher"]
                .iter().any(|ty| is_type(&id, ty))))
    })
}
fn slot_busy(pl: &Handle, side: usize) -> bool {
    slot_busy_for(pl,side,false)
}
fn slots(pl: &Handle) -> Handle {
    sp::find_comp(pl, SLOTS)
}
fn slot_pose(pl: &Handle, side: usize) -> Option<(V3, Q)> {
    super::reload_core::slot_world(&slots(pl), HAND_SLOT[side])
}
fn mouth_world() -> Option<V3> {
    native::<[f32; 4]>("VRSmokeMouthWorldPos", &[]).filter(|p| p[3] >= 0.5).map(f3)
}
fn hand_world(side: usize) -> Option<V3> {
    native::<[f32; 4]>("VRHandRawWorld", &[Value::Int32(side as i32)]).filter(|p| p[3] >= 0.5).map(f3)
}
/// The palm as the grasp measured it in the hand's slot (cvr-rig grasp: written every pose pass).
fn palm(side: usize) -> Option<con::Palm> {
    // SAFETY: the grasp's read-out of the palm, plain floats written on the pose pass.
    let v = unsafe { core::ptr::read_volatile(&raw const cvr_rig::vrik::shared_globals::CyberpunkVR_DebugGraspPalm[side.min(1)]) };
    let at = |i: usize| [f64::from(v[i * 3]), f64::from(v[i * 3 + 1]), f64::from(v[i * 3 + 2])];
    let p = con::Palm { skin: at(0), n: at(1), d: at(2), t: at(3) };
    (sp::dot(p.n, p.n) > 0.5 && sp::dot(p.d, p.d) > 0.5 && sp::dot(p.t, p.t) > 0.5).then_some(p)
}
fn v3(a: [f32; 3]) -> V3 {
    [f64::from(a[0]), f64::from(a[1]), f64::from(a[2])]
}

// ---------------------------------------------------------------- the drawn entity
fn prop_spawn(pl: &Handle, mesh: &'static str, look: &'static str) -> Option<Prop> {
    prop_with_tag(pl, mesh, look, TAG)
}
fn prop_with_tag(pl: &Handle, mesh: &'static str, look: &'static str, tag: &'static str) -> Option<Prop> {
    let p = m::<[f32; 4]>(pl, "GetWorldPosition", &[]).ok()?;
    // out of sight under the floor until it is the model and on the hand
    let at = [f64::from(p[0]), f64::from(p[1]), f64::from(p[2]) - 10.0];
    let id = sp::spawn_tagged(HOST, HOST_LOOK, at, [0.0, 0.0, 0.0, 1.0], &[tag])?;
    Some(Prop {
        id,
        entity: Handle::null(),
        comp: Handle::null(),
        mesh,
        look,
        mask: u64::MAX,
        scale: [1.0; 3],
        dirty: false,
        asked: false,
        pending: false,
        shown: false,
        attached: false,
    })
}
fn alive(e: &Handle) -> bool {
    !e.is_null() && m::<bool>(e, "IsAttached", &[]).unwrap_or(false)
}
/// The entity once it is in the world and its mesh component is there (its appearance loaded), None before.
fn prop_comp(p: &mut Prop) -> Option<Handle> {
    if !p.entity.is_null() && !alive(&p.entity) {
        (p.entity, p.comp) = (Handle::null(), Handle::null());
    }
    if p.entity.is_null() {
        let mut e = sp::native_handle("VRSpawnedEntity", &[Value::U64(p.id)]);
        if e.is_null() {
            e = sp::find_entity(Some(p.id));
        }
        if !alive(&e) {
            return None;
        }
        p.entity = e;
    }
    if p.comp.is_null() {
        p.comp = sp::find_comp(&p.entity, HOST_MESH);
    }
    (!p.comp.is_null()).then(|| p.comp.clone())
}
/// The chunks and the size written into the component (taken up when it is next switched on).
fn prop_write(p: &Prop) {
    // SAFETY: the mesh component's chunkMask (a uint64) and visualScale (a Vector3), written in place.
    unsafe {
        if let Some(a) = crate::script_call::property(p.comp.instance, "chunkMask") {
            *(a as *mut u64) = p.mask;
        }
        if let Some(a) = crate::script_call::property(p.comp.instance, "visualScale") {
            *(a as *mut [f32; 3]) = p.scale;
        }
    }
}
include!("consume_surfaces.rs");
/// One frame of a prop: its model asked once its component is there (hidden first: the host's own bottle is never
/// seen), switched on when the model has loaded, its chunks and size written when they change. True once it draws the
/// model asked.
fn prop_frame(p: &mut Prop) -> bool {
    let Some(c) = prop_comp(p) else { return false };
    if !p.asked {
        super::belt::toggle(&c, false);
        p.shown = false;
        if !crate::engine_objects::component_change_resource_and_appearance(&c, held_surface(p.mesh), CName::hashed(p.look).0, false) {
            return false;
        }
        (p.asked, p.pending, p.dirty) = (true, true, true);
    }
    if p.pending {
        if crate::engine_objects::component_reload_pending(&c) {
            return false;
        }
        p.pending = false;
    }
    if p.dirty {
        p.dirty = false;
        prop_write(p);
        if p.shown {
            super::belt::toggle(&c, false);
            p.shown = false;
        }
    }
    true
}
fn prop_show(p: &mut Prop, on: bool) {
    if p.shown != on && !p.comp.is_null() {
        super::belt::toggle(&p.comp, on);
        p.shown = on;
    }
}
/// Another model (a stage's mesh), or only another look of the same one.
fn prop_model(p: &mut Prop, mesh: &'static str, look: &'static str) {
    let (mesh, look) = (if mesh.is_empty() { p.mesh } else { mesh }, if look.is_empty() { p.look } else { look });
    if mesh == p.mesh && look == p.look {
        return;
    }
    if mesh == p.mesh && p.asked && !p.pending && !p.comp.is_null() {
        p.look = look;
        super::belt::change_appearance(&p.comp, look, false);
        return;
    }
    (p.mesh, p.look, p.asked) = (mesh, look, false);
}
fn prop_attach(p: &mut Prop, pl: &Handle, side: usize, lp: V3, lq: Q) -> bool {
    let hang = slots(pl);
    if hang.is_null() || p.entity.is_null() {
        return false;
    }
    if !p.attached {
        native::<bool>("VRDetachFromSlot", &[Value::Handle(&p.entity)]);
        p.attached = native::<bool>("VRAttachToSlot", &[Value::Handle(&p.entity), Value::Handle(&hang), sp::cn(HAND_SLOT[side])]) == Some(true);
    }
    if !p.attached {
        return false;
    }
    let root = super::holster::root_of(&p.entity);
    !root.is_null() && super::reload_core::set_local(&root, lp, lq)
}
/// Off the hand (the entity stays in the world: a throw's).
fn prop_detach(p: &mut Prop) {
    if p.attached && !p.entity.is_null() {
        native::<bool>("VRDetachFromSlot", &[Value::Handle(&p.entity)]);
    }
    p.attached = false;
}
/// An independent, non-inventory attachment for a blade when the optional
/// arm components are absent. Reuse only the native mesh carrier lifecycle.
#[derive(Default)]
pub(super) struct WristBlade(Option<Prop>);
impl WristBlade {
    pub(super) fn clear(&mut self) {
        if let Some(p) = self.0.take() { prop_drop(p); }
    }
    pub(super) fn place(&mut self, pl: &Handle, side: usize, base: [f32;3], forward: [f32;3], up: [f32;3]) -> bool {
        let Some((wp, wq)) = slot_pose(pl, side) else { self.clear(); return false };
        if self.0.is_none() {
            self.0 = prop_with_tag(pl, r"betapatch\vr_blade\hybrid.mesh", "default", "CVRHybridArm");
        }
        let Some(p) = self.0.as_mut() else { return false };
        if !prop_frame(p) { return false }
        if crate::engine_objects::component_resource(&p.comp) != Some(red4ext_abi::resource::resource_path(p.mesh)) {
            prop_show(p, false);
            return false;
        }
        let y = sp::norm(forward.map(f64::from));
        let x = sp::norm(sp::cross(y, up.map(f64::from)));
        let z = sp::cross(x, y);
        let qi = super::belt::conj(wq);
        let local = qrot(qi, sub(base.map(f64::from), wp));
        let rot = qmul(qi, sp::quat_from_basis(x, y, z));
        let ok = local.iter().all(|n| n.is_finite() && n.abs()<0.8)
            && rot.iter().all(|n| n.is_finite()) && prop_attach(p,pl,side,local,rot);
        prop_show(p,ok);
        if ok && super::melee::melee_trace_on() {
            static SAMPLE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n=SAMPLE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n%40==20 && n < 3000 {
                let observed=m::<[f32;4]>(&p.entity,"GetWorldOrientation",&[]).map(f4).unwrap_or([0.;4]);
                let rendered=qrot(observed,[0.,1.,0.]);
                cvr_host::log!("[blade-axis] requested {y:.3?} observed {rendered:.3?} root {local:.3?} rotation {rot:.3?}\n");
            }
        }
        ok
    }
}
/// Optional finish for weapons without a built-in edge component. Only
/// share spawning and slot binding with props. This is never an inventory item.
#[derive(Default)]
pub(super) struct KatanaFinish {
    surface: Option<Prop>,
    retry: f64,
    expires: f64,
    hand: usize,
}
impl KatanaFinish {
    pub(super) fn clear(&mut self) {
        if let Some(p) = self.surface.take() { prop_drop(p); }
        self.retry = 0.;
    }
    pub(super) fn place(&mut self, player: &Handle, weapon: &Handle, side: usize, now: f64, mask: u64) {
        const FINISH: &str = r"betapatch\vr_blade\finish.mesh";
        if self.hand != side { self.clear(); self.hand = side; }
        if self.surface.is_none() {
            if now < self.retry { return; }
            self.retry = now + 5.;
            if !super::blade_protocol::depot_has(FINISH) { return; }
            self.surface = prop_with_tag(player, FINISH, "default", "CVRBladeFinish");
            self.expires = now + 2.;
        }
        let Some(p) = self.surface.as_mut() else { return };
        // Set the mask before first reveal. Subsequent levels only update
        // visibility, never loading a second resource onto the live proxy.
        let changed = p.mask != mask;
        if changed { p.mask = mask; p.dirty = true; }
        if !prop_frame(p) || crate::engine_objects::component_resource(&p.comp)
            != Some(red4ext_abi::resource::resource_path(FINISH)) {
            if now >= self.expires { self.clear(); self.retry = now + 5.; }
            return;
        }
        if changed && super::melee::melee_trace_on() {
            cvr_host::log!("[blade_protocol] katana finish mask={mask}\n");
        }
        self.expires = now + 2.;
        // Match the actual weapon root in the same attachment space, including
        // left-handed and reversed grips. Never leave a detached mark in space.
        let pose = (|| {
            let (wp, wq) = slot_pose(player, side)?;
            let pos = f3(m::<[f32;4]>(weapon, "GetWorldPosition", &[]).ok()?);
            let rot = f4(m::<[f32;4]>(weapon, "GetWorldOrientation", &[]).ok()?);
            let inv = super::belt::conj(wq);
            let lp = qrot(inv, sub(pos, wp));
            let lq = qmul(inv, rot);
            let valid = lp.iter().all(|n| n.is_finite() && n.abs() < 0.85)
                && (0.95..1.05).contains(&lq.iter().map(|n| n*n).sum::<f64>());
            Some(valid && prop_attach(p, player, side, lp, lq))
        })();
        if pose != Some(true) {
            self.clear();
            self.retry = now + 0.25;
            return;
        }
        if !p.shown {
            // Match the sword's first-person pass after resource loading and
            // slot binding, immediately before revealing the new chunks.
            if let Some(plane) = crate::script_call::enum_value("ERenderingPlane", "RPl_Weapon") {
                // SAFETY: As in reload_glow, renderingPlane is an enum with
                // small positive values. Only its low byte changes on x64.
                if let Some(ptr) = unsafe { crate::script_call::property(p.comp.instance, "renderingPlane") } {
                    unsafe { ptr.cast::<u8>().write(plane as u8) };
                }
            }
        }
        prop_show(p, true);
    }
}
fn prop_drop(mut p: Prop) {
    prop_detach(&mut p);
    sp::delete(Some(p.id));
}

// ---------------------------------------------------------------- the fingers
fn grasp_set(s: &mut State, side: usize, t: &con::Take, p: V3, q: Q) {
    let blend = s.grasp[side].map_or(0.0, |g| g.blend);
    let (pv, qv) = (super::belt::v4(p, 1.0), super::belt::q4(q));
    let at = Value::Int32(side as i32);
    let set = sp::native::<bool>("VRGraspBlend", &[at, Value::Float(blend as f32)]).is_some()
        && sp::native::<bool>(
            "VRGraspSet",
            &[at, Value::Int32(t.shape), Value::Float(t.half[0] as f32), Value::Float(t.half[1] as f32), Value::Float(t.half[2] as f32), Value::Ptr(pv.as_ptr().cast()), Value::Ptr(qv.as_ptr().cast())],
        )
        .is_some();
    if set {
        cvr_rig::vrik::grasp::item_contacts(side, [None; 3]);
        s.grasp[side] = Some(Grasp { blend, target: 1.0 });
    } else {
        sp::native::<bool>("VRGraspClear", &[at]);
        s.grasp[side] = None;
    }
}
fn cradle_case(side:usize) {
    cvr_rig::vrik::grasp::cradle_case(side);
}
fn apply_fit(side:usize, fit:&HandFit) {
    cvr_rig::vrik::grasp::item_fit(side,&fit.joints);
}
fn syringe_grip(side:usize,spent:bool) {
    cvr_rig::vrik::grasp::syringe_grip(side,spent);
}
fn set_digits(side:usize, local:(V3,Q), contacts:[Option<V3>;3]) {
    let points=contacts.map(|p|p.map(|v|add(local.0,qrot(local.1,v)).map(|x|x as f32)));
    cvr_rig::vrik::grasp::item_contacts(side,points);
}
fn grasp_off(s: &mut State, side: usize) {
    if let Some(g) = s.grasp[side].as_mut() {
        g.target = 0.0;
    }
}
/// Eased on over GRASP_IN s and off over GRASP_OUT s, then given back to tracking.
fn grasp_frame(s: &mut State, dt: f64) {
    for side in 0..2 {
        let Some(g) = s.grasp[side].as_mut() else { continue };
        let rate = if g.target > g.blend { 1.0 / GRASP_IN } else { 1.0 / GRASP_OUT };
        g.blend = if g.blend < g.target { g.target.min(g.blend + rate * dt) } else { g.target.max(g.blend - rate * dt) };
        if g.blend <= 0.001 && g.target == 0.0 {
            sp::native::<bool>("VRGraspClear", &[Value::Int32(side as i32)]);
            s.grasp[side] = None;
        } else {
            sp::native::<bool>("VRGraspBlend", &[Value::Int32(side as i32), Value::Float(g.blend as f32)]);
        }
    }
}
/// Where the grasp seats that take in the slot (None: the palm is not measured yet).
fn seat(side: usize, t: &con::Take) -> Option<(V3, Q)> {
    let (at, q) = (super::belt::v4(t.p, 1.0), super::belt::q4(t.q));
    let tr = sp::native_owned(
        "VRGraspSeat",
        &[
            Value::Int32(side as i32),
            Value::Int32(t.shape),
            Value::Float(t.half[0] as f32),
            Value::Float(t.half[1] as f32),
            Value::Float(t.half[2] as f32),
            Value::Ptr(at.as_ptr().cast()),
            Value::Ptr(q.as_ptr().cast()),
        ],
    )?;
    // SAFETY: a Transform: position Vector4, orientation Quaternion.
    let tr = unsafe { *(tr.as_ptr() as *const [[f32; 4]; 2]) };
    (tr[0][3] >= 0.5).then(|| (f3(tr[0]), f4(tr[1])))
}

// ---------------------------------------------------------------- the held thing
/// The liquid's chunks alone, at the level after `bites` sips; None for a thing with no liquid of its own, or none left.
fn liquid_for(pl: &Handle, model: &'static Model, bites: u8) -> Option<Prop> {
    if pose_number(model)==195 {
        let mut layer=prop_spawn(pl,*MASH.get(bites as usize)?,"default")?;
        layer.mask=1;
        return Some(layer);
    }
    match pour(model) {
        Some(Pour::Inside(..)) => return None,
        Some(Pour::Separate(stages)) => {
            let mut p = prop_spawn(pl,*stages.get(bites as usize)?,"default")?;
            p.mask = 1;
            return Some(p);
        }
        None => {}
    }
    if model.fluid == 0 || bites >= con::BITES {
        return None;
    }
    let mut p = prop_spawn(pl, model.mesh, model.look)?;
    p.mask = model.fluid;
    p.scale = [1.0, 1.0, LEVELS[bites as usize]];
    Some(p)
}
/// What the glass draws after `bites`: its model's stage, without the liquid's chunks while the liquid is drawn beside
/// it, in its empty look once there is none.
fn dress(h: &mut Held) {
    let model = h.model;
    let (mut mesh, mut look, mut scale) = (model.mesh, model.look, 1.0f32);
    let (mut cut, mut bounds) = ([0.0f32; 3], (model.min, model.max));
    for st in model.stages.iter().take(h.bites as usize) {
        if !st.mesh.is_empty() {
            mesh = st.mesh;
            look = if st.look.is_empty() { "default" } else { st.look };
        } else if !st.look.is_empty() {
            look = st.look;
        }
        scale = st.scale;
        cut = st.bite;
        if !st.mesh.is_empty() {
            // a made stage has its own box (what is left, back in the hand's middle); the game's keep the model's
            bounds = if st.min == st.max { (model.min, model.max) } else { (st.min, st.max) };
        }
    }

    let mut mask = u64::MAX;
    if model.fluid != 0 {
        if h.bites >= con::BITES {
            if !model.empty.is_empty() {
                look = model.empty;
            }
        } else if h.liquid.is_some() && pose_number(model)!=195 {
            mask = !model.fluid;
        }
    }
    // Translucent vessels own the liquid in the same render component.
    // One transform, one sort key, and one mesh swap at each sip. The empty
    // stage still comes from the original catalogue.
    if let Some(Pour::Inside(stages,first))=pour(model) {
        if let Some(&stage)=stages.get(h.bites as usize) {
            mesh=stage;
            let k=first[h.bites as usize];
            let bits=(h.glass.mask >> k) & FILLS;
            let pick=if h.glass.mesh==mesh && bits.is_power_of_two() {bits} else {1};
            mask=(mask & !(FILLS << k)) | (pick << k);
        }
    }
    mask &= !scene_surface(model);
    dress_access(h,&mut look,&mut mask,&mut bounds);
    (h.cut,h.bounds)=(cut,bounds);
    h.scale = f64::from(scale);
    prop_model(&mut h.glass, mesh, look);
    if h.glass.mask != mask || h.glass.scale != [scale; 3] {
        (h.glass.mask, h.glass.scale, h.glass.dirty) = (mask, [scale; 3], true);
    }
    if let Some(l) = h.liquid.as_mut() {
        if pose_number(model)==195 {
            if let Some(&mesh)=MASH.get(h.bites as usize) {
                prop_model(l,mesh,"default");
                let bit=(h.glass.mask>>1)&FILLS;
                if l.mask!=bit { l.mask=bit; l.dirty=true; }
            }
            return;
        }
        if let Some(Pour::Separate(stages))=pour(model) {
            if let Some(&stage)=stages.get(h.bites as usize) { prop_model(l,stage,"default"); }
            return;
        }
        let level = [1.0, 1.0, LEVELS[(h.bites as usize).min(3)]];
        if l.scale != level {
            (l.scale, l.dirty) = (level, true);
        }
    }
}
/// CON-09 (r121): what is left of a bitten thing turned in the hand so that its bitten side is where the mouth is
/// (a bite is where the mouth was; the game's own bitten burger and hot dog and our bitten bun and pizza are each
/// bitten on one side of the model). The turn made, in radians; None when there is nothing to turn.
fn turn_to_mouth(h: &mut Held, pl: &Handle, side: usize) -> Option<f64> {
    let (local, t) = (h.local?, h.take?);
    let (spos, sq) = slot_pose(pl, side)?;
    let at = (add(spos, qrot(sq, local.0)), qmul(sq, local.1));
    let yaw = con::bite_turn(h.hold, [f64::from(h.cut[0]), f64::from(h.cut[1])], t.centre, at, mouth_world()?)?;
    if yaw.abs() < 1e-6 {
        return None;
    }
    let (lp, lq) = con::turned(local, t.centre, yaw);
    h.local = Some((lp, lq));
    prop_attach(&mut h.glass, pl, side, lp, lq);
    if let Some(l) = h.liquid.as_mut() {
        prop_attach(l, pl, side, lp, lq);
    }
    Some(yaw)
}
fn begin(s: &mut State, pl: &Handle, side: usize, id: [u64; 2], kind: i32, model: &'static Model) -> bool {
    begin_in(s,pl,side,id,kind,model,false)
}
fn begin_in(s: &mut State, pl: &Handle, side: usize, id: [u64; 2], kind: i32, model: &'static Model, caught: bool) -> bool {
    let tdbid = record(&id);
    let detached=drug(model)==226 && s.opened.get(&tdbid)==Some(&true);
    if occupied(s,side) || (!caught && wanted_side(s,model,tdbid).is_some_and(|k|k!=side)){return false}
    // One active portion per inventory record. Selecting it while it is in
    // the world recalls that same portion, never a second usable copy.
    if kind == HEAL {
        if let Some(k) = s.dropped.iter().position(|d| d.held.kind==HEAL && !d.held.done && d.held.tdbid==tdbid) {
            return recover(s,pl,side,k);
        }
    }
    if kind <= ALCOHOL {
        if s.held.iter().flatten().any(|h| stocked(h) && h.tdbid == tdbid) { return false; }
        if let Some(k) = s.dropped.iter().position(|d| stocked(&d.held) && d.held.tdbid == tdbid) {
            return recover(s,pl,side,k);
        }
    }
    let bites = 0;
    let Some(glass) = prop_spawn(pl, model.mesh, model.look) else {
        cvr_host::log!("[Consume] the spawn system made nothing to hold: the item could not be put in the hand (from Rust)\n");
        return false;
    };
    for clip in [opening_clip(model), bite_clip(model)].into_iter().flatten() {
        cvr_rig::vrik::port_sound::preload(clip);
    }
    let liquid = liquid_for(pl, model, bites);
    let mut h = Held {
        syringe: detached,
        extracted: false,
        opened: kind <= ALCOHOL && s.opened.remove(&tdbid).is_some(),
        portion:false,
        served: 0, sushi_slot:0,
        id,
        tdbid,
        kind,
        model,
        hold: con::hold_for(model.hold, v3(model.min), v3(model.max)),
        bites,
        done: false,
        glass,
        liquid,
        since: s.clock,
        take: None,
        local: None,
        mouth: con::Mouth::default(),
        scale: 1.0,
        cut: [0.0; 3],
        bounds: (model.min, model.max),
        ready: false,
        path: None,
        used: -1e9,
        contact: Contact::default(),
    };
    dress(&mut h);
    s.held[side] = Some(h);
    true
}
/// Putting away a started item must not mark the next unit in the stack as partially consumed.
fn put_away(s: &mut State, side: usize, why: &str) {
    let Some(h) = s.held[side].take() else { return };
    if keg(h.model){park(s);}
    if s.second.as_ref().is_some_and(|x|x.source==h.glass.id && x.spec.kind.portion()){end_second(s);}
    if stocked(&h) && h.opened {
        s.opened.insert(h.tdbid,h.syringe);
    }
    prop_drop(h.glass);
    if let Some(l) = h.liquid {
        prop_drop(l);
    }
    grasp_off(s, side);
    if h.kind != HEAL { super::smoke::haptic(PULSE_TAKE, side); }
    say(s, &format!("out of the {} hand: {why}", SIDE[side]));
}
/// Use the current stage bounds. A removed syringe and its case share a mesh.
fn body_of(s: &mut State, h: &Held) -> &'static super::smoke_toss::Body {
    let model = h.model;
    let key = (model as *const Model as usize, h.bites, h.opened, h.syringe);
    *s.bodies.entry(key).or_insert_with(|| {
        let lo = mul(v3(h.bounds.0),h.scale);
        let hi = mul(v3(h.bounds.1),h.scale);
        let t = con::thrown(lo,hi);
        super::smoke_toss::body(if model.sip && model.hold == con::UP { "upright drink" } else { "food or drink" }, t.centre, t.long, t.thin, t.probe, t.arm, t.flat, t.inertia, 0.5*(hi[2]-lo[2]),mul(sub(hi,lo),0.5))
    })
}
// CON-20. Keep ownership of the physical object across handoffs, flight and rest.
// Only an untouched unit is backed by an inventory entry. On sushi trays the
// first piece changes the served mask before the first stage change.
struct Dropped {
    held: Held,
    quantity: i32,
    check_at: f64,
}
fn stock(pl: &Handle, id: &[u64;2]) -> Option<i32> {
    script_num("VRConCount", &[A::H(pl),item(id)]).map(|q| q as i32)
}
fn stocked(h: &Held) -> bool { h.kind <= ALCOHOL && !h.done && h.bites == 0 && h.served == 0 }
fn throw(s: &mut State, pl: &Handle, side: usize) {
    let Some(mut h) = s.held[side].take() else { return };
    let Some(path) = h.path.take() else {
        s.held[side] = Some(h);
        return;
    };
    let quantity = if stocked(&h) { stock(pl,&h.id).unwrap_or(0) } else { 0 };
    if stocked(&h) && quantity < 1 {
        s.held[side] = Some(h);
        put_away(s,side,"inventory changed");
        return;
    }
    if keg(h.model){park(s);h.portion=false;dress(&mut h);if prop_frame(&mut h.glass){prop_show(&mut h.glass,true)}}
    let def = body_of(s, &h);
    prop_detach(&mut h.glass);
    if let Some(l) = h.liquid.as_mut() { prop_detach(l); }
    if !super::smoke_toss::fly(path,def,h.glass.id,h.done) {
        s.held[side] = Some(h);
        put_away(s,side,"no release pose");
        return;
    }
    h.since = s.clock;
    s.dropped.push(Dropped { held:h, quantity, check_at:s.clock+0.5 });
    grasp_off(s, side);
    super::smoke::haptic(PULSE_GO, side);
    say(s, "set down or thrown, recoverable while nearby (CON-20)");
}
fn retirement(s: &mut State, pl: &Handle, index:usize, expired:bool) {
    let Dropped {held:mut h,quantity,..} = s.dropped.swap_remove(index);
    if stocked(&h) {
        // A sale, use from the backpack, etc. must never cost another unit.
        if expired && quantity > 0 && stock(pl,&h.id).is_some_and(|q| q >= quantity) {
            script_num("VRConDiscard", &[A::H(pl), item(&h.id), A::N(0.0), A::N(0.0)]);
        }
    }
    if super::smoke_toss::reclaim(h.glass.id) { prop_drop(h.glass); }
    if let Some(l) = h.liquid.take() { prop_drop(l); }
}
fn dropped_frame(s:&mut State, pl:&Handle, block:bool) {
    for k in (0..s.dropped.len()).rev() {
        let d = &mut s.dropped[k];
        let h = &mut d.held;
        let Some((pos,rot)) = super::smoke_toss::food_pose(h.glass.id) else {
            if !block { retirement(s,pl,k,true); }
            continue;
        };
        if !block && stocked(h) && s.clock >= d.check_at {
            d.check_at = s.clock+0.5;
            if stock(pl,&h.id).is_some_and(|n| n < d.quantity) {
                retirement(s,pl,k,false);
                continue;
            }
        }
        level_liquid(h,rot);
        // Keep the liquid aligned after dropping, including a sideways landing.
        if let Some(l) = h.liquid.as_mut() {
            if prop_frame(l) {
                super::reload_core::place_ent(&l.entity,pos,rot);
                prop_show(l,true);
            }
        }
        if prop_frame(&mut h.glass) { prop_show(&mut h.glass,true); }
    }
}
fn recover(s:&mut State, pl:&Handle, side:usize, k:usize) -> bool {
    let d = &s.dropped[k];
    if s.held[side].is_some() || occupied(s,side) {return false}
    if stocked(&d.held) {
        let Some(count) = stock(pl,&d.held.id) else { return false };
        if count < d.quantity {
            retirement(s,pl,k,false);
            return false;
        }
    }
    if !super::smoke_toss::reclaim(d.held.glass.id) {
        retirement(s,pl,k,true);
        return false;
    }
    let mut h = s.dropped.swap_remove(k).held;
    h.since = s.clock;
    h.contact=Contact::default();
    h.local = None;
    h.take = None;
    h.mouth = con::Mouth::default();
    h.ready = false;
    prop_show(&mut h.glass,false);
    if let Some(l) = h.liquid.as_mut() { prop_show(l,false); }
    dress(&mut h);
    s.held[side] = Some(h);
    cvr_rig::vrik::hand_claim::claim(side as i32,true);
    say(s,"picked up with the same bites and effects (CON-20)");
    true
}
// Prefer a physical item in reach over an unrelated neck draw. Test the
// tracked controller and the animated palm, including the tips of the fingers.
fn reach_probes(pl:&Handle,side:usize,hand:V3)->[V3;3]{
    if let (Some((p,q)),Some(pm))=(slot_pose(pl,side),palm(side)) {
        let center=add(p,qrot(q,pm.skin));
        [hand,center,add(center,qrot(q,mul(pm.d,0.052)))]
    } else {[hand;3]}
}
fn carry_distance(h:&Held, p:V3,q:Q, probes:[V3;3])->f64 {
    probes.into_iter().map(|hand|con::mouth_dist(con::BAR,v3(h.bounds.0),v3(h.bounds.1),h.scale,p,q,hand))
        .fold(f64::INFINITY,f64::min)
}
fn transfer_frame(s:&mut State,pl:&Handle,grips:[GripAction;2],block:bool)->[bool;2] {
    let mut used=[false;2];
    let old=std::mem::take(&mut s.input.nearby);
    let mut hover=[false;2];
    if block {return used}
    for dst in 0..2 {
        let src=1-dst;
        let nozzle=s.tap.as_ref().is_some_and(|t|t.hand==dst);
        if !nozzle && (!hand_free(s,pl,dst) || occupied(s,dst)){continue}
        let Some(hand)=hand_world(dst) else{continue};
        let points=reach_probes(pl,dst,hand);
        let limit=if old[dst] {0.112} else {0.090};
        let mut grab=None;
        if let Some(h)=s.held[src].as_ref().filter(|h|h.glass.shown && h.contact.pin.is_none()) {
            if let (Some((lp,lq)),Some((p,q)))=(h.local,slot_pose(pl,src)) {
                let gap=carry_distance(h,add(p,qrot(q,lp)),qmul(q,lq),points);
                if gap<limit {grab=Some((gap,h.glass.id,None));}
            }
        }
        if !nozzle {
            if let Some((k,gap))=pickup_target(s,points,limit) {
                if grab.is_none_or(|(best,_,_)| gap<best) {
                    grab=Some((gap,s.dropped[k].held.glass.id,Some(k)));
                }
            }
        }
        // A detached cover or bite can be handed over once the other hand is free.
        // Carry its original owner and mask through the reattachment.
        if !nozzle {
            if let Some(x)=s.second.as_mut().filter(|x|x.hand==src && x.part.shown) {
                if let (Some((lp,lq)),Some((p,q)))=(x.local,slot_pose(pl,src)) {
                    let origin=add(p,qrot(q,lp));
                    let rot=qmul(q,lq);
                    let gap=points.into_iter().map(|v|access_gap(x.spec,origin,rot,1.,v))
                        .fold(f64::INFINITY,f64::min);
                    if gap<limit && grab.is_none_or(|(d,_,_)|gap<=d) {
                        s.input.nearby[dst]=true;
                        hover[dst]=true;
                        if grips[dst]!=GripAction::Press || super::holster::grip_consumed(dst) {continue}
                        prop_show(&mut x.part,false);
                        prop_detach(&mut x.part);
                        x.hand=dst;
                        x.local=None;
                        x.path=None;
                        x.start=s.clock;
                        x.recovered=true;
                        x.button=TriggerHold::Held;
                        x.mouth=con::Mouth::default();
                        grasp_off(s,src);
                        s.input.armed_drop=[None;2];
                        s.input.nearby=[false;2];
                        s.input.mouth=[Cue::default(),Cue::default()];
                        pulse(src,0.78,48);
                        pulse(dst,0.96,68);
                        return [true;2]
                    }
                }
            }
        }
        if !nozzle && s.second.is_none() {
            let loose=s.loose.iter().enumerate().filter_map(|(j,x)|{
                if s.clock-x.start<0.18 {return None}
                if x.spec.kind.portion() && !s.held[src].iter().chain(s.dropped.iter().map(|d|&d.held))
                    .any(|h|h.glass.id==x.source && !h.done && h.portion){return None}
                let (p,q)=super::smoke_toss::food_pose(x.part.id)?;
                let gap=points.into_iter().map(|v|access_gap(x.spec,p,q,1.,v)).fold(f64::INFINITY,f64::min);
                (gap<limit && grab.is_none_or(|(d,_,_)|gap<=d)).then_some((j,gap))
            }).min_by(|a,b|a.1.total_cmp(&b.1));
            if let Some((j,_))=loose {
                let id=s.loose[j].part.id;
                s.input.nearby[dst]=true;
                hover[dst]=true;
                if grips[dst]==GripAction::Press && !super::holster::grip_consumed(dst) && super::smoke_toss::reclaim(id) {
                    let mut x=s.loose.swap_remove(j);
                    x.hand=dst;
                    x.start=s.clock;
                    prop_show(&mut x.part,false);
                    s.second=Some(x);
                    s.input.nearby[dst]=false;
                    used[dst]=true;
                    pulse(dst,0.96,68);
                    break;
                }
                continue;
            }
        }
        let Some((_,_,world))=grab else {continue};
        s.input.nearby[dst]=true;
        if world.is_some() || accessory(s.held[src].as_ref().unwrap().model).is_none() {
            hover[dst]=true;
        }
        if grips[dst]!=GripAction::Press || super::holster::grip_consumed(dst) {continue}
        if let Some(index)=world {
            if !recover(s,pl,dst,index){continue}
        } else {
            if nozzle {park(s);}
            let mut h=s.held[src].take().unwrap();
            prop_show(&mut h.glass,false);
            prop_detach(&mut h.glass);
            if let Some(l)=h.liquid.as_mut(){prop_show(l,false);prop_detach(l);}
            h.since=s.clock;h.contact=Contact::default();h.local=None;h.take=None;h.path=None;
            h.mouth=con::Mouth::default();h.ready=false;
            s.held[dst]=Some(h);
            grasp_off(s,src);
            cvr_rig::vrik::hand_claim::claim(dst as i32,true);
            s.input.armed_drop[src]=None;
            s.input.mouth[src]=Cue::default();
            used[src]=true;
            pulse(src,0.78,48);
        }
        s.input.armed_drop[dst]=None;
        s.input.mouth[dst]=Cue::default();
        s.input.nearby=[false;2];
        used[dst]=true;
        pulse(dst,0.96,68);
        break;
    }
    for k in 0..2 {s.input.hover[k].update(k,hover[k] && !used[k],s.clock);}
    used
}
// One query for both hover and pickup. Keep the old raw-controller reach
// and add the palm and finger probes, using a wider exit radius.
fn pickup_target(s: &State, points: [V3; 3], limit: f64) -> Option<(usize, f64)> {
    s.dropped
        .iter()
        .enumerate()
        .filter_map(|(k, d)| {
            if s.clock - d.held.since < 0.18 {
                return None;
            }
            let h = &d.held;
            let (p, q) = super::smoke_toss::food_pose(h.glass.id)?;
            let gap = carry_distance(h, p, q, points);
            (gap < limit || (gap < 0.105 && carry_distance(h, p, q, [points[0]; 3]) < 0.105))
                .then_some((k, gap))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

// The neck cue is cleared whenever this hand is busy. Keep proximity
// feedback independent so that clearing it cannot buzz the hand every frame.
// Treat overlapping objects as one region until the hand actually exits.
#[derive(Default)]
struct Hover {
    inside: bool,
    outside_since: Option<f64>,
}
impl Hover {
    fn update(&mut self, side: usize, near: bool, clock: f64) {
        if let Some(left) = self.outside_since {
            if clock - left >= 0.08 || clock < left {
                self.inside = false;
            }
        }
        if near {
            self.outside_since = None;
            if !self.inside {
                pulse(side, 0.74, 54);
            }
            self.inside = true;
        } else if self.inside {
            self.outside_since.get_or_insert(clock);
        }
    }
}

// CON-19. Lengths in metres, from the LOD0 meshes in the game's component frame.
// The inhaler's outlet projects from the bottom in +Y. The injector has four
// finger scallops on +Y and a projecting end at -Z, offset from the origin.
const OUTLET: V3 = [0.0, 0.0370, -0.0230];
const TIP: V3 = [0.0, 0.0225, -0.1087];
// CON-24. The contact zone excludes openings, decorations, loose food and lids.
include!("consume_holds.rs");
include!("consume_poses.rs");
fn catalogue_take(model:&Model,p:&con::Palm)->Option<con::Take> {
    use self::HoldZone::*;
    let (zone,c,h)=contact_zone(model)?;
    let take=|kind|con::take(kind,sub(c,h),add(c,h),p,false);
    match zone {
        Support|Palm|FlatFood=>take(con::PALM),
        // Back of case (+Y) rests on the palm. Keep the opening (-Y) clear
        // and run the long edge along the fingers, including after lid removal.
        Kit=>Some(con::Take {
            hold:con::PALM, shape:con::BOX, half:h, centre:c,
            p:add(add(p.skin,mul(p.n,h[1])),mul(p.d,0.027)),
            q:con::turn(1,mul(p.n,-1.),2,p.d)?,
        }),
        Fruit=>{
            let mut t=take(con::PALM)?;
            t.shape=1; // sphere, keep leaves and stems outside the grasp
            t.half=h;t.p=add(p.skin,mul(p.n,h[0]+0.006));Some(t)
        }
        Device|Keg=>rx_grip(p,if zone==Keg{110}else{drug(model)}),
        Body=>take(con::UP),
        Handle|Bar=>take(con::BAR),
        Pack=>{
            // Place the lower seam against the palm, free of the opening.
            let mut t=take(con::BAR)?;
            t.hold=model.hold;
            t.q=con::turn(2,p.t,1,p.n)?;
            Some(t)
        }
    }
}
fn accessory_take(p:&con::Palm,a:Accessory)->Option<con::Take>{
    let d=sub(a.max,a.min);
    let many=a.kind==AccessKind::Beans || (a.kind==AccessKind::Dose && d[0]>0.036);
    let plate=d[0].max(d[1]).max(d[2])>0.085 && !a.kind.portion();
    let mode=if many {con::PALM} else if plate {con::EDGE} else {con::BAR};
    let mut t=con::take(mode,a.min,a.max,p,false)?;
    if plate && d[2]>0.08 && d[1]<0.055 {
        t.centre[0]=a.max[0]-0.024;
        t.half=[0.021,d[1]*0.5,0.035];
        t.q=con::turn(2,p.t,1,p.n)?;
    }
    Some(t)
}
fn device_contacts(which:u16,spent:bool)->[Option<V3>;3] {
    match which {
        217=>[None,Some([0.,0.,if spent{0.120}else{0.129}]),None],
        1=>[None,Some([0.,0.,0.069]),None],
        _=>[None;3],
    }
}
fn medical_grasp(p: &con::Palm, injector: bool) -> Option<con::Take> {
    // Wrap just the barrel, excluding the nozzle, guards and top button.
    let mut frame = *p;
    let (centre, radius, length) = if injector {
        frame.d = mul(p.d, -1.0); // grooves face the fingers, not the wrist
        ([0.0, 0.022, -0.030], 0.0218, 0.053)
    } else {
        ([0.0, -0.001, 0.026], 0.018, 0.032)
    };
    let half = [radius, radius, length];
    let mut t=con::take(con::UP, sub(centre, half), add(centre, half), &frame, true)?;
    // Keep the barrel centred on the curled fingers and the outlet at the wrist.
    t.p=add(add(p.skin,mul(p.n,radius+0.004)),mul(p.d,if injector{0.019}else{0.027}));
    Some(t)
}
fn inhaler_press(ready: &mut bool, trig: f64, at_mouth: bool) -> bool {
    if trig < FREE {
        *ready = true;
    }
    trig >= ARM && std::mem::take(ready) && at_mouth
}

#[derive(Default)]
struct Contact {
    pin:Option<Pierce>,
    press:f64,
    pressed_until:f64,
    last:f64,
    clear: bool,
    prev: Option<f64>,
}
// Signed surface clearance and the alignment between the tip axis and the
// inward normal. Use a line segment so elbows, knees and crouching follow V.
fn surface(tip: V3, axis: V3, a: V3, b: V3, radius: f64) -> (f64, f64) {
    let d = sub(b, a);
    let t = (sp::dot(sub(tip, a), d) / sp::dot(d, d).max(1e-9)).clamp(0.0, 1.0);
    let inward = sub(add(a, mul(d, t)), tip);
    let length = sp::dot(inward, inward).sqrt();
    (length - radius, sp::dot(inward, axis) / length.max(1e-8))
}
impl Contact {
    // Require withdrawal first (including after a neck draw or lost pose).
    // A sideways brush consumes this approach, as does a refused charge.
    fn step(&mut self, sample: Option<(f64, f64)>) -> bool {
        self.approach(sample, false)
    }
    fn approach(&mut self, sample: Option<(f64, f64)>, injector: bool) -> bool {
        let Some((gap, facing)) = sample.filter(|(g,f)| g.is_finite() && f.is_finite()) else {
            *self = Self::default();
            return false;
        };
        let before = self.prev.replace(gap);
        if gap > 0.050 {
            self.clear = true;
        }
        // The short auto-injector has a broad spring-loaded contact face.
        // The kit syringe remains a fine needle with its own precise gate.
        let (limit, overshoot, alignment, jump) = if injector {
            (0.016, 0.080, 0.40, 0.20)
        } else {
            (0.009, 0.055, 0.52, 0.16)
        };
        if gap > limit || !std::mem::take(&mut self.clear) { return false; }
        gap >= -overshoot && facing >= alignment && before.is_some_and(|g| g > gap && g - gap < jump)
    }
}
// Map the tip once into V's model space. Use the post-IK bones for both
// arms and both legs, including when V crouches or leans. Slots are the
// fallback for a body rig whose joint indices are not published yet.
fn skin(pl: &Handle, side: usize, tip_w: V3, axis_w: V3) -> Option<(f64, f64)> {
    skin_site(pl, side, tip_w, axis_w, None).map(InjectionSite::sense)
}
include!("consume_injector.rs");
fn skin_site(
    pl: &Handle,
    side: usize,
    tip_w: V3,
    axis_w: V3,
    locked: Option<usize>,
) -> Option<InjectionSite> {
    use super::reload_core as rc;
    use crate::vrik_state_exports as rig;
    let to_model = |p: V3| {
        let v = super::belt::v4(p, 1.0);
        native::<[f32; 4]>("VRWorldToModel", &[Value::Ptr(v.as_ptr().cast())])
            .filter(|p| p[3] > 0.5)
            .map(f3)
    };
    let tip = to_model(tip_w)?;
    let direction = super::belt::v4(axis_w, 0.0);
    let axis = sp::norm(f3(native::<[f32; 4]>(
        "VRWorldDirToModel",
        &[Value::Ptr(direction.as_ptr().cast())],
    )
    .filter(|p| p[3] > 0.5)?));
    if !((0.95..=1.05).contains(&sp::dot(axis, axis)) && sp::dot(tip, tip) < 16.0) {
        return None;
    }
    let skel = slots(pl);
    let joint = |idx: i32, name: &str| {
        (0..2048)
            .contains(&idx)
            .then(|| rc::bone_pos(idx))
            .flatten()
            .filter(|v| v[3] > 0.5)
            .map(f3)
            .or_else(|| {
                if skel.is_null() {
                    None
                } else {
                    to_model(rc::slot_world(&skel, name)?.0)
                }
            })
            .filter(|p| sp::dot(*p, *p) < 16.0)
    };
    // SAFETY: snapshot the same integer indices read by the rig on the pose
    // pass. All indices are checked again before querying model positions.
    let (hips_i, neck_i, head_i, arm_i, elbow_i, wrist_i, thigh_i, knee_i, foot_i) = unsafe {
        (
            rig::g_VRHipsIdx,
            rig::g_VRNeckIdx,
            rig::g_VRHeadBoneIdx,
            [rig::g_VRLeftUpperArmIdx, rig::g_VRRightUpperArmIdx],
            [rig::g_VRLeftForeArmIdx, rig::g_VRRightForeArmIdx],
            [rig::g_VRLeftBoneIdx, rig::g_VRRightBoneIdx],
            [rig::g_VRLeftUpLegIdx, rig::g_VRRightUpLegIdx],
            [rig::g_VRLeftLegIdx, rig::g_VRRightLegIdx],
            [rig::g_VRLeftFootIdx, rig::g_VRRightFootIdx],
        )
    };
    let mut best: Option<InjectionSite> = None;
    let mut next = 0;
    let mut part = |bone: i32, a: Option<V3>, b: Option<V3>, r: f64| {
        let index = next;
        next += 1;
        if locked.is_some_and(|i| i != index) {
            return;
        }
        let (Some(x), Some(y)) = (a, b) else { return };
        if super::belt::dist(x, y) > 0.85 {
            return;
        }
        let hit = surface(tip, axis, x, y, r);
        if hit.0.is_finite() && hit.1.is_finite() && best.is_none_or(|old| hit.0 < old.gap) {
            best = Some(InjectionSite {
                part: index,
                bone,
                wrist: wrist_i[side],
                a: x,
                b: y,
                tip,
                axis,
                gap: hit.0,
                facing: hit.1,
            });
        }
    };
    let hips = joint(hips_i, "Hips");
    let chest = joint(13, "Chest"); // Spine3, as in the rig's calibration table
    let neck = joint(neck_i, "Neck");
    let head = joint(head_i, "Head");
    part(13, hips, chest, 0.151);
    part(hips_i, hips, hips, 0.141);
    part(13, chest, chest, 0.155);
    part(13, chest, neck, 0.089);
    part(neck_i, neck, head, 0.072);
    part(head_i, head, head, 0.106);
    for k in 0..2 {
        let arm = joint(arm_i[k], ["LeftArm", "RightArm"][k]);
        let elbow = joint(elbow_i[k], ["LeftForeArm", "RightForeArm"][k]);
        let wrist = joint(wrist_i[k], ["LeftHand", "RightHand"][k]);
        part(13, chest, arm, 0.087);
        part(arm_i[k], arm, elbow, 0.068);
        // Exclude only the gripping fist and its wrist cuff. Counting the
        // grip itself as contact can continuously block a new approach.
        if k == side {
            let cuff = wrist
                .zip(elbow)
                .map(|(w, e)| add(w, mul(sp::norm(sub(e, w)), 0.064)));
            part(elbow_i[k], elbow, cuff, 0.049);
        } else {
            part(elbow_i[k], elbow, wrist, 0.053);
            let hand = rc::raw_hand(k).filter(|p| p[3] > 0.5).map(f3);
            part(wrist_i[k], wrist, hand, 0.049);
            part(wrist_i[k], hand, hand, 0.052);
            part(wrist_i[k], hand, rc::pad_model(k), 0.042);
        }
        let thigh = joint(thigh_i[k], ["LeftUpLeg", "RightUpLeg"][k]);
        let knee = joint(knee_i[k], ["LegLeft", "LegRight"][k]);
        let foot = joint(foot_i[k], ["LeftFoot", "RightFoot"][k]);
        part(hips_i, hips, thigh, 0.116);
        part(thigh_i[k], thigh.or(hips), knee, 0.105);
        part(knee_i[k], knee, foot, 0.072);
        let toes = (0..2048)
            .contains(&foot_i[k])
            .then(|| rc::bone_rot(foot_i[k]))
            .flatten()
            .zip(foot)
            .map(|(q, f)| add(f, qrot(q, [0.0, 0.115, -0.035])));
        part(foot_i[k], foot, toes, 0.064);
    }
    best
}

fn heal_frame(s: &mut State, pl: &Handle, side: usize, trig: f64, wp: V3, wq: Q, block: bool) {
    let h = s.held[side].as_mut().unwrap();
    if block || !h.glass.shown || hand_world(side).is_none() {
        clear_injector(h,side);
        h.ready = false;
        return;
    }
    if s.input.medical_up[side].is_some() { return; }
    let injector = std::ptr::eq(h.model, &INJECTOR);
    let activate = if injector {
        if s.clock - h.since < 0.20 { return; }
        injection_input(h,pl,side,trig,wp,wq,s.clock,&mut s.input.mouth[side])
    } else {
        let nozzle = add(wp, qrot(wq,OUTLET));
        let gap=mouth_world().map_or(f64::INFINITY,|mw|super::belt::dist(nozzle,mw));
        s.input.mouth[side].near(h.glass.id,side,gap,USE_NEAR,USE_NEAR+0.03);
        let near=gap<=USE_NEAR;
        inhaler_press(&mut h.ready, trig, near)
    };
    if !activate {return;}
    if s.clock - h.used < USE_GAP || s.clock < s.next_heal {
        if injector {pulse(side,0.3,40);}
        return;
    }
    if script_item("VRConHealItem",pl).is_none_or(|id| record(&id) != h.tdbid) {
        put_away(s,side,"healing item changed");
        return;
    }
    h.used = s.clock;
    let r = script_num("VRConHealUse", &[A::H(pl)]).map_or(0, |v| v as i32);
    if r == 1 {
        s.next_heal = s.clock + USE_GAP;
        if injector {
            if let Some(pin)=h.contact.pin.as_mut(){pin.dosed=true;}
            health_monitor(pl);
        }
        pulse(side, 1.0, 145);
        super::smoke::haptic(PULSE_TAKE, side);
    } else {
        pulse(side, 0.3, 40);
        super::smoke::haptic(PULSE_GO, side);
    }
    let how = if injector { "seated injector button pressed" } else { "inhaler trigger at mouthpiece (CON-19)" };
    say(s,&format!("{how}: response {r}"));
}


/// A bite or a sip: the game's side first (refused, nothing changes), then the sound, the pulse and the next stage.
fn bite(s: &mut State, pl: &Handle, side: usize) {
    bite_at(s,pl,side,None);
}
/// A portion keeps the tray's inventory token even while the tray rests on a surface.
/// The opposite hand can be empty, or it can already hold an unrelated object.
fn bite_at(s: &mut State, pl: &Handle, side: usize, resting: Option<usize>) {
    let owner = match resting {
        Some(k) => s.dropped.get_mut(k).map(|d|&mut d.held),
        None => s.held[side].as_mut(),
    };
    let Some(h) = owner else { return };
    if h.done || locked(h){return}
    // CON-18: one action for the two prototype pills or the three pills of the other types.
    let all_pills = matches!(h.tdbid, 0x193387DDF1 | 0x1E6230701A | 0x1F57999C85 | 0x12B5A9AF44);
    let single=all_pills || matches!(drug(h.model),217..=220|223..=226);
    let tray=sushi(h.model).is_some();
    let first=h.bites==0 && h.served==0;
    let served=if tray {h.served | (1u8<<h.sushi_slot)} else {0};
    if tray && served==h.served {return}
    let last=if tray {served==0x3f} else {single || h.bites+1>=con::BITES};
    if h.kind <= ALCOHOL {
        // The existing script's final-action branch performs the stock consume
        // action (including every effect and one inventory removal). Use it
        // on first contact, with no speculative effects to reconcile.
        if first {
            let result = script_num("VRConBite", &[A::H(pl),item(&h.id),A::B(true),A::N(0.0)]);
            if result != Some(0.0) {
                pulse(side, 0.25, 40);
                if resting.is_none() {put_away(s, side, "the game refused the bite");}
                return;
            }
        } else if m::<bool>(pl,"IsInCombat",&[])==Ok(true) {
            pulse(if resting.is_some(){1-side}else{side}, 0.25, 40);
            return;
        }
    }
    let previous_bites=h.bites;
    h.served=served;
    h.bites=if tray {served.count_ones() as u8 / 2} else if single {con::BITES} else { h.bites+1 };
    if all_pills {
        cvr_host::vlog!("[Consume] whole pill dose taken together (CON-18) (from Rust)\n");
    }
    // Only after the game accepts the bite. The normal cue is also the fallback if playback fails.
    if is_puff(h.model) {
        health_monitor(pl);
        inhaler_audio(pl);
    } else if !bite_clip(h.model).is_some_and(play_item_sound) {
        script("VRConSound", &[A::H(pl), A::N(if h.model.sip { 2.0 } else { 1.0 })]);
    }
    // a bite is short and hard, a sip longer and soft; the last one of either is felt twice
    let action_hand=if keg(h.model)||h.portion {1-side}else{side};
    if action_hand!=side {pulse(action_hand,0.90,88);}
    if resting.is_none() {
        if h.model.sip {pulse(side, 0.86, 160);}
        else {pulse(side, 0.92, 88);}
    }
    if last {
        super::smoke::haptic(PULSE_TAKE, if resting.is_some(){action_hand}else{side});
    }
    let (bites, keeps) = (h.bites, h.model.keeps);
    if last {
        h.done = true;
        if let Some(l) = h.liquid.take() {
            prop_drop(l);
        }
    }
    dress(h);
    if last && (h.syringe || drug(h.model)==217) {
        if h.syringe {
            syringe_grip(side,true);
            health_monitor(pl);
        } else if hand_fit(h.model,0,h.bites,side,h.opened).is_none() {if let Some(local)=h.local {set_digits(side,local,device_contacts(217,true));}}
    }
    // Re-seat a shortened bar, slice or fruit on the fitted contact patch.
    // Never rotate a fitted grip after the fingers have closed.
    let fit=hand_fit(h.model,0,h.bites,side,h.opened);
    if !h.syringe && resting.is_none() && (!last || keeps) {
        adjust_contact(h,pl,side,s.clock,previous_bites,h.opened,h.opened);
    }
    let turn = if resting.is_some() || fit.is_some() || tray || drug(h.model)!=0 || keg(h.model) {None} else {turn_to_mouth(h, pl, side)};
    say(s, &format!("{bites} of {} in the {} hand{}: a bite or a sip at the mouth (CON-02); its next stage and the liquid's level drawn (CON-03)", con::BITES, SIDE[side], if last { ", finished" } else { "" }));
    if let Some(yaw) = turn {
        say(s, &format!("what is left turned {:.0} degrees in the {} hand: its bitten side to the mouth (CON-09)", yaw.to_degrees(), SIDE[side]));
    }
    if last && !keeps {
        // food goes with its last bite
        if let Some(k)=resting {retirement(s,pl,k,false);return}
        if let Some(h) = s.held[side].take() {
            prop_drop(h.glass);
        }
        grasp_off(s, side);
    }
}
/// One frame of one hand's thing.
fn held_frame(s: &mut State, pl: &Handle, side: usize, trig: f64, release: bool, dt: f64, block: bool) {
    let clock = s.clock;
    let Some(h) = s.held[side].as_mut() else { return };
    // A neck draw owns only this squeeze. Release even if still loading,
    // tracking is unavailable, or gameplay was blocked after the draw.
    if release && h.kind == HEAL {
        if !block && h.path.is_some() && h.glass.shown {
            throw(s,pl,side);
        } else {
            put_away(s,side,"healing grip released");
        }
        pulse(side,0.90,60);
        return;
    }
    // a weapon, the cigarette or the lighter came into this hand
    if slot_busy_for(pl, side, h.kind == HEAL) {
        put_away(s, side, "something else came into that hand");
        return;
    }
    let ready = prop_frame(&mut h.glass) & h.liquid.as_mut().is_none_or(prop_frame);
    if h.local.is_none() {
        // not in the hand yet: the model loaded and the palm measured, then seated, hung on the slot and shown
        let take = if !ready {
            None
        } else if h.kind == HEAL {
            palm(side).and_then(|p| medical_grasp(&p, std::ptr::eq(h.model, &INJECTOR)))
        } else if h.syringe {
            palm(side).and_then(|p|rx_grip(&p,226))
        } else if let Some(t)=palm(side).and_then(|p|catalogue_take(h.model,&p)) {
            Some(t)
        } else if h.model.grip[0] > 0.0 {
            // CON-12: a stemmed glass is held by its stem, its bowl on top of the hand
            palm(side).and_then(|p| con::take_at(h.model.hold, v3(h.model.min), v3(h.model.max), &p, [f64::from(h.model.grip[0]), f64::from(h.model.grip[1])]))
        } else {
            palm(side).and_then(|p| con::take(h.model.hold, v3(h.model.min), v3(h.model.max), &p, false))
        };
        let device=if h.syringe {226} else if h.kind==HEAL {if std::ptr::eq(h.model,&INJECTOR){2}else{1}} else {drug(h.model)};
        let fit=if h.syringe {None} else {hand_fit(h.model,if snack_bag(h.model) && !h.extracted {2}else{0},h.bites,side,h.opened)};
        let seated = take.and_then(|mut t| {
            let at=if let Some(f)=fit {f.place(&palm(side)?,side,&mut t)}
                else if matches!(device,1|2|217|226) {Some((t.p,t.q))} else {seat(side,&t)};
            at.map(|at|(t,at))
        });
        let Some((t, (sp_, sq))) = seated else {
            if clock - h.since > LOAD_WAIT {
                cvr_host::log!("[Consume] the item could not be put in the {} hand: its model or the hand's palm was not ready in {LOAD_WAIT} s (from Rust)\n", SIDE[side]);
                put_away(s, side, "it never came into the hand");
            }
            return;
        };
        let (mut lp, mut lq) = con::origin(sp_, sq, t.centre);
        let flip = con::bar_turn(t.hold, [f64::from(h.cut[0]), f64::from(h.cut[1])], v3(h.model.min), v3(h.model.max));
        if fit.is_none() && flip != 0.0 {
            // CON-09: a bar taken again with a bite out of it: its bitten end where the mouth will be, past the thumb
            (lp, lq) = con::turned((lp, lq), t.centre, flip);
        }
        if let Some(pm) = palm(side).filter(|_| !h.syringe && h.kind != HEAL) {
            let target = slot_pose(pl, side).zip(mouth_world()).map(|((pos, rot), mouth)| {
                let rel = sub(mouth, add(pos, qrot(rot, sp_)));
                qrot([-rot[0], -rot[1], -rot[2], rot[3]], rel)
            });
            (lp, lq) = face_label(h.model, h.bites, h.extracted, t.hold, t.centre, (lp,lq), target, pm, side);
        }
        let on = prop_attach(&mut h.glass, pl, side, lp, lq) & h.liquid.as_mut().is_none_or(|l| prop_attach(l, pl, side, lp, lq));
        if !on {
            cvr_host::log!("[Consume] the item could not be hung on the {} hand's slot (from Rust)\n", SIDE[side]);
            put_away(s, side, "the attach failed");
            return;
        }
        (h.take, h.local, h.hold) = (Some(t), Some((lp, lq)), t.hold);
        let kind = h.kind;
        let spent=h.done;
        let grips_device=h.syringe || matches!(device,1|2|217);
        grasp_set(s, side, &t, sp_, sq);
        if let Some(f)=fit {if device==2 {injector_thumb(side,0.);}else{apply_fit(side,f);}}
        else if device==226 && grips_device {syringe_grip(side,spent);}
        else if grips_device {set_digits(side,(lp,lq),device_contacts(device,spent));}
        if fit.is_none() && device==226 && !grips_device {cradle_case(side);}
        if kind!=HEAL {pulse(side, 0.80, 68);}
        say(s, &format!("in the {} hand (kind {kind}, hold {}): held by the hand's grasp on its slot (CON-01)", SIDE[side], t.hold));
        return;
    }
    if ready {
        prop_show(&mut h.glass, true);
        if let Some(l) = h.liquid.as_mut() {
            prop_show(l, true);
        }
    }
    cvr_rig::vrik::hand_claim::claim(side as i32, true);
    let Some((lp, lq)) = h.local else { return };
    let Some((spos, sq)) = slot_pose(pl, side) else {
        clear_injector(h,side);
        h.ready = false;
        return;
    };
    let (wp, wq) = (add(spos, qrot(sq, lp)), qmul(sq, lq));
    level_liquid(h,wq);
    // Keep sampling through the last frame of the squeeze for a release-time toss.
    if block || !h.glass.shown {
        h.path=None;
        h.ready=false;
    } else {
        h.path.get_or_insert_with(||super::smoke_toss::Path::start(side)).sample(pl,wp,wq);
        if release {
            throw(s,pl,side);
            pulse(side,0.83,56);
            return;
        }
    }
    if h.kind == HEAL {
        heal_frame(s,pl,side,trig,wp,wq,block);
        return;
    }
    if h.syringe && !h.done {
        if block || !h.glass.shown || hand_world(side).is_none() || s.clock-h.since<0.20 {
            h.contact=Contact::default();
        } else if needle_contact(h,pl,side,wp,wq,&mut s.input.mouth[side]) {
            h.path=None;h.ready=false;
            bite(s,pl,side);
            return;
        }
    }
    // A pouch can pass close to the lips with the spout pointing away.
    // Measure the rim in world space, allowing a little tracking error at the lip.
    let outlet = match pose_number(h.model) {
        59 => Some([-0.611, 0.0, 0.792]),
        163 | 172 => Some([1.0, 0.0, 0.0]),
        _ => None,
    };
    let (near, far) = if outlet.is_some() { (0.055, 0.110) }
        else if h.hold == con::UP { NEAR_UP } else { NEAR_BOX };
    let dist = mouth_world().map(|mw| if let Some(tip)=snack_point(h.model,h.bites) {
        let rim = add(wp, qrot(wq, mul(tip, h.scale)));
        let distance = super::belt::dist(mw, rim);
        if outlet.is_some_and(|axis| sp::dot(sub(mw, rim), qrot(wq, axis)) < -0.012) {
            // Turning the pouch in place must not re-arm another sip.
            distance.max(near + 0.001)
        } else {
            distance
        }
    } else {
        con::mouth_dist_cut(h.hold, v3(h.bounds.0), v3(h.bounds.1), h.scale, v3(h.cut), (wp, wq), mw)
    });
    // A trigger can activate an item, never discard it.
    let at_mouth = !h.syringe && !keg(h.model) && dist.is_some_and(|d|d<far.max(USE_NEAR));
    if is_puff(h.model) && !h.done && !block && h.glass.shown {
        s.input.mouth[side].near(h.glass.id,side,dist.unwrap_or(f64::INFINITY),USE_NEAR,USE_NEAR+0.03);
    }
    if is_puff(h.model) && !h.done && at_mouth {
        h.path=None;
        if block || !h.glass.shown || hand_world(side).is_none(){h.ready=false;return}
        if inhaler_press(&mut h.ready,trig,dist.is_some_and(|d|d<=USE_NEAR)){bite(s,pl,side)}
        return
    }
    if is_puff(h.model) {
        h.ready = !block && trig < FREE;
        return;
    }
    // at the mouth
    if h.done || block || h.syringe || is_puff(h.model) || keg(h.model) || locked(h) || (!h.extracted && accessory(h.model).is_some_and(|a|a.kind.portion())) {
        return;
    }
    let Some(d) = dist else { return };
    s.input.mouth[side].near(h.glass.id,side,d,near,far);
    if h.mouth.step(d, dt, near, far) {
        bite(s, pl, side);
    }
}

// The exporter measures these component-local boxes and masks from RED geometry.
pub(super) fn med_id(record:u64)->u16 {
    match record {
        0x11eaa5927e | 0x119da2a2e8 => 217,
        0x26a3f3d7b5 => 218,
        0x1fa92fdca9 => 219,
        0x107f736e1b => 220,
        0x1f96260e41 => 221,
        0x201a462dc3 => 222,
        0x1a9710018f => 223,
        0x130c0c64ad => 224,
        0x14b360a9fa => 225,
        0x133305b645 => 226,
        _ => 0
    }
}
fn drug(model:&Model)->u16 {
    match model.mesh {
        r"betapatch\vr_cellar\rx_inhaler_1_royce_blacklace.mesh" => 217,
        r"betapatch\vr_cellar\rx_ol_donkey.mesh" => 218,
        r"betapatch\vr_cellar\rx_asskick.mesh" => 219,
        r"betapatch\vr_cellar\rx_oxygen_booster.mesh" => 220,
        r"betapatch\vr_cellar\rx_ram_nugs.mesh" => 221,
        r"betapatch\vr_cellar\rx_stamina_tube.mesh" => 222,
        r"betapatch\vr_cellar\rx_carry_capacity_booster.mesh" => 223,
        r"betapatch\vr_cellar\rx_memory_booster.mesh" => 224,
        r"betapatch\vr_cellar\rx_stamina_booster.mesh" => 225,
        r"betapatch\vr_cellar\rx_health_booster.mesh" => 226,
        _ => 0
    }
}
fn rx_top(model:&Model)->Option<Accessory> {
    match drug(model) {
        218 => Some(Accessory { kind:AccessKind::Strip, bits:1, min:[-0.0411738, -0.0141804, 0.1159993], max:[0.0411738, 0.0141804, 0.1295591] }),
        221 => Some(Accessory { kind:AccessKind::Strip, bits:1, min:[-0.0531740, -0.0221805, 0.1049999], max:[0.0531740, 0.0221805, 0.1185583] }),
        223 => Some(Accessory { kind:AccessKind::Strip, bits:1, min:[-0.0248102, -0.0248102, 0.0784198], max:[0.0248102, 0.0248102, 0.0904746] }),
        224 => Some(Accessory { kind:AccessKind::Strip, bits:1, min:[-0.0248102, -0.0248102, 0.0784198], max:[0.0248102, 0.0248102, 0.0904746] }),
        225 => Some(Accessory { kind:AccessKind::Strip, bits:1, min:[-0.0248102, -0.0248102, 0.0784198], max:[0.0248102, 0.0248102, 0.0904746] }),
        226 => Some(Accessory { kind:AccessKind::Strip, bits:3, min:[-0.0519996, -0.0269998, 0.0000006], max:[0.0519996, -0.0045001, 0.1519994] }),
        _ => None
    }
}
fn rx_pick(model:&Model,stage:u8)->Option<Accessory> {
    match (drug(model),stage) {
        (218,_) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[-0.0103101, -0.0054951, 0.1011353], max:[0.0103101, 0.0054951, 0.1108639] }),
        (221,0) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[-0.0183273, -0.0167220, 0.0442994], max:[0.0185599, 0.0147797, 0.0795763] }),
        (221,1) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[-0.0345784, -0.0191279, 0.0122985], max:[-0.0030746, 0.0177590, 0.0475754] }),
        (221,2) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[0.0004422, -0.0163763, 0.0122985], max:[0.0373295, 0.0151274, 0.0475754] }),
        (222,_) => Some(Accessory { kind:AccessKind::Top, bits:1, min:[-0.0131198, -0.0131200, 0.0010006], max:[0.0131198, 0.0131200, 0.0200002] }),
        (223,_) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[-0.0233735, -0.0185698, 0.0053541], max:[0.0167031, 0.0167220, 0.0316459] }),
        (224,_) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[-0.0233735, -0.0185698, 0.0053541], max:[0.0167031, 0.0167220, 0.0316459] }),
        (225,_) => Some(Accessory { kind:AccessKind::Dose, bits:2, min:[-0.0122986, -0.0120039, 0.0663705], max:[0.0134783, 0.0125275, 0.0866300] }),
        (226,_) => Some(Accessory { kind:AccessKind::Dose, bits:28, min:[-0.0190006, -0.0210003, 0.0100003], max:[0.0190006, 0.0010002, 0.1385009] }),
        _ => None
    }
}
const KEG_SPOUT:u64=96;
const KEG_COIL:u64=8;
const KEG_LINK:u64=16;
pub(super) fn wheel_kind(record:u64,kind:i32)->i32 {
    if kind>0 && med_id(record)!=0 {7}else{kind}
}
fn is_puff(model:&Model)->bool {matches!(drug(model),217|219|220)}
fn held_side(h:&Held)->Option<usize>{if h.syringe || h.extracted {Some(1)}else{fixed_side(h.model)}}
fn wanted_side(s:&State,m:&Model,id:u64)->Option<usize>{
    if drug(m)==226 {
        if let Some(d)=s.dropped.iter().find(|d|d.held.tdbid==id && stocked(&d.held)){return held_side(&d.held)}
        if s.opened.get(&id)==Some(&true){return Some(1)}
    }
    fixed_side(m)
}
fn rx_grip(p:&con::Palm,id:u16)->Option<con::Take>{
    if id==110 {return con::take(con::BAR,[-0.043,-0.010,0.184],[0.043,0.010,0.204],p,false)}
    let (c,half)=match id {
        217=>([0.,0.,0.078],[0.024,0.022,0.033]),
        219|220=>([0.,0.,0.054],[0.016,0.016,0.045]),
        226=>{
            // This grasp is calibrated against the skinned hand. The origin
            // is the flange centre, 104 mm along the model's barrel.
            let hand=|v:V3|add(add(mul(p.n,v[0]),mul(p.d,v[1])),mul(p.t,v[2]));
            let axis=hand([0.032842090, -0.660254791, 0.750323346]);
            let q=con::turn(2,axis,0,hand([-0.146324110, 0.739462886, 0.657102709]))?;
            let wings=add(p.skin,hand([0.059066269, 0.054282608, 0.025511063]));
            // Keep the collision proxy on the barrel, below the sliding piston.
            return Some(con::Take{hold:con::UP,shape:con::CYLINDER,half:[0.009,0.009,0.022],
                p:sub(wings,mul(axis,0.024)),q,centre:[0.,-0.010,0.080]})
        },
        _=>return None
    };
    let mut t=con::take(con::UP,sub(c,half),add(c,half),p,true)?;
    // Turn the side-mounted mouthpiece (-X) to the wrist (+Y).
    if id == 217 {
        let half = core::f64::consts::FRAC_1_SQRT_2;
        t.q = qmul(t.q, [0., 0., -half, half]);
    }
    Some(t)
}
fn needle_contact(h:&mut Held,pl:&Handle,side:usize,wp:V3,wq:Q,cue:&mut Cue)->bool{
    let tip=add(wp,qrot(wq,[0.,-0.010,0.010]));
    let sample=skin(pl,side,tip,qrot(wq,[0.,0.,-1.]));
    cue.skin(h.glass.id,side,sample);
    h.contact.step(sample)
}

// The keg owns inventory. Only the nozzle reads the right trigger.
// A separate mask includes the resting hose and valve when the keg is set down.
fn keg(m:&Model)->bool {m.mesh.ends_with("pic_alcohol_trailerbrew.mesh")}
const SECTIONS:usize=14;
struct KegTap{
    hand:usize, owner:u64, valve:Prop, spans:Vec<Prop>, local:Option<(V3,Q)>, armed:bool
}
fn park(s:&mut State){
    if let Some(t)=s.tap.take(){
        prop_drop(t.valve);
        for p in t.spans{prop_drop(p)}
        if t.local.is_some(){grasp_off(s,t.hand)}
        if let Some(h)=s.held[1-t.hand].as_mut().filter(|h|h.glass.id==t.owner){
            h.portion=false;dress(h);
        }
    }
}
fn hose_len(x:V3)->f64{sp::dot(x,x).sqrt()}
// Equal arc length samples along a hanging curve. The lateral bow keeps
// the bend out of the barrel when the hands are directly over one another.
fn hose_curve(a:V3,b:V3,out:V3)->[V3;SECTIONS+1]{
    let chord=sub(b,a);
    let d=hose_len(chord);
    let slack=(0.72*0.72-d*d).max(0.0_f64).sqrt();
    let bow=add(mul(out,0.095+0.13*slack),[0.,0.,-0.39*slack]);
    let point=|t:f64|add(add(a,mul(chord,t)),mul(bow,4.*t*(1.-t)));
    let mut arc=[0.0;65];
    let mut prev=a;
    for i in 1..=64{let q=point(i as f64/64.);arc[i]=arc[i-1]+hose_len(sub(q,prev));prev=q}
    let mut line=[a;SECTIONS+1];line[SECTIONS]=b;
    let mut j=1;
    for i in 1..SECTIONS{
        let wanted=arc[64]*i as f64/SECTIONS as f64;
        while j<64 && arc[j]<wanted {j+=1}
        let u=(wanted-arc[j-1])/(arc[j]-arc[j-1]).max(1e-9);
        line[i]=point((j as f64-1.+u)/64.);
    }
    line
}
fn hose_orientation(d:V3)->Q{
    let r=hose_len(d);
    if r+d[2]<1e-11 {return [1.,0.,0.,0.]}
    let w=(2.*r*(r+d[2])).sqrt();
    [-d[1]/w,d[0]/w,0.,(r+d[2])/w]
}
fn keg_hand(s:&State)->Option<usize>{
    s.held.iter().position(|slot|slot.as_ref().is_some_and(|h|keg(h.model)))
}
fn tap_frame(s:&mut State,pl:&Handle,trig:f64,block:bool)->bool{
    let Some(parent)=keg_hand(s) else{park(s);return false};
    let side=1-parent;
    let h=s.held[parent].as_ref().unwrap();
    if s.tap.as_ref().is_some_and(|tap|tap.owner!=h.glass.id) || slot_busy(pl,side) || s.held[side].is_some(){
        park(s);return false
    }
    let (Some((lp,lq)),Some((p0,q0)),Some((p1,q1)))=(h.local,slot_pose(pl,parent),slot_pose(pl,side)) else{
        if let Some(tap)=&mut s.tap{tap.armed=false;}
        return s.tap.is_some()
    };
    let base=add(p0,qrot(q0,lp));let bq=qmul(q0,lq);
    if s.tap.is_none(){
        if block || !hand_free(s,pl,side) || !h.glass.shown{return false}
        let Some(mut valve)=prop_spawn(pl,h.glass.mesh,"default") else{return false};
        valve.mask=KEG_SPOUT;valve.dirty=true;
        s.tap=Some(KegTap{hand:side,owner:h.glass.id,valve,spans:Vec::new(),local:None,armed:false});
    }
    let mut tap=s.tap.take().unwrap();
    cvr_rig::vrik::hand_claim::claim(side as i32,true);
    prop_model(&mut tap.valve,h.glass.mesh,"default");
    let mut ready=prop_frame(&mut tap.valve);
    while tap.spans.len()<SECTIONS{
        let Some(mut link)=prop_spawn(pl,h.model.mesh,"default")else{break};
        link.mask=KEG_LINK;link.dirty=true;tap.spans.push(link);
    }
    ready&=tap.spans.len()==SECTIONS;
    for link in &mut tap.spans{ready &=prop_frame(link)}
    if !ready || block || hand_world(side).is_none() {
        tap.armed=false;s.tap=Some(tap);return true
    }
    if tap.local.is_none(){
        let t=palm(side).and_then(|p|con::take(con::UP,[0.097,-0.059,0.066],[0.117,-0.039,0.120],&p,true));
        let fit=hand_fit(h.model,KEG_SPOUT,0,side,true);
        let Some((t,(p,q)))=t.and_then(|mut t|{
            let at=if let Some(f)=fit {f.place(&palm(side)?,side,&mut t)}else{seat(side,&t)};
            at.map(|pose|(t,pose))
        }) else{s.tap=Some(tap);return true};
        let local=con::origin(p,q,t.centre);
        if !prop_attach(&mut tap.valve,pl,side,local.0,local.1){s.tap=Some(tap);park(s);return false}
        tap.local=Some(local);
        pulse(side,0.80,68);
        grasp_set(s,side,&t,p,q);
        if let Some(f)=fit {apply_fit(side,f);}
        let parent=s.held[parent].as_mut().unwrap();
        parent.portion=true;dress(parent);
        if prop_frame(&mut parent.glass){prop_show(&mut parent.glass,true)}
    }
    prop_show(&mut tap.valve,true);
    let (vp,vq)=tap.local.unwrap();
    let valve=add(p1,qrot(q1,vp));let rotation=qmul(q1,vq);
    let a=add(base,qrot(bq,[0.042,-0.032,0.164]));
    let b=add(valve,qrot(rotation,[0.107,-0.049,0.053]));
    let line=hose_curve(a,b,qrot(bq,[0.80,-0.60,0.]));
    for (n,p) in tap.spans.iter_mut().enumerate(){
        let d=sub(line[n+1],line[n]);
        let z=(hose_len(d)*20.).max(0.025) as f32;
        // Overlap the rounded ends. Avoid reloading the component for submillimetre jitter.
        if (p.scale[2]-z).abs()>0.038*z {p.scale=[1.,1.,z];p.dirty=true;}
        if prop_frame(p){
            super::reload_core::place_ent(&p.entity,line[n],hose_orientation(d));
            prop_show(p,true);
        }
    }
    let tip=add(valve,qrot(rotation,[0.107,-0.049,0.159]));
    let gap=mouth_world().map_or(f64::INFINITY,|v|super::belt::dist(v,tip));
    if !s.held[parent].as_ref().unwrap().done {s.input.mouth[side].near(tap.owner,side,gap,USE_NEAR,USE_NEAR+0.03);}
    let near=gap<=USE_NEAR;
    let sip=inhaler_press(&mut tap.armed,trig,near);
    s.tap=Some(tap);
    if sip && s.held[parent].as_ref().is_some_and(|h|!h.done){bite(s,pl,parent)}
    true
}

// A cap and a handful never count as a second inventory item.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AccessKind { Tab, Top, Beans, Fish, Dose, Strip, Sushi(u8) }
impl AccessKind {
    fn portion(self)->bool { matches!(self,Self::Dose|Self::Beans|Self::Fish|Self::Sushi(_)) }
    fn right(self)->bool { self.portion() || self==Self::Strip }
}
fn wrapped_bar(model:&Model)->bool {
    matches!(pose_number(model),61|86|87|140..=144|147|150|174|177|178|190)
}
fn burrito(model:&Model)->bool {matches!(pose_number(model),175|176|186)}
fn snack_bag(model:&Model)->bool {matches!(pose_number(model),135|146) || burrito(model)}
fn snack_bits(model:&Model)->u64 {if burrito(model) {28} else {4}}
fn strip(model:&Model)->Option<Accessory>{
    if burrito(model) {
        return Some(Accessory{kind:AccessKind::Strip,bits:1,min:[0.010,-0.033,-0.006],max:[0.088,0.033,0.042]})
    }
    if snack_bag(model) {
        return Some(Accessory{kind:AccessKind::Strip,bits:1,min:[0.003,-0.050,0.0],max:[0.078,0.050,0.038]})
    }
    if let Some(top)=rx_top(model){return Some(top)}
    let x=if model.mesh.ends_with("pic_sardines.mesh"){0.055}
        else if model.mesh.ends_with("pic_pepper_chips.mesh"){0.053}
        else if model.mesh.ends_with("pic_dolphin_jerky.mesh"){0.074}
        else if matches!(pose_number(model),180..=182){0.066}
        else if model.mesh.ends_with("pic_popturd.mesh"){0.063}
        else{return None};
    Some(Accessory{kind:AccessKind::Strip,bits:1,min:[-x,-0.017,-0.002],max:[x,0.017,0.014]})
}
#[derive(Clone, Copy)]
struct Accessory { kind: AccessKind, bits: u64, min: V3, max: V3 }
fn sushi(model:&Model) -> Option<[Accessory;6]> {
    Some(match model.mesh {
        r"betapatch\vr_cellar\pic_norimaki.mesh" => [
            Accessory { kind: AccessKind::Sushi(0), bits: 6, min: [-0.0641011, -0.0415996, 0.0039998], max: [-0.0258997, -0.0034006, 0.0358799] },
            Accessory { kind: AccessKind::Sushi(1), bits: 24, min: [-0.0641011, 0.0034006, 0.0039998], max: [-0.0258997, 0.0415996, 0.0358799] },
            Accessory { kind: AccessKind::Sushi(2), bits: 96, min: [-0.0244489, -0.0415996, 0.0039998], max: [0.0137502, -0.0034006, 0.0358799] },
            Accessory { kind: AccessKind::Sushi(3), bits: 384, min: [-0.0244489, 0.0034006, 0.0039998], max: [0.0137502, 0.0415996, 0.0358799] },
            Accessory { kind: AccessKind::Sushi(4), bits: 1536, min: [0.0152010, -0.0415996, 0.0039998], max: [0.0534001, -0.0034006, 0.0358799] },
            Accessory { kind: AccessKind::Sushi(5), bits: 6144, min: [0.0152010, 0.0034006, 0.0039998], max: [0.0534001, 0.0415996, 0.0358799] },
        ],
        r"betapatch\vr_cellar\pic_nigiri.mesh" => [
            Accessory { kind: AccessKind::Sushi(0), bits: 14, min: [-0.0634459, -0.0466923, 0.0035759], max: [-0.0306266, -0.0008190, 0.0325989] },
            Accessory { kind: AccessKind::Sushi(1), bits: 112, min: [-0.0633757, 0.0008141, 0.0035759], max: [-0.0307834, 0.0466677, 0.0325999] },
            Accessory { kind: AccessKind::Sushi(2), bits: 896, min: [-0.0270651, -0.0466874, 0.0035759], max: [0.0056419, -0.0008256, 0.0325894] },
            Accessory { kind: AccessKind::Sushi(3), bits: 7168, min: [-0.0273880, 0.0008305, 0.0035759], max: [0.0056910, 0.0467038, 0.0325232] },
            Accessory { kind: AccessKind::Sushi(4), bits: 57344, min: [0.0089531, -0.0466923, 0.0035759], max: [0.0422240, -0.0008157, 0.0325207] },
            Accessory { kind: AccessKind::Sushi(5), bits: 458752, min: [0.0093836, 0.0008108, 0.0035759], max: [0.0418589, 0.0466710, 0.0325889] },
        ],
        _=>return None
    })
}
fn accessory(model:&Model) -> Option<Accessory> {
    // The closure is the first one or two chunks. The neck stays on the pouch.
    match pose_number(model) {
        59 => return Some(Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0476000, -0.0089000, -0.0141000], max: [-0.0201000, 0.0110000, 0.0135000] }),
        163 => return Some(Accessory { kind: AccessKind::Top, bits: 3, min: [0.0480000, -0.0104000, -0.1446000], max: [0.0680000, 0.0104000, -0.1106000] }),
        172 => return Some(Accessory { kind: AccessKind::Top, bits: 3, min: [0.0624000, -0.0114000, -0.1679000], max: [0.0758000, 0.0114000, -0.1349000] }),
        _ => {}
    }
    // Like the jerky, only the top piece is selectable. Each stage promotes one more gummy.
    if matches!(pose_number(model),180..=182) {
        return Some(Accessory {kind: AccessKind::Fish, bits: 2,
            min: [-0.025,-0.014,-0.016], max: [0.024,0.014,-0.004]})
    }
    if wrapped_bar(model) {
        return Some(Accessory{kind:AccessKind::Top,bits:3,min:[0.018,-0.025,-0.002],max:[0.095,0.025,0.034]})
    }
    if burrito(model) {
        return Some(Accessory{kind:AccessKind::Fish,bits:snack_bits(model),min:[0.003,-0.021,-0.002],max:[0.060,0.021,0.038]})
    }
    if snack_bag(model) {
        return Some(Accessory{kind:AccessKind::Fish,bits:4,min:[0.006,-0.024,-0.002],max:[0.056,0.024,0.044]})
    }
    if let Some(a)=rx_pick(model,0){return Some(a)}
    if let Some(pieces)=sushi(model){return Some(pieces[0])}
    Some(match model.mesh {
        r"betapatch\vr_cellar\pic_pepper_chips.mesh" => Accessory { kind: AccessKind::Beans, bits: 6, min: [-0.0249630, -0.0180629, -0.0011293], max: [0.0261459, 0.0193947, 0.0117722] },
        r"betapatch\vr_cellar\pic_dolphin_jerky.mesh" => Accessory { kind: AccessKind::Fish, bits: 6, min: [-0.0194255, -0.0061203, -0.1194428], max: [0.0197068, 0.0060152, -0.0130156] },
        r"betapatch\vr_cellar\pic_donaghys.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0121356, -0.0111408, 0.2852763], max: [0.0101705, 0.0111655, 0.3106269] },
        r"betapatch\vr_cellar\pic_alcohol_centzon_totochtin.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [-0.0153846, -0.0139816, 0.2744334], max: [0.0154312, 0.0149518, 0.3030189] },
        r"betapatch\vr_cellar\pic_alcohol_randver.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0117601, -0.0117601, 0.2374985], max: [0.0117601, 0.0117601, 0.2610262] },
        r"betapatch\vr_cellar\pic_alcohol_absynth.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0121154, -0.0127058, 0.2578241], max: [0.0130143, 0.0127058, 0.2810861] },
        r"betapatch\vr_cellar\pic_champaradise.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0092602, -0.0092602, 0.2903585], max: [0.0092602, 0.0092602, 0.3151587] },
        r"betapatch\vr_cellar\pic_chateu_piquette.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0108497, -0.0100613, 0.2859407], max: [0.0088095, 0.0100613, 0.3110467] },
        r"betapatch\vr_cellar\pic_beverage_water.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0312487, -0.0312487, 0.1990014], max: [0.0312487, 0.0312487, 0.2206864] },
        r"betapatch\vr_cellar\pic_beverage_tomato_juice.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0104705, -0.0104934, 0.0135334], max: [0.0104705, 0.0104718, 0.0249994] },
        r"betapatch\vr_cellar\pic_beverage_chromanticore_lime.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1876497], max: [0.0140000, 0.0140000, 0.1956497] },
        r"betapatch\vr_cellar\pic_beverages_vitamine.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1621656], max: [0.0140000, 0.0140000, 0.1701656] },
        r"betapatch\vr_cellar\pic_beverage_chromanticore_fizz.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1876497], max: [0.0140000, 0.0140000, 0.1956497] },
        r"betapatch\vr_cellar\pic_vatnajokull_still.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0189926, -0.0191325, 0.1909983], max: [0.0189926, 0.0188507, 0.2189311] },
        r"betapatch\vr_cellar\pic_vatnajokull_sparkling.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0189926, -0.0191325, 0.1909983], max: [0.0189926, 0.0188507, 0.2189311] },
        r"betapatch\vr_cellar\pic_comrade_kolyas_premium_black_caviar.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0392580, -0.0392320, 0.0629996], max: [0.0392209, 0.0391950, 0.0752297] },
        r"betapatch\vr_cellar\pic_mq_055_chromanticore_special.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1887509], max: [0.0140000, 0.0140000, 0.1967509] },
        r"betapatch\vr_cellar\pic_mq_055_centzon_tequila.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0148320, -0.0167609, 0.2629983], max: [0.0148322, 0.0167609, 0.2811189] },
        r"betapatch\vr_cellar\pic_alcohol_abydos_classic.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0159822, -0.0159381, 0.2416954], max: [0.0158045, 0.0159381, 0.2494177] },
        r"betapatch\vr_cellar\pic_alcohol_abydos_kingsize.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0168722, -0.0168255, 0.3020943], max: [0.0166840, 0.0168255, 0.3098175] },
        r"betapatch\vr_cellar\pic_alcohol_broseph_ale.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0169720, -0.0169255, 0.3035755], max: [0.0167832, 0.0169255, 0.3112975] },
        r"betapatch\vr_cellar\pic_alcohol_broseph_lager.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0169720, -0.0169255, 0.3035755], max: [0.0167832, 0.0169255, 0.3112975] },
        r"betapatch\vr_cellar\pic_alcohol_21st_stout.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0151826, -0.0151398, 0.2415268], max: [0.0150126, 0.0151398, 0.2492477] },
        r"betapatch\vr_cellar\pic_bumelant.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0151897, -0.0151893, 0.2839996], max: [0.0151902, 0.0151903, 0.2926524] },
        r"betapatch\vr_cellar\pic_alcohol_moonshine.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0118504, -0.0118500, 0.2049994], max: [0.0118493, 0.0118500, 0.2213464] },
        r"betapatch\vr_cellar\drink_bottle_p_especial.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0218203, 0.0421800, 0.2399979], max: [0.0218203, 0.0858190, 0.2600011] },
        r"betapatch\vr_cellar\pic_nicola.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_beverage_coffee_milk.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0151382, -0.0151386, 0.1450000], max: [0.0151382, 0.0151386, 0.1605666] },
        r"betapatch\vr_cellar\pic_beverage_coffee_milk_sugar.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0151382, -0.0151386, 0.1450000], max: [0.0151382, 0.0151386, 0.1605666] },
        r"betapatch\vr_cellar\pic_dairing_dairy.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0121892, -0.0121895, 0.0052004], max: [0.0121892, 0.0121894, 0.0200994] },
        r"betapatch\vr_cellar\pic_spunky_monkey.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1789015], max: [0.0140000, 0.0140000, 0.1869015] },
        r"betapatch\vr_cellar\pic_spunky_monkey_mint.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1789015], max: [0.0140000, 0.0140000, 0.1869015] },
        r"betapatch\vr_cellar\pic_cirrus_classic.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316860], max: [0.0140000, 0.0140000, 0.1396860] },
        r"betapatch\vr_cellar\pic_cirrus_lime.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316860], max: [0.0140000, 0.0140000, 0.1396860] },
        r"betapatch\vr_cellar\pic_cirrus_light.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316860], max: [0.0140000, 0.0140000, 0.1396860] },
        r"betapatch\vr_cellar\pic_nicola_blue.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_holobites_grape_pie.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0753994, -0.0087800, -0.1587792], max: [-0.0530004, 0.0087800, -0.1280010] },
        r"betapatch\vr_cellar\pic_holobites_mint_pie.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0753994, -0.0087800, -0.1587792], max: [-0.0530004, 0.0087800, -0.1280010] },
        r"betapatch\vr_cellar\pic_holobites_peach_pie.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0753994, -0.0087800, -0.1587792], max: [-0.0530004, 0.0087800, -0.1280010] },
        r"betapatch\vr_cellar\pic_orgiatic_salsa_agave.mesh" | r"betapatch\vr_cellar\pic_orgiatic.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [0.0710010, -0.0256646, 0.0041601], max: [0.0902093, -0.0063351, 0.0198402] },
        r"betapatch\vr_cellar\pic_orgiatic_vinegar_chilli.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [0.0710010, -0.0256646, 0.0041601], max: [0.0902093, -0.0063351, 0.0198402] },
        r"betapatch\vr_cellar\pic_moonchies_andromeda.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [-0.0070678, -0.0167330, -0.0923369], max: [0.0817892, 0.0159992, 0.0003486] },
        r"betapatch\vr_cellar\pic_moonchies_pulsar.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [-0.0070678, -0.0167330, -0.0923369], max: [0.0817892, 0.0159992, 0.0003492] },
        r"betapatch\vr_cellar\pic_leelou_beans_lagoon.mesh" => Accessory { kind: AccessKind::Beans, bits: 1, min: [-0.0360000, -0.0180000, 0.0000000], max: [0.0360000, 0.0180000, 0.0110000] },
        r"betapatch\vr_cellar\pic_leelou_beans_meyer_lemon.mesh" => Accessory { kind: AccessKind::Beans, bits: 1, min: [-0.0360000, -0.0180000, 0.0000000], max: [0.0360000, 0.0180000, 0.0110000] },
        r"betapatch\vr_cellar\pic_leelou_beans_platain.mesh" => Accessory { kind: AccessKind::Beans, bits: 1, min: [-0.0360000, -0.0180000, 0.0000000], max: [0.0360000, 0.0180000, 0.0110000] },
        r"betapatch\vr_cellar\pic_leelou_beans_tropical.mesh" => Accessory { kind: AccessKind::Beans, bits: 1, min: [-0.0360000, -0.0180000, 0.0000000], max: [0.0360000, 0.0180000, 0.0110000] },
        r"betapatch\vr_cellar\pic_popturd.mesh" => Accessory { kind: AccessKind::Beans, bits: 2, min: [-0.0360000, -0.0180000, 0.0000000], max: [0.0360000, 0.0180000, 0.0110000] },
        r"betapatch\vr_cellar\pic_alcohol_ze_teixeira.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0183901, -0.0183901, 0.2250013], max: [0.0183901, 0.0183901, 0.2509990] },
        r"betapatch\vr_cellar\pic_odickin.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [-0.0146818, -0.0264901, 0.2079996], max: [0.0143263, 0.0264901, 0.2280837] },
        r"betapatch\vr_cellar\pic_bolshevik.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0221908, -0.0214637, 0.2869996], max: [0.0208207, 0.0215913, 0.3062987] },
        r"betapatch\vr_cellar\pic_alcohol_conine.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0138665, -0.0140159, 0.2454238], max: [0.0140932, 0.0140159, 0.2710562] },
        r"betapatch\vr_cellar\pic_joe_tiels.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0336672, -0.0199060, 0.2425366], max: [0.0123802, 0.0214334, 0.2637409] },
        r"betapatch\vr_cellar\pic_alcohol_papa_garcin.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0139910, -0.0145514, 0.2559615], max: [0.0139912, 0.0145514, 0.2710789] },
        r"betapatch\vr_cellar\pic_alcohol_blue_grass.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [-0.0202510, -0.0205356, 0.2650021], max: [0.0202706, 0.0205356, 0.2809489] },
        r"betapatch\vr_cellar\pic_nicola_fire.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_beverage_soulhiker.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1886220], max: [0.0140000, 0.0140000, 0.1966220] },
        r"betapatch\vr_cellar\pic_tiancha_pomegranate.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_tiancha_berry.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_nicola_red.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_beverage_realwater_still.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_beverage_realwater_sparkling.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_beverages_naranjita_classic.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1876508], max: [0.0140000, 0.0140000, 0.1956508] },
        r"betapatch\vr_cellar\pic_beverages_naranjita_zero.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1876508], max: [0.0140000, 0.0140000, 0.1956508] },
        r"betapatch\vr_cellar\pic_chromanticore.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1876497], max: [0.0140000, 0.0140000, 0.1956497] },
        r"betapatch\vr_cellar\pic_tiancha_kumquat.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_tiancha_mango.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1316034], max: [0.0140000, 0.0140000, 0.1396034] },
        r"betapatch\vr_cellar\pic_slaughterhouse_vegetarian.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0770934, -0.0132012, -0.0719661], max: [-0.0494898, 0.0132012, -0.0371708] },
        r"betapatch\vr_cellar\pic_slaughterhouse.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0770934, -0.0132012, -0.0719661], max: [-0.0494898, 0.0132012, -0.0371708] },
        r"betapatch\vr_cellar\pic_food_meat_delight.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0226018, -0.0186081, 0.1382099], max: [0.0179001, 0.0186081, 0.1749749] },
        r"betapatch\vr_cellar\pic_food_veggie_delight.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0189585, -0.0189179, 0.1382104], max: [0.0192671, 0.0192895, 0.1763955] },
        r"betapatch\vr_cellar\pic_food_slaughterhouse_prime.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0770934, -0.0132012, -0.0719661], max: [-0.0494898, 0.0132012, -0.0371708] },
        r"betapatch\vr_cellar\pic_bzzzzzt.mesh" => Accessory { kind: AccessKind::Tab, bits: 0, min: [-0.0140000, -0.0140000, 0.1874220], max: [0.0140000, 0.0140000, 0.1954220] },
        r"betapatch\vr_cellar\pic_sardines.mesh" => Accessory { kind: AccessKind::Fish, bits: 6, min: [-0.0164455, -0.0067031, -0.1383792], max: [0.0164455, 0.0067188, -0.0270004] },
        r"betapatch\vr_cellar\pic_alcohol_chirrisco.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0493972, -0.0493972, 0.1260003], max: [0.0493972, 0.0493972, 0.1407244] },
        r"betapatch\vr_cellar\pic_alcohol_pitorro.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0079061, -0.0079061, 0.1957003], max: [0.0079061, 0.0079061, 0.2218891] },
        r"betapatch\vr_cellar\pic_cactus_juice.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0123948, -0.0123956, 0.0040011], max: [0.0124489, 0.0124498, 0.0209994] },
        r"betapatch\vr_cellar\pic_food_soy_paste.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [0.0528505, -0.0085501, -0.1585502], max: [0.0763994, 0.0085501, -0.1259992] },
        r"betapatch\vr_cellar\pic_calavera_feliz.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0151902, -0.0151902, 0.3020072], max: [0.0151902, 0.0151902, 0.3110192] },
        r"betapatch\vr_cellar\pic_alcohol_massy_armagnac.mesh" => Accessory { kind: AccessKind::Top, bits: 3, min: [-0.0143998, -0.0143993, 0.1690004], max: [0.0144003, 0.0143993, 0.1889492] },
        r"betapatch\vr_cellar\pic_alcohol_sake_utagawa.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0177397, -0.0172198, 0.2519985], max: [0.0169997, 0.0172198, 0.2710562] },
        r"betapatch\vr_cellar\pic_alcohol_baalbek_arak.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0209073, -0.0209078, 0.1979986], max: [0.0209074, 0.0209078, 0.2209064] },
        r"betapatch\vr_cellar\pic_alcohol_romvlvs_gin.mesh" => Accessory { kind: AccessKind::Top, bits: 7, min: [-0.0149671, -0.0157902, 0.2550020], max: [0.0142345, 0.0157902, 0.2713489] },
        r"betapatch\vr_cellar\pic_alcohol_paul_night.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0210833, -0.0146546, 0.1817893], max: [0.0149001, 0.0146546, 0.2232191] },
        r"betapatch\vr_cellar\pic_alcohol_chateu_delen.mesh" => Accessory { kind: AccessKind::Top, bits: 1, min: [-0.0151897, -0.0151898, 0.3020341], max: [0.0151901, 0.0151898, 0.3110467] },
        _=>return None
    })
}
fn fixed_side(model:&Model)->Option<usize> {
    if keg(model){return Some(0)}
    if is_puff(model){return Some(1)}
    accessory(model).map(|a| if a.kind.right() {0} else {1})
}
fn touch_point(a:Accessory)->V3 {
    if matches!(a.kind, AccessKind::Fish|AccessKind::Beans) && !(a.bits==28 && a.min[0]>0.0) { [0.0,0.0,-0.005] } else { mul(add(a.min,a.max),0.5) }
}
// The fitted fingers own the centre and the long axis. Rotate only about
// that axis. Project the mouth vector onto the cross-section in model space.
// When the hand is almost directly below the mouth, use the wrist direction.
fn drink_facing(model: &Model, spout: f64, q: Q, target: Option<V3>, palm: Option<con::Palm>) -> Option<f64> {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let angle = target.and_then(|delta| {
        let v = qrot([-q[0], -q[1], -q[2], q[3]], delta);
        let radial = v[0].hypot(v[1]);
        if !radial.is_finite() || radial < 0.08 || radial < 0.35 * v[2].abs() {
            return None;
        }
        Some((v[1].atan2(v[0]) - spout + PI).rem_euclid(TAU) - PI)
    }).or_else(|| con::spout_turn(con::UP, spout, q, &palm?))?;
    // Keep flats seated on fingers. Circular sleeves can turn freely.
    let step = match pose_number(model) {
        64 | 66 | 78 | 79 | 115 | 116 | 151 | 156 => FRAC_PI_2,
        102 | 152 | 155 | 209 | 212 | 213 => PI,
        _ => return Some(angle),
    };
    Some((angle / step).round() * step)
}

// A single presentation choice when the item enters a hand. Use the player's
// actual viewing direction when available. Keep the resulting transform through
// every frame of the grip, including the cap, later stages and the liquid.
// Fit in the palm frame first. The envelope of a soft packet, a handle or
// a flared vessel changes if the item is turned under already-curled fingers.
// On round items pick the nearest tested yaw to the requested label/spout
// direction. No scene queries, allocations or per-frame changes to the grip.
fn face_label(
    model: &Model, bites: u8, extracted: bool, hold: u8, centre: V3,
    local: (V3, Q), delta: Option<V3>, palm: con::Palm, side: usize,
) -> (V3, Q) {
    use std::f64::consts::TAU;
    let id = pose_number(model);
    if extracted || (wrapped_bar(model) && bites != 0) {
        return local;
    }
    let flat = wrapped_bar(model) || snack_bag(model) || matches!(id,131|132|148|226);
    let (normal, distal, thumb) = if flat { (0.37,-0.12,0.13) } else { (0.22,-0.29,0.19) };
    let ray = add(mul(palm.n,normal),add(mul(palm.d,distal),mul(palm.t,thumb)));
    let seated = if id >= 400 {local} else {
        presentation(model,hold,centre,local,Some(ray),palm)
    };
    let allowed = allowed_turns(id,side);
    if allowed == 1 { return seated; }
    let desired = presentation(model,hold,centre,local,delta,palm);
    let q = seated.1;
    let diff = con::qmul([-q[0],-q[1],-q[2],q[3]],desired.1);
    let turns = 2.*diff[2].atan2(diff[3]) / TAU;
    let step = nearest_turn(allowed,turns*60.);
    if step == 0 {seated} else {con::turned(seated,centre,step as f64*(TAU/60.))}
}
fn nearest_turn(mask: u64, steps: f64) -> u32 {
    let preferred=(steps.round() as i32).rem_euclid(60);
    let sign=if steps < steps.round() {-1} else {1};
    for distance in 0..=30 {
        for candidate in [preferred+distance*sign,preferred-distance*sign] {
            let bit=candidate.rem_euclid(60) as u32;
            if mask & (1u64 << bit) != 0 {return bit;}
        }
    }
    0
}

fn presentation(
    model: &Model, hold: u8, centre: V3,
    local: (V3, Q), delta: Option<V3>, palm: con::Palm,
) -> (V3, Q) {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let id = pose_number(model);
    if let Some(a) = model.spout.filter(|_| hold == con::UP) {
        if let Some(yaw) = drink_facing(model, f64::from(a), local.1, delta, Some(palm)) {
            cvr_host::vlog!("[Consume] the drinking hole turned {:.0} degrees toward the player in the fitted hand (CON-11) (from Rust)\n", yaw.to_degrees());
            return con::turned(local, centre, yaw);
        }
        return local;
    }
    // The contact patch and the label are different on a packet, a medicine
    // bottle and a flat bar. Work in model coordinates even on the left hand.
    let q = local.1;
    let rest = add(mul(palm.n, 0.23), add(mul(palm.d, -0.30), mul(palm.t, 0.20)));
    let target = delta.filter(|v| sp::dot(*v,*v) > 0.0064 && v.iter().all(|x| x.is_finite()))
        .unwrap_or(rest);
    let inv = [-q[0], -q[1], -q[2], q[3]];
    let eye = qrot(inv, target);
    let natural = qrot(inv, rest);
    let around = |axis: usize, front: f64| {
        let (u,v) = ((axis+1)%3, (axis+2)%3);
        let ray = if eye[u].hypot(eye[v]) < 0.05 { natural } else { eye };
        let (x,y) = (ray[u],ray[v]);
        if x.hypot(y) < 0.02 { 0.0 } else { (y.atan2(x) - front + PI).rem_euclid(TAU) - PI }
    };
    let limited = |a:f64, max:f64| a.clamp(-max, max);
    let tilt = |axis:usize, angle:f64| {
        let (s,c) = (angle*0.5).sin_cos();
        let mut r = [0.,0.,0.,c];
        r[axis] = s;
        con::origin(add(local.0, qrot(q, centre)), con::qmul(q,r), centre)
    };
    match id {
        // Round jars, tubes and medicine containers.
        97 | 219 | 220 | 223..=225 => con::turned(local, centre, around(2, -FRAC_PI_2)),
        187 | 188 | 205 => con::turned(local, centre, around(2, PI)),
        // Keep the bent inhaler outlet closer to the lips than the print.
        217 => con::turned(local, centre, around(2, -PI + 0.54)),
        // Bags standing upright. For a reverse grip, choose the seat on the
        // other edge of the body instead of swinging the whole bag through
        // the wrist. The offset nozzles are outside these body widths.
        59 | 60 | 62 | 71 | 118 | 128..=130 | 133 | 134 | 136..=139 | 149 |
        163 | 172 | 180..=182 | 184 | 185 | 189 | 193 | 197 | 198 | 218 | 221 | 222 => {
            let mid = match id {
                59 => 0.002, 128..=130 => 0.016, 133 | 134 => -0.0095,
                163 => -0.0245, 172 => -0.016, 198 => -0.014, _ => 0.,
            };
            let angle = around(2, -FRAC_PI_2);
            let flip = angle.abs() > FRAC_PI_2;
            let half = if flip {PI * angle.signum()} else {0.};
            let pivot = [mid, 0., centre[2]];
            let seated = con::turned(local, pivot, half);
            let contact = if flip { [2.*mid-centre[0], -centre[1], centre[2]] } else { centre };
            con::turned(seated, contact, limited(angle-half, if id == 222 {0.15} else {0.09}))
        }
        // The broad printed surface lies across the fingers. A small roll
        // presents it without turning the torn end into the palm.
        61 | 131 | 132 | 140..=144 | 147 | 148 | 150 | 174 | 177 | 178 | 190 =>
            tilt(0, limited(around(0, FRAC_PI_2), 0.105)),
        86 | 87 | 135 | 146 | 175 | 176 | 186 =>
            tilt(1, limited(around(1, 0.), 0.065)),
        // Keep the bowl upright and put the side print in front.
        126 => con::turned(local, centre, (around(2, PI)/PI).round()*PI),
        // Keep the case lid outside the fingers. Handles pivot along the rail.
        226 => tilt(2, limited(around(2, -FRAC_PI_2), 0.045)),
        110 => {
            // The rail is symmetric. Reverse the grip on it for the rear view.
            let seat = tilt(0, limited(around(0, if eye[1] < 0. {PI} else {0.}), 0.08));
            con::turned(seat, centre, (around(2, -FRAC_PI_2)/PI).round()*PI)
        },
        111 => tilt(1, limited(around(1, if eye[0] < 0. {-FRAC_PI_2} else {FRAC_PI_2}), 0.08)),
        // Loose portions, fresh food, plates and exposed pills have no print.
        _ => local,
    }
}

// The usable end is not the nearest corner of a packet. Measure in the same frame
// as the hand's packed model, including the retreating edge of a bitten cake.
fn snack_point(model:&Model,bites:u8)->Option<V3> {
    match pose_number(model) {
        // Match the exposed hole, including the offset screw neck on the fuel can.
        72 | 74 | 169 => return Some([-0.020, 0.0, 0.191]),
        73 => return Some([-0.020, 0.0, 0.166]),
        100 | 159 | 192 => return Some([-0.018, 0.0, 0.194]),
        113 | 121..=124 | 158 | 161 | 162 | 164..=166 | 170 | 171 =>
            return Some([-0.014, 0.0, 0.137]),
        119 | 120 => return Some([-0.014, 0.0, 0.184]),
        167 | 168 => return Some([-0.017, 0.0, 0.192]),
        75..=77 => return Some([-0.034, 0.0, 0.145]),
        112 | 114 | 117 => return Some([-0.032, 0.0, 0.135]),
        160 => return Some([-0.037, 0.0, 0.165]),
        111 => return Some([0.0, 0.064, 0.257]),
        59 => return Some([-0.0319752, 0.0010600, -0.0031324]),
        163 => return Some([0.0503000, 0.0000000, -0.1320000]),
        172 => return Some([0.0663500, 0.0000000, -0.1514000]),
        _ => {}
    }
    if pose_number(model)==135 {return Some([0.032,0.0,0.021])}
    match drug(model) {
        217=>return Some([-0.0383,0.0,0.0115]),
        219=>return Some([0.0123,0.0,0.1267]),
        220=>return Some([-0.0104,0.0,0.1362]),
        222=>return Some([0.0,0.0,0.010]),
        _=>{}
    }
    if model.mesh.ends_with("drink_bottle_p_especial.mesh"){return Some([0.0,0.064,0.257])}
    let path=model.mesh;
    if path.ends_with("pic_holobites_grape_pie.mesh") || path.ends_with("pic_holobites_mint_pie.mesh") || path.ends_with("pic_holobites_peach_pie.mesh") {
        Some([-0.055,0.0,-0.150])
    } else if path.ends_with("pic_orgiatic.mesh") || path.ends_with("pic_orgiatic_salsa_agave.mesh") || path.ends_with("pic_orgiatic_vinegar_chilli.mesh") {
        Some([0.073,-0.016,0.012])
    } else if path.ends_with("pic_moonchies_andromeda.mesh") || path.ends_with("pic_moonchies_pulsar.mesh") {
        Some([[0.0625,0.0445,0.0285][bites.min(2) as usize],0.0,-0.046])
    } else if path.ends_with("pic_slaughterhouse.mesh") || path.ends_with("pic_slaughterhouse_vegetarian.mesh") || path.ends_with("pic_food_slaughterhouse_prime.mesh") {
        Some([-0.057,0.0,-0.055])
    } else {None}
}
include!("consume_pours.rs");

// CON-21. Each hand has its own trigger latch. Haptics are edge triggered.
#[derive(Default)]
struct Interaction {
    medical_down: [bool; 2],
    medical_up: [Option<std::time::Instant>; 2],
    armed_drop: [Option<u64>;2],
    backpack: [Option<u64>;2],
    tab_down: [bool;2],
    trigger: [bool;2],
    target: [Option<(u64,AccessKind)>;2],
    mouth: [Cue;2],
    pickup: [Cue;2],
    hover: [Hover;2],
    nearby: [bool;2],
}
// CON-23. Use the same button for both cycles. A grip which picks something up
// starts with an empty hand. Only a new squeeze on an attached item can drop it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GripAction { Idle, Press, Drop }

// Yaw only. Looking down should not lower either shoulder. The larger
// exit envelope prevents a second buzz when tracking jitters at the edge.
fn over_shoulder(delta: V3, forward: V3, inside: bool) -> bool {
    let [x,y,_] = forward;
    let len=x.hypot(y);
    if len < 0.15 { return false; }
    let side=((delta[0]*y-delta[1]*x)/len).abs();
    let back=-(delta[0]*x+delta[1]*y)/len;
    let pad=if inside {0.035} else {0.0};
    (0.105-pad..=0.415+pad).contains(&side)
        && (0.055-pad..=0.425+pad).contains(&back)
        && (-0.285-pad..=0.155+pad).contains(&delta[2])
}
fn backpack_frame(s:&mut State, side:usize, pose:Option<(V3,V3)>, released:bool) -> bool {
    let previous=s.input.backpack[side].take();
    let Some(h)=s.held[side].as_ref() else {return false};
    let id=h.glass.id;
    // The inventory already owns this unit. No refunds for spent portions,
    // detached finger food, neck devices, or empties.
    if !stocked(h) || (h.portion && !keg(h.model)) || h.extracted || h.tdbid==0
        || s.second.as_ref().is_some_and(|a|a.source==id && a.spec.kind.portion())
    { return false; }
    // A missing pose is not a measured exit. Retain only the cue latch for
    // this same held item. Never stow from a stale pose on grip release.
    let Some((delta, forward)) = pose else {
        if !released && previous == Some(id) {
            s.input.backpack[side] = previous;
        }
        return false;
    };
    if !over_shoulder(delta, forward, previous == Some(id)) { return false; }
    if previous!=Some(id) {pulse(side,1.0,82);}
    if released {
        s.input.armed_drop[side]=None;
        put_away(s,side,"backpack");
        return true;
    }
    s.input.backpack[side]=Some(id);
    false
}

// Ignore an isolated zero in the gameplay grip channel. A real release
// still drops the neck item even in slow motion. Never turn a missing
// trigger sample into a fresh injection while the grip is uncertain.
fn medical_release(up: &mut Option<std::time::Instant>, down: bool, blocked: bool,
                   pinned: bool, now: std::time::Instant) -> bool {
    if down || blocked {
        *up = None;
        return !down;
    }
    // A seated injector can bridge a few missing input frames while
    // remaining fixed to the injection site. Loose props release sooner.
    let grace_ms = if pinned { 72 } else { 38 };
    now.saturating_duration_since(*up.get_or_insert(now)).as_millis() >= grace_ms
}

#[test]
fn medical_grip_survives_short_zero_but_releases_even_when_paused() {
    use std::time::{Instant, Duration};
    let t = Instant::now();
    let mut up = None;
    for (ms, down, blocked, drop) in [
        (0,false,false,false), (21,false,false,false), (33,true,false,false),
        (85,false,false,false), (116,false,false,false), (124,false,false,true),
        (150,true,false,false), (160,false,true,true)
    ] {
        assert_eq!(medical_release(&mut up, down, blocked, false, t+Duration::from_millis(ms)),drop);
        if down || blocked { assert!(up.is_none()); }
    }
    for (ms, down, drop) in [(0,false,false),(63,false,false),(64,true,false),
                              (120,false,false),(180,false,false),(193,false,true)] {
        assert_eq!(medical_release(&mut up, down, false, true, t+Duration::from_millis(ms)),drop);
    }
}

fn grip_frame(s: &mut State, down: [bool; 2], block: bool) -> [GripAction; 2] {
    let previous = std::mem::replace(&mut s.grip, down);
    [0, 1].map(|side| {
        let id = s.held[side].as_ref().filter(|h| h.local.is_some()).map(|h| h.glass.id);
        let armed = &mut s.input.armed_drop[side];
        // Only equipped neck items are hold-to-carry. The kit syringe,
        // portions and other props still require a separate release gesture.
        if s.held[side].as_ref().is_some_and(|h|h.kind==HEAL) {
            *armed=None;
            let pinned = s.held[side].as_ref().is_some_and(|h| h.contact.pin.is_some());
            let release = medical_release(&mut s.input.medical_up[side], down[side],
                                          block, pinned, std::time::Instant::now());
            return if release {GripAction::Drop} else {GripAction::Idle};
        }
        s.input.medical_up[side] = None;
        if block || *armed != id { *armed = None; }
        if block || previous[side] == down[side] { return GripAction::Idle; }
        if down[side] {
            *armed = id;
            if id.is_some() { pulse(side, 0.93, 52); }
            return GripAction::Press;
        }
        if armed.take().is_some() { return GripAction::Drop; }
        if id.is_some() { pulse(side, 0.76, 44); }
        GripAction::Idle
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum TriggerHold {
    #[default]
    Taking,
    Held,
    Releasing,
}
impl TriggerHold {
    // The initial down is emitted on acquisition, even if the model loads later.
    fn step(&mut self, side: usize, press: bool, up: bool, blocked: bool) -> bool {
        if blocked {
            *self = Self::Held;
        } else if *self == Self::Taking && up {
            *self = Self::Held;
            pulse(side, 0.76, 44);
        } else if *self == Self::Held && press {
            *self = Self::Releasing;
            pulse(side, 0.93, 52);
        } else if *self == Self::Releasing && up {
            pulse(side, 0.83, 56);
            return true;
        }
        false
    }
}

#[derive(Default)]
struct PulseQueue {
    events: std::collections::VecDeque<(f32,i32)>,
    wait: f64,
}
impl PulseQueue {
    fn add(&mut self, amplitude:f32, ms:i32) {
        if self.events.len()>=5 { self.events.pop_front(); }
        self.events.push_back((amplitude,ms));
    }
    fn advance(&mut self,dt:f64,blocked:bool)->Option<(f32,i32)> {
        if blocked {
            self.events.clear();
            self.wait=0.;
            return None;
        }
        self.wait=(self.wait-dt).max(0.);
        if self.wait>0. {return None}
        let event=self.events.pop_front()?;
        self.wait=event.1 as f64 * 0.001 + 0.022;
        Some(event)
    }
}

#[derive(Default)]
struct Cue(Option<u64>);
impl Cue {
    fn near(&mut self,id:u64,side:usize,d:f64,enter:f64,leave:f64) {
        if !d.is_finite() || d>leave || self.0!=Some(id) {self.0=None;}
        if d<=enter && self.0.is_none() {
            self.0=Some(id);
            pulse(side,0.74,54);
        }
    }
    fn skin(&mut self,id:u64,side:usize,contact:Option<(f64,f64)>) {
        let d=contact.filter(|(gap,axis)|*axis>=0.52 && *gap>=-0.055).map_or(f64::INFINITY,|q|q.0);
        self.near(id,side,d,0.042,0.065);
    }
}
// Distance to the oriented, scaled accessory, including the edges of a long
// medkit lid. The tracked point is near the wrist. Also test the visible palm
// and a point on the fingers when their slot is close to the tracked hand.
fn access_gap(a:Accessory,origin:V3,q:Q,scale:f64,point:V3)->f64 {
    let p=qrot([-q[0],-q[1],-q[2],q[3]],sub(point,origin));
    let d=[0,1,2].map(|i|{
        let lo=a.min[i]*scale;
        let hi=a.max[i]*scale;
        (lo-p[i]).max(p[i]-hi).max(0.0)
    });
    let surface=sp::dot(d,d).sqrt();
    let centre=sub(p,mul(touch_point(a),scale));
    surface.min(sp::dot(centre,centre).sqrt())
}
fn target_gap(a:Accessory,origin:V3,q:Q,scale:f64,raw:V3,probes:Option<[V3;2]>)->f64{
    let raw_gap=access_gap(a,origin,q,scale,raw);
    probes.into_iter().flatten().filter(|&p|super::belt::dist(raw,p)<0.19)
        .fold(raw_gap,|best,p|best.min(access_gap(a,origin,q,scale,p)+0.025))
}
fn click(ready:&mut bool,t:f64)->bool {
    if t < FREE { *ready=true; }
    t >= ARM && std::mem::take(ready)
}
fn locked(h:&Held)->bool {
    if keg(h.model){return !h.portion}
    if h.syringe || h.extracted{return false}
    accessory(h.model).is_some_and(|a| if a.kind.portion() {!h.portion || (!h.opened && strip(h.model).is_some())} else {!h.opened})
}
fn bite_clip(model: &Model) -> Option<&'static str> {
    // Phish & Chips contains individual fish. Only the pepper chips get a crunch.
    (pose_number(model) == 60).then_some("VRConsume/chip_crunch.wav")
}

fn opening_clip(model:&Model)->Option<&'static str> {
    // Several unrelated closures share the same grip type. Route by what actually detaches.
    if wrapped_bar(model) || snack_bag(model) || matches!(pose_number(model),
        60 | 62 | 128..=134 | 148 | 149 | 163 | 172 | 180..=182 | 184 | 185 | 189 | 193 | 198 | 218 | 221
    ) {
        return Some("VRConsume/plastic_tear.wav");
    }
    // Jar lids, pouch caps, tubes and the three medication bottles. The hinged kit is silent.
    if matches!(pose_number(model), 59 | 71 | 97 | 118 | 187 | 188 | 194 | 197 | 222..=225) {
        return Some("VRConsume/twist_open.wav");
    }
    if accessory(model).is_some_and(|a|a.kind==AccessKind::Tab) {
        return Some("VRConsume/can_open.wav");
    }
    Some(match model.mesh {
        r"betapatch\vr_cellar\pic_alcohol_abydos_classic.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_abydos_kingsize.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_broseph_ale.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_broseph_lager.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_21st_stout.mesh" => "VRConsume/bottle_open.wav",
        r"betapatch\vr_cellar\pic_beverage_water.mesh"
        | r"betapatch\vr_cellar\pic_bumelant.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_moonshine.mesh"
        | r"betapatch\vr_cellar\drink_bottle_p_especial.mesh"
        | r"betapatch\vr_cellar\pic_beverage_coffee_milk.mesh"
        | r"betapatch\vr_cellar\pic_beverage_coffee_milk_sugar.mesh"
        | r"betapatch\vr_cellar\pic_calavera_feliz.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_sake_utagawa.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_baalbek_arak.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_chateu_delen.mesh" => "VRConsume/twist_open.wav",
        r"betapatch\vr_cellar\pic_donaghys.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_centzon_totochtin.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_randver.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_absynth.mesh"
        | r"betapatch\vr_cellar\pic_champaradise.mesh"
        | r"betapatch\vr_cellar\pic_chateu_piquette.mesh"
        | r"betapatch\vr_cellar\pic_vatnajokull_still.mesh"
        | r"betapatch\vr_cellar\pic_vatnajokull_sparkling.mesh"
        | r"betapatch\vr_cellar\pic_mq_055_centzon_tequila.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_ze_teixeira.mesh"
        | r"betapatch\vr_cellar\pic_odickin.mesh"
        | r"betapatch\vr_cellar\pic_bolshevik.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_conine.mesh"
        | r"betapatch\vr_cellar\pic_joe_tiels.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_papa_garcin.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_blue_grass.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_pitorro.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_massy_armagnac.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_romvlvs_gin.mesh"
        | r"betapatch\vr_cellar\pic_alcohol_paul_night.mesh" => "VRConsume/stopper_open.wav",
        _=>return None,
    })
}
// Opening film or shrinking a pouch changes the surface even when the item
// stays in the same hand. Move the seat by the difference between fitted
// offsets. Preserve wrist rotation, the release latch and the throw history.
fn adjust_contact(h:&mut Held, pl:&Handle, side:usize, clock:f64,
                  was:u8, was_open:bool, opened:bool) {
    let part=if snack_bag(h.model) && !h.extracted {2} else {0};
    let Some(old)=hand_fit(h.model,part,was,side,was_open) else {return};
    let Some(new)=hand_fit(h.model,part,h.bites,side,opened) else {return};
    if std::ptr::eq(old,new) {return}
    if old.centre==new.centre && old.axes==new.axes && old.mirror==new.mirror {
        // A prop sitting on a surface will select the new fit on pickup.
        if h.take.is_none() && !h.extracted {return}
        if let (Some(pm),Some((lp,lq)))=(palm(side),h.local) {
            let diff=sub(new.offset,old.offset);
            let delta=add(mul(pm.n,diff[0]),add(mul(pm.d,diff[1]),mul(pm.t,diff[2])));
            let at=add(lp,delta);
            if prop_attach(&mut h.glass,pl,side,at,lq) &&
                h.liquid.as_mut().is_none_or(|l|prop_attach(l,pl,side,at,lq)) {
                h.local=Some((at,lq));
                if let Some(t)=&mut h.take {t.p=add(t.p,delta);}
                apply_fit(side,new);
                return;
            }
        }
    }
    // A bite can change the contact centre or the long axis of the model.
    h.local=None;
    h.take=None;
    h.since=clock;
    h.path=None;
}
fn expose(h:&mut Held, side:usize, clock:f64, pl:&Handle) {
    if h.opened {return;}
    adjust_contact(h,pl,side,clock,h.bites,false,true);
    h.opened=true;
    if let Some(clip)=opening_clip(h.model) {play_item_sound(clip);}
    h.mouth=con::Mouth::default();
    h.path=None;
    h.ready=false;
    dress(h);
}
fn dress_access(h:&Held,look:&mut &'static str,mask:&mut u64,bounds:&mut ([f32;3],[f32;3])) {
    if wrapped_bar(h.model) {
        if h.bites==0 {
            // First four chunks form the sealed film. Two end faces detach together.
            *mask=if h.opened {!15} else if pose_number(h.model)==61 {15 | (7<<6)} else {15};
            if !h.opened {bounds.0[0]=-0.095;bounds.1[0]=0.095;}
        }
        return
    }
    if snack_bag(h.model) {
        if h.extracted {
            // Reduced pieces and the stick are standalone meshes.
            if h.bites==0 {*mask=snack_bits(h.model);}
        } else {
            let food=snack_bits(h.model);
            *mask=if h.done {2} else if h.opened {2|food} else {3|food};
            if burrito(h.model) {
                *bounds=([-0.094,-0.035,-0.008],[if h.done {0.003} else {0.088},0.035,0.044]);
                return
            }
            *bounds=([-0.106,-0.065,-0.005],[if h.done {0.008} else {0.079},0.065,0.048]);
        }
        return
    }
    if keg(h.model){*mask=if h.portion {!(KEG_SPOUT|KEG_COIL|KEG_LINK)} else {!KEG_LINK};return}
    let Some(a)=accessory(h.model) else{return};
    if h.opened {if let Some(top)=strip(h.model){*mask &= !top.bits;}}
    if drug(h.model)==226 {
        if h.syringe {
            *mask=a.bits;
            *bounds=(a.min.map(|v|v as f32),a.max.map(|v|v as f32));
        } else if h.done {*mask &= !a.bits;}
        return
    }
    if let Some(pieces)=sushi(h.model) {
        if !h.done {
            for (slot,piece) in pieces.iter().enumerate() {
                if h.served & (1u8<<slot)!=0 || (h.portion && slot==h.sushi_slot as usize) {
                    *mask &= !piece.bits;
                }
            }
        }
        return;
    }
    match a.kind {
        AccessKind::Tab if h.opened=>*look="open",
        AccessKind::Top if h.opened=>{
            // Kolya's eaten stages have no lid geometry at all.
            if h.bites==0 || !h.model.mesh.ends_with("pic_comrade_kolyas_premium_black_caviar.mesh") {
                *mask &= !a.bits;
            }
            if h.hold==con::UP { bounds.1[2]=a.min[2].max(0.001) as f32; }
        }
        AccessKind::Fish|AccessKind::Dose if h.portion && !h.done=>*mask &= !a.bits,
        AccessKind::Beans if !h.done && h.bites<con::BITES=>*mask &= !a.bits,
        _=>{}
    }
}


// Left fingers lift a lid or operate a tab. Right fingers scoop a portion.
// A new second prop is only a masked visual. The original hand owns the item.
struct Offhand {
    model: &'static Model,
    stage: u8,
    recovered: bool,
    hand: usize,
    button: TriggerHold,
    part: Prop,
    source: u64,
    spec: Accessory,
    local: Option<(V3,Q)>,
    mouth: con::Mouth,
    path: Option<super::smoke_toss::Path>,
    start: f64,
}
impl Offhand {
    fn side(&self)->usize { self.hand }
}
fn occupied(s:&State,k:usize)->bool { s.tap.as_ref().is_some_and(|t|t.hand==k) || s.second.as_ref().is_some_and(|x|x.side()==k) }
fn end_second(s:&mut State) {
    if let Some(x)=s.second.take(){
        let side=x.side();
        if x.spec.kind.portion() {restore_piece(s,x.source);}
        prop_drop(x.part);
        grasp_off(s,side);
    }
}
fn restore_piece(s:&mut State,id:u64) {
    for h in s.held.iter_mut().flatten().chain(s.dropped.iter_mut().map(|d|&mut d.held)) {
        if h.glass.id==id {
            h.portion=false;
            dress(h);
            if h.glass.shown && prop_frame(&mut h.glass){prop_show(&mut h.glass,true);}
            break;
        }
    }
}
// A detached portion keeps exactly one inventory owner. A detached cover
// can still be retrieved after its bottle has gone away.
fn loose_frame(s:&mut State) {
    for k in (0..s.loose.len()).rev() {
        let x=&s.loose[k];
        let portion=x.spec.kind.portion();
        let valid=!portion || s.held.iter().flatten().chain(s.dropped.iter().map(|d|&d.held))
            .any(|h|h.glass.id==x.source && h.portion && !h.done);
        if !valid || super::smoke_toss::food_pose(x.part.id).is_none() {
            let x=s.loose.swap_remove(k);
            if super::smoke_toss::reclaim(x.part.id) {prop_drop(x.part);}
            if portion && valid {restore_piece(s,x.source);}
        }
    }
}
fn discard_lid(s:&mut State,mut x:Offhand) {
    let a=x.spec;
    prop_detach(&mut x.part);
    let tossed=x.path.take().is_some_and(|path|{
        let def=*s.lid_bodies.entry((x.part.mesh,a.bits)).or_insert_with(||{
            let t=con::thrown(a.min,a.max);
            super::smoke_toss::body("removed lid",t.centre,t.long,t.thin,t.probe,t.arm,t.flat,t.inertia,0.0,[0.0;3])
        });
        super::smoke_toss::fly(path,def,x.part.id,false)
    });
    grasp_off(s,x.hand);
    if tossed {
        x.local=None;
        x.start=s.clock;
        x.button=TriggerHold::Held;
        x.mouth=con::Mouth::default();
        x.recovered=true;
        s.loose.push(x);
    } else {
        if x.spec.kind.portion() {restore_piece(s,x.source);}
        prop_drop(x.part);
    }
}
fn offhand_frame(s:&mut State,pl:&Handle,trig:[f64;2],_grips:[GripAction;2],dt:f64,block:bool)->[bool;2] {
    let mut used=[false;2];
    let pressed=[0,1].map(|k|click(&mut s.input.trigger[k],trig[k]) && !block);
    for side in 0..2 {
        if s.input.tab_down[side] && (block || trig[side]<FREE) {
            s.input.tab_down[side]=false;
            if !block {pulse(side,0.76,44);}
        }
    }
    let previous=std::mem::take(&mut s.input.target);
    if s.second.is_none() && !block {
        for side in 0..2 {
            let Some(h)=s.held[1-side].as_ref() else{continue};
            if h.done || h.syringe || h.extracted || h.portion || !h.glass.shown || !hand_free(s,pl,side) {continue}
            let Some(a)=accessory(h.model) else{continue};
            let a=if h.opened {rx_pick(h.model,h.bites).unwrap_or(a)} else {strip(h.model).unwrap_or(a)};
            if !a.kind.portion() && h.opened {continue}
            let (Some((lp,lq)),Some((sp0,sq)),Some(hand))=(h.local,slot_pose(pl,1-side),hand_world(side)) else {continue};
            let origin=add(sp0,qrot(sq,lp));let rot=qmul(sq,lq);
            let probes=slot_pose(pl,side).zip(palm(side)).map(|((p,q),palm)|{
                let skin=add(p,qrot(q,palm.skin));
                [skin,add(skin,qrot(q,mul(palm.d,0.045)))]
            });
            let distance=|a|target_gap(a,origin,rot,h.scale,hand,probes);
            let a=if let Some(pieces)=sushi(h.model) {
                let Some((_,p))=pieces.iter().enumerate()
                    .filter(|(n,_)|h.served & (1u8<<*n)==0)
                    .min_by(|(_,a),(_,b)|distance(**a).total_cmp(&distance(**b))) else {continue};
                *p
            } else {a};
            let target=Some((h.glass.id,a.kind));
            let radius=match a.kind {AccessKind::Sushi(_)=>0.073,AccessKind::Tab=>0.108,_=>0.103};
            let gap=distance(a);
            if !gap.is_finite() || gap>radius+if previous[side]==target {0.018}else{0.0} {continue}
            s.input.target[side]=target;
            used[side]=true;
            if previous[side]!=target {pulse(side,0.90,65);}
            if !pressed[side] {continue}
            if a.kind==AccessKind::Tab {
                let h=s.held[1-side].as_mut().unwrap();
                expose(h,1-side,s.clock,pl);
                s.input.tab_down[side]=true;
                pulse(side,1.0,70);pulse(1-side,0.64,66);
                say(s,"opposite trigger opened tab before first sip");
                break
            }
            let Some(mut part)=prop_spawn(pl,h.glass.mesh,"default")else{continue};
            part.mask=a.bits;
            part.dirty=true;
            pulse(side,0.98,78);
            s.second=Some(Offhand{model:h.model,stage:h.bites,recovered:false,hand:side,button:TriggerHold::Taking,part,source:h.glass.id,spec:a,local:None,mouth:con::Mouth::default(),path:None,start:s.clock});
            break
        }
    }
    let Some(mut x)=s.second.take()else{return used};
    let side=x.side();let parent=1-side;
    let scoop=x.spec.kind.portion();
    used[side]=true;
    let resting=if scoop && (x.local.is_some() || x.recovered) {
        s.dropped.iter().position(|d|d.held.glass.id==x.source && !d.held.done && d.held.portion)
    } else {None};
    let valid=resting.is_some() || s.held[parent].as_ref().is_some_and(|h|h.glass.id==x.source && !h.done);
    if slot_busy(pl,side) || s.held[side].is_some() || (!valid && (scoop || (!x.recovered && x.local.is_none()))) {
        s.second=Some(x);end_second(s);return used
    }
    if x.local.is_none() && (s.clock-x.start>LOAD_WAIT || block) {
        if scoop && x.recovered {restore_piece(s,x.source);}
        prop_drop(x.part);
        return used
    }
    cvr_rig::vrik::hand_claim::claim(side as i32,true);
    // A fresh trigger takes the syringe. Subsequent grip edges carry it like any item.
    // Detached lids, strips and portions release on the second trigger-up.
    let needle=x.spec.kind==AccessKind::Dose && drug(x.model)==226;
    let snack=snack_bag(x.model) && x.spec.kind==AccessKind::Fish;
    let release=!needle && !snack && x.button.step(side,pressed[side],trig[side]<FREE,block);
    if release && x.local.is_none() {prop_drop(x.part);return used}
    if release {
        if let (Some(path),Some((lp,lq)),Some((p,q)))=(&mut x.path,x.local,slot_pose(pl,side)) {
            path.sample(pl,add(p,qrot(q,lp)),qmul(q,lq));
        }
        discard_lid(s,x);
        return used;
    }
    if !prop_frame(&mut x.part){s.second=Some(x);return used}
    if x.local.is_none() {
        let a=x.spec;
        let Some(mut t)=palm(side).and_then(|p|if needle {rx_grip(&p,226)} else {accessory_take(&p,a)}) else{s.second=Some(x);return used};
        let fit=hand_fit(x.model,a.bits,x.stage,side,true);
        let Some((p,q))=(if needle {Some((t.p,t.q))}
            else if let Some(f)=fit {palm(side).and_then(|pm|f.place(&pm,side,&mut t))}
            else {seat(side,&t)}) else{s.second=Some(x);return used};
        let local=con::origin(p,q,t.centre);
        if !prop_attach(&mut x.part,pl,side,local.0,local.1){
            if scoop && x.recovered {restore_piece(s,x.source);}
            prop_drop(x.part);return used
        }
        if needle || snack {
            // Transfer the inventory token only after attachment to the receiving hand succeeds.
            let h=s.held[parent].as_mut().unwrap();
            let mut dose=Held{
                id:h.id,tdbid:h.tdbid,kind:h.kind,model:h.model,hold:if snack {h.model.hold}else{con::UP},syringe:needle,extracted:snack,
                opened:true,portion:false,served:0,sushi_slot:0,bites:0,done:false,
                glass:x.part,liquid:None,since:s.clock,take:None,local:Some(local),mouth:Default::default(),
                scale:1.,cut:[0.;3],bounds:(h.model.min,h.model.max),ready:false,path:None,used:-1e9,contact:Default::default()
            };
            h.done=true;h.tdbid=0;h.id=[0,0];h.bites=if snack {0}else{con::BITES};
            dress(h);dress(&mut dose);
            if prop_frame(&mut h.glass){prop_show(&mut h.glass,true)}
            prop_show(&mut dose.glass,true);
            grasp_set(s,side,&t,p,q);
            if needle {syringe_grip(side,false);} else if let Some(f)=fit {apply_fit(side,f);}
            dose.take=Some(t);
            s.held[side]=Some(dose);
            return used;
        }
        x.local=Some(local);
        x.path=Some(super::smoke_toss::Path::start(side));
        if scoop && !x.recovered {
            let h=s.held[parent].as_mut().unwrap();
            h.portion=true;
            if let AccessKind::Sushi(slot)=a.kind {h.sushi_slot=slot;}
            if matches!(a.kind, AccessKind::Dose|AccessKind::Fish|AccessKind::Sushi(_)) {
                dress(h);
                if prop_frame(&mut h.glass){prop_show(&mut h.glass,true)}
            } else { say(s,"right hand took one portion of beans"); }
        }else if !x.recovered {
            let h=s.held[parent].as_mut().unwrap();
            expose(h,1-side,s.clock,pl);
            // Commit both mask changes in the same frame.
            if prop_frame(&mut h.glass){prop_show(&mut h.glass,true)}
            say(s,"removed the cover");
        }
        grasp_set(s,side,&t,p,q);
        if let Some(f)=fit {apply_fit(side,f);}
    }
    prop_show(&mut x.part,true);
    if let (Some((lp,lq)),Some((p,q)))=(x.local,slot_pose(pl,side)) {
        let (wp,wq)=(add(p,qrot(q,lp)),qmul(q,lq));
        if let Some(ref mut path)=x.path {path.sample(pl,wp,wq);}
        if scoop && !block {
            if let Some(mw)=mouth_world(){
                let d=con::mouth_dist(con::BAR,x.spec.min,x.spec.max,1.0,wp,wq,mw);
                s.input.mouth[side].near(x.part.id,side,d,NEAR_BOX.0,NEAR_BOX.1);
                if x.mouth.step(d,dt,NEAR_BOX.0,NEAR_BOX.1){
                    prop_drop(x.part);
                    grasp_off(s,side);
                    bite_at(s,pl,parent,resting);
                    restore_piece(s,x.source);
                    return used
                }
            }
        }
    }
    s.second=Some(x);
    used
}


// ---------------------------------------------------------------- the neck, the vendor, the scene
fn hand_free(s: &State, pl: &Handle, side: usize) -> bool {
    available(s, pl, side, false)
}
fn available(s: &State, pl: &Handle, side: usize, medical: bool) -> bool {
    s.held[side].is_none() && !occupied(s,side)
        && !super::vr_healing::holding_hand(side)
        && !slot_busy_for(pl, side, medical)
        && (!medical || (!super::reload::mag_held_by(side)
            && !super::hand_collision::holding(side)
            && !super::blade_protocol::traversal::climbing(side)
            && !super::vr_perks::finisher_action_active()))
        && !cvr_rig::vrik::reach::hand_holds(side as i32)
        && !((medical || s.grasp[side].is_none()) && cvr_rig::vrik::hand_claim::claimed(side))
        && !super::smoke::hand_owns_grip(pl, side == 0)
}
/// The front of the neck in the world, from the eyes: None without the view.
fn neck() -> Option<V3> {
    let (eye, q) = sp::view_world()?;
    let f = qrot(q, [0.0, 1.0, 0.0]);
    let level = sp::norm([f[0], f[1], 0.0]);
    Some(add(add(sub(eye, mul(f, NECK_BACK)), mul(level, NECK_AHEAD)), [0.0, 0.0, -NECK_DOWN]))
}
/// Share the injector's single owner, occupied-hand gates and release path.
pub(super) fn shoulder_injector(pl: &Handle, id: [u64;2]) -> bool {
    with(pl, |s| {
        if blocked() || !there(s) || s.held.iter().flatten().any(|h| h.kind == HEAL)
            || !available(s,pl,0,true) || !begin(s,pl,0,id,HEAL,&INJECTOR) {
            return false;
        }
        pulse(0,0.96,74);
        say(s,"left shoulder draw, injector ready to seat");
        true
    })
}
/// CON-06: a fresh press of a grip with that hand empty at the front of the neck, not within reach of a holstered
/// weapon (the chest's throwing knife) and not a grip the holsters took this frame: V's healing item into that hand.
fn neck_frame(s: &mut State, pl: &Handle, grips: [GripAction; 2], used:[bool;2]) {
    for side in 0..2 {
        if s.held.iter().flatten().any(|h| h.kind == HEAL) || super::vr_healing::holding_hand(0) {
            s.input.pickup[side] = Cue::default();
            continue;
        }
        let fresh = grips[side] == GripAction::Press;
        let Some(hand)=hand_world(side).filter(|_|!used[side] && available(s,pl,side,true)) else {
            s.input.pickup[side]=Cue::default();
            continue;
        };
        let d=neck().map_or(f64::INFINITY,|p|super::belt::dist(p,hand));
        // With blades extended the wrist can't comfortably come as close
        // to the neck. Use the tracked controller, never the stopped blade
        // tip. Keep the normal hand ownership, holster and climb gates.
        let radius = if d <= NECK + 0.080 && WEAPON_SLOT.iter().any(|slot| {
            super::belt::item_id(&super::belt::in_slot(pl,slot))
                .is_some_and(|id| is_type(&id,"Cyb_MantisBlades"))
        }) { NECK + 0.055 } else { NECK };
        if d>radius+0.025 || super::holster::near_other_holster(side,None) {
            s.input.pickup[side]=Cue::default();
            continue;
        }
        s.input.pickup[side].near(0,side,d,radius,radius+0.025);
        if !fresh || d>radius || super::holster::grip_consumed(side){continue}
        let Some(id) = script_item("VRConHealItem", pl) else {
            pulse(side, 0.25, 40);
            say(s, "a grip at the neck: V has no inhaler or injector as the healing item");
            continue;
        };
        let kind = script_num("VRConHealKind", &[item(&id)]).unwrap_or(0.0) as i32;
        if !matches!(kind,1|2) { continue; }
        if begin(s, pl, side, id, HEAL, if kind == 2 { &INJECTOR } else { &INHALER }) {
            pulse(side,0.96,74);
            say(s, &format!("a grip at the neck (CON-06), {d:.2} m from it: the healing item into the {} hand", SIDE[side]));
        }
    }
}
/// The hand that does not point (the left for a right-handed V), else the other, when it is free.
fn off_hand(s: &State, pl: &Handle) -> Option<usize> {
    let off = if native::<bool>("VRLeftHanded", &[]) == Some(true) { 1 } else { 0 };
    [off, 1 - off].into_iter().find(|&side| hand_free(s, pl, side))
}
/// Use the catalog version for purchases too. Keep the served-glass fallback
/// for alcohol supplied by other mods without a model in this catalog.
fn purchased_model(tdbid: u64, kind: i32) -> &'static Model {
    let model = data::food_draw(tdbid,kind);
    if kind == ALCOHOL && !model.mesh.starts_with("betapatch\\") {
        data::glass_of(tdbid)
    } else {
        model
    }
}
/// CON-05: what a vendor sold V (taken once the shop is closed) and what a scene gave V, into the off hand. Asked only
/// while that hand can take it: the script's answer clears what it noted, so with no hand free it waits there (a
/// scene's for 45 s, VRConTakeScene).
fn given_frame(s: &mut State, pl: &Handle) {
    if s.clock < s.ask_at {
        return;
    }
    s.ask_at = s.clock + ASK_EVERY;
    let Some(side) = off_hand(s, pl) else { return };
    if let Some(id) = script_item("VRConTakeBought", pl) {
        let kind = script_num("VRConKind", &[item(&id)]).unwrap_or(0.0) as i32;
        let model = purchased_model(record(&id),kind);
        let side=fixed_side(model).unwrap_or(side);
        if (FOOD..=ALCOHOL).contains(&kind) && hand_free(s,pl,side) && begin(s, pl, side, id, kind, model) {
            say(s, &format!("bought from a vendor (CON-05){}: into the {} hand", if kind == ALCOHOL { ", by record (CON-12)" } else { "" }, SIDE[side]));
        }
        return;
    }
    let what = script_num("VRConTakeScene", &[A::H(pl)]).unwrap_or(0.0) as i32;
    if (FOOD..=ALCOHOL).contains(&what) {
        let model = &data::MODELS[data::SCENE[match what {
            ALCOHOL => 0,
            FOOD => 2,
            _ => 1,
        }] as usize];
        if begin(s, pl, side, [0, 0], SCENE, model) {
            say(s, &format!("a scene's drink or bite (CON-05), kind {what}: into the {} hand", SIDE[side]));
        }
    }
}
fn there(s: &mut State) -> bool {
    if s.there_at.is_none_or(|at| !s.there && s.clock - at >= THERE_EVERY) {
        s.there_at = Some(s.clock);
        let none = [0u64; 2];
        s.there = script("VRConKind", &[item(&none)]).is_some();
    }
    s.there
}
fn clear(s: &mut State) {
    for side in 0..2 {cvr_rig::vrik::arm::injector_pin(side,None,false);}
    output_feedback(0.,true);
    for x in s.loose.drain(..) {super::smoke_toss::reclaim(x.part.id);}
    for d in s.dropped.drain(..) {
        super::smoke_toss::reclaim(d.held.glass.id);
    }
    park(s);
    end_second(s);
    s.input=Interaction::default();
    s.grip=[true;2];
    s.next_heal = 0.0;
    s.world_poll = 0.0;
    s.stowing_for = None;
    for side in 0..2 {
        if let Some(h) = s.held[side].take() {
            prop_drop(h.glass);
            if let Some(l) = h.liquid {
                prop_drop(l);
            }
        }
        if s.grasp[side].take().is_some() {
            sp::native::<bool>("VRGraspClear", &[Value::Int32(side as i32)]);
        }
    }
    sp::clear(TAG);
}

// ---------------------------------------------------------------- the callers'
fn with<T>(pl: &Handle, f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let s = g.get_or_insert_with(State::default);
    let owner = pl.instance as usize;
    if s.owner != owner {
        // another player (a save loaded): the last one's world is gone, and what was held in it
        clear(s);
        (s.owner, s.swept, s.there_at, s.told) = (owner, false, None, 0);
        s.opened.clear();
    }
    f(s)
}
/// The bridge's tick (mechanics.rs `smoking`, after the smoke's and before the throw's): the triggers (0..1) and the
/// grips, the left and the right. Answers the hands whose trigger is this module's this frame (a thing of ours is in
/// that hand).
pub(super) fn tick(pl: &Handle, trig: [f64; 2], grip: [bool; 2], dt: f64) -> [bool; 2] {
    with(pl, |s| {
        let dt = if dt > 0.0 { dt.min(0.25) } else { 0.016 };
        s.clock += dt;
        if !s.swept {
            // once, before anything of this session's is spawned: whatever is still in the world under the tag
            s.swept = true;
            sp::clear(TAG);
        }
        if !there(s) {
            output_feedback(dt,true);
            return [false; 2];
        }
        let block = blocked();
        dropped_frame(s,pl,block);
        if !block {loose_frame(s);}
        // The receiving grip is sampled before ownership changes. Its own
        // release must not arm a drop or draw a healing device.
        let previous=s.grip;
        let wire = cvr_rig::vrik::xinput::wire_med_grips();
        let med_down = [0,1].map(|i| grip[i] || wire[i]);
        let prior_med = core::mem::replace(&mut s.input.medical_down, med_down);
        // A wire grip outside the neck must never pick up a loose item.
        let grip = [0,1].map(|i| grip[i] || (wire[i] && s.held[i].as_ref().is_some_and(|h| h.kind == HEAL)));
        let grips=grip_frame(s,grip,block);
        let neck_actions = [0,1].map(|i| {
            if med_down[i] && !prior_med[i] { GripAction::Press } else { GripAction::Idle }
        });
        let owned=[0,1].map(|k|s.held[k].is_some() || occupied(s,k));
        let grabbed=transfer_frame(s,pl,grips,block);
        let mut used=offhand_frame(s,pl,trig,grips,dt,block);
        for k in 0..2 {used[k]|=grabbed[k];}
        let nozzle=keg_hand(s).map_or(1,|k|1-k);
        used[nozzle]|=tap_frame(s,pl,trig[nozzle],block);
        for side in 0..2 {
            let released=previous[side] && !grip[side];
            if block { s.input.backpack[side] = None; }
            let pack = if block || s.held[side].is_none() { None } else {
                sp::view_world().zip(hand_world(side)).map(|((eye,q),hand)| {
                    // Anchor the zones to body yaw when the player turns
                    // their head, while following seated/standing eye height.
                    let body=m::<[f32;4]>(pl,"GetWorldOrientation",&[]).ok().map(f4)
                        .filter(|v| (0.98..=1.02).contains(&v.iter().map(|x|x*x).sum::<f64>()));
                    (sub(hand,eye),qrot(body.unwrap_or(q),[0.0,1.0,0.0]))
                })
            };
            if !backpack_frame(s,side,pack,released) {
                held_frame(s, pl, side, trig[side], grips[side] == GripAction::Drop, dt, block);
            }
            let pin=s.held[side].as_ref().and_then(|h|h.contact.pin).map(|c|c.pose);
            let drawing = s.held[side].as_ref().is_some_and(|h|
                h.kind == HEAL && std::ptr::eq(h.model, &INJECTOR));
            cvr_rig::vrik::arm::injector_pin(side,pin,drawing && !block);
            used[side]|=owned[side] || s.input.nearby[side];
            if block || (!occupied(s,side) && s.held[side].is_none()){s.input.mouth[side]=Cue::default();}
        }
        if !block {
            neck_frame(s, pl, neck_actions,used);
            if !world_frame(s, pl) { given_frame(s, pl); }
        } else {
            s.input=Interaction { medical_down: med_down, ..Interaction::default() };
        }
        output_feedback(dt,block);
        grasp_frame(s, dt);
        [s.held[0].is_some()||used[0], s.held[1].is_some()||used[1]]
    })
}
/// No player (a save loading, the main menu): what was held goes with the world it was in.
pub(super) fn lost() {
    for side in 0..2 {cvr_rig::vrik::arm::injector_pin(side,None,false);}
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(s) = g.as_mut() {
        if s.second.is_some() || !s.loose.is_empty() || !s.dropped.is_empty() || s.held.iter().any(Option::is_some) || s.grasp.iter().any(Option::is_some) {
            clear(s);
        }
        s.opened.clear();
        s.grip = [false; 2];
    }
}
// The scripted transaction is addressed to the actual pulled entity.
// Never synthesize stock and never select the next unrelated loot prompt.
pub(super) fn request_pull(pl:&Handle, source:&Handle, id:&[u64;2], side:usize) -> Option<(i32,bool)> {
    let kind=kind_of(id);
    if blocked() || !(FOOD..=ALCOHOL).contains(&kind)
        || !with(pl,|s|there(s) && catch_free(s,pl,id,side)) {return None;}
    let before=stock(pl,id)?;
    match script_num("VRConPull",&[A::H(pl),A::H(source),item(id)])? as i32 {
        0=>Some((before,false)),
        1=>Some((before,true)),
        _=>None,
    }
}
pub(super) fn finish_pull(pl:&Handle, id:[u64;2], side:usize, before:i32) -> bool {
    if blocked() || !received(before,stock(pl,&id)) {return false;}
    let kind=kind_of(&id);
    with(pl,|s|catch_in_hand(s,pl,id,kind,side))
}
/// The script is in the game (the wheel makes its food and drink discs only then).
pub(super) fn present(pl: &Handle) -> bool {
    !pl.is_null() && with(pl, there)
}
/// What an item is to the wheel: 0 not food or drink, 1 food, 2 a drink, 3 alcohol (VRConKind).
pub(super) fn kind_of(id: &[u64; 2]) -> i32 {
    script_num("VRConKind", &[item(id)]).unwrap_or(0.0) as i32
}
/// The record of the food or drink in a hand (0 the left, 1 the right) and its kind, for the wheel.
pub(super) fn holding(pl: &Handle, side: usize) -> Option<(u64, i32)> {
    with(pl, |s| s.held[side.min(1)].as_ref().filter(|h| stocked(h) && h.tdbid!=0).map(|h| (h.tdbid,wheel_kind(h.tdbid,h.kind))))
}
fn received(before:i32, now:Option<i32>) -> bool {
    before>=0 && now.is_some_and(|qty|qty>before)
}
fn catch_free(s:&State, pl:&Handle, id:&[u64;2], side:usize) -> bool {
    let key=record(id);
    side < 2 && key!=0 && hand_free(s,pl,side)
        && !s.held.iter().flatten().chain(s.dropped.iter().map(|d|&d.held))
            .any(|h|h.tdbid==key && stocked(h))
}
fn catch_in_hand(s:&mut State, pl:&Handle, id:[u64;2], kind:i32, side:usize) -> bool {
    if !(FOOD..=ALCOHOL).contains(&kind) || !catch_free(s,pl,&id,side) { return false; }
    // As with a grip swap, keep the actual receiving hand. All model, pose,
    // accessory, opening, drink and first-bite logic is shared with the wheel.
    if !begin_in(s,pl,side,id,kind,data::food_draw(record(&id),kind),true) {return false;}
    s.input.armed_drop[side]=None;
    s.input.backpack[side]=None;
    s.grip[side]=true;
    cvr_rig::vrik::hand_claim::claim(side as i32,true);
    pulse(side,1.0,64);
    true
}

/// The wheel and explicit world actions use the same hand policy and the
/// same draw. Only a second selection on the wheel toggles a held item off.
fn draw_hand(s: &State, pl: &Handle, first: usize) -> Option<usize> {
    let first = first.min(1);
    [first, 1 - first].into_iter().find(|&side| {
        (s.held[side].as_ref().is_some_and(|h| h.kind != HEAL) && !slot_busy(pl, side))
            || hand_free(s, pl, side)
    })
}
#[derive(Debug, PartialEq, Eq)]
enum DrawResult { Done, WaitForHand, Retry }

fn draw_choice(s: &mut State, pl: &Handle, id: [u64; 2], kind: i32, first: usize, toggle: bool) -> DrawResult {
    let tdbid = record(&id);
    if let Some(at) = (0..2).find(|&k| s.held[k].as_ref().is_some_and(|h| h.tdbid == tdbid && stocked(h))) {
        if toggle { put_away(s, at, "chosen again on the wheel"); }
        return DrawResult::Done;
    }
    if stock(pl, &id).unwrap_or(0) < 1 {
        return DrawResult::Retry;
    }
    let model = data::food_draw(tdbid, kind);
    let fixed = wanted_side(s, model, tdbid);
    let Some(side) = draw_hand(s, pl, fixed.unwrap_or(first)) else { return DrawResult::WaitForHand };
    if fixed.is_some_and(|k| k != side) { return DrawResult::WaitForHand; }
    // Do not destroy a charged portion when its hand is needed for a new unit.
    if s.held[side].as_ref().is_some_and(|h| h.kind <= ALCOHOL && !h.done && !stocked(h) && h.path.is_some()) {
        throw(s, pl, side);
    } else {
        put_away(s, side, "another item chosen");
    }
    if begin(s, pl, side, id, kind, model) { DrawResult::Done } else { DrawResult::Retry }
}

// The script retains a pending world choice until the physical handoff succeeds.
// Wait for inventory replication and any occupied equipment slot without consuming.
fn world_frame(s: &mut State, pl: &Handle) -> bool {
    if s.clock < s.world_poll { return s.stowing_for.is_some(); }
    s.world_poll = s.clock + 0.10;
    let Some(id) = script_item("VRConWorldPending", pl) else {
        s.stowing_for = None;
        return false;
    };
    let kind = script_num("VRConKind", &[item(&id)]).unwrap_or(0.0) as i32;
    if !(FOOD..=ALCOHOL).contains(&kind) { return false; }
    match draw_choice(s, pl, id, kind, super::menu_wheel::dominant() - 1, false) {
        DrawResult::Done => {
            s.stowing_for = None;
            script("VRConWorldTaken", &[A::H(pl), item(&id)]);
        }
        DrawResult::WaitForHand if s.stowing_for != Some(id) => {
            if super::menu_wheel::holster_for_draw(pl) { s.stowing_for = Some(id); }
        }
        _ => {}
    }
    true
}

pub(super) fn free_hand(pl: &Handle, first: usize) -> Option<usize> {
    with(pl, |s| draw_hand(s, pl, first))
}
pub(super) fn take(pl: &Handle, id: [u64; 2], first: usize) -> bool {
    let kind = kind_of(&id);
    (FOOD..=ALCOHOL).contains(&kind)
        && with(pl, |s| draw_choice(s, pl, id, kind, first, true) == DrawResult::Done)
}
/// The food or drink in a hand put away (the wheel's group disc pressed while something of the group is held).
pub(super) fn stow(pl: &Handle, side: usize) {
    with(pl, |s| put_away(s, side.min(1), "put away on the wheel"));
}
/// The holster's question (holster.rs grip_owned_elsewhere): a thing of ours is in that hand, its grip is not a draw.
pub(super) fn hand_owns_grip(left: bool) -> bool {
    let Ok(g) = STATE.try_lock() else { return false };
    g.as_ref().is_some_and(|s| s.held[usize::from(!left)].is_some() || occupied(s,usize::from(!left)) || s.input.nearby[usize::from(!left)])
}

/// Called from other mechanics without taking a second blocking lock.
pub(super) fn occupied_hand(side: usize, any_medical: bool) -> bool {
    let Ok(g) = STATE.try_lock() else { return true };
    g.as_ref().is_some_and(|s| s.held[side].is_some() || occupied(s,side)
        || (any_medical && s.held.iter().flatten().any(|h| h.kind == HEAL)))
}
