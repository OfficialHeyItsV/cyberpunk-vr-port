//! Fixed foveated variable-rate shading's policy (formerly src/Render/FixedVrsSettings.cpp): its settings (the mode,
//! the full-rate centre's size in percent of the view and its offset from the eye's lens axis), the rate map over the
//! shading-rate tiles, and the pipelines the rate may apply to. Under engine stereo the engine's own rate image is
//! foveated instead (rate_foveation.rs) with the same settings.
use core::ffi::{c_char, c_void};
use cvr_crt::{cpp_clamp, format, ptr, scan, Arg};
use windows::Win32::Graphics::Direct3D12::D3D12_GRAPHICS_PIPELINE_STATE_DESC;

/// cvr::vrs::Settings.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Off, 2x2, 4x4 (with a 2x2 transition).
    pub mode: i32,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}
impl Default for Settings {
    fn default() -> Settings {
        Settings { mode: 0, width: 70.0, height: 65.0, offset_x: 0.0, offset_y: 0.0 }
    }
}
const _: () = assert!(core::mem::size_of::<Settings>() == 20);

/// D3D12_SHADING_RATE_1X1, _2X2, _4X4.
const RATE_1X1: u8 = 0;
const RATE_2X2: u8 = 5;
const RATE_4X4: u8 = 10;

/// Normalize: the mode 0..2, the centre 20..100% (non-finite: the defaults), its offset within the view.
pub fn normalize(mut s: Settings) -> Settings {
    let percent = |x: f32, fallback: f32| if x.is_finite() { cpp_clamp(x, 20.0, 100.0) } else { fallback };
    s.mode = s.mode.clamp(0, 2);
    s.width = percent(s.width, 70.0);
    s.height = percent(s.height, 65.0);
    // From the lens axis; the placement keeps the centre inside the image.
    let range = crate::foveated::OFFSET_RANGE;
    s.offset_x = cpp_clamp(if s.offset_x.is_finite() { s.offset_x } else { 0.0 }, -range, range);
    s.offset_y = cpp_clamp(if s.offset_y.is_finite() { s.offset_y } else { 0.0 }, -range, range);
    s
}

/// ParseSetting with legacy-region bitmask (`PARSED_VRS_*` in `foveated.rs` for one-way migration of old `xr_vrs_*`
/// geometry keys into the unified foveated region).
///
/// # Safety
/// `line` is a C string.
pub unsafe fn parse_setting_with_mask(line: *const c_char, s: &mut Settings) -> (bool, u8) {
    // SAFETY: the caller's line; each field converted into its own type.
    unsafe {
        if scan(line, c"xr_vrs = %d", &[ptr(&mut s.mode)]) == 1 {
            (true, 0)
        } else if scan(line, c"xr_vrs_width = %f", &[ptr(&mut s.width)]) == 1 {
            (true, crate::foveated::PARSED_VRS_WIDTH)
        } else if scan(line, c"xr_vrs_height = %f", &[ptr(&mut s.height)]) == 1 {
            (true, crate::foveated::PARSED_VRS_HEIGHT)
        } else if scan(line, c"xr_vrs_offset_x = %f", &[ptr(&mut s.offset_x)]) == 1 {
            (true, crate::foveated::PARSED_VRS_OFFSET_X)
        } else if scan(line, c"xr_vrs_offset_y = %f", &[ptr(&mut s.offset_y)]) == 1 {
            (true, crate::foveated::PARSED_VRS_OFFSET_Y)
        } else {
            (parse_extra(line), 0)
        }
    }
}

/// ParseSetting: one ini line, as `sscanf_s` reads it.
///
/// # Safety
/// `line` is a C string.
pub unsafe fn parse_setting(line: *const c_char, s: &mut Settings) -> bool {
    // SAFETY: forwarded to `parse_setting_with_mask`.
    unsafe { parse_setting_with_mask(line, s).0 }
}

/// WriteSettings' text: VRS shares the unified `xr_foveated_*` region, so only `xr_vrs` mode is persisted.
pub fn settings_text(s: Settings) -> std::ffi::CString {
    let s = normalize(s);
    format(c"xr_vrs=%d\n", &[Arg::I(s.mode)])
}

// ---- FOV keys: our keys beside 0.2.5.9's Settings (its size is fixed by the C++ half's static_assert)

/// The keys the Settings struct has no room for, kept in Rust beside it and in the panel's snapshot (its last
/// members): following the eyes (FOV-02, which is also what lets VRS run under engine stereo) and the zones' rates.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extras {
    /// xr_vrs_follow: the full-rate area follows the eyes.
    pub follow: i32,
    /// xr_vrs_ring1_rate, xr_vrs_ring2_rate, xr_vrs_far_rate: 0 Auto, 1 1x1, 2 2x2, 3 4x4.
    pub zone_rate: [i32; 3],
}
const _: () = assert!(core::mem::size_of::<Extras>() == 16);
pub const EXTRAS_DEFAULTS: Extras = Extras { follow: 0, zone_rate: [0; 3] };
pub fn normalize_extras(mut e: Extras) -> Extras {
    e.follow = (e.follow != 0) as i32;
    for r in &mut e.zone_rate {
        *r = (*r).clamp(0, 3);
    }
    e
}
static EXTRAS: std::sync::Mutex<Extras> = std::sync::Mutex::new(EXTRAS_DEFAULTS);
fn extras_lock() -> std::sync::MutexGuard<'static, Extras> {
    EXTRAS.lock().unwrap_or_else(|p| p.into_inner())
}
/// The keys in effect.
pub fn extras() -> Extras {
    normalize_extras(*extras_lock())
}
/// Set from the panel's snapshot.
pub fn set_extras(e: Extras) {
    *extras_lock() = normalize_extras(e);
}
/// One of our keys, as `sscanf_s` reads it, into the keys in effect (the ini's poll applies what it reads).
///
/// # Safety
/// `line` is a C string.
unsafe fn parse_extra(line: *const c_char) -> bool {
    let mut number = 0i32;
    let mut guard = extras_lock();
    let e = &mut *guard;
    let [ring1, ring2, far] = &mut e.zone_rate;
    let keys: [(&core::ffi::CStr, &mut i32); 4] = [
        (c"xr_vrs_follow = %d", &mut e.follow),
        (c"xr_vrs_ring1_rate = %d", ring1),
        (c"xr_vrs_ring2_rate = %d", ring2),
        (c"xr_vrs_far_rate = %d", far),
    ];
    for (format, field) in keys {
        // SAFETY: the caller's line, into an int.
        if unsafe { scan(line, format, &[ptr(&mut number)]) } == 1 {
            *field = number;
            return true;
        }
    }
    false
}
/// Our keys' text, after the stock ones and in the old file's order.
pub fn extras_text(e: Extras) -> std::ffi::CString {
    let e = normalize_extras(e);
    format(
        c"xr_vrs_follow=%d\nxr_vrs_ring1_rate=%d\nxr_vrs_ring2_rate=%d\nxr_vrs_far_rate=%d\n",
        &[Arg::I(e.follow), Arg::I(e.zone_rate[0]), Arg::I(e.zone_rate[1]), Arg::I(e.zone_rate[2])],
    )
}
/// Our keys written to vrport.ini's FILE (after cvr_vrs_write_settings).
///
/// # Safety
/// `file` is an open C runtime FILE.
pub unsafe fn write_extras(file: *mut c_void, e: Extras) {
    // SAFETY: the caller's FILE.
    unsafe { cvr_crt::fputs_to(file, &extras_text(e)) };
}

// ---- FOV-02: the follow mode's pattern (formerly src/Render/FixedVrsSettings.cpp's ZoneRate, MakeCircles, BuildCircles)

/// What the follow mode's circles are made of: the foveated zones when foveated DLSS is on (its centre, rings and far
/// periphery), else VRS's own centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneSpec {
    pub foveated: bool,
    /// The centre's rectangle, percent of the eye image (its circle is inscribed).
    pub center_w: f32,
    pub center_h: f32,
    /// 0..2.
    pub rings: i32,
    /// Each ring's diameter, percent of the eye image.
    pub ring_size: [f32; 2],
    /// Each ring's share of the render resolution, percent (for the automatic rates).
    pub ring_scale: [f32; 2],
    /// The far periphery's share of the render resolution.
    pub far_scale: f32,
    /// The foveated "Round full-quality area": circles; off, the crops' rectangles.
    pub round: bool,
}
pub const ZONES: ZoneSpec =
    ZoneSpec { foveated: false, center_w: 70.0, center_h: 65.0, rings: 0, ring_size: [80.0, 92.0], ring_scale: [75.0, 50.0], far_scale: 1.0, round: true };
/// One follow map's pattern: everything the map is built from, so it is also the map's key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circles {
    /// 1: one eye per target; 2: engine stereo, both eyes side by side in one target.
    pub halves: u32,
    /// Per half, 0..1 of that half (quantized by the caller).
    pub focus_u: [f32; 2],
    pub focus_v: [f32; 2],
    /// The centre, plus the rings.
    pub circles: u32,
    /// Each circle's bounding box as a share of the half's width and height.
    pub frac_w: [f32; 3],
    pub frac_h: [f32; 3],
    /// Outside circle i (inside circle i + 1); rate[circles - 1] is the far periphery's.
    pub rate: [u8; 3],
    /// A 4x4 far periphery gets a 2x2 band before it (as the fixed mode).
    pub band: bool,
    /// Extra full-rate tiles round the centre: the map arrives a frame or two behind the gaze.
    pub margin_tiles: u32,
    /// Off (the foveated square mode): each zone is its crop's rectangle, clamped inside its half.
    pub round: bool,
}
pub const CIRCLES: Circles = Circles {
    halves: 1,
    focus_u: [0.5; 2],
    focus_v: [0.5; 2],
    circles: 1,
    frac_w: [0.0; 3],
    frac_h: [0.0; 3],
    rate: [RATE_1X1; 3],
    band: false,
    margin_tiles: 1,
    round: true,
};
/// ZoneRate: a zone's rate, from its setting (0 automatic from its resolution: 75 % or more 1x1, 40 % or more 2x2,
/// below 4x4), capped at 2x2 by the 2x2 mode, and 4x4 -> 2x2 without the additional rates.
pub fn zone_rate(setting: i32, zone_scale: f32, mode: i32, additional: bool) -> u8 {
    if mode == 0 {
        return RATE_1X1;
    }
    let mut coarse = setting.clamp(0, 3);
    if coarse == 0 {
        coarse = if !(zone_scale < 0.75) {
            1
        } else if !(zone_scale < 0.40) {
            2
        } else {
            3
        };
    }
    if mode == 1 {
        coarse = coarse.min(2);
    }
    if coarse == 3 && !additional {
        coarse = 2;
    }
    match coarse {
        1 => RATE_1X1,
        2 => RATE_2X2,
        _ => RATE_4X4,
    }
}
/// MakeCircles: the pattern for these settings, zones and focus points.
pub fn make_circles(s: Settings, e: Extras, z: &ZoneSpec, halves: u32, focus_u: [f32; 2], focus_v: [f32; 2], additional: bool) -> Circles {
    let (s, e) = (normalize(s), normalize_extras(e));
    let mut c = CIRCLES;
    c.halves = if halves == 2 { 2 } else { 1 };
    for i in 0..2 {
        c.focus_u[i] = if focus_u[i].is_finite() { focus_u[i].clamp(0.0, 1.0) } else { 0.5 };
        c.focus_v[i] = if focus_v[i].is_finite() { focus_v[i].clamp(0.0, 1.0) } else { 0.5 };
    }
    if c.halves == 1 {
        (c.focus_u[1], c.focus_v[1]) = (c.focus_u[0], c.focus_v[0]);
    }
    if z.foveated {
        let rings = z.rings.clamp(0, 2) as usize;
        c.circles = 1 + rings as u32;
        c.round = z.round;
        c.frac_w[0] = z.center_w.clamp(1.0, 100.0) / 100.0;
        c.frac_h[0] = z.center_h.clamp(1.0, 100.0) / 100.0;
        for i in 0..rings {
            c.frac_w[1 + i] = z.ring_size[i].clamp(1.0, 100.0) / 100.0;
            c.frac_h[1 + i] = c.frac_w[1 + i];
            c.rate[i] = zone_rate(e.zone_rate[i], z.ring_scale[i] / 100.0, s.mode, additional);
        }
        c.rate[rings] = zone_rate(e.zone_rate[2], z.far_scale, s.mode, additional);
    } else {
        // VRS's own centre, as a circle; the far periphery is the mode's (4x4 with the fixed mode's 2x2 band).
        c.circles = 1;
        c.frac_w[0] = s.width / 100.0;
        c.frac_h[0] = s.height / 100.0;
        let far = if e.zone_rate[2] != 0 { e.zone_rate[2] } else if s.mode == 2 { 3 } else { 2 };
        c.rate[0] = zone_rate(far, 0.0, s.mode, additional);
        c.band = c.rate[0] == RATE_4X4;
    }
    c
}
/// BuildCircles: every tile touching the centre (plus the margin) 1x1, each ring's tiles its rate, the rest the far
/// periphery's; under engine stereo each half is patterned round its own eye's focus (left [0, w - w/2), right
/// [w - w/2, w)) and a tile on the seam takes the finer rate. False when the map cannot be made.
pub fn build_circles(c: &Circles, w: u32, h: u32, tile: u32, out: &mut [u8]) -> bool {
    if rate_count(w, h, tile) != out.len() || out.is_empty() || c.circles == 0 || c.circles > 3 {
        return false;
    }
    let (columns, rows) = (w.div_ceil(tile), h.div_ceil(tile));
    let split = if c.halves == 2 { w - w / 2 } else { w };
    let hf = h as f32;
    let rate_in = |half: usize, x0: f32, y0: f32, x1: f32, y1: f32| -> u8 {
        let (hx0, hw) = if half == 1 { (split as f32, (w - split) as f32) } else { (0.0, split as f32) };
        let (fx, fy) = (hx0 + c.focus_u[half] * hw, c.focus_v[half] * hf);
        let n = c.circles as usize;
        if !c.round {
            // Square mode: each zone is its crop's rectangle, centred on the focus and clamped inside the half; the
            // centre grows by the margin plus one tile (its crop trails the focus).
            for i in 0..n {
                let (sw, sh) = ((c.frac_w[i] * hw).min(hw), (c.frac_h[i] * hf).min(hf));
                let rx0 = hx0 + (fx - hx0 - sw * 0.5).clamp(0.0, hw - sw);
                let ry0 = (fy - sh * 0.5).clamp(0.0, hf - sh);
                let grow = if i == 0 { ((c.margin_tiles + 1) * tile) as f32 } else { 0.0 };
                if x1 > rx0 - grow && x0 < rx0 + sw + grow && y1 > ry0 - grow && y0 < ry0 + sh + grow {
                    return if i == 0 { RATE_1X1 } else { c.rate[i - 1] };
                }
            }
            return c.rate[n - 1];
        }
        // The tile's nearest point to the focus: a tile that touches a circle is inside it.
        let dx = (x0 - fx).max(0.0).max(fx - x1);
        let dy = (y0 - fy).max(0.0).max(fy - y1);
        let d = (dx * dx + dy * dy).sqrt();
        for i in 0..n {
            let mut r = (c.frac_w[i] * hw).min(c.frac_h[i] * hf) * 0.5;
            if i == 0 {
                r += (c.margin_tiles * tile) as f32;
            }
            if d < r {
                return if i == 0 { RATE_1X1 } else { c.rate[i - 1] };
            }
        }
        let far = c.rate[n - 1];
        if c.band && far == RATE_4X4 {
            let r = (c.frac_w[n - 1] * hw).min(c.frac_h[n - 1] * hf) * 0.5 + hw.max(hf) * 0.08;
            if d < r {
                return RATE_2X2;
            }
        }
        far
    };
    for y in 0..rows {
        for x in 0..columns {
            let (x0, y0) = ((x * tile) as f32, (y * tile) as f32);
            let (x1, y1) = (w.min((x + 1) * tile) as f32, h.min((y + 1) * tile) as f32);
            let mut rate = u8::MAX;
            for half in 0..c.halves as usize {
                let (hx0, hx1) = if half == 1 { (split as f32, w as f32) } else { (0.0, split as f32) };
                if x1 <= hx0 || x0 >= hx1 {
                    continue;
                }
                // D3D12's rates order as numbers: 1x1 < 2x2 < 4x4.
                rate = rate.min(rate_in(half, x0.max(hx0), y0, x1.min(hx1), y1));
            }
            out[(y * columns + x) as usize] = if rate == u8::MAX { RATE_1X1 } else { rate };
        }
    }
    true
}

/// The rate map's size for a view and a tile (0 when the view or the tile cannot have one).
pub fn rate_count(w: u32, h: u32, tile: u32) -> usize {
    if w == 0 || h == 0 || w > 16384 || h > 16384 || !(8..=32).contains(&tile) || tile & (tile - 1) != 0 {
        return 0;
    }
    (w.div_ceil(tile) as usize) * (h.div_ceil(tile) as usize)
}

/// BuildRates: full rate on every tile touching the centre, 2x2 outside it, and with mode 2 (and the additional
/// rates) 4x4 beyond a further 8% of the view.
pub fn build_rates(s: Settings, w: u32, h: u32, tile: u32, additional: bool, out: &mut [u8]) {
    let s = normalize(s);
    let columns = w.div_ceil(tile);
    let rows = h.div_ceil(tile);
    for r in out.iter_mut() {
        *r = RATE_1X1;
    }
    if s.mode == 0 {
        return;
    }
    let (wf, hf) = (w as f32, h as f32);
    let (cw, ch) = (wf * s.width / 100.0, hf * s.height / 100.0);
    let left = (wf * (0.5 + s.offset_x / 100.0) - cw * 0.5).clamp(0.0, (wf - cw).max(0.0));
    let right = left + cw;
    let top = (hf * (0.5 + s.offset_y / 100.0) - ch * 0.5).clamp(0.0, (hf - ch).max(0.0));
    let bottom = top + ch;
    for y in 0..rows {
        for x in 0..columns {
            let x0 = (x * tile) as f32;
            let y0 = (y * tile) as f32;
            let x1 = w.min((x + 1) * tile) as f32;
            let y1 = h.min((y + 1) * tile) as f32;
            let intersects = |mx: f32, my: f32| x1 > left - mx && x0 < right + mx && y1 > top - my && y0 < bottom + my;
            if intersects(0.0, 0.0) {
                continue;
            }
            out[(y * columns + x) as usize] = if s.mode == 2 && additional && !intersects(wf * 0.08, hf * 0.08) { RATE_4X4 } else { RATE_2X2 };
        }
    }
}

/// EligiblePipeline: a scene pass the rate may apply to -- 3 or 4 targets, vertex and pixel shaders and nothing else,
/// depth on, one sample, no alpha-to-coverage, no forced samples, no blending or logic ops.
pub fn eligible_pipeline(d: &D3D12_GRAPHICS_PIPELINE_STATE_DESC) -> bool {
    if d.NumRenderTargets < 3
        || d.NumRenderTargets > 4
        || d.PS.BytecodeLength == 0
        || d.VS.BytecodeLength == 0
        || !d.DepthStencilState.DepthEnable.as_bool()
        || d.SampleDesc.Count != 1
        || d.SampleDesc.Quality != 0
        || d.BlendState.AlphaToCoverageEnable.as_bool()
        || d.RasterizerState.ForcedSampleCount != 0
        || d.GS.BytecodeLength != 0
        || d.HS.BytecodeLength != 0
        || d.DS.BytecodeLength != 0
    {
        return false;
    }
    (0..d.NumRenderTargets as usize).all(|i| {
        let b = &d.BlendState.RenderTarget[if d.BlendState.IndependentBlendEnable.as_bool() { i } else { 0 }];
        !b.BlendEnable.as_bool() && !b.LogicOpEnable.as_bool()
    })
}

// ---- the C ABI (include/Render/FixedVrs.hpp)

#[no_mangle]
pub extern "C" fn cvr_vrs_normalize(s: Settings) -> Settings {
    normalize(s)
}
/// # Safety
/// `line` is a C string, `s` a Settings.
#[no_mangle]
pub unsafe extern "C" fn cvr_vrs_parse_setting(line: *const c_char, s: *mut Settings) -> bool {
    // SAFETY: the caller's line and settings.
    match unsafe { s.as_mut() } {
        Some(s) if !line.is_null() => unsafe { parse_setting(line, s) },
        _ => false,
    }
}
/// # Safety
/// `file` is an open C runtime FILE.
#[no_mangle]
pub unsafe extern "C" fn cvr_vrs_write_settings(file: *mut c_void, s: Settings) {
    // SAFETY: the caller's FILE.
    unsafe { cvr_crt::fputs_to(file, &settings_text(s)) };
}
#[no_mangle]
pub extern "C" fn cvr_vrs_rate_count(w: u32, h: u32, tile: u32) -> usize {
    rate_count(w, h, tile)
}
/// # Safety
/// `out` holds `count` bytes, cvr_vrs_rate_count's.
#[no_mangle]
pub unsafe extern "C" fn cvr_vrs_build_rates(s: Settings, w: u32, h: u32, tile: u32, additional: bool, out: *mut u8, count: usize) {
    if out.is_null() || count == 0 || count != rate_count(w, h, tile) {
        return;
    }
    // SAFETY: the caller's buffer of `count` bytes.
    build_rates(s, w, h, tile, additional, unsafe { core::slice::from_raw_parts_mut(out, count) });
}
/// # Safety
/// `d` is a D3D12_GRAPHICS_PIPELINE_STATE_DESC.
#[no_mangle]
pub unsafe extern "C" fn cvr_vrs_eligible_pipeline(d: *const D3D12_GRAPHICS_PIPELINE_STATE_DESC) -> bool {
    // SAFETY: the caller's description.
    unsafe { d.as_ref() }.is_some_and(eligible_pipeline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_as_the_cpp() {
        let s = normalize(Settings { mode: 9, width: f32::NAN, height: 150.0, offset_x: 100.0, offset_y: f32::NAN });
        assert_eq!(s, Settings { mode: 2, width: 70.0, height: 100.0, offset_x: 25.0, offset_y: 0.0 });
    }

    #[test]
    fn rate_map_shapes() {
        assert_eq!(rate_count(256, 256, 0), 0);
        assert_eq!(rate_count(256, 256, 12), 0);
        assert_eq!(rate_count(100, 50, 16), 7 * 4);
        let s = Settings { mode: 2, width: 50.0, height: 50.0, offset_x: 0.0, offset_y: 0.0 };
        let mut map = vec![0u8; rate_count(256, 256, 16)];
        build_rates(s, 256, 256, 16, true, &mut map);
        assert_eq!(map[8 * 16 + 8], RATE_1X1);
        assert_eq!(map[0], RATE_4X4);
        assert!(map.contains(&RATE_2X2));

        // Box stays clamped inside the eye image even when offsets exceed (100 - width) / 2.
        let full_with_offset = Settings { mode: 2, width: 100.0, height: 100.0, offset_x: 25.0, offset_y: -25.0 };
        build_rates(full_with_offset, 256, 256, 16, true, &mut map);
        assert!(map.iter().all(|&r| r == RATE_1X1), "100% region must stay full-rate even with non-zero offset");

        let right_clamped = Settings { mode: 2, width: 80.0, height: 100.0, offset_x: 25.0, offset_y: 0.0 };
        build_rates(right_clamped, 256, 256, 16, true, &mut map);
        // Rightmost 80% (x >= 51.2 px, tiles 3..16) stays 1x1; leftmost tiles (x < 48 px, tiles 0..3) coarsen.
        assert_eq!(map[8 * 16 + 15], RATE_1X1);
        assert_eq!(map[8 * 16 + 4], RATE_1X1);
        assert_ne!(map[8 * 16], RATE_1X1);
    }

    #[test]
    fn our_keys_survive_the_rewrite() {
        let mut s = Settings::default();
        unsafe {
            assert!(parse_setting(c"xr_vrs_follow=1".as_ptr(), &mut s));
            assert!(parse_setting(c"xr_vrs_ring1_rate=3".as_ptr(), &mut s));
            assert!(parse_setting(c"xr_vrs_far_rate = 3".as_ptr(), &mut s));
        }
        assert_eq!(extras(), Extras { follow: 1, zone_rate: [3, 0, 3] });
        assert_eq!(extras_text(extras()).to_str().unwrap(), "xr_vrs_follow=1\nxr_vrs_ring1_rate=3\nxr_vrs_ring2_rate=0\nxr_vrs_far_rate=3\n");
    }

    #[test]
    fn zone_rates_as_the_cpp() {
        assert_eq!(zone_rate(0, 0.8, 2, true), RATE_1X1);
        assert_eq!(zone_rate(0, 0.5, 2, true), RATE_2X2);
        assert_eq!(zone_rate(0, 0.25, 2, true), RATE_4X4);
        assert_eq!(zone_rate(3, 1.0, 1, true), RATE_2X2);
        assert_eq!(zone_rate(3, 1.0, 2, false), RATE_2X2);
        assert_eq!(zone_rate(3, 1.0, 0, true), RATE_1X1);
    }

    #[test]
    fn circles_follow_each_half_and_the_seam_takes_the_finer_rate() {
        let s = Settings { mode: 2, width: 30.0, height: 30.0, offset_x: 0.0, offset_y: 0.0 };
        let e = Extras { follow: 1, zone_rate: [0, 0, 3] };
        let c = make_circles(s, e, &ZONES, 2, [0.2, 0.8], [0.5, 0.5], true);
        let (w, h, tile) = (1024, 512, 16);
        let mut map = vec![0u8; rate_count(w, h, tile)];
        assert!(build_circles(&c, w, h, tile, &mut map));
        let at = |map: &[u8], px: u32, py: u32| map[((py / tile) * w.div_ceil(tile) + px / tile) as usize];
        // Left half's focus at 0.2 of [0, 512), the right's at 0.8 of [512, 1024).
        assert_eq!(at(&map, 102, 256), RATE_1X1);
        assert_eq!(at(&map, 512 + 409, 256), RATE_1X1);
        assert_eq!(at(&map, 400, 256), RATE_4X4);
        assert_eq!(at(&map, 0, 0), RATE_4X4);
        // A tile straddling the seam is the finer of its two halves'.
        let c2 = make_circles(s, e, &ZONES, 2, [1.0, 0.0], [0.5, 0.5], true);
        assert!(build_circles(&c2, w, h, tile, &mut map));
        assert_eq!(at(&map, 511, 256), RATE_1X1);
    }

    #[test]
    fn foveated_zones_give_ring_rates() {
        let s = Settings { mode: 2, ..Settings::default() };
        let e = Extras { follow: 1, zone_rate: [2, 0, 3] };
        let z = ZoneSpec { foveated: true, center_w: 20.0, center_h: 20.0, rings: 1, ring_size: [60.0, 92.0], ring_scale: [70.0, 50.0], far_scale: 0.5, round: true };
        let c = make_circles(s, e, &z, 1, [0.5, 0.5], [0.5, 0.5], true);
        assert_eq!((c.circles, c.rate[0], c.rate[1]), (2, RATE_2X2, RATE_4X4));
    }

    #[test]
    fn square_mode_clamps_inside_the_half_and_grows_the_centre() {
        let s = Settings { mode: 2, ..Settings::default() };
        let e = Extras { follow: 1, zone_rate: [0, 0, 3] };
        let z = ZoneSpec { foveated: true, center_w: 20.0, center_h: 20.0, rings: 0, ring_size: [80.0, 92.0], ring_scale: [75.0, 50.0], far_scale: 0.5, round: false };
        // The right half's focus on its left edge: its rectangle is clamped inside that half.
        let c = make_circles(s, e, &z, 2, [0.5, 0.0], [0.5, 0.5], true);
        let (w, h, tile) = (2048u32, 1024u32, 16u32);
        let mut map = vec![0u8; rate_count(w, h, tile)];
        assert!(build_circles(&c, w, h, tile, &mut map));
        let at = |px: u32, py: u32| map[((py / tile) * w.div_ceil(tile) + px / tile) as usize];
        // The right half [1024, 2048): 20 % of 1024 from x 1024, grown by the margin and a tile (32 px).
        assert_eq!(at(1024 + 100, 512), RATE_1X1);
        assert_eq!(at(1024 + 204 + 31, 512), RATE_1X1);
        assert_eq!(at(1024 + 204 + 64, 512), RATE_4X4);
        // The left half's centre at 0.5 of [0, 1024).
        assert_eq!(at(512, 512), RATE_1X1);
        assert_eq!(at(512 + 102 + 64, 512), RATE_4X4);
        assert_eq!(at(0, 0), RATE_4X4);
    }

    #[test]
    fn parses_and_writes() {
        let mut s = Settings::default();
        unsafe {
            assert!(parse_setting(c"xr_vrs = 2".as_ptr(), &mut s));
            assert!(parse_setting(c"xr_vrs_width=80".as_ptr(), &mut s));
            assert!(!parse_setting(c"xr_vrs_extra=1".as_ptr(), &mut s));
        }
        assert_eq!((s.mode, s.width), (2, 80.0));
        assert_eq!(
            settings_text(Settings { mode: 1, width: 70.0, height: 65.0, offset_x: -5.0, offset_y: 2.5 }).to_str().unwrap(),
            "xr_vrs=1\n"
        );
    }
}
