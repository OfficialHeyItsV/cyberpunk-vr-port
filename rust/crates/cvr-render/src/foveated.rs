//! Foveated DLSS's policy (formerly src/Render/FoveatedDlssSettings.cpp): its settings (the mode, the full-resolution
//! centre's size in percent of the view and its offset from the lens axis, the boundary overlay), the delayed
//! application (an expensive rebuild waits a second after the last change and while the panel is being edited), and the
//! centre region in render and output pixels.
//!
//! The centre sits on the eye's lens axis -- the point of its rendered image the eye looks straight ahead through (on an
//! asymmetric headset ~12 % of the width towards the nose and ~9 % of the height above the image centre on a Quest 3)
//! -- plus the user's offset. Its crop is chosen so that its origin and size land on whole output pixels: the centre's
//! own DLSS output is then copied into the eye image pixel for pixel, never resampled.
//! FOV-01 part b (ours): the far periphery's scale per mode, the rings' zones and the centre moved with the eyes.
use core::ffi::{c_char, c_void};
use std::sync::Mutex;

use cvr_crt::{cpp_clamp, format, lroundf, ptr, scan, Arg};
use cvr_gpu::foveated_gpu::{Region as GpuRegion, Zone};

/// cvr::foveated::Settings.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Off, Quality, Balanced, Performance, Ultra performance, Extreme (peripheral_scale).
    pub mode: i32,
    pub width_percent: f32,
    pub height_percent: f32,
    pub show_boundary: bool,
    pub offset_x_percent: f32,
    pub offset_y_percent: f32,
    /// INI migration only; explicit axes take precedence.
    pub parsed_dimensions: u8,
}
const DEFAULTS: Settings = Settings {
    mode: 0,
    width_percent: 70.0,
    height_percent: 65.0,
    show_boundary: false,
    offset_x_percent: 0.0,
    offset_y_percent: 0.0,
    parsed_dimensions: 0,
};
/// The offsets' range in percent of the eye image (the placement keeps the region inside the image).
pub const OFFSET_RANGE: f32 = 25.0;
/// parsed_dimensions: the width, the height, the centre's x and y offsets read from their own keys.
const PARSED_WIDTH: u8 = 1;
const PARSED_HEIGHT: u8 = 2;
const PARSED_CENTER_X: u8 = 4;
const PARSED_CENTER_Y: u8 = 8;
/// The image-centred offset the old keys defaulted to (xr_foveated_offset_y=-10: about where a Quest 3's lens axis
/// lies); an old offset is migrated relative to it.
const OLD_DEFAULT_OFFSET_Y: f32 = -10.0;
impl Default for Settings {
    fn default() -> Settings {
        DEFAULTS
    }
}
impl Settings {
    /// SameAllocation: the mode and the centre's dimensions (moving its offset reuses the textures and NGX features).
    pub fn same_allocation(&self, o: &Settings) -> bool {
        self.mode == o.mode
            && self.width_percent == o.width_percent
            && self.height_percent == o.height_percent
    }
    /// SameReconstruction: everything that needs a rebuild (not the boundary overlay).
    pub fn same_reconstruction(&self, o: &Settings) -> bool {
        self.same_allocation(o)
            && self.offset_x_percent == o.offset_x_percent
            && self.offset_y_percent == o.offset_y_percent
    }
}
const _: () = assert!(core::mem::size_of::<Settings>() == 28 && core::mem::offset_of!(Settings, offset_x_percent) == 16);

/// cvr::foveated::Region: the centre in output pixels, its input size and its source origin in render pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub input_w: u32,
    pub input_h: u32,
    pub source_x: u32,
    pub source_y: u32,
}

/// Normalize: the mode 0..5, the centre 20..100% (non-finite: the defaults), its offset within the view.
pub fn normalize(mut v: Settings) -> Settings {
    // FOV keys: 4 (Ultra performance) and 5 (Extreme) are kept as set (FOV-01 part b: a third and a quarter).
    v.mode = v.mode.clamp(0, 5);
    v.width_percent = if v.width_percent.is_finite() { cpp_clamp(v.width_percent, 20.0, 100.0) } else { DEFAULTS.width_percent };
    v.height_percent = if v.height_percent.is_finite() { cpp_clamp(v.height_percent, 20.0, 100.0) } else { DEFAULTS.height_percent };
    let range = OFFSET_RANGE;
    v.offset_x_percent = cpp_clamp(if v.offset_x_percent.is_finite() { v.offset_x_percent } else { DEFAULTS.offset_x_percent }, -range, range);
    v.offset_y_percent = cpp_clamp(if v.offset_y_percent.is_finite() { v.offset_y_percent } else { DEFAULTS.offset_y_percent }, -range, range);
    v.parsed_dimensions = 0;
    v
}
pub fn enabled(v: Settings) -> bool {
    normalize(v).mode != 0
}

/// cvr::foveated::SettingsDelay.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SettingsDelay {
    pub requested: Settings,
    pub applied: Settings,
    pub apply_after: u64,
    pub editing: bool,
}
const _: () = assert!(core::mem::size_of::<SettingsDelay>() == 72 && core::mem::offset_of!(SettingsDelay, apply_after) == 56);
impl SettingsDelay {
    pub const NEW: SettingsDelay = SettingsDelay { requested: DEFAULTS, applied: DEFAULTS, apply_after: 0, editing: false };
    /// A new request: a change that needs a rebuild waits a second; offset moves and the boundary overlay apply at
    /// once, and Off never waits for a pending rebuild.
    pub fn request(&mut self, value: Settings, now: u64) {
        let value = normalize(value);
        if !value.same_allocation(&self.requested) {
            self.apply_after = now + 1000;
        }
        self.requested = value;
        self.applied.show_boundary = value.show_boundary;
        if !enabled(value) {
            self.applied = value;
        } else if self.applied.same_allocation(&value) && !self.editing && now >= self.apply_after {
            self.applied.offset_x_percent = value.offset_x_percent;
            self.applied.offset_y_percent = value.offset_y_percent;
        }
    }
    pub fn set_editing(&mut self, active: bool, now: u64) {
        if active || self.editing {
            self.apply_after = now + 1000;
        }
        self.editing = active;
    }
    pub fn update(&mut self, now: u64) {
        if !self.editing && now >= self.apply_after {
            self.applied = self.requested;
        }
    }
}

/// The straight-ahead point of a rendered image with this window (tangents), as fractions of the image from its left
/// and top edges; the centre for a window that does not hold it.
pub fn axis_of(l: f32, r: f32, d: f32, u: f32) -> [f32; 2] {
    let (sx, sy) = (r - l, u - d);
    if !(sx > 0.0 && sy > 0.0 && l < 0.0 && r > 0.0 && d < 0.0 && u > 0.0) {
        return [0.5, 0.5];
    }
    // Quantised to 1/400: the windows come from float tracking data; the region must not move with their noise.
    let q = |v: f32| (v.clamp(0.1, 0.9) * 400.0).round() / 400.0;
    [q(-l / sx), q(u / sy)]
}

/// The lens axis of physical eye `eye` (0 left, 1 right) in its rendered image: its asymmetric window when the
/// projection gives each eye its own, else the image centre (a symmetric window is centred on the axis).
#[cfg(feature = "rust-build")]
pub fn eye_axis(eye: usize) -> [f32; 2] {
    if eye > 1 || !crate::eye_windows::projection_active() {
        return [0.5, 0.5];
    }
    crate::eye_windows::eye_windows(true).map_or([0.5, 0.5], |w| axis_of(w[eye].l, w[eye].r, w[eye].d, w[eye].u))
}
/// Without the plugin's views (the unit tests' build): the image centre.
#[cfg(not(feature = "rust-build"))]
pub fn eye_axis(_eye: usize) -> [f32; 2] {
    [0.5, 0.5]
}

/// One axis of the centre: a size near `percent` of `full` render pixels and an origin near `centre` (a fraction of
/// `full`) whose images at `scale` output pixels per render pixel are as close to whole pixels as a few pixels' search
/// finds -- the centre's DLSS output then lands on the eye image's pixel grid.
fn place(full: u32, percent: f32, centre: f32, scale: f64) -> (u32, u32) {
    let off_grid = |v: f64| (v - v.round()).abs();
    let least = 32.min(full as i64);
    let wanted = (lroundf(full as f32 * percent / 100.0) as i64).clamp(least, full as i64);
    let mut size = wanted;
    let mut best = f64::MAX;
    for d in -8i64..=8 {
        let candidate = wanted + d;
        if candidate < least || candidate > full as i64 {
            continue;
        }
        let cost = off_grid(candidate as f64 * scale) + d.unsigned_abs() as f64 * 1e-4;
        if cost < best {
            best = cost;
            size = candidate;
        }
    }
    let last = full as i64 - size;
    let wanted_origin = ((centre as f64 * full as f64) - size as f64 * 0.5).round() as i64;
    let mut origin = wanted_origin.clamp(0, last);
    let mut best = f64::MAX;
    for d in -8i64..=8 {
        let candidate = wanted_origin.clamp(0, last) + d;
        if candidate < 0 || candidate > last {
            continue;
        }
        let cost = off_grid(candidate as f64 * scale) + d.unsigned_abs() as f64 * 1e-4;
        if cost < best {
            best = cost;
            origin = candidate;
        }
    }
    (origin as u32, size as u32)
}

/// CenterRegion: the full-resolution centre, at least 32 render pixels, on the lens axis `axis` (fractions of the image,
/// eye_axis) moved by the offset, inside the image, its crop aligned to the output's pixels (place).
pub fn center_region(settings: Settings, render_w: u32, render_h: u32, output_w: u32, output_h: u32, axis: [f32; 2]) -> Region {
    if render_w == 0 || render_h == 0 || output_w == 0 || output_h == 0 {
        return Region::default();
    }
    let s = normalize(settings);
    let (scale_x, scale_y) = (output_w as f64 / render_w as f64, output_h as f64 / render_h as f64);
    let (source_x, input_w) = place(render_w, s.width_percent, axis[0] + s.offset_x_percent / 100.0, scale_x);
    let (source_y, input_h) = place(render_h, s.height_percent, axis[1] + s.offset_y_percent / 100.0, scale_y);
    let x = ((source_x as f64 * scale_x).round() as u32).min(output_w - 1);
    let y = ((source_y as f64 * scale_y).round() as u32).min(output_h - 1);
    Region {
        x,
        y,
        width: ((input_w as f64 * scale_x).round() as u32).clamp(1, output_w - x),
        height: ((input_h as f64 * scale_y).round() as u32).clamp(1, output_h - y),
        input_w,
        input_h,
        source_x,
        source_y,
    }
}

/// Computes `(moved, center_reset, saccade_reset, crop_shift)` between two same-sized central crops.
///
/// Small and medium moves shift central motion vectors by `(next.source_x - prev.source_x, next.source_y - prev.source_y)`
/// so DLSS temporal history tracks the moving crop; jumps larger than 60% of the central crop span reset ONLY the
/// central DLSS feature (`center_reset = true, crop_shift = [0, 0]`) while leaving peripheral DLSS untouched.
pub fn compute_crop_step(explicit_reset: bool, prev: Region, next: Region) -> (bool, bool, bool, [f32; 2]) {
    let moved = prev.x != next.x
        || prev.y != next.y
        || prev.source_x != next.source_x
        || prev.source_y != next.source_y;
    if explicit_reset {
        return (moved, true, false, [0.0, 0.0]);
    }
    if !moved {
        return (false, false, false, [0.0, 0.0]);
    }
    let dx = next.source_x as f32 - prev.source_x as f32;
    let dy = next.source_y as f32 - prev.source_y as f32;
    let large_saccade = dx.abs() > prev.input_w as f32 * 0.60 || dy.abs() > prev.input_h as f32 * 0.60;
    if large_saccade {
        (true, true, true, [0.0, 0.0])
    } else {
        (true, false, false, [dx, dy])
    }
}

/// ParseSetting: one ini line, as `sscanf_s` reads it; xr_foveated_edges (the old form) sets the axes no explicit key set.
///
/// # Safety
/// `line` is a C string.
pub unsafe fn parse_setting(line: *const c_char, v: &mut Settings) -> bool {
    let (mut number, mut amount) = (0i32, 0f32);
    // SAFETY: the caller's line; each field converted into its own type.
    unsafe {
        if scan(line, c"xr_foveated_dlss = %d", &[ptr(&mut number)]) == 1 {
            v.mode = number;
            return true;
        }
        if scan(line, c"xr_foveated_width = %f", &[ptr(&mut amount)]) == 1 {
            v.width_percent = amount;
            v.parsed_dimensions |= PARSED_WIDTH;
            return true;
        }
        if scan(line, c"xr_foveated_height = %f", &[ptr(&mut amount)]) == 1 {
            v.height_percent = amount;
            v.parsed_dimensions |= PARSED_HEIGHT;
            return true;
        }
        if scan(line, c"xr_foveated_center_x = %f", &[ptr(&mut amount)]) == 1 {
            v.offset_x_percent = amount;
            v.parsed_dimensions |= PARSED_CENTER_X;
            return true;
        }
        if scan(line, c"xr_foveated_center_y = %f", &[ptr(&mut amount)]) == 1 {
            v.offset_y_percent = amount;
            v.parsed_dimensions |= PARSED_CENTER_Y;
            return true;
        }
        // The old keys were offsets from the image centre; their default (0, -10) put the region about on a Quest 3's
        // lens axis, so an old offset becomes one from the axis relative to that default.
        if scan(line, c"xr_foveated_offset_x = %f", &[ptr(&mut amount)]) == 1 {
            if v.parsed_dimensions & PARSED_CENTER_X == 0 {
                v.offset_x_percent = amount;
            }
            return true;
        }
        if scan(line, c"xr_foveated_offset_y = %f", &[ptr(&mut amount)]) == 1 {
            if v.parsed_dimensions & PARSED_CENTER_Y == 0 {
                v.offset_y_percent = amount - OLD_DEFAULT_OFFSET_Y;
            }
            return true;
        }
        if scan(line, c"xr_foveated_edges = %f", &[ptr(&mut amount)]) == 1 {
            let size = 100.0 - 2.0 * cpp_clamp(amount, 0.0, 40.0);
            if v.parsed_dimensions & PARSED_WIDTH == 0 {
                v.width_percent = if amount.is_finite() { size } else { DEFAULTS.width_percent };
            }
            if v.parsed_dimensions & PARSED_HEIGHT == 0 {
                v.height_percent = if amount.is_finite() { size } else { DEFAULTS.height_percent };
            }
            return true;
        }
        if scan(line, c"xr_foveated_boundary = %d", &[ptr(&mut number)]) == 1 {
            v.show_boundary = number != 0;
            return true;
        }
        // FOV keys: the members 0.2.5.9's Settings has no room for, applied as read.
        if parse_extra(line) {
            return true;
        }
    }
    false
}

/// WriteSettings' text.
pub fn settings_text(v: Settings) -> std::ffi::CString {
    let v = normalize(v);
    format(
        c"xr_foveated_dlss=%d\nxr_foveated_width=%.2f\nxr_foveated_height=%.2f\nxr_foveated_boundary=%d\nxr_foveated_center_x=%.2f\nxr_foveated_center_y=%.2f\n",
        &[
            Arg::I(v.mode),
            Arg::F(v.width_percent as f64),
            Arg::F(v.height_percent as f64),
            Arg::I(v.show_boundary as i32),
            Arg::F(v.offset_x_percent as f64),
            Arg::F(v.offset_y_percent as f64),
        ],
    )
}

// ---- FOV keys: our keys beside 0.2.5.9's Settings (its size is fixed by the C++ half's static_assert)

/// The keys the Settings struct has no room for, kept in Rust beside it and in the panel's snapshot (its last
/// members): eye tracking's (FOV-01 part a) and the zones' (part b: the round centre, the rings).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extras {
    /// xr_foveated_gaze: the first follow setting (FOV-01 part a), kept in the ini and the snapshot; on 0.2.7 the
    /// centre follows the eyes with Region tracking (xr_eye_tracked_foveation) instead.
    pub gaze_follow: i32,
    /// xr_foveated_round (part b): the centre blended in as a circle.
    pub round_center: i32,
    /// xr_foveated_zones (part b): 2..4 (3 and 4 add rings).
    pub zones: i32,
    /// xr_foveated_ring1_size / _ring2_size (part b): each ring's diameter, percent of the view.
    pub ring_size_percent: [f32; 2],
    /// xr_foveated_ring1_scale / _ring2_scale (part b): each ring's resolution, percent.
    pub ring_scale_percent: [f32; 2],
    /// xr_eye_gaze_offset_x / _y: the eye-tracking offset, degrees (yaw right, pitch up).
    pub gaze_offset_deg: [f32; 2],
    /// xr_foveated_gaze_offset_x / _y: the first version's offsets, percent of the eye image (+y down), converted to
    /// degrees once an eye image is known.
    pub gaze_offset_percent: [f32; 2],
}
const _: () = assert!(core::mem::size_of::<Extras>() == 44);
pub const EXTRAS_DEFAULTS: Extras = Extras {
    gaze_follow: 0,
    round_center: 1,
    zones: 2,
    ring_size_percent: [80.0, 92.0],
    ring_scale_percent: [75.0, 50.0],
    gaze_offset_deg: [0.0; 2],
    gaze_offset_percent: [0.0; 2],
};
/// NormalizeExtras (the old Normalize's part): the zones 2..4, each ring at least 5 % wider than the zone inside it
/// (the centre's smaller side first) within 20..100, the rings' resolution 20..100, the offsets within 15 degrees and
/// 25 %.
pub fn normalize_extras(mut e: Extras, s: Settings) -> Extras {
    let s = normalize(s);
    let finite = |x: f32, fallback: f32| if x.is_finite() { x } else { fallback };
    e.gaze_follow = (e.gaze_follow != 0) as i32;
    e.round_center = (e.round_center != 0) as i32;
    e.zones = e.zones.clamp(2, 4);
    let mut inside = s.width_percent.min(s.height_percent);
    for i in 0..2 {
        let size = finite(e.ring_size_percent[i], EXTRAS_DEFAULTS.ring_size_percent[i]);
        e.ring_size_percent[i] = cpp_clamp(size.max(inside + 5.0), 20.0, 100.0);
        inside = e.ring_size_percent[i];
        e.ring_scale_percent[i] = cpp_clamp(finite(e.ring_scale_percent[i], EXTRAS_DEFAULTS.ring_scale_percent[i]), 20.0, 100.0);
    }
    for i in 0..2 {
        e.gaze_offset_deg[i] = cpp_clamp(finite(e.gaze_offset_deg[i], 0.0), -15.0, 15.0);
        e.gaze_offset_percent[i] = cpp_clamp(finite(e.gaze_offset_percent[i], 0.0), -25.0, 25.0);
    }
    e
}
static EXTRAS: Mutex<Extras> = Mutex::new(EXTRAS_DEFAULTS);
fn extras_lock() -> std::sync::MutexGuard<'static, Extras> {
    EXTRAS.lock().unwrap_or_else(|p| p.into_inner())
}
/// The keys in effect.
pub fn extras() -> Extras {
    *extras_lock()
}
/// Set from the panel's snapshot (normalized against the centre requested).
pub fn set_extras(e: Extras) {
    let s = delay().requested;
    *extras_lock() = normalize_extras(e, s);
}
/// One of our keys, as `sscanf_s` reads it, into the keys in effect (the ini's poll applies what it reads).
///
/// # Safety
/// `line` is a C string.
unsafe fn parse_extra(line: *const c_char) -> bool {
    let (mut number, mut amount) = (0i32, 0f32);
    let mut guard = extras_lock();
    let e = &mut *guard;
    // SAFETY: the caller's line; each field converted into its own type.
    unsafe {
        let int_keys: [(&core::ffi::CStr, &mut i32); 3] = [
            (c"xr_foveated_gaze = %d", &mut e.gaze_follow),
            (c"xr_foveated_round = %d", &mut e.round_center),
            (c"xr_foveated_zones = %d", &mut e.zones),
        ];
        for (format, field) in int_keys {
            if scan(line, format, &[ptr(&mut number)]) == 1 {
                *field = number;
                return true;
            }
        }
        let [size1, size2] = &mut e.ring_size_percent;
        let [scale1, scale2] = &mut e.ring_scale_percent;
        let [deg_x, deg_y] = &mut e.gaze_offset_deg;
        let [pct_x, pct_y] = &mut e.gaze_offset_percent;
        let float_keys: [(&core::ffi::CStr, &mut f32); 8] = [
            (c"xr_foveated_ring1_size = %f", size1),
            (c"xr_foveated_ring1_scale = %f", scale1),
            (c"xr_foveated_ring2_size = %f", size2),
            (c"xr_foveated_ring2_scale = %f", scale2),
            (c"xr_eye_gaze_offset_x = %f", deg_x),
            (c"xr_eye_gaze_offset_y = %f", deg_y),
            (c"xr_foveated_gaze_offset_x = %f", pct_x),
            (c"xr_foveated_gaze_offset_y = %f", pct_y),
        ];
        for (format, field) in float_keys {
            if scan(line, format, &[ptr(&mut amount)]) == 1 {
                *field = amount;
                return true;
            }
        }
    }
    false
}
/// FOV-01 part b: the keys whose change needs a rebuild (the zones, the rings' sizes and resolutions; the old
/// SameReconstruction's part), applied as the settings are: a second after their last change and never while the
/// panel is being edited. The rest of the keys apply at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zones {
    pub zones: i32,
    pub ring_size_percent: [f32; 2],
    pub ring_scale_percent: [f32; 2],
}
impl Zones {
    pub fn of(e: &Extras) -> Zones {
        Zones { zones: e.zones, ring_size_percent: e.ring_size_percent, ring_scale_percent: e.ring_scale_percent }
    }
    /// The zones over the other keys of `e`, normalized against the centre of `s`.
    pub fn in_extras(self, e: Extras, s: Settings) -> Extras {
        normalize_extras(
            Extras { zones: self.zones, ring_size_percent: self.ring_size_percent, ring_scale_percent: self.ring_scale_percent, ..e },
            s,
        )
    }
}
/// SettingsDelay's rule for the zones.
#[derive(Clone, Copy, Debug)]
pub struct ZonesDelay {
    pub requested: Zones,
    pub applied: Zones,
    pub apply_after: u64,
    pub editing: bool,
}
impl ZonesDelay {
    pub const NEW: ZonesDelay = ZonesDelay {
        requested: Zones { zones: EXTRAS_DEFAULTS.zones, ring_size_percent: EXTRAS_DEFAULTS.ring_size_percent, ring_scale_percent: EXTRAS_DEFAULTS.ring_scale_percent },
        applied: Zones { zones: EXTRAS_DEFAULTS.zones, ring_size_percent: EXTRAS_DEFAULTS.ring_size_percent, ring_scale_percent: EXTRAS_DEFAULTS.ring_scale_percent },
        apply_after: 0,
        editing: false,
    };
    /// The zones asked for now: a change waits a second; with foveation off they apply at once.
    pub fn update(&mut self, wanted: Zones, on: bool, now: u64) {
        if wanted != self.requested {
            self.requested = wanted;
            self.apply_after = now + 1000;
        }
        if !on || (!self.editing && now >= self.apply_after) {
            self.applied = self.requested;
        }
    }
    pub fn set_editing(&mut self, active: bool, now: u64) {
        if active || self.editing {
            self.apply_after = now + 1000;
        }
        self.editing = active;
    }
}
static ZONES_DELAY: Mutex<ZonesDelay> = Mutex::new(ZonesDelay::NEW);
fn zones_delay() -> std::sync::MutexGuard<'static, ZonesDelay> {
    ZONES_DELAY.lock().unwrap_or_else(|p| p.into_inner())
}
/// The zones the passes are built with now.
pub fn applied_zones() -> Zones {
    zones_delay().applied
}
/// The keys in effect with the zones applied, normalized against `s` (the settings applied): what the passes and VRS's
/// follow mode draw.
pub fn applied_extras(s: Settings) -> Extras {
    applied_zones().in_extras(extras(), s)
}

/// PeripheralScale: the far periphery's share of the render resolution for a mode -- Off and Quality 1, Balanced 0.75,
/// Performance 0.5, Ultra performance a third, Extreme a quarter.
pub fn peripheral_scale(mode: i32) -> f32 {
    const SCALES: [f32; 6] = [1.0, 1.0, 0.75, 0.5, 1.0 / 3.0, 0.25];
    SCALES[mode.clamp(0, 5) as usize]
}
/// RingZone: ring `ring` (0 inner, 1 outer) round the focus (render pixels) -- the square on the eye image bounding its
/// circle (the diameter a share of each axis), clamped inside the image, reconstructed at the ring's resolution
/// (DLAA: input = output), and the rectangle of the output it covers; disabled when the settings have no such ring.
#[allow(clippy::too_many_arguments)]
pub fn ring_zone(settings: Settings, zones: Zones, ring: usize, focus_x: f32, focus_y: f32, render_w: u32, render_h: u32, output_w: u32, output_h: u32) -> Zone {
    let s = normalize(settings);
    let e = zones.in_extras(EXTRAS_DEFAULTS, s);
    let mut z = Zone::default();
    if ring >= 2 || ring as i32 >= e.zones - 2 || render_w == 0 || render_h == 0 || output_w == 0 || output_h == 0 {
        return z;
    }
    if !focus_x.is_finite() || !focus_y.is_finite() {
        return z;
    }
    let percent = e.ring_size_percent[ring];
    z.crop_w = (lroundf(render_w as f32 * percent / 100.0).max(0) as u32).max(32).min(render_w);
    z.crop_h = (lroundf(render_h as f32 * percent / 100.0).max(0) as u32).max(32).min(render_h);
    let origin = |focus: f32, size: u32, full: u32| (i64::from(lroundf(focus - size as f32 * 0.5))).clamp(0, i64::from(full - size)) as u32;
    z.crop_x = origin(focus_x, z.crop_w, render_w);
    z.crop_y = origin(focus_y, z.crop_h, render_h);
    let scale = e.ring_scale_percent[ring] / 100.0;
    z.dlss.input_w = (lroundf(z.crop_w as f32 * scale).max(0) as u32).max(32);
    z.dlss.width = z.dlss.input_w;
    z.dlss.input_h = (lroundf(z.crop_h as f32 * scale).max(0) as u32).max(32);
    z.dlss.height = z.dlss.input_h;
    z.out_w = output_w.min((f64::from(z.crop_w) * f64::from(output_w) / f64::from(render_w)).ceil() as u32);
    z.out_h = output_h.min((f64::from(z.crop_h) * f64::from(output_h) / f64::from(render_h)).ceil() as u32);
    z.out_x = ((f64::from(z.crop_x) * f64::from(output_w) / f64::from(render_w)) as u32).min(output_w - z.out_w);
    z.out_y = ((f64::from(z.crop_y) * f64::from(output_h) / f64::from(render_h)) as u32).min(output_h - z.out_h);
    z.enabled = true;
    z
}
/// MoveRegion: the same region with its crop origin moved to `source_x`, `source_y` on the render grid (clamped inside
/// it); the output rectangle follows, kept inside the output after the rounding. The size is unchanged, so the private
/// NGX features and textures stay valid. r72 (0.2.6): the origin is taken within three render pixels of the one asked
/// for where its image lands on a whole output pixel (aligned_origin), because 0.2.6's Composite copies the centre's
/// output into the eye image pixel for pixel from the region's output origin.
pub fn move_region(mut r: GpuRegion, source_x: u32, source_y: u32, render_w: u32, render_h: u32, output_w: u32, output_h: u32) -> GpuRegion {
    if render_w == 0 || render_h == 0 || output_w == 0 || output_h == 0 || r.input_w > render_w || r.input_h > render_h {
        return r;
    }
    let (scale_x, scale_y) = (f64::from(output_w) / f64::from(render_w), f64::from(output_h) / f64::from(render_h));
    r.source_x = aligned_origin(source_x.min(render_w - r.input_w), render_w - r.input_w, scale_x);
    r.source_y = aligned_origin(source_y.min(render_h - r.input_h), render_h - r.input_h, scale_y);
    r.x = (f64::from(r.source_x) * scale_x).round() as u32;
    r.y = (f64::from(r.source_y) * scale_y).round() as u32;
    if r.width <= output_w && r.x > output_w - r.width {
        r.x = output_w - r.width;
    }
    if r.height <= output_h && r.y > output_h - r.height {
        r.y = output_h - r.height;
    }
    r
}
/// The origin within three render pixels of `wanted` (and within 0..=`last`) whose image at `scale` output pixels per
/// render pixel is nearest a whole output pixel; the nearer to `wanted` of two as good.
pub fn aligned_origin(wanted: u32, last: u32, scale: f64) -> u32 {
    let off_grid = |v: f64| (v - v.round()).abs();
    let mut best = (f64::MAX, wanted.min(last));
    for d in -3i64..=3 {
        let candidate = i64::from(wanted) + d;
        if candidate < 0 || candidate > i64::from(last) {
            continue;
        }
        let cost = off_grid(candidate as f64 * scale) + d.unsigned_abs() as f64 * 1e-3;
        if cost < best.0 {
            best = (cost, candidate as u32);
        }
    }
    best.1
}

/// Our keys' text, after the stock ones and in the old file's order.
pub fn extras_text(e: Extras, s: Settings) -> std::ffi::CString {
    let e = normalize_extras(e, s);
    format(
        c"xr_foveated_gaze=%d\nxr_foveated_round=%d\nxr_foveated_zones=%d\nxr_foveated_ring1_size=%.2f\nxr_foveated_ring1_scale=%.2f\nxr_foveated_ring2_size=%.2f\nxr_foveated_ring2_scale=%.2f\nxr_eye_gaze_offset_x=%.2f\nxr_eye_gaze_offset_y=%.2f\nxr_foveated_gaze_offset_x=%.2f\nxr_foveated_gaze_offset_y=%.2f\n",
        &[
            Arg::I(e.gaze_follow),
            Arg::I(e.round_center),
            Arg::I(e.zones),
            Arg::F(e.ring_size_percent[0] as f64),
            Arg::F(e.ring_scale_percent[0] as f64),
            Arg::F(e.ring_size_percent[1] as f64),
            Arg::F(e.ring_scale_percent[1] as f64),
            Arg::F(e.gaze_offset_deg[0] as f64),
            Arg::F(e.gaze_offset_deg[1] as f64),
            Arg::F(e.gaze_offset_percent[0] as f64),
            Arg::F(e.gaze_offset_percent[1] as f64),
        ],
    )
}
/// Our keys written to vrport.ini's FILE (after cvr_foveated_write_settings).
///
/// # Safety
/// `file` is an open C runtime FILE.
pub unsafe fn write_extras(file: *mut c_void, e: Extras, s: Settings) {
    // SAFETY: the caller's FILE.
    unsafe { cvr_crt::fputs_to(file, &extras_text(e, s)) };
}

// ---- the settings the passes read (GetSettings / SetSettings ...)

static DELAY: Mutex<SettingsDelay> = Mutex::new(SettingsDelay::NEW);
fn delay() -> std::sync::MutexGuard<'static, SettingsDelay> {
    DELAY.lock().unwrap_or_else(|p| p.into_inner())
}
fn tick_ms() -> u64 {
    // SAFETY: a plain clock read.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}

// ---- the C ABI (include/Render/FoveatedDlss.hpp)

#[no_mangle]
pub extern "C" fn cvr_foveated_normalize(v: Settings) -> Settings {
    normalize(v)
}
#[no_mangle]
pub extern "C" fn cvr_foveated_enabled(v: Settings) -> bool {
    enabled(v)
}
#[no_mangle]
pub extern "C" fn cvr_foveated_get_settings() -> Settings {
    delay().requested
}
#[no_mangle]
pub extern "C" fn cvr_foveated_get_applied_settings() -> Settings {
    delay().applied
}
#[no_mangle]
pub extern "C" fn cvr_foveated_set_settings(v: Settings) {
    delay().request(v, tick_ms());
}
#[no_mangle]
pub extern "C" fn cvr_foveated_set_ui_editing(active: bool) {
    let now = tick_ms();
    delay().set_editing(active, now);
    // FOV-01 part b: the ring sliders hold the zones' rebuild as the centre's hold the settings'.
    zones_delay().set_editing(active, now);
}
#[no_mangle]
pub extern "C" fn cvr_foveated_update_settings() {
    let now = tick_ms();
    let on = {
        let mut d = delay();
        d.update(now);
        enabled(d.applied)
    };
    // FOV-01 part b: the zones asked for now, applied as the settings are.
    let wanted = Zones::of(&extras());
    zones_delay().update(wanted, on, now);
}
#[no_mangle]
pub extern "C" fn cvr_foveated_center_region(v: Settings, render_w: u32, render_h: u32, output_w: u32, output_h: u32) -> Region {
    center_region(v, render_w, render_h, output_w, output_h, [0.5, 0.5])
}
/// # Safety
/// `line` is a C string, `v` a Settings.
#[no_mangle]
pub unsafe extern "C" fn cvr_foveated_parse_setting(line: *const c_char, v: *mut Settings) -> bool {
    // SAFETY: the caller's line and settings.
    match unsafe { v.as_mut() } {
        Some(v) if !line.is_null() => unsafe { parse_setting(line, v) },
        _ => false,
    }
}
/// # Safety
/// `file` is an open C runtime FILE.
#[no_mangle]
pub unsafe extern "C" fn cvr_foveated_write_settings(file: *mut c_void, v: Settings) {
    // SAFETY: the caller's FILE.
    unsafe { cvr_crt::fputs_to(file, &settings_text(v)) };
}
/// SettingsDelay::Request on the caller's delay.
///
/// # Safety
/// `d` is a SettingsDelay.
#[no_mangle]
pub unsafe extern "C" fn cvr_foveated_delay_request(d: *mut SettingsDelay, v: Settings, now: u64) {
    // SAFETY: the caller's delay.
    if let Some(d) = unsafe { d.as_mut() } {
        d.request(v, now);
    }
}
/// # Safety
/// `d` is a SettingsDelay.
#[no_mangle]
pub unsafe extern "C" fn cvr_foveated_delay_set_editing(d: *mut SettingsDelay, active: bool, now: u64) {
    // SAFETY: the caller's delay.
    if let Some(d) = unsafe { d.as_mut() } {
        d.set_editing(active, now);
    }
}
/// # Safety
/// `d` is a SettingsDelay.
#[no_mangle]
pub unsafe extern "C" fn cvr_foveated_delay_update(d: *mut SettingsDelay, now: u64) {
    // SAFETY: the caller's delay.
    if let Some(d) = unsafe { d.as_mut() } {
        d.update(now);
    }
}

fn le_u16(b: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(off..off + 2)?.try_into().ok()?))
}
fn le_u32(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

/// Returns `true` when a PE image's `IMAGE_EXPORT_DIRECTORY.Name` is `"nvngx_dlss.dll"` (identifying DLSS Super
/// Resolution across `nvngx_dlss.dll`, NGX OTA `.bin` modules, and custom overrides).
pub fn pe_export_name_is_dlss_sr<'a>(mut read_at: impl FnMut(usize, usize) -> Option<&'a [u8]>) -> bool {
    let mut check = || -> Option<bool> {
        let dos = read_at(0, 64)?;
        if dos.len() < 64 || le_u16(dos, 0)? != 0x5A4D {
            return Some(false);
        }
        let pe = le_u32(dos, 0x3C)? as usize;
        let coff = read_at(pe, 24)?;
        if coff.len() < 24 || le_u32(coff, 0)? != 0x0000_4550 {
            return Some(false);
        }
        let opt = read_at(pe.checked_add(24)?, usize::from(le_u16(coff, 20)?).min(240))?;
        let (size_of_image, exp_rva, exp_size) = match le_u16(opt, 0)? {
            0x020B if opt.len() >= 120 => (le_u32(opt, 56)?, le_u32(opt, 112)?, le_u32(opt, 116)?),
            0x010B if opt.len() >= 104 => (le_u32(opt, 56)?, le_u32(opt, 96)?, le_u32(opt, 100)?),
            _ => return Some(false),
        };
        if exp_rva == 0 || exp_size < 40 || exp_rva.checked_add(40)? > size_of_image {
            return Some(false);
        }
        let exp = read_at(exp_rva as usize, 40)?;
        if exp.len() < 40 {
            return Some(false);
        }
        let name_rva = le_u32(exp, 12)? as usize;
        let image_size = size_of_image as usize;
        if name_rva == 0 || name_rva >= image_size || (image_size - name_rva).min(64) < 15 {
            return Some(false);
        }
        let name = read_at(name_rva, 15)?;
        Some(name.len() >= 15 && name[14] == 0 && name[..14].eq_ignore_ascii_case(b"nvngx_dlss.dll"))
    };
    check().unwrap_or(false)
}

/// Returns `true` when `path` points to the game's shipped `\bin\x64\nvngx_dlss.dll`.
pub fn is_shipped_game_dlss_path(path: &str) -> bool {
    let suffix = b"\\bin\\x64\\nvngx_dlss.dll";
    let bytes = path.as_bytes();
    bytes.len() >= suffix.len()
        && bytes[bytes.len() - suffix.len()..].iter().zip(suffix).all(|(&a, &b)| {
            (if a == b'/' { b'\\' } else { a }).eq_ignore_ascii_case(&b)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_region_lands_on_output_pixels() {
        let s = Settings { mode: 1, width_percent: 60.0, height_percent: 60.0, show_boundary: false, offset_x_percent: 0.0, offset_y_percent: 0.0, parsed_dimensions: 0 };
        for (render, output) in [(1485u32, 2560u32), (1081, 1864), (1169, 2016)] {
            let r = center_region(s, render, render, output, output, [0.5, 0.5]);
            let scale = output as f64 / render as f64;
            assert!((r.input_w as i64 - (render as f64 * 0.6).round() as i64).abs() <= 8);
            assert!(((r.source_x as f64 + r.input_w as f64 * 0.5) - render as f64 * 0.5).abs() <= 9.0);
            // origin and size within a twentieth of an output pixel of whole pixels
            for v in [r.source_x as f64 * scale, r.input_w as f64 * scale] {
                assert!((v - v.round()).abs() < 0.05, "{render}->{output}: {v}");
            }
            assert!(r.x + r.width <= output && r.y + r.height <= output);
        }
    }

    #[test]
    fn centre_follows_the_lens_axis() {
        let s = Settings { mode: 2, width_percent: 70.0, height_percent: 65.0, show_boundary: false, offset_x_percent: 0.0, offset_y_percent: 0.0, parsed_dimensions: 0 };
        // Quest 3's left eye: 54 deg left, 40 right, 44.6 up, 54.7 down
        let axis = axis_of((-0.942f32).tan(), 0.698f32.tan(), (-0.954f32).tan(), 0.778f32.tan());
        assert!((axis[0] - 0.621).abs() < 0.01 && (axis[1] - 0.41).abs() < 0.01, "{axis:?}");
        let r = center_region(s, 1081, 1169, 1864, 2016, axis);
        let centre = (r.source_x as f32 + r.input_w as f32 * 0.5) / 1081.0;
        // 0.621 wanted; a 70 % region stops at the image's right edge first
        assert!(r.source_x + r.input_w <= 1081 && centre > 0.6, "{r:?}");
        let vertical = (r.source_y as f32 + r.input_h as f32 * 0.5) / 1169.0;
        assert!((vertical - 0.41).abs() < 0.01, "{r:?}");
    }

    #[test]
    fn old_offsets_migrate_to_the_axis() {
        let mut v = DEFAULTS;
        unsafe {
            assert!(parse_setting(c"xr_foveated_offset_x = 3".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_foveated_offset_y = -10".as_ptr(), &mut v));
        }
        assert_eq!((v.offset_x_percent, v.offset_y_percent), (3.0, 0.0));
        let mut v = DEFAULTS;
        unsafe {
            assert!(parse_setting(c"xr_foveated_center_y = 4".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_foveated_offset_y = -10".as_ptr(), &mut v));
        }
        assert_eq!(v.offset_y_percent, 4.0);
        assert!(settings_text(DEFAULTS).to_str().unwrap().contains("xr_foveated_center_y=0.00"));
    }

    #[test]
    fn the_delay_holds_a_rebuild_a_second() {
        let mut d = SettingsDelay::NEW;
        let mut s = DEFAULTS;
        s.mode = 1;
        d.request(s, 0);
        d.update(500);
        assert_eq!(d.applied.mode, 0);
        d.update(1000);
        assert_eq!(d.applied.mode, 1);
        s.mode = 0;
        d.request(s, 2000);
        assert_eq!(d.applied.mode, 0);
    }

    #[test]
    fn our_keys_survive_the_rewrite() {
        let mut v = DEFAULTS;
        unsafe {
            assert!(parse_setting(c"xr_foveated_dlss=5".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_foveated_gaze=1".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_foveated_zones=3".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_foveated_ring1_size=60.00".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_eye_gaze_offset_x=-2.16".as_ptr(), &mut v));
        }
        assert_eq!(normalize(v).mode, 5);
        let e = extras();
        assert_eq!((e.gaze_follow, e.zones, e.ring_size_percent[0], e.gaze_offset_deg[0]), (1, 3, 60.0, -2.16));
        let text = extras_text(e, v);
        let text = text.to_str().unwrap();
        assert!(text.starts_with("xr_foveated_gaze=1\nxr_foveated_round=1\nxr_foveated_zones=3\nxr_foveated_ring1_size=60.00\n"));
        assert!(text.contains("xr_eye_gaze_offset_x=-2.16\n"));
    }

    #[test]
    fn the_zones_wait_as_the_settings_do() {
        let mut d = ZonesDelay::NEW;
        let mut z = d.requested;
        z.zones = 4;
        d.update(z, true, 0);
        assert_eq!(d.applied.zones, 2);
        d.set_editing(true, 500);
        d.update(z, true, 2000);
        assert_eq!(d.applied.zones, 2, "held while the panel is edited");
        d.set_editing(false, 2000);
        d.update(z, true, 2999);
        assert_eq!(d.applied.zones, 2);
        d.update(z, true, 3000);
        assert_eq!(d.applied.zones, 4);
        z.zones = 3;
        d.update(z, false, 3001);
        assert_eq!(d.applied.zones, 3, "off never waits");
    }

    #[test]
    fn the_far_periphery_per_mode() {
        let got: Vec<f32> = (-1..7).map(peripheral_scale).collect();
        assert_eq!(got, vec![1.0, 1.0, 1.0, 0.75, 0.5, 1.0 / 3.0, 0.25, 0.25]);
    }

    #[test]
    fn rings_round_the_focus_as_the_old_ring_zone() {
        let s = Settings { mode: 4, width_percent: 40.0, height_percent: 40.0, ..DEFAULTS };
        let z = Zones { zones: 4, ring_size_percent: [60.0, 80.0], ring_scale_percent: [70.0, 50.0] };
        // 2000 x 2000 render, 3000 x 3000 output, the focus in the middle
        let inner = ring_zone(s, z, 0, 1000.0, 1000.0, 2000, 2000, 3000, 3000);
        assert!(inner.enabled);
        assert_eq!((inner.crop_w, inner.crop_h, inner.crop_x, inner.crop_y), (1200, 1200, 400, 400));
        assert_eq!((inner.dlss.input_w, inner.dlss.width, inner.dlss.input_h), (840, 840, 840));
        assert_eq!((inner.out_w, inner.out_h, inner.out_x, inner.out_y), (1800, 1800, 600, 600));
        let outer = ring_zone(s, z, 1, 1000.0, 1000.0, 2000, 2000, 3000, 3000);
        assert_eq!((outer.crop_w, outer.crop_x, outer.dlss.input_w), (1600, 200, 800));
        // clamped inside the image at an edge
        let edge = ring_zone(s, z, 1, 1990.0, 10.0, 2000, 2000, 3000, 3000);
        assert_eq!((edge.crop_x, edge.crop_y), (400, 0));
        assert_eq!(edge.out_x + edge.out_w, 3000);
        // three zones have no outer ring; two none
        assert!(!ring_zone(s, Zones { zones: 3, ..z }, 1, 1000.0, 1000.0, 2000, 2000, 3000, 3000).enabled);
        assert!(!ring_zone(s, Zones { zones: 2, ..z }, 0, 1000.0, 1000.0, 2000, 2000, 3000, 3000).enabled);
        // a ring a few % wider than the zone inside it: 30 % asked inside a 40 % centre is 45 %
        let small = ring_zone(s, Zones { ring_size_percent: [30.0, 80.0], ..z }, 0, 1000.0, 1000.0, 2000, 2000, 3000, 3000);
        assert_eq!(small.crop_w, 900);
        assert!(!ring_zone(s, z, 0, f32::NAN, 1000.0, 2000, 2000, 3000, 3000).enabled);
    }

    #[test]
    fn a_moved_centre_stays_inside() {
        let s = Settings { mode: 1, width_percent: 50.0, height_percent: 50.0, offset_x_percent: 0.0, offset_y_percent: 0.0, ..DEFAULTS };
        let c = center_region(s, 1001, 1001, 1999, 1999, [0.5, 0.5]);
        let g = GpuRegion { x: c.x, y: c.y, width: c.width, height: c.height, input_w: c.input_w, input_h: c.input_h, source_x: c.source_x, source_y: c.source_y };
        let m = move_region(g, 5000, 0, 1001, 1001, 1999, 1999);
        assert_eq!((m.source_x, m.source_y, m.input_w, m.width), (1001 - g.input_w, 0, g.input_w, g.width));
        assert!(m.x + m.width <= 1999);
    }

    #[test]
    fn edges_fill_only_the_axes_not_set() {
        let mut v = DEFAULTS;
        unsafe {
            assert!(parse_setting(c"xr_foveated_width = 50".as_ptr(), &mut v));
            assert!(parse_setting(c"xr_foveated_edges = 10".as_ptr(), &mut v));
        }
        assert_eq!((v.width_percent, v.height_percent), (50.0, 80.0));
    }

    #[test]
    fn offset_only_changes_apply_immediately_without_rebuild_delay() {
        let mut d = SettingsDelay::NEW;
        let mut s = DEFAULTS;
        s.mode = 2;
        d.request(s, 0);
        d.update(1000);
        assert_eq!(d.applied.mode, 2);

        s.offset_x_percent = 12.5;
        s.offset_y_percent = -8.0;
        d.request(s, 1100);
        assert_eq!((d.applied.offset_x_percent, d.applied.offset_y_percent), (12.5, -8.0));
    }

    #[test]
    fn compute_crop_step_shifts_small_moves_and_resets_large_saccades() {
        let prev = Region { x: 100, y: 100, width: 800, height: 800, input_w: 400, input_h: 400, source_x: 50, source_y: 50 };
        assert_eq!(compute_crop_step(false, prev, prev), (false, false, false, [0.0, 0.0]));

        let small = Region { x: 140, y: 80, source_x: 70, source_y: 40, ..prev };
        assert_eq!(compute_crop_step(false, prev, small), (true, false, false, [20.0, -10.0]));

        let saccade = Region { x: 620, y: 100, source_x: 310, source_y: 50, ..prev }; // dx = 260 > 400 * 0.60 = 240
        assert_eq!(compute_crop_step(false, prev, saccade), (true, true, true, [0.0, 0.0]));

        assert_eq!(compute_crop_step(true, prev, small), (true, true, false, [0.0, 0.0]));
    }

    #[test]
    fn pe_export_name_and_shipped_path_identify_dlss_sr_overrides() {
        let make_pe64 = |name: &[u8], exp_rva: u32, name_rva: u32| -> Vec<u8> {
            let total = name_rva as usize + name.len();
            let mut b = vec![0u8; total.max(0x280)];
            b[0..2].copy_from_slice(&0x5A4Du16.to_le_bytes());
            b[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
            b[0x80..0x84].copy_from_slice(&0x0000_4550u32.to_le_bytes());
            b[0x80 + 20..0x80 + 22].copy_from_slice(&240u16.to_le_bytes());
            b[0x98..0x9A].copy_from_slice(&0x020Bu16.to_le_bytes());
            b[0x98 + 56..0x98 + 60].copy_from_slice(&(total as u32).to_le_bytes());
            b[0x98 + 112..0x98 + 116].copy_from_slice(&exp_rva.to_le_bytes());
            b[0x98 + 116..0x98 + 120].copy_from_slice(&40u32.to_le_bytes());
            if (exp_rva as usize) + 16 <= b.len() {
                b[exp_rva as usize + 12..exp_rva as usize + 16].copy_from_slice(&name_rva.to_le_bytes());
            }
            if (name_rva as usize) + name.len() <= b.len() {
                b[name_rva as usize..name_rva as usize + name.len()].copy_from_slice(name);
            }
            b
        };
        let check = |b: &[u8]| pe_export_name_is_dlss_sr(|off, len| b.get(off..off.checked_add(len)?));
        assert!(check(&make_pe64(b"nvngx_dlss.dll\0", 0x200, 0x240)));
        assert!(check(&make_pe64(b"NVNGX_DLSS.DLL\0", 0x200, 0x240)));
        for other in [b"nvngx_dlssd.dll\0".as_slice(), b"nvngx_dlssg.dll\0", b"sl.dlss.dll\0", b"nvngx_dlss.dll_x\0"] {
            assert!(!check(&make_pe64(other, 0x200, 0x240)));
        }
        assert!(!check(&make_pe64(b"nvngx_dlss.dll\0", 0, 0x240)));
        let mut bad = make_pe64(b"nvngx_dlss.dll\0", 0x200, 0x240);
        bad[0x200 + 12..0x200 + 16].copy_from_slice(&0x900u32.to_le_bytes());
        assert!(!check(&bad));
        bad[0x98 + 112..0x98 + 116].copy_from_slice(&0x900u32.to_le_bytes());
        assert!(!check(&bad));
        let valid = make_pe64(b"nvngx_dlss.dll\0", 0x200, 0x240);
        assert!(!check(&[]) && !check(&valid[..32]) && !check(&valid[..0x80 + 20]));
        assert!(is_shipped_game_dlss_path(r"C:\Games\Cyberpunk 2077\bin\x64\nvngx_dlss.dll"));
        assert!(is_shipped_game_dlss_path("D:/Cyberpunk 2077/BIN/X64/NVNGX_DLSS.DLL"));
        assert!(!is_shipped_game_dlss_path(r"C:\ProgramData\NVIDIA\NGX\models\dlss\versions\1\files\160_E658700.bin"));
        assert!(!is_shipped_game_dlss_path(r"C:\DLSS\nvngx_dlss.dll"));
    }
}
