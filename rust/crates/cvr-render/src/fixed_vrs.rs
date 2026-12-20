//! Fixed foveated variable-rate shading on the GPU (formerly src/Render/FixedVrs.cpp; the policy is `vrs`): per
//! command list, the state the engine set (rate, combiners, image, pipeline, viewport, targets) is tracked, and a
//! scene draw (RenderElements, one eye per target) of an eligible pipeline gets the port's rate map bound in place of
//! the engine's image; any other draw gets the engine's own state back. The maps are built on the present queue, one
//! per view size and setting, and bound only once their upload has completed.
//!
//! The C++ half keeps the exports (`CyberpunkVR_FixedVrsReport*`), the pipeline-stream reader and the engine-stereo
//! query, attached here at its static initialisation.
use cvr_host::fast::FastMap;
use core::cell::Cell;
use core::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;

use windows::core::{Interface, GUID};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8_UINT, DXGI_SAMPLE_DESC};
use windows::Win32::System::SystemInformation::GetTickCount64;

use crate::vrs::{build_rates, eligible_pipeline, normalize, rate_count, Settings};
// FOV-02: the follow mode's pattern and the gaze it follows.
use crate::vrs::{build_circles, make_circles, Circles, Extras, ZONES};
use cvr_camera::gaze::{Follower, FOLLOW, NO_POINT};

const PIPELINE_KEY: GUID = GUID::from_values(0x5a4ac73c, 0x80da, 0x4983, [0xb5, 0x12, 0x1f, 0x54, 0xa9, 0xa0, 0xbe, 0x47]);
/// RenderElements (game 2.5): the only node whose draws are scene draws.
const SCENE_NODE: u32 = 0x33DDA4;

/// cvr::vrs::Status.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Status {
    pub checked: bool,
    pub supported: bool,
    pub additional_rates: bool,
    pub failed: bool,
    pub tile_size: u32,
    pub ready_maps: u32,
    pub draws: [u64; 2],
    pub scene_draws: [u64; 2],
    pub eligible_draws: [u64; 2],
}
const _: () = assert!(core::mem::size_of::<Status>() == 64);

pub type RateFn = unsafe extern "system" fn(*mut c_void, D3D12_SHADING_RATE, *const D3D12_SHADING_RATE_COMBINER);
pub type ImageFn = unsafe extern "system" fn(*mut c_void, *mut c_void);

const PASSTHROUGH: [D3D12_SHADING_RATE_COMBINER; 2] = [D3D12_SHADING_RATE_COMBINER_PASSTHROUGH, D3D12_SHADING_RATE_COMBINER_PASSTHROUGH];

/// One command list's recording state. Recording one list is externally serialised by D3D12's contract, so a state is
/// only touched by the thread recording its list.
struct State {
    known: bool,
    eligible: bool,
    depth: bool,
    targets: u32,
    expected_targets: u32,
    width: u32,
    height: u32,
    rate: D3D12_SHADING_RATE,
    combiners: [D3D12_SHADING_RATE_COMBINER; 2],
    image: *mut c_void,
    retained: *mut c_void,
    pipeline: *mut c_void,
    revision: u64,
    recording_epoch: u64,
    map_width: u32,
    map_height: u32,
    viewport_count: u32,
    viewport_x: f32,
    selected: Option<ID3D12Resource>,
    override_image: *mut c_void,
    rate_fn: Option<RateFn>,
    image_fn: Option<ImageFn>,
    // FOV-02: engine stereo (follow): the half this draw's viewport is, 0 left, 1 right (-1: one eye per target), and
    // the slot its map was looked up for.
    half: i32,
    map_slot: u32,
}
impl Default for State {
    fn default() -> State {
        State {
            known: false,
            eligible: false,
            depth: false,
            targets: 0,
            expected_targets: 0,
            width: 0,
            height: 0,
            rate: D3D12_SHADING_RATE_1X1,
            combiners: PASSTHROUGH,
            image: core::ptr::null_mut(),
            retained: core::ptr::null_mut(),
            pipeline: core::ptr::null_mut(),
            revision: 0,
            recording_epoch: 0,
            map_width: 0,
            map_height: 0,
            viewport_count: 0,
            viewport_x: 0.0,
            selected: None,
            override_image: core::ptr::null_mut(),
            rate_fn: None,
            image_fn: None,
            half: -1,
            map_slot: 0,
        }
    }
}

struct Map {
    settings: Settings,
    width: u32,
    height: u32,
    image: Option<ID3D12Resource>,
    upload: Option<ID3D12Resource>,
    allocator: Option<ID3D12CommandAllocator>,
    list: Option<ID3D12GraphicsCommandList>,
    completion: u64,
    last_used: u64,
    ready: bool,
    // FOV-02: the follow mode's pattern (the map's key; None for the fixed map), the slot it is for (engine stereo 0,
    // else the view side) and when it was made.
    circles: Option<Circles>,
    slot: u32,
    serial: u64,
}

struct Global {
    requested: Settings,
    applied: Settings,
    apply_after: u64,
    fence_value: u64,
    use_serial: u64,
    last_report: u64,
    status: Status,
    device: Option<ID3D12Device>,
    fence: Option<ID3D12Fence>,
    maps: Vec<Map>,
    requests: Vec<(u32, u32)>,
    // FOV-02: the follow mode's keys requested and applied (as the settings: a second after their last change), the
    // pattern each slot wants now, the follow maps' requests (width, height, slot), the maps' serial, per slot whether
    // a tracked gaze places it, and VRS's own follower per OpenXR eye (without foveated DLSS).
    requested_extras: Extras,
    applied_extras: Extras,
    extras_after: u64,
    wanted: [Option<Circles>; 2],
    follow_requests: Vec<(u32, u32, u32)>,
    map_serial: u64,
    live: [bool; 2],
    followers: [Follower; 2],
    follow_ms: [u64; 2],
}
// SAFETY: free-threaded D3D12 objects, used under the global mutex.
unsafe impl Send for Global {}

static GLOBAL: Mutex<Option<Global>> = Mutex::new(None);
fn with_global<R>(f: impl FnOnce(&mut Global) -> R) -> R {
    let mut guard = GLOBAL.lock().unwrap_or_else(|p| p.into_inner());
    f(guard.get_or_insert_with(|| Global {
        requested: Settings::default(),
        applied: Settings::default(),
        apply_after: 0,
        fence_value: 0,
        use_serial: 0,
        last_report: 0,
        status: Status::default(),
        device: None,
        fence: None,
        maps: Vec::new(),
        requests: Vec::new(),
        requested_extras: crate::vrs::EXTRAS_DEFAULTS,
        applied_extras: crate::vrs::EXTRAS_DEFAULTS,
        extras_after: 0,
        wanted: [None; 2],
        follow_requests: Vec::new(),
        map_serial: 0,
        live: [false; 2],
        followers: [Follower::NEW; 2],
        follow_ms: [0; 2],
    }))
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static EVER_ENABLED: AtomicBool = AtomicBool::new(false);
static REVISION: AtomicU64 = AtomicU64::new(1);
static RECORDING_EPOCH: AtomicU64 = AtomicU64::new(1);
static DRAWS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static SCENE_DRAWS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static ELIGIBLE_DRAWS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
// FOV-02: engine stereo with the follow mode asked for (the viewport gate, read on the recording threads), the follow
// mode applied (a list's map then depends on its slot), and the follow key as the tick last saw it (a change decides
// again whether VRS runs).
static STEREO_FOLLOW: AtomicBool = AtomicBool::new(false);
static FOLLOW_APPLIED: AtomicBool = AtomicBool::new(false);
static FOLLOW_SEEN: AtomicBool = AtomicBool::new(false);
/// FOV-02 on 0.2.6 (r72): whether the follow mode's map had the engine stereo frame at the last tick (a line on a change).
static FOLLOW_OWNS_SAID: AtomicBool = AtomicBool::new(false);

/// Live diagnostic: 1 counts every draw's engine shading-rate state per render-graph node (whether the engine bound a
/// rate image, its combiners and base rate, the pipeline's eligibility, the viewports); 2 writes the census to the log
/// ("[vrs-census]") and stops.
#[unsafe(no_mangle)]
pub static CyberpunkVR_FixedVrsCensus: AtomicU32 = AtomicU32::new(0);
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CensusKey {
    node: u32,
    image: bool,
    combiners: [i32; 2],
    rate: i32,
    eligible: bool,
    viewports: u32,
    right: bool,
}
struct Census {
    draws: FastMap<CensusKey, u64>,
    images: FastMap<usize, (u64, u32, i32)>,
}
static CENSUS: Mutex<Option<Census>> = Mutex::new(None);
fn census_on() -> bool {
    CyberpunkVR_FixedVrsCensus.load(Ordering::Relaxed) != 0
}
fn census_note(s: &State, node: u32) {
    let key = CensusKey {
        node,
        image: !s.image.is_null(),
        combiners: [s.combiners[0].0, s.combiners[1].0],
        rate: s.rate.0,
        eligible: s.eligible,
        viewports: s.viewport_count,
        right: s.viewport_x > 0.0,
    };
    let mut guard = CENSUS.lock().unwrap_or_else(|p| p.into_inner());
    let c = guard.get_or_insert_with(|| Census { draws: cvr_host::fast::fast_map(), images: cvr_host::fast::fast_map() });
    *c.draws.entry(key).or_insert(0) += 1;
    if !s.image.is_null() && !c.images.contains_key(&(s.image as usize)) {
        // SAFETY: the engine's live rate image, bound on this list.
        let desc = unsafe { ID3D12Resource::from_raw_borrowed(&s.image) }.map(|r| unsafe { r.GetDesc() });
        let shape = desc.map_or((0, 0, 0), |d| (d.Width, d.Height, d.Format.0));
        c.images.insert(s.image as usize, shape);
    }
}
fn census_dump() {
    let taken = CENSUS.lock().unwrap_or_else(|p| p.into_inner()).take();
    let Some(c) = taken else {
        cvr_host::log!("[vrs-census] nothing counted\n");
        return;
    };
    let mut rows: Vec<_> = c.draws.into_iter().collect();
    rows.sort_by_key(|(k, n)| (k.node, core::cmp::Reverse(*n)));
    for (k, n) in rows {
        cvr_host::log!(
            "[vrs-census] node=0x{:X} draws={} image={} combiners={},{} rate={} eligible={} viewports={} right={}\n",
            k.node, n, k.image as i32, k.combiners[0], k.combiners[1], k.rate, k.eligible as i32, k.viewports, k.right as i32
        );
    }
    for (image, (w, h, f)) in c.images {
        cvr_host::log!("[vrs-census] image=0x{:X} {}x{} format={}\n", image, w, h, f);
    }
}

/// The registry of list states: list address -> its state, leaked so it never moves (entries are only reset).
static STATES: Mutex<Option<FastMap<usize, usize>>> = Mutex::new(None);
thread_local! {
    static CACHED: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}
fn find_state(list: *mut c_void, create: bool) -> Option<&'static mut State> {
    let key = list as usize;
    let (previous, cached) = CACHED.get();
    if previous == key && cached != 0 {
        // SAFETY: a leaked state of this list, touched only by the thread recording it.
        return Some(unsafe { &mut *(cached as *mut State) });
    }
    let found = {
        let mut guard = STATES.lock().unwrap_or_else(|p| p.into_inner());
        let states = guard.get_or_insert_with(cvr_host::fast::fast_map);
        match states.get(&key) {
            Some(&state) => state,
            None if create && states.len() < 512 => {
                let state = Box::into_raw(Box::<State>::default()) as usize;
                states.insert(key, state);
                state
            }
            None => 0,
        }
    };
    CACHED.set((key, found));
    // SAFETY: as above.
    (found != 0).then(|| unsafe { &mut *(found as *mut State) })
}

/// What the C++ half attaches.
#[repr(C)]
pub struct Attach {
    pub engine_stereo_enabled: extern "C" fn() -> bool,
    pub report_seq: *const AtomicU32,
    pub report: *mut u8,
    pub report_bytes: usize,
}
static ATTACHED: AtomicPtr<Attach> = AtomicPtr::new(core::ptr::null_mut());
fn attach() -> Option<&'static Attach> {
    // SAFETY: a table the C++ half attached for the process's lifetime.
    unsafe { ATTACHED.load(Ordering::Acquire).as_ref() }
}
/// # Safety
/// `table` and everything it points to live for the rest of the process.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_attach(table: *const Attach) {
    ATTACHED.store(table.cast_mut(), Ordering::Release);
}

fn internal() -> bool {
    cvr_host::probe::internal()
}

fn restore_state(list: *mut c_void, s: &mut State) {
    if s.override_image.is_null() {
        return;
    }
    if let (Some(image_fn), Some(rate_fn)) = (s.image_fn, s.rate_fn) {
        // SAFETY: the engine's own setters, with the state it set.
        unsafe {
            image_fn(list, s.image);
            rate_fn(list, s.rate, s.combiners.as_ptr());
        }
    }
    s.override_image = core::ptr::null_mut();
}
fn tracking() -> bool {
    ENABLED.load(Ordering::Relaxed) || census_on()
}
fn edit(list: *mut c_void, f: impl FnOnce(&mut State)) {
    if !tracking() || internal() {
        return;
    }
    if let Some(s) = find_state(list, false) {
        if s.known && s.recording_epoch == RECORDING_EPOCH.load(Ordering::Acquire) {
            f(s);
        }
    }
}
fn set_pipeline(s: &mut State, pso: *mut c_void) {
    if s.pipeline == pso {
        return;
    }
    s.pipeline = pso;
    let (mut count, mut size) = (0u32, 4u32);
    // SAFETY: the engine's live pipeline (or null); at most `size` bytes written.
    s.eligible = unsafe { ID3D12PipelineState::from_raw_borrowed(&pso) }.is_some_and(|p| {
        unsafe { p.GetPrivateData(&PIPELINE_KEY, &mut size, Some(&mut count as *mut u32 as *mut c_void)) }.is_ok() && size == 4 && (3..=4).contains(&count)
    });
    s.expected_targets = if s.eligible { count } else { 0 };
}

fn create_map(g: &mut Global, map: &mut Map, queue: &ID3D12CommandQueue) -> bool {
    let (tile, additional) = (g.status.tile_size, g.status.additional_rates);
    let mut bytes = vec![0u8; rate_count(map.width, map.height, tile)];
    if bytes.is_empty() {
        return false;
    }
    build_rates(map.settings, map.width, map.height, tile, additional, &mut bytes);
    // FOV-02: a follow map is its pattern's.
    if map.circles.is_some_and(|c| !build_circles(&c, map.width, map.height, tile, &mut bytes)) {
        return false;
    }
    let (Some(device), Some(fence)) = (g.device.clone(), g.fence.clone()) else {
        return false;
    };
    let d = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: map.width.div_ceil(tile) as u64,
        Height: map.height.div_ceil(tile),
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT_R8_UINT,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        ..Default::default()
    };
    // SAFETY (whole body): the live device and queue; descriptions on the stack outliving the calls that read them.
    unsafe {
        let mut heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let mut image: Option<ID3D12Resource> = None;
        if device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &d, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut image)
            .is_err()
        {
            return false;
        }
        let Some(image) = image else { return false };
        let _ = image.SetName(windows::core::w!("CVR_fixed_foveated_shading_rate"));
        map.image = Some(image.clone());
        let mut fp = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        let mut size = 0u64;
        device.GetCopyableFootprints(&d, 0, 1, 0, Some(&mut fp), None, None, Some(&mut size));
        let buffer = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        heap.Type = D3D12_HEAP_TYPE_UPLOAD;
        let mut upload: Option<ID3D12Resource> = None;
        if device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &buffer, D3D12_RESOURCE_STATE_GENERIC_READ, None, &mut upload)
            .is_err()
        {
            return false;
        }
        let Some(upload) = upload else { return false };
        map.upload = Some(upload.clone());
        let mut data = core::ptr::null_mut();
        let no_read = D3D12_RANGE { Begin: 0, End: 0 };
        if upload.Map(0, Some(&no_read), Some(&mut data)).is_err() || data.is_null() {
            return false;
        }
        core::ptr::write_bytes(data as *mut u8, 0, size as usize);
        let row = d.Width as usize;
        for y in 0..d.Height as usize {
            let at = (data as *mut u8).add(fp.Offset as usize + y * fp.Footprint.RowPitch as usize);
            core::ptr::copy_nonoverlapping(bytes.as_ptr().add(y * row), at, row);
        }
        upload.Unmap(0, None);
        let Ok(allocator) = device.CreateCommandAllocator::<ID3D12CommandAllocator>(D3D12_COMMAND_LIST_TYPE_DIRECT) else {
            return false;
        };
        let Ok(list) = device.CreateCommandList::<_, _, ID3D12GraphicsCommandList>(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None::<&ID3D12PipelineState>)
        else {
            return false;
        };
        map.allocator = Some(allocator.clone());
        map.list = Some(list.clone());
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: core::mem::transmute_copy(&upload),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: fp },
        };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: core::mem::transmute_copy(&image),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        let barrier = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: core::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: core::mem::transmute_copy(&image),
                    Subresource: 0,
                    StateBefore: D3D12_RESOURCE_STATE_COPY_DEST,
                    StateAfter: D3D12_RESOURCE_STATE_SHADING_RATE_SOURCE,
                }),
            },
        };
        list.ResourceBarrier(&[barrier]);
        if list.Close().is_err() || !cvr_gpu::command_resources::keep(&list, &[image.as_raw(), upload.as_raw(), allocator.as_raw()]) {
            return false;
        }
        let lists = [list.as_raw()];
        let resources = cvr_gpu::command_resources::prepare(&lists);
        queue.ExecuteCommandLists(&[Some((*list).clone())]);
        cvr_gpu::command_resources::submit(Some(queue), resources);
        g.fence_value += 1;
        map.completion = g.fence_value;
        queue.Signal(&fence, map.completion).is_ok()
    }
}

/// Pure tick transition: mode changes wait until both VRS's and foveated's debounce deadlines expire (and no UI
/// slider drag is active), while Off (`requested_mode == 0`) applies immediately; region geometry always mirrors
/// `fov_applied` from `cvr_foveated_get_applied_settings()`.
fn resolve_tick_applied(
    applied: Settings,
    requested_mode: i32,
    vrs_apply_after: u64,
    fov_applied: crate::foveated::Settings,
    fov_apply_after: u64,
    editing: bool,
    now: u64,
) -> Settings {
    let deadline = vrs_apply_after.max(fov_apply_after);
    let next_mode = if applied.mode != requested_mode && (requested_mode == 0 || (!editing && now >= deadline)) {
        requested_mode
    } else {
        applied.mode
    };
    crate::foveated::apply_region_to_vrs(Settings { mode: next_mode, ..applied }, fov_applied)
}

/// The settings applied (mode debounced with unified foveated region from `cvr_foveated_get_applied_settings`).
pub fn applied_settings() -> Settings {
    let applied = with_global(|g| g.applied);
    crate::foveated::apply_region_to_vrs(applied, crate::foveated::cvr_foveated_get_applied_settings())
}
/// FOV-02 on 0.2.6 (r72): engine stereo with the follow mode applied: its map replaces the engine's rate image on the
/// draws it shades, so 0.2.6's rate foveation (rate_foveation.rs, the engine's image coarsened about the lens axis)
/// stands aside, as it did not exist before.
pub fn follow_owns_rate() -> bool {
    STEREO_FOLLOW.load(Ordering::Relaxed) && FOLLOW_APPLIED.load(Ordering::Relaxed)
}
/// GetSettings.
pub fn get_settings() -> Settings {
    with_global(|g| g.requested)
}
/// SetSettings: mode changes apply a second after their last change (Off applies at once); region timing follows
/// `crate::foveated::SettingsDelay`. The rate map is laid out for one eye per target; engine stereo has both in one,
/// so the setting is kept but stays off while it is on.
pub fn set_settings(s: Settings) {
    let s = normalize(s);
    let stereo = attach().is_some_and(|t| (t.engine_stereo_enabled)());
    with_global(|g| {
        let on = s.mode != 0 && (!stereo || crate::vrs::extras().follow != 0);
        if ENABLED.load(Ordering::Relaxed) != on {
            RECORDING_EPOCH.fetch_add(1, Ordering::Release);
        }
        ENABLED.store(on, Ordering::Relaxed);
        if on {
            EVER_ENABLED.store(true, Ordering::Relaxed);
        }
        if s == g.requested {
            return;
        }
        let mode_changed = s.mode != g.requested.mode;
        g.requested = s;
        if mode_changed {
            // SAFETY: a plain clock read.
            g.apply_after = unsafe { GetTickCount64() } + 1000;
            if s.mode == 0 {
                g.applied.mode = 0;
                g.requests.clear();
                REVISION.fetch_add(1, Ordering::Release);
            }
        }
    });
}
/// Applies INI-loaded VRS settings immediately unless the user is actively dragging a UI region slider.
pub fn set_settings_immediate(s: Settings) {
    let s = normalize(s);
    if crate::foveated::is_editing() {
        set_settings(s);
        return;
    }
    let stereo = attach().is_some_and(|t| (t.engine_stereo_enabled)());
    with_global(|g| {
        let on = s.mode != 0 && !stereo;
        if ENABLED.load(Ordering::Relaxed) != on {
            RECORDING_EPOCH.fetch_add(1, Ordering::Release);
        }
        ENABLED.store(on, Ordering::Relaxed);
        if on {
            EVER_ENABLED.store(true, Ordering::Relaxed);
        }
        g.requested = s;
        g.apply_after = 0;
        if g.applied != s {
            g.applied = s;
            g.requests.clear();
            REVISION.fetch_add(1, Ordering::Release);
        }
    });
}
/// GetStatus.
pub fn get_status() -> Status {
    let mut value = with_global(|g| g.status);
    for i in 0..2 {
        value.draws[i] = DRAWS[i].load(Ordering::SeqCst);
        value.scene_draws[i] = SCENE_DRAWS[i].load(Ordering::SeqCst);
        value.eligible_draws[i] = ELIGIBLE_DRAWS[i].load(Ordering::SeqCst);
    }
    value
}
/// GraphicsCreated: the pipeline's eligible target count, kept in its private data (0: not eligible).
pub fn graphics_created(pso: &ID3D12PipelineState, d: &D3D12_GRAPHICS_PIPELINE_STATE_DESC) {
    if internal() {
        return;
    }
    let count: u32 = if eligible_pipeline(d) { d.NumRenderTargets } else { 0 };
    // SAFETY: four bytes copied by the runtime.
    let _ = unsafe { pso.SetPrivateData(&PIPELINE_KEY, 4, Some(&count as *const u32 as *const c_void)) };
}
/// Reset: a list starts recording (`known`: its engine-side rate state is known).
pub fn reset(list: *mut c_void, known: bool, pso: *mut c_void) {
    if census_on() {
        EVER_ENABLED.store(true, Ordering::Relaxed);
    }
    if !EVER_ENABLED.load(Ordering::Relaxed) || internal() {
        return;
    }
    // SAFETY: the engine's live list (or null).
    let direct = unsafe { ID3D12GraphicsCommandList::from_raw_borrowed(&list) }.is_some_and(|l| unsafe { l.GetType() } == D3D12_COMMAND_LIST_TYPE_DIRECT);
    let active = tracking() && known && direct;
    if let Some(s) = find_state(list, active) {
        *s = State {
            known: active,
            recording_epoch: RECORDING_EPOCH.load(Ordering::Acquire),
            ..State::default()
        };
        if active {
            set_pipeline(s, pso);
        }
    }
}
/// Invalidate: the list's state is unknown from here (a bundle ran).
pub fn invalidate(list: *mut c_void) {
    if !EVER_ENABLED.load(Ordering::Relaxed) || internal() {
        return;
    }
    if let Some(s) = find_state(list, false) {
        *s = State::default();
    }
}
pub fn pipeline(list: *mut c_void, pso: *mut c_void) {
    edit(list, |s| set_pipeline(s, pso));
}
/// Viewports: `one` is the list's viewport when exactly one was set (else the scene size is unknown).
pub fn viewports(list: *mut c_void, count: u32, one: Option<&D3D12_VIEWPORT>) {
    edit(list, |s| {
        s.width = 0;
        s.height = 0;
        s.viewport_count = count;
        s.viewport_x = one.map_or(0.0, |v| v.TopLeftX);
        s.half = -1;
        let Some(v) = one else { return };
        let size = |x: f32| (64.0..=16384.0).contains(&x) && (x as u32) as f32 == x;
        // FOV-02: engine stereo (follow): each eye's draws come with its half of the one side-by-side target (left
        // [0, W - W/2), right [W - W/2, W)), and the rate image is indexed by target pixel, so the map is the whole
        // target's: the left half's viewport is W - W/2 wide at 0 (W twice it, for the even widths engine stereo
        // makes), the right half's starts where the left one ends. A target is at most 16384 wide.
        if STEREO_FOLLOW.load(Ordering::Relaxed) {
            let x = v.TopLeftX;
            if v.TopLeftY != 0.0 || !size(v.Width) || !size(v.Height) || !(0.0..=16384.0).contains(&x) || (x as u32) as f32 != x {
                return;
            }
            let (x, w) = (x as u32, v.Width as u32);
            let (width, half) = match x {
                0 => (2 * w, 0),
                _ if x >= w && x <= w + 1 => (x + w, 1),
                _ => return,
            };
            if width <= 16384 {
                (s.width, s.height, s.half) = (width, v.Height as u32, half);
            }
            return;
        }
        if v.TopLeftX != 0.0 || v.TopLeftY != 0.0 || !size(v.Width) || !size(v.Height) {
            return;
        }
        s.width = v.Width as u32;
        s.height = v.Height as u32;
    });
}
pub fn targets(list: *mut c_void, count: u32, depth: bool) {
    edit(list, |s| {
        s.targets = count;
        s.depth = depth;
    });
}
pub fn shading_rate(list: *mut c_void, rate: D3D12_SHADING_RATE, combiners: Option<&[D3D12_SHADING_RATE_COMBINER; 2]>) {
    edit(list, |s| {
        s.rate = rate;
        s.combiners = combiners.copied().unwrap_or(PASSTHROUGH);
    });
}
pub fn shading_image(list: *mut c_void, image: *mut c_void) {
    edit(list, |s| s.image = image);
}

/// PrepareDraw: before a draw at `node` for `eye`, with the engine's own setters.
///
/// # Safety
/// `list` is the engine's live list being recorded on this thread; the setters are its own.
pub unsafe fn prepare_draw(list: *mut c_void, node: u32, eye: i32, set_rate: Option<RateFn>, set_image: Option<ImageFn>) {
    if !EVER_ENABLED.load(Ordering::Relaxed) || internal() {
        return;
    }
    let Some(s) = find_state(list, false) else { return };
    if !s.known {
        return;
    }
    match CyberpunkVR_FixedVrsCensus.load(Ordering::Relaxed) {
        0 => {}
        1 => census_note(s, node),
        _ => {
            CyberpunkVR_FixedVrsCensus.store(0, Ordering::Relaxed);
            census_dump();
        }
    }
    let (Some(set_rate), Some(set_image)) = (set_rate, set_image) else {
        restore_state(list, s);
        return;
    };
    if !ENABLED.load(Ordering::Relaxed) || s.recording_epoch != RECORDING_EPOCH.load(Ordering::Acquire) || node != SCENE_NODE || !(0..=1).contains(&eye) {
        restore_state(list, s);
        return;
    }
    let eye = eye as usize;
    SCENE_DRAWS[eye].fetch_add(1, Ordering::Relaxed);
    if !s.eligible || !s.depth || s.targets != s.expected_targets || s.width == 0 || s.height == 0 {
        restore_state(list, s);
        return;
    }
    // FOV-02: engine stereo's halves share slot 0's map and are counted per half; one eye per target, per view side.
    let slot = if s.half >= 0 { 0 } else { eye as u32 };
    let eye = if s.half >= 0 { s.half as usize } else { eye };
    if s.map_slot != slot {
        s.map_slot = slot;
        if FOLLOW_APPLIED.load(Ordering::Relaxed) {
            s.revision = 0;
        }
    }
    ELIGIBLE_DRAWS[eye].fetch_add(1, Ordering::Relaxed);
    let version = REVISION.load(Ordering::Acquire);
    if s.revision != version || s.map_width != s.width || s.map_height != s.height {
        with_global(|g| {
            s.selected = None;
            s.revision = version;
            s.map_width = s.width;
            s.map_height = s.height;
            // FOV-02: the follow mode looks up its own maps.
            if s.half >= 0 || g.applied_extras.follow != 0 {
                follow_lookup(g, s, slot);
                return;
            }
            if g.applied.mode != 0 && g.status.supported && !g.status.failed {
                let applied = g.applied;
                match g.maps.iter().position(|m| m.settings == applied && m.width == s.width && m.height == s.height) {
                    Some(i) => {
                        if g.maps[i].ready {
                            s.selected = g.maps[i].image.clone();
                            g.use_serial += 1;
                            g.maps[i].last_used = g.use_serial;
                        }
                    }
                    None => {
                        let size = (s.width, s.height);
                        if g.requests.len() < 8 && !g.requests.contains(&size) {
                            g.requests.push(size);
                        }
                    }
                }
            }
        });
    }
    let Some(image) = s.selected.clone() else {
        restore_state(list, s);
        return;
    };
    let raw = image.as_raw();
    if s.retained != raw {
        // SAFETY: the engine's live list.
        let kept = unsafe { ID3D12GraphicsCommandList::from_raw_borrowed(&list) }.is_some_and(|l| cvr_gpu::command_resources::keep(l, &[raw]));
        if !kept {
            restore_state(list, s);
            return;
        }
        s.retained = raw;
    }
    DRAWS[eye].fetch_add(1, Ordering::Relaxed);
    if s.override_image == raw {
        return;
    }
    restore_state(list, s);
    s.rate_fn = Some(set_rate);
    s.image_fn = Some(set_image);
    s.override_image = raw;
    let combine = [D3D12_SHADING_RATE_COMBINER_PASSTHROUGH, D3D12_SHADING_RATE_COMBINER_OVERRIDE];
    // SAFETY: the engine's own setters on its list, with the port's live (retained) image.
    unsafe {
        set_image(list, raw);
        set_rate(list, D3D12_SHADING_RATE_1X1, combine.as_ptr());
    }
}
/// Restore: the engine's own rate state back on the list.
///
/// # Safety
/// `list` is the engine's live list being recorded on this thread.
pub unsafe fn restore(list: *mut c_void) {
    if !EVER_ENABLED.load(Ordering::Relaxed) || internal() {
        return;
    }
    if let Some(s) = find_state(list, false) {
        restore_state(list, s);
    }
}

// ---- FOV-02: the follow mode (formerly src/Render/FixedVrs.cpp's follow paths and src/Render/FixedVrsFocus.cpp)

/// A list's follow map: the one for where its slot's eyes are now, else (until that one is uploaded) the newest ready
/// one of the slot, a frame or two behind the gaze (the centre's margin covers it). Never a stall.
fn follow_lookup(g: &mut Global, s: &mut State, slot: u32) {
    if g.applied.mode == 0 || !g.status.supported || g.status.failed || g.applied_extras.follow == 0 {
        return;
    }
    let Some(want) = g.wanted[slot as usize] else { return };
    let applied = g.applied;
    let (mut exact, mut newest): (Option<usize>, Option<usize>) = (None, None);
    for (i, m) in g.maps.iter().enumerate() {
        let Some(c) = m.circles else { continue };
        if m.slot != slot || m.width != s.width || m.height != s.height || m.settings != applied || c.halves != want.halves {
            continue;
        }
        if c == want {
            exact = Some(i);
        }
        if m.ready && newest.is_none_or(|n| m.serial > g.maps[n].serial) {
            newest = Some(i);
        }
    }
    let request = (s.width, s.height, slot);
    if exact.is_none() && g.follow_requests.len() < 8 && !g.follow_requests.contains(&request) {
        g.follow_requests.push(request);
    }
    let Some(i) = exact.filter(|&i| g.maps[i].ready).or(newest) else { return };
    s.selected = g.maps[i].image.clone();
    g.use_serial += 1;
    g.maps[i].last_used = g.use_serial;
}

/// The eye view side `slot` (0 MAIN) is submitted as: foveated DLSS's own answer (CyberpunkVR_MainIsRightEye).
#[cfg(feature = "rust-build")]
fn view_eye(slot: u32) -> usize {
    crate::foveated_gaze::submitted_eye(slot + 1)
}
/// The probe and test builds link no C++ half to say which eye MAIN is: MAIN the left eye.
#[cfg(not(feature = "rust-build"))]
fn view_eye(slot: u32) -> usize {
    slot as usize
}

/// Where eye `eye`'s circles go: its gaze through VRS's own follower (the foveated centre's kind: it eases, holds
/// through blinks and falls back to the fixed placement), and whether a tracked gaze places it.
fn follow_focus(g: &mut Global, eye: usize, fixed: (f32, f32), now: u64) -> (f32, f32, bool) {
    // Host tests have no XR session. Exercise the same loss/return policy without linking the game.
    #[cfg(test)]
    let sample = NO_POINT;
    #[cfg(not(test))]
    let sample = cvr_xr::eye_gaze_fov::read(100).map_or(NO_POINT, |both| both[eye]);
    let dt = if g.follow_ms[eye] == 0 { 0.0 } else { now.wrapping_sub(g.follow_ms[eye]).min(1000) as f32 };
    g.follow_ms[eye] = now;
    let (at, live) = g.followers[eye].update(sample, fixed.0, fixed.1, now, dt, &FOLLOW);
    (at.u, at.v, live)
}

/// Where foveated DLSS centred eye `eye`'s zones in the last 100 ms: (u, v, placed by a tracked gaze).
#[cfg(feature = "rust-build")]
fn zones_focus(eye: usize) -> Option<(f32, f32, bool)> {
    crate::foveated_gaze::focus(eye, 100)
}
/// The probe and test builds evaluate no foveated DLSS.
#[cfg(not(feature = "rust-build"))]
fn zones_focus(_eye: usize) -> Option<(f32, f32, bool)> {
    None
}

/// The tick's part (FocusInput): the follow mode's keys applied as the settings are, a second after their last change,
/// and the pattern each slot wants now. Its zones are the foveated ones when foveated DLSS is on -- the centre, the
/// rings and the far periphery at Peripheral quality's scale, circles or (Round full-quality area off) the crops'
/// rectangles -- else VRS's own centre as a circle. The focus is quantized to 1/96 of the eye image (under a 16-pixel
/// tile at these sizes), so a map is made only when the pattern can change.
fn follow_tick(g: &mut Global, now: u64, stereo: bool) {
    let e = crate::vrs::extras();
    if e != g.requested_extras {
        g.requested_extras = e;
        g.extras_after = now + 1000;
    }
    if now >= g.extras_after && g.applied_extras != g.requested_extras {
        g.applied_extras = g.requested_extras;
        g.follow_requests.clear();
        REVISION.fetch_add(1, Ordering::Release);
    }
    FOLLOW_APPLIED.store(g.applied.mode != 0 && g.applied_extras.follow != 0, Ordering::Relaxed);
    if g.applied.mode == 0 || g.applied_extras.follow == 0 {
        g.wanted = [None; 2];
        g.live = [false; 2];
        return;
    }
    let fov = crate::foveated::normalize(crate::foveated::cvr_foveated_get_applied_settings());
    let mut zones = ZONES;
    let mut fixed = (0.5 + g.applied.offset_x / 100.0, 0.5 + g.applied.offset_y / 100.0);
    if fov.mode != 0 {
        // FOV-01 part b: the zones the passes are built with.
        let e = crate::foveated::applied_extras(fov);
        zones.foveated = true;
        zones.center_w = fov.width_percent;
        zones.center_h = fov.height_percent;
        zones.round = e.round_center != 0;
        zones.rings = e.zones - 2;
        zones.ring_size = e.ring_size_percent;
        zones.ring_scale = e.ring_scale_percent;
        zones.far_scale = crate::foveated::peripheral_scale(fov.mode);
        fixed = (0.5 + fov.offset_x_percent / 100.0, 0.5 + fov.offset_y_percent / 100.0);
    }
    let halves = if stereo { 2 } else { 1 };
    for slot in 0..2u32 {
        if stereo && slot == 1 {
            (g.wanted[1], g.live[1]) = (None, false);
            continue;
        }
        // Engine stereo: the left half the left eye, the right half the right one. Else the view side's eye (0 MAIN).
        let eyes = if stereo { [0, 1] } else { [view_eye(slot); 2] };
        let (mut u, mut v, mut live) = ([0.5f32; 2], [0.5f32; 2], false);
        for i in 0..halves as usize {
            let (mut fu, mut fv, mut eye_live) = follow_focus(g, eyes[i], fixed, now);
            // r90: with foveated DLSS on, 0.2.7's eye-tracked foveation places the zones (its own filter), so the
            // circles go where that eye's last evaluation centred them; the follower above is the fallback.
            if fov.mode != 0 {
                if let Some((u, v, placed_by_gaze)) = zones_focus(eyes[i]) {
                    (fu, fv, eye_live) = (u, v, placed_by_gaze);
                }
            }
            (u[i], v[i]) = ((fu * 96.0).round() / 96.0, (fv * 96.0).round() / 96.0);
            live |= eye_live;
        }
        let want = make_circles(g.applied, g.applied_extras, &zones, halves, u, v, g.status.additional_rates);
        g.live[slot as usize] = live;
        if g.wanted[slot as usize] != Some(want) {
            g.wanted[slot as usize] = Some(want);
            REVISION.fetch_add(1, Ordering::Release);
        }
    }
}

/// The tick's follow maps: a bounded LRU (never one uploading, nor the one a slot wants now), then the slots' requests,
/// one upload in flight per slot and size (the gaze outruns the uploads, so a request waits for the newest).
fn follow_maps(g: &mut Global, queue: &ID3D12CommandQueue) {
    if g.applied_extras.follow == 0 {
        g.follow_requests.clear();
        return;
    }
    loop {
        let (mut count, mut victim) = (0usize, None::<usize>);
        for (i, m) in g.maps.iter().enumerate() {
            let Some(c) = m.circles else { continue };
            count += 1;
            let keep = !m.ready || g.wanted[m.slot as usize] == Some(c);
            if !keep && victim.is_none_or(|v| m.last_used < g.maps[v].last_used) {
                victim = Some(i);
            }
        }
        let Some(victim) = victim.filter(|_| count > 12) else { break };
        // Recorded lists and submissions retain any in-flight image.
        g.maps.remove(victim);
    }
    let applied = g.applied;
    for (w, h, slot) in core::mem::take(&mut g.follow_requests) {
        let Some(want) = g.wanted[slot as usize] else { continue };
        let same = |m: &Map| m.circles.is_some() && m.slot == slot && m.width == w && m.height == h;
        if g.maps.iter().any(|m| same(m) && m.settings == applied && m.circles == Some(want)) {
            continue;
        }
        if g.maps.iter().any(|m| same(m) && !m.ready) {
            g.follow_requests.push((w, h, slot));
            continue;
        }
        if g.maps.len() >= 24 {
            break;
        }
        g.map_serial += 1;
        let mut map = Map {
            settings: applied,
            width: w,
            height: h,
            image: None,
            upload: None,
            allocator: None,
            list: None,
            completion: 0,
            last_used: 0,
            ready: false,
            circles: Some(want),
            slot,
            serial: g.map_serial,
        };
        let created = create_map(g, &mut map, queue);
        g.maps.push(map);
        if !created {
            g.status.failed = true;
            break;
        }
    }
}

/// The panel's status lines for the follow mode (`follow`: the panel's key); None where another line stands (a failure,
/// no Tier 2, preparing, the fixed mode -- and, r102, engine stereo without the follow mode: the port's own rate
/// foveation shades then (0.2.6), and from 0.2.8.5 the panel has its status, where ours said "Off: engine stereo
/// needs Follow eye tracking").
pub fn follow_status_lines(s: &Status, follow: bool) -> Option<Vec<std::ffi::CString>> {
    if s.failed || (s.checked && !s.supported) {
        return None;
    }
    let engine = attach().is_some_and(|t| (t.engine_stereo_enabled)());
    if !follow || (s.ready_maps == 0 && s.draws == [0; 2]) {
        return None;
    }
    let (applied, live) = with_global(|g| (g.applied_extras.follow != 0, g.live[0] || g.live[1]));
    if !applied {
        return None;
    }
    let placed = if live { "following the eyes" } else { "fixed placement (no gaze)" };
    let active = format!("Active{} | {placed} | {} px tiles", if engine { " (engine stereo)" } else { "" }, s.tile_size);
    let draws = if engine {
        format!("Draws shaded: left eye {} / right eye {}", s.draws[0], s.draws[1])
    } else {
        format!("Draws shaded: first view {} / second view {}", s.draws[0], s.draws[1])
    };
    Some([active, draws].into_iter().map(|t| std::ffi::CString::new(t).unwrap_or_default()).collect())
}

fn publish_report(t: &Attach, g: &Global) {
    let text = format!(
        "{{\"requested\":{},\"applied\":{},\"checked\":{},\"supported\":{},\"additional\":{},\"failed\":{},\"tile\":{},\"maps\":{},\"draws\":[{},{}],\"scene\":[{},{}],\"eligible\":[{},{}]}}",
        g.requested.mode,
        g.applied.mode,
        g.status.checked as i32,
        g.status.supported as i32,
        g.status.additional_rates as i32,
        g.status.failed as i32,
        g.status.tile_size,
        g.status.ready_maps,
        DRAWS[0].load(Ordering::SeqCst),
        DRAWS[1].load(Ordering::SeqCst),
        SCENE_DRAWS[0].load(Ordering::SeqCst),
        SCENE_DRAWS[1].load(Ordering::SeqCst),
        ELIGIBLE_DRAWS[0].load(Ordering::SeqCst),
        ELIGIBLE_DRAWS[1].load(Ordering::SeqCst)
    );
    if t.report.is_null() || t.report_bytes == 0 {
        return;
    }
    // SAFETY: the attached export (seqlock: odd while it is written).
    unsafe {
        let seq = &*t.report_seq;
        seq.fetch_add(1, Ordering::SeqCst);
        let n = text.len().min(t.report_bytes - 1);
        core::ptr::copy_nonoverlapping(text.as_ptr(), t.report, n);
        *t.report.add(n) = 0;
        seq.fetch_add(1, Ordering::SeqCst);
    }
}

/// Tick: once per presented frame on the present queue: the report, the device's support, settings applied, maps
/// finished, retired and built.
pub fn tick(current: &ID3D12Device, queue: &ID3D12CommandQueue) {
    let _internal = cvr_host::probe::Internal::new();
    // FOV-02: a change of the follow key decides again whether VRS runs under engine stereo (the panel sets it after
    // the settings), and the halves' viewports are told apart while it is asked for.
    let follow = crate::vrs::extras().follow != 0;
    if FOLLOW_SEEN.swap(follow, Ordering::Relaxed) != follow {
        set_settings(get_settings());
    }
    let stereo = attach().is_some_and(|t| (t.engine_stereo_enabled)());
    STEREO_FOLLOW.store(stereo && follow, Ordering::Relaxed);
    // SAFETY: a plain clock read.
    let now = unsafe { GetTickCount64() };
    // Advance and snapshot unified foveated region outside `GLOBAL` lock to avoid nested mutex ordering.
    let (fov_applied, fov_apply_after, editing) = crate::foveated::update_and_delay_state(now);
    with_global(|g| {
        if now.wrapping_sub(g.last_report) >= 250 {
            g.last_report = now;
            if let Some(t) = attach() {
                publish_report(t, g);
            }
        }
        // Both engine-stereo VRS (rate_foveation.rs) and AER VRS (here) follow the unified applied region and
        // synchronized debounce deadline from `crate::foveated`.
        let next = resolve_tick_applied(g.applied, g.requested.mode, g.apply_after, fov_applied, fov_apply_after, editing, now);
        if next != g.applied {
            g.applied = next;
            g.requests.clear();
            REVISION.fetch_add(1, Ordering::Release);
        }
        // FOV-02 on 0.2.6 (r72): said when the follow mode's map takes the engine stereo frame over, and gives it back
        let owns = follow_owns_rate();
        if FOLLOW_OWNS_SAID.swap(owns, Ordering::Relaxed) != owns {
            cvr_host::log!(
                "[vrs] {} (FOV-02)\n",
                if owns {
                    "the follow mode's map (VRS follows the eyes) shades the engine stereo frame: 0.2.6's rate foveation stands aside"
                } else {
                    "the follow mode's map no longer shades the engine stereo frame: 0.2.6's rate foveation may run"
                }
            );
        }
        #[cfg(feature = "rust-build")]
        crate::rate_foveation::tick(g.applied.mode);
        crate::engine_vrs::tick();
        if !ENABLED.load(Ordering::Relaxed) {
            return;
        }
        if g.device.as_ref().is_some_and(|d| d.as_raw() != current.as_raw()) {
            g.status.failed = true;
            return;
        }
        if !g.status.checked {
            g.device = Some(current.clone());
            g.status.checked = true;
            let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS6::default();
            // SAFETY: the options struct and its size.
            let ok = unsafe {
                current.CheckFeatureSupport(
                    D3D12_FEATURE_D3D12_OPTIONS6,
                    &mut options as *mut _ as *mut c_void,
                    core::mem::size_of_val(&options) as u32,
                )
            }
            .is_ok();
            g.status.supported = ok && options.VariableShadingRateTier.0 >= D3D12_VARIABLE_SHADING_RATE_TIER_2.0 && options.ShadingRateImageTileSize > 0;
            g.status.tile_size = options.ShadingRateImageTileSize;
            g.status.additional_rates = options.AdditionalShadingRatesSupported.as_bool();
            if g.status.supported {
                // SAFETY: the live device.
                match unsafe { current.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) } {
                    Ok(f) => g.fence = Some(f),
                    Err(_) => g.status.failed = true,
                }
            }
            REVISION.fetch_add(1, Ordering::Release);
        }
        if !g.status.supported || g.status.failed {
            return;
        }
        follow_tick(g, now, stereo);
        // SAFETY: the port's live fence.
        let done = g.fence.as_ref().map_or(0, |f| unsafe { f.GetCompletedValue() });
        if done == u64::MAX {
            g.status.failed = true;
            return;
        }
        g.status.ready_maps = 0;
        let applied = g.applied;
        for map in &mut g.maps {
            if map.completion != 0 && map.completion <= done {
                if !map.ready {
                    REVISION.fetch_add(1, Ordering::Release);
                }
                map.ready = true;
                map.upload = None;
                map.allocator = None;
                map.list = None;
                if map.settings == applied {
                    g.status.ready_maps += 1;
                }
            }
        }
        g.maps.retain(|m| !(m.ready && m.settings != applied));
        // FOV-02: the follow mode's maps and the fixed ones are not kept across a switch between them.
        let follow_on = g.applied_extras.follow != 0;
        g.maps.retain(|m| !(m.ready && m.circles.is_some() != follow_on));
        if applied.mode == 0 {
            return;
        }
        // FOV-02: the follow mode's maps.
        follow_maps(g, queue);
        let pending = core::mem::take(&mut g.requests);
        for (w, h) in pending {
            if g.maps.iter().any(|m| m.width == w && m.height == h && m.settings == applied) {
                continue;
            }
            if g.maps.len() >= 16 {
                let mut victim: Option<usize> = None;
                for (i, m) in g.maps.iter().enumerate() {
                    if m.ready && victim.is_none_or(|v| m.last_used < g.maps[v].last_used) {
                        victim = Some(i);
                    }
                }
                let Some(victim) = victim else { break };
                // Recorded lists and submissions retain any in-flight image.
                g.maps.remove(victim);
            }
            let mut map = Map {
                settings: applied,
                width: w,
                height: h,
                image: None,
                upload: None,
                allocator: None,
                list: None,
                completion: 0,
                last_used: 0,
                ready: false,
                circles: None,
                slot: 0,
                serial: 0,
            };
            let created = create_map(g, &mut map, queue);
            g.maps.push(map);
            if !created {
                g.status.failed = true;
                break;
            }
        }
    });
}
/// Shutdown: off; uploads already submitted stay retained until their fence completes.
pub fn shutdown() {
    ENABLED.store(false, Ordering::Relaxed);
    RECORDING_EPOCH.fetch_add(1, Ordering::Release);
    with_global(|g| {
        g.requests.clear();
        // SAFETY: the port's live fence.
        let done = g.fence.as_ref().map_or(0, |f| unsafe { f.GetCompletedValue() });
        g.maps.retain(|m| !(m.completion != 0 && m.completion <= done));
    });
}

// The header's forwarders (FixedVrs.hpp in the Rust build).

#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_get_settings() -> Settings {
    get_settings()
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_set_settings(s: Settings) {
    set_settings(s);
}
/// # Safety
/// `out` points to a Status.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_get_status(out: *mut Status) {
    // SAFETY: the caller's output.
    unsafe { *out = get_status() };
}
/// # Safety
/// `pso` is null or live; `desc` points to its description.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_graphics_created(pso: *mut c_void, desc: *const D3D12_GRAPHICS_PIPELINE_STATE_DESC) {
    // SAFETY: the caller's pipeline and description.
    if let (Some(p), Some(d)) = (unsafe { ID3D12PipelineState::from_raw_borrowed(&pso) }, unsafe { desc.as_ref() }) {
        graphics_created(p, d);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_reset(list: *mut c_void, known: bool, pso: *mut c_void) {
    reset(list, known, pso);
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_invalidate(list: *mut c_void) {
    invalidate(list);
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_pipeline(list: *mut c_void, pso: *mut c_void) {
    pipeline(list, pso);
}
/// # Safety
/// `v` points to `count` viewports (or is null).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_viewports(list: *mut c_void, count: u32, v: *const D3D12_VIEWPORT) {
    // SAFETY: the caller's viewport, when there is exactly one.
    viewports(list, count, if count == 1 { unsafe { v.as_ref() } } else { None });
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_targets(list: *mut c_void, count: u32, depth: bool) {
    targets(list, count, depth);
}
/// # Safety
/// `combiners` is null or points to two combiners.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_shading_rate(list: *mut c_void, rate: D3D12_SHADING_RATE, combiners: *const [D3D12_SHADING_RATE_COMBINER; 2]) {
    // SAFETY: the caller's combiners.
    shading_rate(list, rate, unsafe { combiners.as_ref() });
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_shading_image(list: *mut c_void, image: *mut c_void) {
    shading_image(list, image);
}
/// # Safety
/// `device` and `queue` are null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_tick(device: *mut c_void, queue: *mut c_void) {
    // SAFETY: borrowed for this call.
    if let (Some(d), Some(q)) = (unsafe { ID3D12Device::from_raw_borrowed(&device) }, unsafe {
        ID3D12CommandQueue::from_raw_borrowed(&queue)
    }) {
        tick(d, q);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn cvr_vrs_shutdown() {
    shutdown();
}
/// # Safety
/// As prepare_draw.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_prepare_draw(list: *mut c_void, node: u32, eye: i32, set_rate: Option<RateFn>, set_image: Option<ImageFn>) {
    // SAFETY: the engine's list and setters.
    unsafe { prepare_draw(list, node, eye, set_rate, set_image) };
}
/// # Safety
/// As restore.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvr_vrs_restore(list: *mut c_void) {
    // SAFETY: the engine's list.
    unsafe { restore(list) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaze_loss_holds_only_the_tracked_eye_then_returns_to_fixed() {
        use cvr_camera::gaze::Point;
        with_global(|g| {
            let fixed = (0.5, 0.5);
            let sample = Point { u: 0.75, v: 0.25, valid: true };
            let mut eye = Follower::NEW;
            eye.update(sample, fixed.0, fixed.1, 10, 0.0, &FOLLOW);
            let saved = (g.followers, g.follow_ms);
            g.followers = [eye, Follower::NEW];
            let held = 10 + FOLLOW.hold_ms;
            let left = follow_focus(g, 0, fixed, held);
            let right = follow_focus(g, 1, fixed, held);
            let returned = follow_focus(g, 0, fixed, held + FOLLOW.return_ms);
            (g.followers, g.follow_ms) = saved;
            assert_eq!(left, (sample.u, sample.v, true));
            assert_eq!(right, (fixed.0, fixed.1, false));
            assert_eq!(returned, right);
        });
    }

    #[test]
    fn tick_syncs_mode_and_region_with_foveated_delay() {
        let mut applied = Settings::default();
        let mut fov = crate::foveated::SettingsDelay::NEW;
        // Enable VRS at t=0 (vrs_apply_after=1000) and drag width 70 -> 45, holding until t=1500.
        let mut req_fov = crate::foveated::Settings::default();
        req_fov.width_percent = 45.0;
        fov.set_editing(true, 0);
        fov.request(req_fov, 0);
        // Release at t=1500 -> fov.apply_after becomes 2500.
        fov.set_editing(false, 1500);
        fov.update(1516);
        // Must NOT fire early at t=1516 even though vrs_apply_after (1000) already expired.
        let at_1516 = resolve_tick_applied(applied, 2, 1000, fov.applied, fov.apply_after, fov.editing, 1516);
        assert_eq!((at_1516.mode, at_1516.width), (0, 70.0));
        // Still held at t=2499.
        fov.update(2499);
        let at_2499 = resolve_tick_applied(applied, 2, 1000, fov.applied, fov.apply_after, fov.editing, 2499);
        assert_eq!((at_2499.mode, at_2499.width), (0, 70.0));
        // At t=2500 both mode=2 and width=45 commit atomically on the same tick.
        fov.update(2500);
        applied = resolve_tick_applied(applied, 2, 1000, fov.applied, fov.apply_after, fov.editing, 2500);
        assert_eq!((applied.mode, applied.width), (2, 45.0));

        // Offset-only move applies immediately (0 ms lag) via fov.applied.
        req_fov.offset_x_percent = 8.0;
        fov.request(req_fov, 2600);
        applied = resolve_tick_applied(applied, 2, 1000, fov.applied, fov.apply_after, fov.editing, 2600);
        assert_eq!((applied.mode, applied.width, applied.offset_x), (2, 45.0, 8.0));

        // Turning VRS Off applies immediately even while dragging a dimension slider.
        fov.set_editing(true, 2700);
        applied = resolve_tick_applied(applied, 0, 3700, fov.applied, fov.apply_after, fov.editing, 2700);
        assert_eq!(applied.mode, 0);
    }
}
