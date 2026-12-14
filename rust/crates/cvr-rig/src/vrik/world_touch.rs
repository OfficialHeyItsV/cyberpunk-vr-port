//! Physical contacts on the game's own world screens (formerly src/Natives/WorldTouch.cpp): the game's mesh/UV picker
//! answers where a fingertip meets a screen -- mesh-bound curved displays included -- rather than an assumed rectangle
//! or the gaze. Only the world-screen picker's call to the triangle leaf (0x29EFD49 -> 0x20FB94) is redirected, through
//! src/Hooks/WorldTouchTriangleThunk.asm: the leaf has a stronger-than-Win64 register contract, the thunk keeps all of
//! its outputs and hands the hit point to `CvrWorldTouchTriangleAfter`. The registration stays in
//! src/Natives/WorldTouch.cpp.
use core::cell::Cell;
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use cvr_engine::code::{image_base, read_bytes};
use red4ext_abi::cname::CName;
use red4ext_abi::dynarray::DynArray;
use red4ext_abi::handle::{Handle, WeakHandle};
use red4ext_abi::rtti::object_class;
use red4ext_abi::stack::StackFrame;

type Vector4 = [f32; 4];

extern "C" {
    static g_menuModeValue: i32;
    fn cvr_cpp_vrmenu_captures_buttons() -> bool;
    fn cvr_cpp_vrui_captures_input() -> bool;
    fn cvr_cpp_vrmenu_finger_world(side: i32, world: *mut f32) -> bool;
    fn CvrWorldTouchTriangleThunk();
}
#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(address: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: *mut c_void, address: *const c_void, size: usize) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
}

/// The triangle leaf the thunk calls (its EXTERN).
#[no_mangle]
pub static mut CvrWorldTouchTriangleOriginal: usize = 0;

const TRIANGLE: usize = 0x20FB94;
const MESH_PICK: usize = 0x29EF804;
const PLANE_PICK: usize = 0x29F006C;
const PICKER_CALL: usize = 0x29EFD49;
/// Verified in the 2.5 database matching the installed executable.
const TRIANGLE_PROLOGUE: [u8; 13] = [0x40, 0x55, 0x48, 0x8B, 0xEC, 0x48, 0x83, 0xEC, 0x40, 0x48, 0x8B, 0x45, 0x30];
const MESH_PROLOGUE: [u8; 11] = [0x48, 0x8B, 0xC4, 0x4C, 0x89, 0x48, 0x20, 0x4C, 0x89, 0x40, 0x18];
const PLANE_PROLOGUE: [u8; 15] = [0x48, 0x8B, 0xC4, 0x48, 0x89, 0x58, 0x18, 0x48, 0x89, 0x70, 0x20, 0x48, 0x89, 0x48, 0x08];

/// ink::Widget (RED4ext.SDK inkWidget.hpp) and ent::IComponent::owner.
const WIDGET_PARENT: usize = 0x168;
const WIDGET_OPACITY: usize = 0x1F0;
const WIDGET_VISIBLE: usize = 0x1F8;
const COMPONENT_OWNER: usize = 0x50;
/// CMP-06 (r106): what the mesh picker itself reads (exe 0x29EF804, the 2.5 build): the world widget component's
/// bound mesh component (a weak reference), its own picking limit and the flag for it, its mesh hit surface's flag
/// and data, the data's positions (an array: the pointer, the capacity, the count); and the window's render scale and
/// size, from which it makes the record's cursor and local.
const SCREEN_BOUND: usize = 0x210;
/// CMP-07 (r106): the component's window object; the pickers turn it into a handle by its weak self reference
/// (exe 0x29EFED9 / 0x29F02D2 and 0x311060) and read the window's size from it.
const SCREEN_WINDOW: usize = 0x140;
const SELF_REFERENCE: usize = 0x8;
const SCREEN_LIMIT: usize = 0x378;
const SCREEN_LIMIT_ON: usize = 0x37C;
const SCREEN_SHAPED: usize = 0x37E;
const SCREEN_SHAPE: usize = 0x388;
const SHAPE_POSITIONS: usize = 0x50;
const WINDOW_SCALE: usize = 0xC0;
const WINDOW_SIZE: usize = 0x198;

/// The world-widget hit record (see keypad.rs).
#[repr(C)]
#[derive(Default)]
struct WorldHit {
    window: WeakHandle,
    component: WeakHandle,
    local: [f32; 2],
    cursor: [f32; 2],
    screen: [f32; 2],
}
const _: () = assert!(core::mem::size_of::<WorldHit>() == 56);
#[repr(C)]
struct Ray {
    origin: [f32; 3],
    direction: [f32; 3],
}
#[repr(C)]
#[derive(Default)]
struct Contact {
    hit: bool,
    point: Vector4,
}
/// The pickers return a C++ bool: only its low byte is defined.
type PickFn = unsafe extern "C" fn(*mut c_void, *const Handle, *const Ray, *mut WorldHit, *mut bool) -> u8;

static MESH: AtomicUsize = AtomicUsize::new(0);
static PLANE: AtomicUsize = AtomicUsize::new(0);
static READY: AtomicBool = AtomicBool::new(false);
thread_local! {
    static QUERY_CONTACT: Cell<*mut Contact> = const { Cell::new(core::ptr::null_mut()) };
}

fn matches(at: usize, want: &[u8]) -> bool {
    let mut got = vec![0u8; want.len()];
    read_bytes(at, &mut got) && got == want
}

/// Points the picker's call at a relay within rel32 reach that jumps to the thunk.
#[no_mangle]
pub unsafe extern "C" fn cvr_hook_world_touch_install() -> bool {
    if !cvr_engine::game_build::supported() || cvr_engine::game_build::overridden() {
        return false;
    }
    let base = image_base();
    if !matches(base + TRIANGLE, &TRIANGLE_PROLOGUE) || !matches(base + MESH_PICK, &MESH_PROLOGUE) || !matches(base + PLANE_PICK, &PLANE_PROLOGUE) {
        return false;
    }
    // Patch ONLY the world-screen picker's call.
    let site = base + PICKER_CALL;
    let mut call = [0u8; 5];
    if !read_bytes(site, &mut call) || call[0] != 0xE8 {
        return false;
    }
    let rel = i32::from_le_bytes([call[1], call[2], call[3], call[4]]);
    if (site as i64 + 5 + rel as i64) as usize != base + TRIANGLE {
        return false;
    }
    let Some(relay) = cvr_engine::trampoline::allocate(site, 14) else {
        return false;
    };
    let delta = relay as i64 - (site as i64 + 5);
    if delta < i32::MIN as i64 || delta > i32::MAX as i64 {
        return false;
    }
    // jmp [rip+0] / the thunk.
    let mut jump = [0u8; 14];
    jump[..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
    jump[6..].copy_from_slice(&(CvrWorldTouchTriangleThunk as *const () as u64).to_le_bytes());
    core::ptr::copy_nonoverlapping(jump.as_ptr(), relay as *mut u8, jump.len());
    FlushInstructionCache(GetCurrentProcess(), relay as *const c_void, jump.len());
    let mut old = 0u32;
    if VirtualProtect(site as *mut c_void, 5, 0x40, &mut old) == 0 {
        return false;
    }
    CvrWorldTouchTriangleOriginal = base + TRIANGLE;
    core::ptr::copy_nonoverlapping((delta as i32).to_le_bytes().as_ptr(), (site + 1) as *mut u8, 4);
    FlushInstructionCache(GetCurrentProcess(), site as *const c_void, 5);
    let mut ignored = 0u32;
    VirtualProtect(site as *mut c_void, 5, old, &mut ignored);
    MESH.store(base + MESH_PICK, Ordering::Relaxed);
    PLANE.store(base + PLANE_PICK, Ordering::Relaxed);
    READY.store(true, Ordering::Release);
    true
}

/// Called by the thunk after the leaf with its full result register (only the low byte is the bool) and its hit.
#[no_mangle]
pub unsafe extern "C" fn CvrWorldTouchTriangleAfter(found: usize, hit: *const Vector4) {
    let contact = QUERY_CONTACT.with(|c| c.get());
    if found as u8 != 0 && !contact.is_null() {
        (*contact).hit = true;
        (*contact).point = *hit;
    }
}

unsafe fn at<T: Copy>(object: *const c_void, offset: usize) -> T {
    core::ptr::read_unaligned((object as *const u8).add(offset) as *const T)
}
/// The widget and every parent up to the root are visible and not transparent.
unsafe fn visible(widget: &Handle) -> bool {
    let mut current = widget.clone();
    let mut i = 0;
    while !current.is_null() && i < 32 {
        let w = current.instance as *const c_void;
        if !at::<bool>(w, WIDGET_VISIBLE) || at::<f32>(w, WIDGET_OPACITY) <= 0.0 {
            return false;
        }
        current = (*((w as *const u8).add(WIDGET_PARENT) as *const WeakHandle)).lock();
        i += 1;
    }
    current.is_null()
}
unsafe fn is_a(object: *const c_void, name: &str) -> bool {
    !object.is_null() && object_class(object).is_some_and(|c| c.is_a(CName::hashed(name)))
}
/// The mesh pick with this thread's contact published for the thunk, the previous one restored after.
unsafe fn mesh_pick(f: usize, component: &Handle, ray: &Ray, hit: &mut WorldHit, from_behind: &mut bool, contact: *mut Contact) -> bool {
    let previous = QUERY_CONTACT.with(|c| c.replace(contact));
    let found = core::mem::transmute::<usize, PickFn>(f)(core::ptr::null_mut(), component, ray, hit, from_behind) != 0;
    QUERY_CONTACT.with(|c| c.set(previous));
    found
}

/// VRWorldTouchPointer(component, centre, normal) -> array<Vector4>: the world widget component, its world centre and
/// outward unit normal (its current transform). Each hand: (native ink X, Y, signed metres in front of the REAL
/// screen, valid), followed by its contact point in world space. No click or button input is generated.
#[no_mangle]
pub unsafe extern "C" fn VRWorldTouchPointer(_this: *mut c_void, frame: *mut StackFrame, out: *mut DynArray<Vector4>, _unused: i64) {
    let mut component = Handle::null();
    let (mut centre, mut normal) = (Vector4::default(), Vector4::default());
    if let Some(frame) = frame.as_mut() {
        frame.get_parameter(&mut component);
        frame.get_parameter(&mut centre);
        frame.get_parameter(&mut normal);
        frame.finish_params();
    }
    let Some(out) = out.as_mut() else { return };
    out.clear();
    for v in pointer(&component, centre, normal) {
        out.push(v);
    }
}
/// VRWorldTouchPointer's work: per hand (ink X, Y, signed metres in front of the real screen, valid) and its contact
/// point in world space; empty when nothing may be touched.
///
/// # Safety
/// On the game's main thread; `component` is null or a live component's handle.
pub unsafe fn pointer(component: &Handle, centre: Vector4, mut normal: Vector4) -> Vec<Vector4> {
    let mut out = Vec::with_capacity(4);
    if !READY.load(Ordering::Acquire)
        || component.is_null()
        || core::ptr::read_volatile(&raw const g_menuModeValue) != 0
        || cvr_cpp_vrmenu_captures_buttons()
        || cvr_cpp_vrui_captures_input()
        || !is_a(component.instance, "WorldWidgetComponent")
    {
        return out;
    }
    let n = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if !n.is_finite() || n < 0.9 || n > 1.1 {
        return out;
    }
    normal[0] /= n;
    normal[1] /= n;
    normal[2] /= n;
    // Drop points have a recessed screen: their script uses a 10 cm approach press and 13 cm rearm. Keep ordinary
    // touch screens at the original reach.
    let owner = at::<*const c_void>(component.instance, COMPONENT_OWNER);
    let reach = if is_a(owner, "DropPoint") { 0.18f32 } else { 0.075 };
    let (mesh, plane) = (MESH.load(Ordering::Relaxed), PLANE.load(Ordering::Relaxed));
    for side in 0..2 {
        let mut sample: Vector4 = [-1.0, -1.0, 0.0, 0.0];
        let mut point = Vector4::default();
        let mut finger = [0f32; 3];
        if cvr_cpp_vrmenu_finger_world(side, finger.as_mut_ptr()) {
            // Limit the search in front of the finger. A far hit cannot activate a button.
            let ray = Ray {
                origin: [finger[0] + normal[0] * 0.08, finger[1] + normal[1] * 0.08, finger[2] + normal[2] * 0.08],
                direction: [-normal[0], -normal[1], -normal[2]],
            };
            let mut hit = WorldHit::default();
            let mut contact = Contact::default();
            let mut from_behind = false;
            let mut found = mesh_pick(mesh, component, &ray, &mut hit, &mut from_behind, &mut contact);
            if found && !contact.hit {
                found = false;
            }
            if !found && core::mem::transmute::<usize, PickFn>(plane)(core::ptr::null_mut(), component, &ray, &mut hit, &mut from_behind) != 0 {
                // The native planar fallback refuses components with a mesh hit surface.
                let d = (finger[0] - centre[0]) * normal[0] + (finger[1] - centre[1]) * normal[1] + (finger[2] - centre[2]) * normal[2];
                contact.point = [finger[0] - normal[0] * d, finger[1] - normal[1] * d, finger[2] - normal[2] * d, 1.0];
                found = true;
            }
            let window = hit.window.lock();
            if found && !window.is_null() && visible(&window) && hit.component.instance == component.instance {
                point = contact.point;
                let d = (finger[0] - point[0]) * normal[0] + (finger[1] - point[1]) * normal[1] + (finger[2] - point[2]) * normal[2];
                if (hit.local[0] + hit.local[1] + d).is_finite() && (-0.035..=reach).contains(&d) {
                    sample = [hit.local[0], hit.local[1], d, 1.0];
                }
            }
        }
        out.push(sample);
        out.push(point);
    }
    out
}

/// CMP-01 (r105): what ray_pick answers -- the game's own hit record for a ray (the window and the component by weak
/// reference, the cursor in the window's pixels, local = cursor x the window's render scale) and, from the mesh
/// picker, the contact point in the world (the planar picker gives none).
pub struct RayPick {
    pub window: WeakHandle,
    pub component: WeakHandle,
    pub local: [f32; 2],
    pub cursor: [f32; 2],
    pub point: Option<[f32; 3]>,
    /// CMP-06 (r106): the mesh picker made the record (the cursor is from the hit shape's uv); false: the planar one.
    pub mesh: bool,
    /// CMP-06 (r106): the picker was told the ray comes from behind, and mirrored the cursor's X.
    pub mirrored: bool,
    /// CMP-06 (r106): the window's size as the picker takes it for the cursor (cursor = (u x W, (1 - v) x H)) and its
    /// render scale (local = cursor x scale), read from the record's window as the picker reads them.
    pub size: [f32; 2],
    pub scale: [f32; 2],
}
/// CMP-01 (r105): where a ray (origin and direction in the world) meets the screen of `component`, by the game's own
/// pickers -- the calls `pointer` makes for a fingertip, here with the given ray, as the game's hit tester makes them
/// with the head's (0x24BD616 the mesh/UV picker, then 0x24BD638 the planar one for a screen with no mesh hit
/// surface). `from_behind` is the tester's own flag for a ray that goes along a custom face vector: the picker then
/// mirrors the cursor's X. None when the hook is not in, a menu or the VR UI has the input, the ray misses, the
/// record is another component's, or the window is not shown. The mesh picker itself refuses a hit farther along the
/// ray than 2.5 m (or the component's own limit).
///
/// # Safety
/// On the game's main thread; `component` is null or a live component's handle.
pub unsafe fn ray_pick(component: &Handle, origin: [f32; 3], direction: [f32; 3], from_behind: bool) -> Option<RayPick> {
    if !READY.load(Ordering::Acquire)
        || component.is_null()
        || core::ptr::read_volatile(&raw const g_menuModeValue) != 0
        || cvr_cpp_vrmenu_captures_buttons()
        || cvr_cpp_vrui_captures_input()
        || !is_a(component.instance, "WorldWidgetComponent")
    {
        return None;
    }
    let n = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
    if !(origin[0] + origin[1] + origin[2]).is_finite() || !n.is_finite() || n < 0.9 || n > 1.1 {
        return None;
    }
    let ray = Ray { origin, direction: [direction[0] / n, direction[1] / n, direction[2] / n] };
    let mut hit = WorldHit::default();
    let mut contact = Contact::default();
    let mut mirrored = from_behind;
    let mut found = mesh_pick(MESH.load(Ordering::Relaxed), component, &ray, &mut hit, &mut mirrored, &mut contact);
    if found && !contact.hit {
        found = false;
    }
    if !found {
        contact = Contact::default();
        if core::mem::transmute::<usize, PickFn>(PLANE.load(Ordering::Relaxed))(core::ptr::null_mut(), component, &ray, &mut hit, &mut mirrored) == 0 {
            return None;
        }
    }
    let window = hit.window.lock();
    if window.is_null() || !visible(&window) || hit.component.instance != component.instance {
        return None;
    }
    let p = contact.point;
    if !(hit.local[0] + hit.local[1] + hit.cursor[0] + hit.cursor[1]).is_finite() || (contact.hit && !(p[0] + p[1] + p[2]).is_finite()) {
        return None;
    }
    let w = window.instance as *const c_void;
    Some(RayPick {
        window: hit.window.clone(),
        component: hit.component.clone(),
        local: hit.local,
        cursor: hit.cursor,
        point: contact.hit.then_some([p[0], p[1], p[2]]),
        mesh: contact.hit,
        mirrored,
        size: cvr_input::pointer::window_size(at::<f32>(w, WINDOW_SIZE), at::<f32>(w, WINDOW_SIZE + 4)),
        scale: [at::<f32>(w, WINDOW_SCALE), at::<f32>(w, WINDOW_SCALE + 4)],
    })
}
/// CMP-01 (r105): whether ray_pick can answer at all: the picker's hook is in on this game build.
pub fn ray_pick_ready() -> bool {
    READY.load(Ordering::Acquire)
}

/// CMP-06 / CMP-07 (r106): what the computer pointer reads of a screen once a use.
pub struct ScreenShape {
    /// The screen has a mesh hit surface, by the mesh picker's own two tests (its flag and its data).
    pub shaped: bool,
    /// The hit shape's vertex count (0 without one).
    pub vertices: u32,
    /// The mesh the screen's picture is bound to: its resource path as the game hashes it (0: none bound, or its
    /// `mesh` is no path to read).
    pub mesh: u64,
    /// The bound component's class and the type of its `mesh` ("": none), for the log.
    pub bound: &'static str,
    pub mesh_type: &'static str,
    /// The screen's own picking limit in metres (0: none, the picker's 2.5 m).
    pub limit: f32,
    /// CMP-07 (r106): maxInteractionDistance as stored and its override flag, read as they are.
    pub max_distance: f32,
    pub max_override: bool,
    /// CMP-07 (r106): the window's size as the pickers take it (0 x 0: no window).
    pub window: [f32; 2],
    /// The game's menu mode (0 in gameplay): ray_pick answers nothing while it is not 0.
    pub menu_mode: i32,
}
/// CMP-06 (r106): the component a screen's picture is bound to -- the weak reference the mesh picker locks (exe
/// 0x29EF8A3-0x29EF8ED) for the mesh's place and scale; null without one, or while the picker's hook is not in.
///
/// # Safety
/// On the game's main thread; `component` is null or a live component's handle.
pub unsafe fn bound_mesh(component: &Handle) -> Handle {
    if !READY.load(Ordering::Acquire) || component.is_null() || !is_a(component.instance, "WorldWidgetComponent") {
        return Handle::null();
    }
    (*((component.instance as *const u8).add(SCREEN_BOUND) as *const WeakHandle)).lock()
}
/// CMP-06 / CMP-07 (r106): a screen's hit shape and bound mesh, read where the mesh picker reads them (exe
/// 0x29EF880-0x29EF9EE): the flag and the data of the mesh hit surface, the count of the data's positions, and the
/// bound component's `mesh` -- a resource path (raRef), eight bytes: the path's hash. None while the picker's hook
/// is not in (the offsets are this game build's), or for what is no world widget component.
///
/// # Safety
/// On the game's main thread; `component` is null or a live component's handle.
pub unsafe fn screen_shape(component: &Handle) -> Option<ScreenShape> {
    if !READY.load(Ordering::Acquire) || component.is_null() || !is_a(component.instance, "WorldWidgetComponent") {
        return None;
    }
    let c = component.instance as *const c_void;
    let data = at::<*const c_void>(c, SCREEN_SHAPE);
    let shaped = at::<u8>(c, SCREEN_SHAPED) != 0 && !data.is_null();
    let vertices = if shaped { at::<u32>(data, SHAPE_POSITIONS + 0xC) } else { 0 };
    let (mut mesh, mut bound_class, mut mesh_type) = (0u64, "", "");
    let bound = bound_mesh(component);
    if !bound.is_null() {
        if let Some(class) = object_class(bound.instance) {
            bound_class = class.class_name().text();
            if let Some(p) = class.property(CName::hashed("mesh")) {
                if let Some(ty) = p.ty.as_ref() {
                    mesh_type = ty.name().text();
                    if mesh_type.starts_with("raRef:") && ty.size() == 8 {
                        mesh = core::ptr::read_unaligned(p.value_ptr::<u64>(bound.instance as *mut c_void) as *const u64);
                    }
                }
            }
        }
    }
    let (max_distance, max_override) = (at::<f32>(c, SCREEN_LIMIT), at::<u8>(c, SCREEN_LIMIT_ON) != 0);
    let limit = if max_override { max_distance } else { 0.0 };
    let mut window = [0f32; 2];
    let object = at::<*const c_void>(c, SCREEN_WINDOW);
    if !object.is_null() {
        // its weak self reference, taken only when it is the object's own
        let me = &*((object as *const u8).add(SELF_REFERENCE) as *const WeakHandle);
        let w = if me.instance as *const c_void == object { me.lock() } else { Handle::null() };
        if !w.is_null() {
            let w = w.instance as *const c_void;
            window = cvr_input::pointer::window_size(at::<f32>(w, WINDOW_SIZE), at::<f32>(w, WINDOW_SIZE + 4));
        }
    }
    Some(ScreenShape {
        shaped,
        vertices,
        mesh,
        bound: bound_class,
        mesh_type,
        limit: if limit.is_finite() && limit > 0.0 { limit } else { 0.0 },
        max_distance,
        max_override,
        window,
        menu_mode: core::ptr::read_volatile(&raw const g_menuModeValue),
    })
}
