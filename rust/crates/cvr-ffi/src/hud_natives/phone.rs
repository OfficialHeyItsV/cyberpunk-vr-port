//! HUD-05: THE PHONE IN THE RIGHT HAND, CROPPED TO ITS SCREENS -- the HUD natives' half (our fork's
//! include/Runtimes/HudClean.hpp: ViewFor, CurrentPhoneView, PanelCrop, PhonePartFor, PhoneTakes, PhoneGivesUp,
//! PhoneBounds, SteadyPhoneBounds, CarListState, HandListHeight; src/Natives/HudPanel.cpp: PhoneRestore, PhoneLeaves,
//! PhoneScreen, TreeDump, the RootPhone upkeep, the Phone channel's snapshot, and VRHudPhoneState, VRHudCarList,
//! VRHudHandListScale and VRHudCarListState, which mechanics/hud_panel.rs calls as Rust now: 0.2.5.9 runs no Lua).
//!
//! WHAT THE PHONE IS DOING comes from the game's own list of active phone elements (UI_ComDevice.ActivatePhoneElements,
//! one bit each, with ContactsActive), reported ten times a second by mechanics/hud_panel.rs. Contacts and messages are
//! the phone's screens; a call or a notification keeps the usual projection; with nothing up, all that is left of the
//! phone is its tiny button, which the clean HUD does not draw. If the report stops, the phone is left as the game has
//! it.
//!
//! THE PHONE, AND ONLY THE PHONE. While the clean HUD is on, xr_hud_phone_hand says "Right hand" and a screen is up,
//! the phone root that holds the screens' slots (contact_list_slot) takes them -- it alone gives them up, when it hides
//! or the screens close (there are two phone roots, the old controller's beside the new one's). What is drawn inside its
//! two screen slots, and a list of the game's handed over (the car list, the radio list), is measured every frame from
//! the widgets themselves; everything else in its window (the red wash, darkFiller, the call and button slots) is taken
//! out of the picture by visibility, which no animation of the game's writes; and the window's crop (its
//! inkHudEntryInfo) is set around the screens. new_phone's slot then goes to the PHONE channel, its canvas the crop
//! alone, shown in the right hand (cvr-xr hud_quad.rs phone_place). As the screens close, the root hides, or the clean
//! HUD or the setting goes off, every widget hidden is shown again and the crop's start given back. "In front", and the
//! clean HUD off, leave the phone as 0.2.5.9 shows it.
use super::*;
use cvr_host::log;
use std::sync::MutexGuard;

// ---- what the phone is doing (clean::ViewFor, ReportPhone, CurrentPhoneView)
pub(crate) const CALL: u32 = 1;
pub(crate) const INCOMING: u32 = 2;
pub(crate) const CONTACTS: u32 = 4;
pub(crate) const MESSAGES: u32 = 8;
pub(crate) const NOTIFICATIONS: u32 = 16;
/// kPhoneCarList: a list of the game's in the phone's window (mechanics/hud_panel.rs), one more of the phone's screens;
/// a bit the game's own elements never use.
pub(crate) const CAR_LIST: u32 = 1 << 20;
/// A drawn rectangle this large in a list is its popup's vignette or dimming, not the list (design units).
const CAR_BACKDROP: [f32; 2] = [1700.0, 950.0];
/// The list counts as drawn by the hand within this of its last measure (CarListState's 2).
const CAR_DRAWN_MS: u64 = 300;
/// A report older than this leaves the phone as the game has it.
const REPORT_MS: u64 = 1500;
/// HandListHeight: the car list as it was found right, 22 cm for its 870 units; a list is between LEAST and MOST high.
const HAND_LIST_SCALE: f32 = 0.22 / 870.0;
const HAND_LIST_LEAST: f32 = 0.12;
const HAND_LIST_MOST: f32 = 0.60;
const CONTACT_LIST_SLOT: u64 = CName::hashed("contact_list_slot").0;
const SMS_MESSENGER_SLOT: u64 = CName::hashed("sms_messenger_slot").0;
const VIGNETTE: u64 = CName::hashed("vignette").0;
const DARK_FILLER: u64 = CName::hashed("darkFiller").0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum View {
    Usual,
    Idle,
    Screen,
}
pub(crate) fn view_for(elements: u32, reported: bool) -> View {
    if !reported {
        return View::Usual;
    }
    if elements & (CONTACTS | MESSAGES | CAR_LIST) != 0 {
        return View::Screen;
    }
    if elements & (CALL | INCOMING | NOTIFICATIONS) != 0 {
        return View::Usual;
    }
    View::Idle
}
static ELEMENTS: AtomicU32 = AtomicU32::new(0);
static REPORTED_MS: AtomicU64 = AtomicU64::new(0);
fn now_ms() -> u64 {
    // SAFETY: a plain Win32 query.
    unsafe { GetTickCount64() }
}
/// VRHudPhoneState's work: the game's active phone elements, as mechanics/hud_panel.rs read them.
pub(crate) fn report(elements: u32) {
    ELEMENTS.store(elements, Relaxed);
    REPORTED_MS.store(now_ms(), Release);
}
/// clean::CurrentPhoneView.
pub(crate) fn current_view(now: u64) -> View {
    let at = REPORTED_MS.load(Acquire);
    view_for(ELEMENTS.load(Relaxed), at != 0 && now >= at && now - at < REPORT_MS)
}
/// The phone's screens wanted in the right hand now: the clean HUD on, "Right hand", a screen up.
pub(super) fn screen_wanted() -> bool {
    cvr_settings::hud_layout::hud_clean() != 0
        && cvr_settings::hud_layout::phone_hand() != 0
        && current_view(now_ms()) == View::Screen
}

// ---- the crop (clean::PhoneBounds, SteadyPhoneBounds, PanelCrop, PhonePartFor, PhoneTakes, PhoneGivesUp)
/// The rectangle around everything drawn in the phone's screens.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Bounds {
    valid: bool,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}
const NO_BOUNDS: Bounds = Bounds { valid: false, x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 };
impl Bounds {
    /// A drawn widget's rectangle. Art as large as the window is a backdrop (or as large as `backdrop`, where that is
    /// given), and a rectangle from nowhere is not the phone.
    fn add(&mut self, x: f32, y: f32, w: f32, h: f32, window: [f32; 2], backdrop: [f32; 2]) {
        if !x.is_finite() || !y.is_finite() || !(w > 0.0) || !(h > 0.0) || !w.is_finite() || !h.is_finite() {
            return;
        }
        let wide = if backdrop[0] > 0.0 { backdrop[0] } else { window[0] * 0.6 };
        let high = if backdrop[1] > 0.0 { backdrop[1] } else { window[1] * 0.6 };
        if w >= wide && h >= high {
            return;
        }
        if x + w <= 0.0 || y + h <= 0.0 || x >= window[0] || y >= window[1] {
            return;
        }
        if !self.valid {
            *self = Bounds { valid: true, x0: x, y0: y, x1: x + w, y1: y + h };
            return;
        }
        self.x0 = cmin(self.x0, x);
        self.y0 = cmin(self.y0, y);
        self.x1 = cmax(self.x1, x + w);
        self.y1 = cmax(self.y1, y + h);
    }
    fn join(&mut self, other: &Bounds) {
        if !other.valid {
            return;
        }
        if !self.valid {
            *self = *other;
            return;
        }
        self.x0 = cmin(self.x0, other.x0);
        self.y0 = cmin(self.y0, other.y0);
        self.x1 = cmax(self.x1, other.x1);
        self.y1 = cmax(self.y1, other.y1);
    }
    fn usable(&self) -> bool {
        self.valid && self.x1 - self.x0 > 64.0 && self.y1 - self.y0 > 64.0
    }
}
/// The crop does not follow every pixel of an animation: it stays until the content leaves it or has shrunk well
/// inside it.
fn steady(kept: Bounds, now: Bounds, slack: f32) -> Bounds {
    if !now.usable() {
        return NO_BOUNDS;
    }
    if !kept.usable() {
        return now;
    }
    let outside = now.x0 < kept.x0 || now.y0 < kept.y0 || now.x1 > kept.x1 || now.y1 > kept.y1;
    let shrunk = now.x0 > kept.x0 + slack || now.y0 > kept.y0 + slack || now.x1 < kept.x1 - slack || now.y1 < kept.y1 - slack;
    if outside || shrunk {
        now
    } else {
        kept
    }
}
/// The crop around the phone's own panels, inside the window.
fn panel_crop(b: &Bounds, window: [f32; 2], margin: f32) -> Rect {
    let x = cmax(0.0, (b.x0 - margin).floor());
    let y = cmax(0.0, (b.y0 - margin).floor());
    Rect { x, y, width: cmin(window[0] - x, (b.x1 + margin).ceil() - x), height: cmin(window[1] - y, (b.y1 + margin).ceil() - y) }
}
/// What is the phone in its window: its root (new_phone.inkwidget, 3840x2160) holds empty slots the game fills -- the
/// contact list and the open message beside the call, notification and button slots -- and two full-screen children,
/// the red wash and darkFiller, that bg_show fades in behind the list.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Screen,
    Backdrop,
    Other,
}
fn part_for(name: u64) -> Part {
    if name == CONTACT_LIST_SLOT || name == SMS_MESSENGER_SLOT {
        Part::Screen
    } else if name == VIGNETTE || name == DARK_FILLER {
        Part::Backdrop
    } else {
        Part::Other
    }
}
/// Which of the phone's roots has the screens: the one that holds the slots, and it alone gives them up.
fn takes(is_owner: bool, owned: bool, has_slots: bool) -> bool {
    is_owner || (!owned && has_slots)
}
fn gives_up(is_owner: bool, active: bool, screen: bool) -> bool {
    is_owner && (!active || !screen)
}
/// clean::HandListHeight: a list in the hand is as high as what it holds, at the scale it was handed over with.
pub(crate) fn hand_list_height(crop_units: f32, metres_per_unit: f32) -> f32 {
    let scale = if metres_per_unit > 1e-5 && metres_per_unit < 1e-2 { metres_per_unit } else { HAND_LIST_SCALE };
    let height = (crop_units + 32.0) * scale;
    if height < HAND_LIST_LEAST {
        HAND_LIST_LEAST
    } else if height > HAND_LIST_MOST {
        HAND_LIST_MOST
    } else {
        height
    }
}
/// clean::CarListState: 0 no list handed over, 1 handed over but not drawn, 2 drawn within CAR_DRAWN_MS.
fn car_list_state_at(handed: bool, drawn_ms: u64, now: u64) -> i32 {
    if !handed {
        return 0;
    }
    if drawn_ms != 0 && now >= drawn_ms && now - drawn_ms < CAR_DRAWN_MS {
        2
    } else {
        1
    }
}

// ---- the phone's state in the HUD natives (HudPanel.cpp phoneCrop, phoneHidden, phoneOwner, carList*)
struct Phone {
    crop: Bounds,
    hidden: Vec<Handle>,
    /// The root whose screens are up, its crop's info, and that info's offset before the crop (given back).
    owner: usize,
    owner_root: Handle,
    owner_info: Handle,
    owner_offset: [f32; 2],
    /// A list of the game's handed over, its scale (metres for a unit), whether the crop is the list's, when it was
    /// handed over, first and last drawn, and its tree written to the log.
    car: WeakHandle,
    car_scale: f32,
    car_is_crop: bool,
    car_set_ms: u64,
    car_first_drawn_ms: u64,
    car_drawn_ms: u64,
    car_told: bool,
    car_said: bool,
    car_said_ms: u64,
    said_ms: u64,
}
// SAFETY: the engine's refcounted handles, used on the game thread under PHONE's lock.
unsafe impl Send for Phone {}
static PHONE: Mutex<Phone> = Mutex::new(Phone {
    crop: NO_BOUNDS,
    hidden: Vec::new(),
    owner: 0,
    owner_root: Handle::null(),
    owner_info: Handle::null(),
    owner_offset: [0.0; 2],
    car: WeakHandle::null(),
    car_scale: HAND_LIST_SCALE,
    car_is_crop: false,
    car_set_ms: 0,
    car_first_drawn_ms: 0,
    car_drawn_ms: 0,
    car_told: false,
    car_said: false,
    car_said_ms: 0,
    said_ms: 0,
});
/// A list taken back while PHONE was held (set_car_list(None) from a hook inside the upkeep): forgotten at the next lock.
static CAR_FORGET: AtomicBool = AtomicBool::new(false);
fn phone() -> MutexGuard<'static, Phone> {
    let mut p = PHONE.lock().unwrap_or_else(|e| e.into_inner());
    if CAR_FORGET.swap(false, Relaxed) {
        p.car = WeakHandle::null();
    }
    p
}
fn try_phone() -> Option<MutexGuard<'static, Phone>> {
    let mut p = match PHONE.try_lock() {
        Ok(p) => p,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => return None,
    };
    if CAR_FORGET.swap(false, Relaxed) {
        p.car = WeakHandle::null();
    }
    Some(p)
}

/// SetWidgetVisible: the widget's own SetVisible through RTTI, else its field.
fn set_widget_visible(widget: usize, visible: bool) -> bool {
    if let Some(f) = class_of(widget).and_then(|c| c.function(CName::hashed("SetVisible"))) {
        if f.params.len() == 1 {
            let mut v = visible;
            let mut args = [StackType { ty: core::ptr::null(), value: &mut v as *mut bool as *mut c_void }];
            // SAFETY: the widget's own function, its one argument in place.
            if unsafe { execute(widget, f, core::ptr::null_mut(), &mut args) } {
                return true;
            }
        }
    }
    // SAFETY: a live widget.
    unsafe { set(widget, WIDGET_VISIBLE, visible) };
    false
}
/// A compound widget with its children's list (HudPanel.cpp ChildrenOf's non-null).
fn compound(widget: usize) -> bool {
    // SAFETY: a live compound's field.
    is_a(widget, "inkCompoundWidget") && unsafe { at::<usize>(widget, COMPOUND_CHILDREN) } != 0
}
/// PhoneRestore: every widget hidden shown again, the crop's start given back, the list's height forgotten.
fn restore(s: &mut State, p: &mut Phone) {
    let hidden = core::mem::take(&mut p.hidden);
    for widget in &hidden {
        if !widget.is_null() {
            set_widget_visible(widget.instance as usize, true);
            repaint(s, widget);
        }
    }
    if !hidden.is_empty() || p.crop.valid {
        cvr_host::vlog!("[hud-panel] phone: screens closed, {} widgets shown again\n", hidden.len());
    }
    p.crop = NO_BOUNDS;
    let info = p.owner_info.instance as usize;
    // SAFETY: the live inkHudEntryInfo, held.
    if info != 0 && unsafe { at::<[f32; 2]>(info, INFO_OFFSET) } != p.owner_offset {
        // SAFETY: as above.
        unsafe { set(info, INFO_OFFSET, p.owner_offset) };
        let root = p.owner_root.clone();
        repaint(s, &root);
    }
    p.owner = 0;
    p.owner_root = Handle::null();
    p.owner_info = Handle::null();
    p.car_is_crop = false;
    cvr_xr::hud_hands::phone_place::set_hand_list_height(0.0);
}
/// PhoneLeaves: everything drawn under one widget. A list that scrolls is its own window onto its rows, so it counts as
/// itself.
#[allow(clippy::too_many_arguments)]
fn leaves(parent: usize, ox: f32, oy: f32, window: [f32; 2], depth: u32, out: &mut Bounds, count: &mut i32, backdrop: [f32; 2]) {
    if depth > 24 || !compound(parent) {
        return;
    }
    // SAFETY: a live compound's children, unchanged during the walk.
    for c in unsafe { children(parent) } {
        let child = c[0];
        if child == 0 || !active(child) {
            continue;
        }
        // SAFETY: the child's handle in the list.
        let handle = unsafe { handle_at(c.as_ptr() as usize, 0) };
        let p = child_position(parent, &handle);
        let size = child_size(parent, &handle);
        if !within(p[0]) || !within(p[1]) {
            continue;
        }
        // SAFETY: a live widget.
        let t = unsafe { at::<[f32; 2]>(child, WIDGET_TRANSLATION) };
        let (x, y) = (ox + p[0] + t[0], oy + p[1] + t[1]);
        if !is_a(child, "inkScrollAreaWidget") && compound(child) {
            leaves(child, x, y, window, depth + 1, out, count, backdrop);
            continue;
        }
        if !within(size[0]) || !within(size[1]) {
            continue;
        }
        out.add(x, y, size[0], size[1], window, backdrop);
        *count += 1;
    }
}
/// TreeDump: a list's widgets as the game built them, for the log (name, class, place, size, what hides or dims each),
/// so the next change to how a list is read is made from what is there.
fn tree_dump(parent: usize, ox: f32, oy: f32, depth: usize, lines: &mut u32, most: u32) {
    if depth > 7 || !compound(parent) {
        return;
    }
    // SAFETY: as in leaves.
    for c in unsafe { children(parent) } {
        let child = c[0];
        if child == 0 {
            continue;
        }
        if *lines >= most {
            return;
        }
        // SAFETY: as in leaves.
        let handle = unsafe { handle_at(c.as_ptr() as usize, 0) };
        let p = child_position(parent, &handle);
        let size = child_size(parent, &handle);
        // SAFETY: a live widget's fields.
        let (t, name, alpha) = unsafe { (at::<[f32; 2]>(child, WIDGET_TRANSLATION), at::<u64>(child, WIDGET_NAME), at::<[f32; 4]>(child, WIDGET_TINT)[3]) };
        let (x, y) = (ox + p[0] + t[0], oy + p[1] + t[1]);
        let class = class_of(child).map_or("-", |k| k.class_name().text());
        let name = CName(name).text();
        cvr_host::vlog!(
            "[hud-panel] hand list tree: {:indent$}{} <{}> at ({x:.0} {y:.0}) {:.0}x{:.0} vis={} op={:.2} tint={:.2}\n",
            "",
            if name.is_empty() { "-" } else { name },
            class,
            size[0],
            size[1],
            widget_visible(child) as i32,
            widget_opacity(child),
            alpha,
            indent = depth * 2
        );
        *lines += 1;
        if active(child) {
            tree_dump(child, x, y, depth + 1, lines, most);
        }
    }
}
/// PhoneScreen: the phone's screens measured, everything else in its window out of the picture.
fn screen(s: &mut State, p: &mut Phone, root: usize, size: [f32; 2]) {
    if !compound(root) {
        p.crop = NO_BOUNDS;
        return;
    }
    let (mut now, mut car) = (NO_BOUNDS, NO_BOUNDS);
    let (mut count, mut screens) = (0i32, 0i32);
    let car_widget = p.car.lock();
    let car_at = car_widget.instance as usize;
    let tick = now_ms();
    // SAFETY: the root's children, unchanged during the walk.
    for c in unsafe { children(root) } {
        let child = c[0];
        if child == 0 {
            continue;
        }
        let is_car = car_at != 0 && child == car_at;
        // SAFETY: a live widget.
        let part = if is_car { Part::Screen } else { part_for(unsafe { at::<u64>(child, WIDGET_NAME) }) };
        // SAFETY: the child's handle in the list.
        let handle = unsafe { handle_at(c.as_ptr() as usize, 0) };
        if part != Part::Screen {
            if !widget_visible(child) {
                continue;
            }
            set_widget_visible(child, false);
            repaint(s, &handle);
            p.hidden.push(handle);
            continue;
        }
        screens += 1;
        if !active(child) {
            continue;
        }
        let at_root = child_position(root, &handle);
        if !within(at_root[0]) || !within(at_root[1]) {
            continue;
        }
        // SAFETY: a live widget.
        let t = unsafe { at::<[f32; 2]>(child, WIDGET_TRANSLATION) };
        let (x, y) = (at_root[0] + t[0], at_root[1] + t[1]);
        if is_car {
            // The popup's vignette and dimming are as large as a screen: they are no part of the list's rectangle.
            leaves(child, x, y, size, 0, &mut car, &mut count, CAR_BACKDROP);
            now.join(&car);
            let settled = p.car_first_drawn_ms != 0;
            if !p.car_told && (if settled { tick.saturating_sub(p.car_first_drawn_ms) > 600 } else { tick.saturating_sub(p.car_set_ms) > 800 }) {
                p.car_told = true;
                // LOG-02 (r101): the list's tree, and the phone's lines below, only with the launcher's DEBUG
                if cvr_host::log::verbose() {
                    log!(
                        "[hud-panel] hand list tree ({}; in the phone's window at ({x:.0} {y:.0}), the window {:.0}x{:.0}):\n",
                        if settled { "settled" } else { "never drawn" },
                        size[0],
                        size[1]
                    );
                    let mut lines = 0;
                    tree_dump(child, x, y, 0, &mut lines, 140);
                }
            }
        } else {
            leaves(child, x, y, size, 0, &mut now, &mut count, [0.0; 2]);
        }
    }
    let (had, kept) = (p.crop.valid, p.crop);
    p.crop = steady(p.crop, now, 96.0);
    let drawn = car.usable() && p.crop.valid;
    if drawn {
        p.car_drawn_ms = tick;
        if p.car_first_drawn_ms == 0 {
            p.car_first_drawn_ms = tick;
        }
    }
    p.car_is_crop = drawn;
    if car_at != 0 && (drawn != p.car_said || tick.saturating_sub(p.car_said_ms) > 5000) {
        (p.car_said, p.car_said_ms) = (drawn, tick);
        cvr_host::vlog!(
            "[hud-panel] hand list: in the phone's window, drawn={}, its rectangle ({:.0} {:.0})-({:.0} {:.0}), active={}\n",
            drawn as i32,
            car.x0,
            car.y0,
            car.x1,
            car.y1,
            active(car_at) as i32
        );
    }
    if car_at == 0 {
        p.car_said = false;
    }
    let changed = had != p.crop.valid || kept.x0 != p.crop.x0 || kept.y0 != p.crop.y0 || kept.x1 != p.crop.x1 || kept.y1 != p.crop.y1;
    if (changed && tick.saturating_sub(p.said_ms) > 250) || tick.saturating_sub(p.said_ms) > 10000 {
        p.said_ms = tick;
        cvr_host::vlog!(
            "[hud-panel] phone: screens={screens} drawn={count} measured=({:.0} {:.0})-({:.0} {:.0}) crop={} ({:.0} {:.0})-({:.0} {:.0}) window={:.0}x{:.0} hidden={}\n",
            now.x0,
            now.y0,
            now.x1,
            now.y1,
            p.crop.valid as i32,
            p.crop.x0,
            p.crop.y0,
            p.crop.x1,
            p.crop.y1,
            size[0],
            size[1],
            p.hidden.len()
        );
    }
}

// ---- in the roots' upkeep (upkeep_roots)
/// A phone root as the upkeep reaches it, before its hidden test: the owner gives the screens up when it is hidden or
/// they are no longer wanted.
pub(super) fn root_seen(s: &mut State, root: usize, is_active: bool, wanted: bool) {
    let mut p = phone();
    if gives_up(p.owner == root, is_active, wanted) {
        restore(s, &mut p);
    }
}
/// A visible phone root while the screens are wanted: it takes them when it holds their slots (or has them already),
/// and its crop is around them -- None until they are measured (the window's crop then stays as it was).
pub(super) fn root_crop(s: &mut State, r: &UpkeepRoot, root: usize, size: [f32; 2]) -> Option<Rect> {
    let mut p = phone();
    if !takes(p.owner == root, p.owner != 0, !child_named(root, CName(CONTACT_LIST_SLOT)).is_null()) {
        return None;
    }
    if p.owner != root {
        p.owner = root;
        p.owner_root = r.root.clone();
        p.owner_info = r.info.clone();
        // SAFETY: the live inkHudEntryInfo, held by the root's entry.
        p.owner_offset = unsafe { at::<[f32; 2]>(r.info.instance as usize, INFO_OFFSET) };
    }
    screen(s, &mut p, root, size);
    p.crop.valid.then(|| panel_crop(&p.crop, size, 16.0))
}
/// Whether this root's crop is the phone's: its offset is then written, as the scanner's is.
pub(super) fn owns(root: usize) -> bool {
    root != 0 && phone().owner == root
}
/// After the roots: the screens given back when their root is gone, or the clean HUD or the setting went off.
pub(super) fn roots_done(s: &mut State, roots: &[UpkeepRoot]) {
    let mut p = phone();
    if p.owner == 0 {
        return;
    }
    let there = roots.iter().any(|r| r.root.instance as usize == p.owner);
    if !there || cvr_settings::hud_layout::hud_clean() == 0 || cvr_settings::hud_layout::phone_hand() == 0 {
        restore(s, &mut p);
    }
}

// ---- in the slots' walk (panel_update_untimed)
/// The phone's screens are in the right hand this frame: its root took them in the upkeep.
pub(super) fn in_hand() -> bool {
    phone().owner != 0
}
/// The PHONE channel's canvas: the crop alone (the texture holds it in its top-left corner), and whether there is a
/// phone to show -- none until its screens are measured, never the whole window in the hand. A list of the game's is
/// shown as high as what it holds, at its own scale (published for the quad); the phone's own screens at the phone's.
pub(super) fn canvas(design_scale: f32, texture: [u32; 2]) -> ([u32; 2], [u32; 2], bool) {
    let p = phone();
    let (tw, th) = (texture[0].clamp(32, 4096), texture[1].clamp(32, 4096));
    let mut size = [tw, th];
    if p.crop.valid && design_scale > 0.01 {
        size[0] = (((p.crop.x1 - p.crop.x0 + 32.0) * design_scale).ceil() as u32).clamp(32, tw);
        size[1] = (((p.crop.y1 - p.crop.y0 + 32.0) * design_scale).ceil() as u32).clamp(32, th);
    }
    let list = if p.car_is_crop && p.crop.valid { hand_list_height(p.crop.y1 - p.crop.y0, p.car_scale) } else { 0.0 };
    cvr_xr::hud_hands::phone_place::set_hand_list_height(list);
    (size, [tw, th], p.crop.valid)
}

// ---- for mechanics/hud_panel.rs (the script's natives as Rust)
/// VRHudCarList's work: a list's popup handed over before it is moved into the phone's window (Some), or taken back
/// (None); true when the hand will show it (the clean HUD on, "Right hand").
pub(crate) fn set_car_list(widget: Option<&Handle>) -> bool {
    let Some(mut p) = try_phone() else {
        if widget.is_none() {
            CAR_FORGET.store(true, Relaxed);
        }
        return false;
    };
    p.car = widget.map_or(WeakHandle::null(), WeakHandle::from_handle);
    p.car_drawn_ms = 0;
    p.car_first_drawn_ms = 0;
    p.car_set_ms = now_ms();
    p.car_told = false;
    p.car_scale = HAND_LIST_SCALE; // until another is named (set_hand_list_scale)
    widget.is_some_and(|w| !w.is_null())
        && cvr_settings::hud_layout::hud_clean() != 0
        && cvr_settings::hud_layout::phone_hand() != 0
}
/// VRHudHandListScale's work: the scale the list handed over is shown at in the hand, metres for one of its units.
pub(crate) fn set_hand_list_scale(scale: f32) {
    if let Some(mut p) = try_phone() {
        p.car_scale = if scale.is_finite() && scale > 1e-5 && scale < 1e-2 { scale } else { HAND_LIST_SCALE };
    }
}
/// VRHudCarListState's work: 0 no list handed over, 1 handed over but not drawn, 2 drawn by the hand just now.
pub(crate) fn car_list_state() -> i32 {
    match try_phone() {
        Some(p) => car_list_state_at(!p.car.alive_instance().is_null(), p.car_drawn_ms, now_ms()),
        None => 1,
    }
}
