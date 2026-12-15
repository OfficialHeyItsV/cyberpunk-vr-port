//! Foveated DLSS's own GPU passes (formerly src/Render/FoveatedGpu.cpp): Prepare crops the full-resolution centre (or
//! scales the whole frame for the periphery, or crops and scales a ring) out of the engine's colour, depth and motion
//! into private inputs -- depth and motion chosen together at discontinuities when downsampling, motion rescaled to
//! the zone's pixels and shifted by its crop's move since its last frame -- and Composite writes the eye image outside
//! in: the periphery's output upscaled with a Catmull-Rom filter clamped to its four nearest texels (sharp without
//! ringing; 0.2.6), the rings' (FOV-01 part b), and the centre's DLSS output copied pixel for pixel (its crop is aligned
//! to the output's pixels, crate foveated::center_region of cvr-render; 0.2.6), each over a soft edge, round or square.
//! The shaders are made from Rust (rust/shaders/passes/src/foveated.rs); the HLSL twin below is what the game draws
//! with by default, compiled at first use as the C++ did.
use core::ffi::c_void;
use std::sync::Mutex;

use cvr_host::log;
use windows::core::{Interface, PCSTR};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const D3DCOMPILE_OPTIMIZATION_LEVEL3: u32 = 1 << 15;
const SHADER: &str = r#"
Texture2D<float4> Color : register(t0);
Texture2D<float> Depth : register(t1);
Texture2D<float2> Motion : register(t2);
Texture2D<float4> Center : register(t3);
Texture2D<float4> Peripheral : register(t4);
Texture2D<float> Reactive : register(t5);
Texture2D<float> Transparency : register(t6);
RWTexture2D<float4> ColorOut : register(u0);
RWTexture2D<float> DepthOut : register(u1);
RWTexture2D<float2> MotionOut : register(u2);
RWTexture2D<float4> Output : register(u3);
RWTexture2D<float> ReactiveOut : register(u4);
RWTexture2D<float> TransparencyOut : register(u5);
SamplerState LinearClamp : register(s0);
cbuffer Constants : register(b0) {
    float4 sourceRect;
    uint4 dimensions; // prepared input width/height, original render width/height
    uint4 bases; // Prepare: original color and depth origins; Composite: output base x/y in xy
    uint2 motionBase;
    float2 pixelScale;
    uint4 flags; // low-res motion (or boundary in Composite), bit0 inverted depth / bit1 reactive / bit2 transparency, original output width/height
    uint4 region; // output x/y/width/height
    float4 motionShift; // xy: input pixels the crop moved since its last frame; zw unused
    uint4 ring0Rect; // Composite: the inner ring's output x/y/width/height (flags.z: how many rings)
    uint4 ring1Rect; // the outer ring's
    float4 focus;    // xy: every zone's circle centre, output pixels
}
[numthreads(8,8,1)] void Prepare(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= dimensions.xy)) return;
    const float2 uv = (id.xy + 0.5) / dimensions.xy;
    const float2 pixel = sourceRect.xy + uv * sourceRect.zw;
    uint cw,ch; Color.GetDimensions(cw,ch);
    const float2 scale = sourceRect.zw / dimensions.xy;
    float4 color;
    if (any(scale > 1.5)) {
        // 4-tap box filter clamped to this eye's sub-rect for 2x-3x periphery downscales.
        const float2 delta = 0.25 * scale;
        const float2 inv = 1.0 / float2(cw, ch);
        const float2 lo = float2(bases.xy) + 0.5;
        const float2 hi = float2(bases.xy + dimensions.zw) - 0.5;
        const float2 center = float2(bases.xy) + pixel;
        color = 0.25 * (
            Color.SampleLevel(LinearClamp, clamp(center + float2(-delta.x, -delta.y), lo, hi) * inv, 0) +
            Color.SampleLevel(LinearClamp, clamp(center + float2( delta.x, -delta.y), lo, hi) * inv, 0) +
            Color.SampleLevel(LinearClamp, clamp(center + float2(-delta.x,  delta.y), lo, hi) * inv, 0) +
            Color.SampleLevel(LinearClamp, clamp(center + float2( delta.x,  delta.y), lo, hi) * inv, 0));
    } else {
        color = Color.SampleLevel(LinearClamp,(bases.xy+pixel)/float2(cw,ch),0);
    }
    ColorOut[id.xy] = color;
    const int2 last = int2(dimensions.zw) - 1;
    const int2 p0 = clamp(int2(floor(pixel)), int2(0, 0), last);
    int2 p = p0;
    float depth = Depth.Load(int3(int2(bases.zw)+p,0));
    const bool inverted = (flags.y & 1u) != 0u;
    // Downsampling selects a surface and its motion together at discontinuities.
    if (any(scale > 1.0)) {
        [unroll] for(int y=0;y<2;++y) [unroll] for(int x=0;x<2;++x) {
            int2 q=clamp(int2(floor(pixel-0.5))+int2(x,y),int2(0,0),last);
            float d=Depth.Load(int3(int2(bases.zw)+q,0));
            if(inverted ? d>depth : d<depth) {depth=d;p=q;}
        }
    }
    DepthOut[id.xy] = depth;
    float2 mpos = (p+0.5) / dimensions.zw * (flags.x ? dimensions.zw : flags.zw);
    float2 motion = Motion.Load(int3(motionBase+uint2(mpos),0));
    // A crop that moved keeps its history registered: the previous frame's crop-local position of this
    // pixel is its global previous position minus the previous origin.
    MotionOut[id.xy] = motion * pixelScale + motionShift.xy;
    if ((flags.y & 2u) != 0u) {
        const int2 base = int2(bases.xy);
        float r = Reactive.Load(int3(base + p0, 0));
        if (any(scale > 1.0)) {
            const float2 hs = 0.5 * scale;
            const int2 lo = clamp(int2(floor(pixel - hs)), int2(0, 0), last);
            const int2 hi = clamp(int2(floor(pixel + hs)), int2(0, 0), last);
            const int2 mid = (lo + hi) >> 1;
            r = max(r, Reactive.Load(int3(base + int2(lo.x, lo.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(hi.x, lo.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(lo.x, hi.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(hi.x, hi.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(mid.x, lo.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(mid.x, hi.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(lo.x, mid.y), 0)));
            r = max(r, Reactive.Load(int3(base + int2(hi.x, mid.y), 0)));
        }
        ReactiveOut[id.xy] = r;
    }
    if ((flags.y & 4u) != 0u) {
        const int2 base = int2(bases.xy);
        float t = Transparency.Load(int3(base + p0, 0));
        if (any(scale > 1.0)) {
            const float2 hs = 0.5 * scale;
            const int2 lo = clamp(int2(floor(pixel - hs)), int2(0, 0), last);
            const int2 hi = clamp(int2(floor(pixel + hs)), int2(0, 0), last);
            const int2 mid = (lo + hi) >> 1;
            t = max(t, Transparency.Load(int3(base + int2(lo.x, lo.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(hi.x, lo.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(lo.x, hi.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(hi.x, hi.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(mid.x, lo.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(mid.x, hi.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(lo.x, mid.y), 0)));
            t = max(t, Transparency.Load(int3(base + int2(hi.x, mid.y), 0)));
        }
        TransparencyOut[id.xy] = t;
    }
}
// r102: the rings' outputs after the port's reactive and transparency sources (t5, t6 from 0.2.8.5)
Texture2D<float4> Ring0 : register(t7);
Texture2D<float4> Ring1 : register(t8);
// The periphery at `uv` through Catmull-Rom (nine bilinear taps), clamped to the range of the four nearest texels.
float4 Upscaled(float2 uv) {
    uint pw, ph; Peripheral.GetDimensions(pw, ph);
    const float2 size = float2(pw, ph);
    const float2 position = uv * size;
    const float2 p1 = floor(position - 0.5) + 0.5;
    const float2 f = position - p1;
    const float2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    const float2 w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    const float2 w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    const float2 w3 = f * f * (-0.5 + 0.5 * f);
    const float2 w12 = w1 + w2;
    const float2 t0 = (p1 - 1.0) / size;
    const float2 t12 = (p1 + w2 / w12) / size;
    const float2 t3 = (p1 + 2.0) / size;
    float4 c = Peripheral.SampleLevel(LinearClamp, float2(t0.x, t0.y), 0) * (w0.x * w0.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t12.x, t0.y), 0) * (w12.x * w0.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t3.x, t0.y), 0) * (w3.x * w0.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t0.x, t12.y), 0) * (w0.x * w12.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t12.x, t12.y), 0) * (w12.x * w12.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t3.x, t12.y), 0) * (w3.x * w12.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t0.x, t3.y), 0) * (w0.x * w3.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t12.x, t3.y), 0) * (w12.x * w3.y);
    c += Peripheral.SampleLevel(LinearClamp, float2(t3.x, t3.y), 0) * (w3.x * w3.y);
    const int2 q = int2(p1 - 0.5);
    const int2 last = int2(pw, ph) - 1;
    const float4 a = Peripheral.Load(int3(clamp(q, int2(0, 0), last), 0));
    const float4 b = Peripheral.Load(int3(clamp(q + int2(1, 0), int2(0, 0), last), 0));
    const float4 d = Peripheral.Load(int3(clamp(q + int2(0, 1), int2(0, 0), last), 0));
    const float4 e = Peripheral.Load(int3(clamp(q + int2(1, 1), int2(0, 0), last), 0));
    return clamp(c, min(min(a, b), min(d, e)), max(max(a, b), max(d, e)));
}
// How much of a zone shows at p: its crop rectangle with a soft edge, and -- round -- its circle round the shared focus,
// cut to that rectangle. edgeDistance: how far p is from the zone's drawn boundary (for "Show zones").
float ZoneBlend(float2 p, uint4 rect, float featherShare, bool isRound, out float edgeDistance) {
    const float2 local = p - rect.xy;
    const float2 edge = min(local, float2(rect.zw) - local);
    // Skip feathering on any edge that sits on the eye's output boundary (e.g. nasal edge on asymmetric FOV; 0.2.8.5).
    const float left = rect.x == 0u ? 1e9 : local.x;
    const float right = (rect.x + rect.z >= dimensions.z) ? 1e9 : (float(rect.z) - local.x);
    const float top = rect.y == 0u ? 1e9 : local.y;
    const float bottom = (rect.y + rect.w >= dimensions.w) ? 1e9 : (float(rect.w) - local.y);
    const float feather = max(1.0, featherShare*min(rect.z, rect.w));
    const float inRect = saturate(min(min(left, right), min(top, bottom))/feather);
    const float radius = min(rect.z, rect.w)*0.5;
    const float dist = length(p - focus.xy);
    edgeDistance = isRound ? (any(edge < 0) ? 1e9 : abs(dist - radius)) : (all(edge >= 0) ? min(edge.x, edge.y) : 1e9);
    return isRound ? min(inRect, saturate((radius - dist)/feather)) : inRect;
}
[numthreads(8,8,1)] void Composite(uint3 id : SV_DispatchThreadID) {
    if(any(id.xy >= dimensions.zw)) return;
    const float2 p = float2(id.xy) + 0.5;
    const bool isRound = flags.y != 0;
    float edge0 = 1e9, edge1 = 1e9, edge2 = 1e9;
    const float centerBlend = ZoneBlend(p, region, 0.04, isRound, edge0);
    // The centre's output covers exactly the region's output pixels: read, never resampled (0.2.6).
    const int2 texel = clamp(int2(id.xy) - int2(region.xy), int2(0, 0), int2(region.zw) - 1);
    float4 value;
    if(centerBlend >= 1.0) {
        value = Center.Load(int3(texel, 0));
    } else {
        const float2 uv = p/float2(dimensions.zw);
        uint pw, ph; Peripheral.GetDimensions(pw, ph);
        // Use bilinear above 2.25x upscale (mode 3) to avoid Catmull-Rom stair-stepping.
        value = any(float2(dimensions.zw) > 2.25 * float2(pw, ph))
            ? Peripheral.SampleLevel(LinearClamp, uv, 0)
            : Upscaled(uv);
        // Outside in: the far periphery, the outer ring, the inner ring (flags.z rings), then the centre on top.
        if(flags.z > 1) {
            const float b = ZoneBlend(p, ring1Rect, 0.10, isRound, edge2);
            if(b > 0) value = lerp(value, Ring1.SampleLevel(LinearClamp, (p - ring1Rect.xy)/float2(ring1Rect.zw), 0), b);
        }
        if(flags.z > 0) {
            const float b = ZoneBlend(p, ring0Rect, 0.10, isRound, edge1);
            if(b > 0) value = lerp(value, Ring0.SampleLevel(LinearClamp, (p - ring0Rect.xy)/float2(ring0Rect.zw), 0), b);
        }
        if(centerBlend > 0) value = lerp(value, Center.Load(int3(texel, 0)), centerBlend);
    }
    // "Show zones": each zone's boundary in its own colour -- centre red, inner ring yellow, outer ring cyan.
    if(flags.x) {
        const float width = isRound ? 1.5 : 3;
        if(edge0 < width) value = float4(1,0,0,1);
        else if(edge1 < width) value = float4(1,1,0,1);
        else if(edge2 < width) value = float4(0,1,1,1);
    }
    Output[id.xy + bases.xy] = value;
}
"#;

pub use crate::foveated_gpu::{Region, Source};
/// cvr::foveated::Zone (Render/FoveatedDlss.hpp), FOV-01 part b: a ring -- its crop of the render (crop_*, render
/// pixels), reconstructed as `dlss` (DLAA: input = output, dlss.input_w x dlss.input_h), and the rectangle of the final
/// image it covers (out_*, output pixels). Disabled: no such ring.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Zone {
    pub enabled: bool,
    pub dlss: Region,
    pub crop_x: u32,
    pub crop_y: u32,
    pub crop_w: u32,
    pub crop_h: u32,
    pub out_x: u32,
    pub out_y: u32,
    pub out_w: u32,
    pub out_h: u32,
}

/// FoveatedGpu::Pass: the zone a Prepare (and its NGX feature) is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pass {
    Center = 0,
    Periphery = 1,
    Ring0 = 2,
    Ring1 = 3,
}
impl Pass {
    /// RingPass: ring 0 (inner) or 1 (outer).
    pub fn ring(ring: usize) -> Pass {
        if ring == 0 {
            Pass::Ring0
        } else {
            Pass::Ring1
        }
    }
    /// The ring this pass is, if it is one.
    pub fn ring_index(self) -> Option<usize> {
        match self {
            Pass::Ring0 => Some(0),
            Pass::Ring1 => Some(1),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct Constants {
    rect: [f32; 4],
    dimensions: [u32; 4],
    bases: [u32; 4],
    motion_base: [u32; 2],
    pixel_scale: [f32; 2],
    flags: [u32; 4],
    region: [u32; 4],
    /// Prepare: the crop's move since its last frame, in this pass's input pixels (xy).
    motion_shift: [f32; 4],
    /// Composite: the rings' output rectangles (flags[2] of them).
    ring0: [u32; 4],
    ring1: [u32; 4],
    /// Composite: every zone's circle centre, output pixels (xy).
    focus: [f32; 4],
}
// The old 176 bytes without the calibration dot, which the overlay draws now.
const _: () = assert!(core::mem::size_of::<Constants>() == 160);
/// The descriptor tables' sizes (r102): SRV t0..t8 -- colour, depth, motion, the centre's and the periphery's outputs,
/// the port's reactive and transparency sources (0.2.8.5), the two rings' outputs (ours) -- and UAV u0..u5 for each of
/// the four passes -- colour, depth, motion, the game's output, the port's reactive and transparency.
const SRVS: u32 = 9;
const UAVS: u32 = 6;

fn view_format(f: DXGI_FORMAT) -> DXGI_FORMAT {
    match f {
        DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT => DXGI_FORMAT_R32_FLOAT,
        DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT => DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS,
        DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT => DXGI_FORMAT_R24_UNORM_X8_TYPELESS,
        DXGI_FORMAT_R16_TYPELESS | DXGI_FORMAT_D16_UNORM => DXGI_FORMAT_R16_UNORM,
        DXGI_FORMAT_R16G16_TYPELESS => DXGI_FORMAT_R16G16_FLOAT,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_R8_TYPELESS => DXGI_FORMAT_R8_UNORM,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
        other => other,
    }
}
/// Optional engine reactive and transparency masks (null when unused, e.g. DLSS).
#[derive(Clone, Copy)]
pub struct Masks {
    pub reactive: *mut c_void,
    pub transparency: *mut c_void,
}
impl Default for Masks {
    fn default() -> Self {
        Self {
            reactive: core::ptr::null_mut(),
            transparency: core::ptr::null_mut(),
        }
    }
}

/// Builds a resource-transition barrier borrowing `resource`.
pub fn transition_barrier(
    resource: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: core::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: the same pointer without an AddRef; ManuallyDrop never releases it.
                pResource: unsafe { core::mem::transmute_copy(resource) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}
/// Builds a UAV barrier borrowing `resource`.
pub fn uav_barrier(resource: *mut c_void) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            // SAFETY: the same pointer without an AddRef; ManuallyDrop never releases it.
            UAV: core::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                pResource: unsafe { core::mem::transmute_copy(&resource) },
            }),
        },
    }
}
fn texture(device: &ID3D12Device, w: u32, h: u32, format: DXGI_FORMAT) -> Option<ID3D12Resource> {
    let d = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: w as u64,
        Height: h,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_DEFAULT,
        ..Default::default()
    };
    let mut r: Option<ID3D12Resource> = None;
    // SAFETY: the live device; descriptions on the stack.
    unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &d, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, None, &mut r) }.ok()?;
    r
}
/// The HLSL the Rust shaders replaced, compiled by FXC (CVR_SHADER_HLSL).
fn hlsl(entry: &core::ffi::CStr) -> Option<ID3DBlob> {
    compile_source(SHADER, entry)
}
/// A compute entry of `source` compiled by FXC.
fn compile_source(source: &str, entry: &core::ffi::CStr) -> Option<ID3DBlob> {
    let _compile = crate::foveated_gpu::COMPILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (mut code, mut error): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
    // SAFETY: the source's bytes and length, NUL-terminated entry and target, out-blobs.
    let hr = unsafe {
        D3DCompile(
            source.as_ptr() as *const c_void,
            source.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry.as_ptr() as *const u8),
            PCSTR(c"cs_5_0".as_ptr() as *const u8),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut error),
        )
    };
    if hr.is_err() {
        let text = match &error {
            // SAFETY: the blob's own NUL-terminated message.
            Some(e) => unsafe { core::ffi::CStr::from_ptr(e.GetBufferPointer() as *const core::ffi::c_char) }
                .to_string_lossy()
                .into_owned(),
            None => "compile failed".to_string(),
        };
        log!("[foveated] {}: {}\n", entry.to_string_lossy(), text);
        return None;
    }
    code
}
/// Both `Prepare` and `Composite` compile from the HLSL above until `foveated_*_cs.dxil` are regenerated
/// (`cargo xtask shaders`) with reactive/transparency resampling, output-origin offset, and boundary-edge feathering.
fn compile(device: &ID3D12Device, root: &ID3D12RootSignature, entry: &core::ffi::CStr) -> Option<ID3D12PipelineState> {
    let code = crate::dxil::Code::Hlsl(hlsl(entry)?);
    let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
        // SAFETY: the same pointer without an AddRef; the field is ManuallyDrop.
        pRootSignature: unsafe { core::mem::transmute_copy(root) },
        CS: code.bytecode(),
        ..Default::default()
    };
    // SAFETY: the live device and a description whose pointers outlive the call.
    unsafe { device.CreateComputePipelineState(&desc) }.ok()
}

/// PreparedRegion: one pass's region and its private inputs and output.
#[derive(Default)]
pub struct Prepared {
    pub region: Region,
    pub color: Option<ID3D12Resource>,
    pub depth: Option<ID3D12Resource>,
    pub motion: Option<ID3D12Resource>,
    pub output: Option<ID3D12Resource>,
    pub reactive: Option<ID3D12Resource>,
    pub transparency: Option<ID3D12Resource>,
}
struct Binding {
    sources: [Option<ID3D12Resource>; 6],
    heap: ID3D12DescriptorHeap,
}
#[derive(Default)]
struct State {
    device: Option<ID3D12Device>,
    root: Option<ID3D12RootSignature>,
    prepare: Option<ID3D12PipelineState>,
    composite: Option<ID3D12PipelineState>,
    bindings: Vec<Binding>,
    stride: u32,
    center: Prepared,
    periphery: Prepared,
    /// FOV-01 part b: the rings' passes, inner and outer, and their zones (disabled: no such ring).
    rings: [Prepared; 2],
    ring_zones: [Zone; 2],
    /// The centre crop's move since its last Prepare, input pixels; each ring's, in its reconstructed pixels.
    center_shift: [f32; 2],
    ring_shift: [[f32; 2]; 2],
    /// Where every zone's circle is centred, output pixels: the gaze, or the fixed placement's middle.
    focus: [f32; 2],
}
// SAFETY: free-threaded D3D12 objects under the mutex.
unsafe impl Send for State {}

/// FoveatedGpu.
#[derive(Default)]
pub struct Gpu {
    state: Mutex<State>,
}

/// Borrowed resources of a Source (None for a null one).
fn borrowed(p: &*mut c_void) -> Option<&ID3D12Resource> {
    // SAFETY: the caller's ID3D12Resource or null.
    unsafe { ID3D12Resource::from_raw_borrowed(p) }
}
fn raw(r: &Option<ID3D12Resource>) -> *mut c_void {
    r.as_ref().map_or(core::ptr::null_mut(), Interface::as_raw)
}

impl State {
    fn pass(&self, pass: Pass) -> &Prepared {
        match pass {
            Pass::Center => &self.center,
            Pass::Periphery => &self.periphery,
            Pass::Ring0 => &self.rings[0],
            Pass::Ring1 => &self.rings[1],
        }
    }
    fn pass_mut(&mut self, pass: Pass) -> &mut Prepared {
        match pass {
            Pass::Center => &mut self.center,
            Pass::Periphery => &mut self.periphery,
            Pass::Ring0 => &mut self.rings[0],
            Pass::Ring1 => &mut self.rings[1],
        }
    }
    fn ensure_transparency(&mut self) -> bool {
        let Some(device) = self.device.clone() else { return false };
        for pass in [&mut self.center, &mut self.periphery] {
            if pass.transparency.is_none() {
                let r = pass.region;
                pass.transparency = texture(&device, r.input_w, r.input_h, DXGI_FORMAT_R8_UNORM);
                if pass.transparency.is_none() {
                    return false;
                }
            }
        }
        true
    }
    /// Descriptor layout (r102: ours of FOV-01 part b with the port's 0.2.8.5 masks): SRV t0..t8 (colour, depth, motion,
    /// the centre's and the periphery's outputs, the port's reactive and transparency sources, the inner and the outer
    /// ring's outputs), then for each pass (centre, periphery, inner ring, outer ring) UAV u0..u5 (its colour, depth,
    /// motion, the game's output, its reactive and transparency). A ring that is not there has null descriptors.
    fn bind(&mut self, s: &Source, masks: Masks) -> Option<usize> {
        let distinct_transparency = !masks.transparency.is_null() && masks.transparency != masks.reactive;
        if distinct_transparency && !self.ensure_transparency() {
            return None;
        }
        let reactive_src = if masks.reactive.is_null() { s.color } else { masks.reactive };
        let transparency_src = if distinct_transparency { masks.transparency } else { s.color };
        let wanted = [s.color, s.depth, s.motion, s.output, reactive_src, transparency_src];
        if let Some(i) = self
            .bindings
            .iter()
            .position(|b| b.sources.iter().zip(wanted).all(|(have, want)| raw(have) == want))
        {
            return Some(i);
        }
        let device = self.device.clone()?;
        let desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: SRVS + 4 * UAVS,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 0,
        };
        // SAFETY (whole block): the live device; the sources are the caller's live resources.
        unsafe {
            let heap: ID3D12DescriptorHeap = match device.CreateDescriptorHeap(&desc) {
                Ok(h) => h,
                Err(e) => {
                    log!("[foveated] bind: CreateDescriptorHeap failed hr=0x{:08X}\n", e.code().0 as u32);
                    return None;
                }
            };
            let mut cpu = heap.GetCPUDescriptorHandleForHeapStart();
            let srvs = [
                (s.color, false),
                (s.depth, false),
                (s.motion, false),
                (raw(&self.center.output), false),
                (raw(&self.periphery.output), false),
                (reactive_src, false),
                (transparency_src, false),
                (raw(&self.rings[0].output), true),
                (raw(&self.rings[1].output), true),
            ];
            for (t, may_be_absent) in srvs {
                let texture = borrowed(&t);
                if texture.is_none() && !may_be_absent {
                    return None;
                }
                let srv = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: texture.map_or(DXGI_FORMAT_R16G16B16A16_FLOAT, |t| view_format(t.GetDesc().Format)),
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV {
                            MipLevels: 1,
                            ..Default::default()
                        },
                    },
                };
                device.CreateShaderResourceView(texture, Some(&srv), cpu);
                cpu.ptr += self.stride as usize;
            }
            let null_formats = [
                DXGI_FORMAT_R16G16B16A16_FLOAT,
                DXGI_FORMAT_R32_FLOAT,
                DXGI_FORMAT_R32G32_FLOAT,
                DXGI_FORMAT_R16G16B16A16_FLOAT,
                DXGI_FORMAT_R8_UNORM,
                DXGI_FORMAT_R8_UNORM,
            ];
            for pass in [Pass::Center, Pass::Periphery, Pass::Ring0, Pass::Ring1] {
                let ring = pass.ring_index().is_some();
                let p = self.pass(pass);
                let trans_uav = if p.transparency.is_some() { raw(&p.transparency) } else { raw(&p.reactive) };
                for (slot, t) in [raw(&p.color), raw(&p.depth), raw(&p.motion), s.output, raw(&p.reactive), trans_uav].into_iter().enumerate() {
                    let texture = borrowed(&t);
                    // (slot 3 is the game's output, which every pass has; the rest are a ring's own, or null)
                    if texture.is_none() && !(ring && slot != 3) {
                        return None;
                    }
                    let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                        Format: texture.map_or(null_formats[slot], |t| view_format(t.GetDesc().Format)),
                        ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                        ..Default::default()
                    };
                    device.CreateUnorderedAccessView(texture, None, Some(&uav), cpu);
                    cpu.ptr += self.stride as usize;
                }
            }
            if self.bindings.len() >= 16 {
                self.bindings.remove(0);
            }
            self.bindings.push(Binding {
                sources: wanted.map(|p| borrowed(&p).cloned()),
                heap,
            });
        }
        Some(self.bindings.len() - 1)
    }
    /// How many rings are drawn: the enabled ones that have their textures.
    fn ring_count(&self) -> usize {
        if self.ring_zones[1].enabled && self.rings[1].output.is_some() {
            2
        } else if self.ring_zones[0].enabled && self.rings[0].output.is_some() {
            1
        } else {
            0
        }
    }
}

impl Gpu {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }
    /// The port's Initialize (0.2.8.5: foveated FSR calls it): the centre and the periphery, no rings.
    pub fn initialize(&self, device: &ID3D12Device, center: Region, periphery: Region) -> bool {
        self.initialize_zones(device, center, periphery, Zone::default(), Zone::default())
    }
    /// Initialize: the passes for `center`, `periphery` and the enabled rings on `device` (the textures made so far stay
    /// on failure). An outer ring without an inner one is the inner one. The focus starts in the middle of the centre.
    pub fn initialize_zones(&self, device: &ID3D12Device, center: Region, periphery: Region, ring0: Zone, ring1: Zone) -> bool {
        let mut s = self.lock();
        s.device = Some(device.clone());
        s.center.region = center;
        s.periphery.region = periphery;
        s.ring_zones = [ring0, ring1];
        if !s.ring_zones[0].enabled && s.ring_zones[1].enabled {
            s.ring_zones = [ring1, Zone::default()];
        }
        s.rings[0].region = s.ring_zones[0].dlss;
        s.rings[1].region = s.ring_zones[1].dlss;
        s.focus = [center.x as f32 + center.width as f32 * 0.5, center.y as f32 + center.height as f32 * 0.5];
        s.center_shift = [0.0; 2];
        s.ring_shift = [[0.0; 2]; 2];
        // SAFETY: the live device.
        s.stride = unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) };
        for which in [Pass::Center, Pass::Periphery, Pass::Ring0, Pass::Ring1] {
            if which.ring_index().is_some_and(|ring| !s.ring_zones[ring].enabled) {
                continue;
            }
            let pass = s.pass_mut(which);
            let r = pass.region;
            pass.color = texture(device, r.input_w, r.input_h, DXGI_FORMAT_R16G16B16A16_FLOAT);
            if pass.color.is_none() {
                return false;
            }
            pass.depth = texture(device, r.input_w, r.input_h, DXGI_FORMAT_R32_FLOAT);
            if pass.depth.is_none() {
                return false;
            }
            pass.motion = texture(device, r.input_w, r.input_h, DXGI_FORMAT_R32G32_FLOAT);
            if pass.motion.is_none() {
                return false;
            }
            pass.output = texture(device, r.width, r.height, DXGI_FORMAT_R16G16B16A16_FLOAT);
            if pass.output.is_none() {
                return false;
            }
            pass.reactive = texture(device, r.input_w, r.input_h, DXGI_FORMAT_R8_UNORM);
            if pass.reactive.is_none() {
                return false;
            }
            pass.transparency = None;
        }
        let ranges = [
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
                NumDescriptors: SRVS,
                ..Default::default()
            },
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_UAV,
                NumDescriptors: UAVS,
                ..Default::default()
            },
        ];
        let table = |range: &D3D12_DESCRIPTOR_RANGE| D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                    NumDescriptorRanges: 1,
                    pDescriptorRanges: range,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        };
        let params = [
            table(&ranges[0]),
            table(&ranges[1]),
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0,
                        RegisterSpace: 0,
                        Num32BitValues: (core::mem::size_of::<Constants>() / 4) as u32,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            MaxLOD: D3D12_FLOAT32_MAX,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: 3,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let (mut blob, mut error): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
        // SAFETY (whole block): the description's arrays outlive the calls; the live device.
        let root: Option<ID3D12RootSignature> = unsafe {
            if D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, Some(&mut error)).is_err() {
                return false;
            }
            let Some(blob) = blob else { return false };
            device
                .CreateRootSignature(0, core::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize()))
                .ok()
        };
        let Some(root) = root else { return false };
        s.root = Some(root.clone());
        s.prepare = compile(device, &root, c"Prepare");
        if s.prepare.is_none() {
            return false;
        }
        s.composite = compile(device, &root, c"Composite");
        s.composite.is_some()
    }

    /// The port's Prepare dispatch (0.2.8.5), for the centre or the periphery: no barriers, so callers can batch
    /// transitions across regions and eyes.
    pub fn prepare_dispatch(&self, list: &ID3D12GraphicsCommandList, src: &Source, masks: Masks, central: bool) -> bool {
        self.prepare_pass_dispatch(list, src, masks, if central { Pass::Center } else { Pass::Periphery })
    }
    /// Dispatches `Prepare` for a zone without emitting barriers: the zone's private colour, depth and motion (and the
    /// port's reactive and transparency, when `masks` has them) from the engine's; false for a ring that is not there.
    /// The crop's move since the last Prepare shifts the motion, and is then used up.
    pub fn prepare_pass_dispatch(&self, list: &ID3D12GraphicsCommandList, src: &Source, masks: Masks, which: Pass) -> bool {
        let mut s = self.lock();
        let ring = which.ring_index();
        if ring.is_some_and(|ring| !s.ring_zones[ring].enabled) {
            return false;
        }
        let Some(index) = s.bind(src, masks) else {
            log!("[foveated] prepare({which:?}): bind failed\n");
            return false;
        };
        let (Some(root), Some(prepare)) = (s.root.clone(), s.prepare.clone()) else {
            log!("[foveated] prepare({which:?}): missing root or pipeline\n");
            return false;
        };
        let heap = s.bindings[index].heap.clone();
        let pass = s.pass(which);
        let r = pass.region;
        let write_reactive = !masks.reactive.is_null();
        let write_transparency = !masks.transparency.is_null() && masks.transparency != masks.reactive;
        let mut keep = Vec::with_capacity(15);
        keep.extend_from_slice(&[
            heap.as_raw(),
            src.color,
            src.depth,
            src.motion,
            src.output,
            root.as_raw(),
            prepare.as_raw(),
            raw(&pass.color),
            raw(&pass.depth),
            raw(&pass.motion),
            raw(&pass.output),
            raw(&pass.reactive),
        ]);
        for opt in [masks.reactive, masks.transparency, raw(&pass.transparency)] {
            if !opt.is_null() {
                keep.push(opt);
            }
        }
        if !crate::command_resources::keep(list, &keep) {
            log!("[foveated] prepare({which:?}): command_resources::keep failed\n");
            return false;
        }
        // The source rectangle on the render: the centre's crop, the whole frame (the periphery, even when its private
        // output is smaller), or a ring's crop (reconstructed smaller).
        let (rect, out_w, out_h) = match ring {
            None if which == Pass::Center => ([r.source_x as f32, r.source_y as f32, r.input_w as f32, r.input_h as f32], r.width as f32, r.height as f32),
            None => ([0.0, 0.0, src.render_w as f32, src.render_h as f32], src.output_w as f32, src.output_h as f32),
            Some(ring) => {
                let z = s.ring_zones[ring];
                ([z.crop_x as f32, z.crop_y as f32, z.crop_w as f32, z.crop_h as f32], z.out_w as f32, z.out_h as f32)
            }
        };
        // The motion field's extent over the source rectangle: render pixels (low-res motion) or output pixels.
        let motion_w = if src.low_motion { rect[2] } else { out_w };
        let motion_h = if src.low_motion { rect[3] } else { out_h };
        let shift = match ring {
            None if which == Pass::Center => core::mem::take(&mut s.center_shift),
            None => [0.0; 2],
            Some(ring) => core::mem::take(&mut s.ring_shift[ring]),
        };
        let flag_bits = (src.inverted as u32) | ((write_reactive as u32) << 1) | ((write_transparency as u32) << 2);
        let data = Constants {
            rect,
            dimensions: [r.input_w, r.input_h, src.render_w, src.render_h],
            bases: [src.color_x, src.color_y, src.depth_x, src.depth_y],
            motion_base: [src.motion_x, src.motion_y],
            pixel_scale: [src.motion_scale_x * r.input_w as f32 / motion_w, src.motion_scale_y * r.input_h as f32 / motion_h],
            flags: [src.low_motion as u32, flag_bits, src.output_w, src.output_h],
            motion_shift: [shift[0], shift[1], 0.0, 0.0],
            ..Default::default()
        };
        // SAFETY (whole block): the recording list and live objects.
        unsafe {
            let mut gpu = heap.GetGPUDescriptorHandleForHeapStart();
            list.SetDescriptorHeaps(&[Some(heap.clone())]);
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(&prepare);
            list.SetComputeRootDescriptorTable(0, gpu);
            gpu.ptr += u64::from(SRVS + UAVS * which as u32) * s.stride as u64;
            list.SetComputeRootDescriptorTable(1, gpu);
            list.SetComputeRoot32BitConstants(2, (core::mem::size_of::<Constants>() / 4) as u32, &data as *const Constants as *const c_void, 0);
            list.Dispatch(r.input_w.div_ceil(8), r.input_h.div_ceil(8), 1);
        }
        true
    }

    /// Appends transitions for one pass's prepared inputs (`color`, `depth`, `motion`, `reactive`, optional `transparency`).
    pub fn push_prepared_transitions(
        &self,
        central: bool,
        before: D3D12_RESOURCE_STATES,
        after: D3D12_RESOURCE_STATES,
        out: &mut Vec<D3D12_RESOURCE_BARRIER>,
    ) {
        self.push_pass_transitions(if central { Pass::Center } else { Pass::Periphery }, before, after, out);
    }
    /// The same for any zone (a ring that is not there has nothing to transition).
    pub fn push_pass_transitions(&self, which: Pass, before: D3D12_RESOURCE_STATES, after: D3D12_RESOURCE_STATES, out: &mut Vec<D3D12_RESOURCE_BARRIER>) {
        let s = self.lock();
        let pass = s.pass(which);
        for t in [&pass.color, &pass.depth, &pass.motion, &pass.reactive, &pass.transparency].into_iter().flatten() {
            out.push(transition_barrier(t, before, after));
        }
    }

    /// Appends transitions for the passes' upscaler outputs (`center.output`, `periphery.output`, and the outputs of
    /// the rings that are drawn).
    pub fn push_output_transitions(
        &self,
        before: D3D12_RESOURCE_STATES,
        after: D3D12_RESOURCE_STATES,
        out: &mut Vec<D3D12_RESOURCE_BARRIER>,
    ) {
        let s = self.lock();
        let count = s.ring_count();
        for t in [&s.center.output, &s.periphery.output].into_iter().chain(s.rings[..count].iter().map(|r| &r.output)).flatten() {
            out.push(transition_barrier(t, before, after));
        }
    }

    /// The port's Composite dispatch (0.2.8.5): into `src.output` at `output_origin`, without emitting barriers.
    pub fn composite_dispatch(
        &self,
        list: &ID3D12GraphicsCommandList,
        src: &Source,
        masks: Masks,
        output_origin: [u32; 2],
        boundary: bool,
    ) -> bool {
        self.composite_zones_dispatch(list, src, masks, output_origin, boundary, false)
    }
    /// Dispatches `Composite` into `src.output` at `output_origin` without emitting barriers: the zones' outputs
    /// outside in -- the periphery, the outer ring, the inner ring, the centre -- each a rectangle with a soft edge,
    /// or (`round`) its circle round the focus cut to it; each zone's edge in its own colour when `boundary`.
    pub fn composite_zones_dispatch(
        &self,
        list: &ID3D12GraphicsCommandList,
        src: &Source,
        masks: Masks,
        output_origin: [u32; 2],
        boundary: bool,
        round: bool,
    ) -> bool {
        let mut s = self.lock();
        let count = s.ring_count();
        let Some(index) = s.bind(src, masks) else { return false };
        let (Some(root), Some(composite)) = (s.root.clone(), s.composite.clone()) else {
            return false;
        };
        let heap = s.bindings[index].heap.clone();
        let keep = [
            heap.as_raw(),
            src.output,
            root.as_raw(),
            composite.as_raw(),
            raw(&s.center.output),
            raw(&s.periphery.output),
        ];
        if !crate::command_resources::keep(list, &keep) {
            return false;
        }
        for ring in &s.rings[..count] {
            if !crate::command_resources::keep(list, &[raw(&ring.output)]) {
                return false;
            }
        }
        let c = s.center.region;
        let rect_of = |z: &Zone| [z.out_x, z.out_y, z.out_w, z.out_h];
        let data = Constants {
            dimensions: [src.render_w, src.render_h, src.output_w, src.output_h],
            bases: [output_origin[0], output_origin[1], 0, 0],
            flags: [boundary as u32, round as u32, count as u32, 0],
            rect: [c.source_x as f32, c.source_y as f32, c.input_w as f32, c.input_h as f32],
            region: [c.x, c.y, c.width, c.height],
            ring0: if count > 0 { rect_of(&s.ring_zones[0]) } else { [0; 4] },
            ring1: if count > 1 { rect_of(&s.ring_zones[1]) } else { [0; 4] },
            focus: [s.focus[0], s.focus[1], 0.0, 0.0],
            ..Default::default()
        };
        // SAFETY (whole block): the recording list and live objects.
        unsafe {
            list.SetDescriptorHeaps(&[Some(heap.clone())]);
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(&composite);
            let mut gpu = heap.GetGPUDescriptorHandleForHeapStart();
            list.SetComputeRootDescriptorTable(0, gpu);
            gpu.ptr += u64::from(SRVS) * s.stride as u64;
            list.SetComputeRootDescriptorTable(1, gpu);
            list.SetComputeRoot32BitConstants(2, (core::mem::size_of::<Constants>() / 4) as u32, &data as *const Constants as *const c_void, 0);
            list.Dispatch(src.output_w.div_ceil(8), src.output_h.div_ceil(8), 1);
        }
        true
    }

    /// Prepare: the zone's private colour, depth and motion from the engine's, left readable; false for a ring that is
    /// not there. The crop's move since the last Prepare shifts the motion, and is then used up.
    pub fn prepare(&self, list: &ID3D12GraphicsCommandList, src: &Source, which: Pass) -> bool {
        if !self.prepare_pass_dispatch(list, src, Masks::default(), which) {
            return false;
        }
        let mut barriers = Vec::with_capacity(5);
        self.push_pass_transitions(which, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, &mut barriers);
        if !barriers.is_empty() {
            // SAFETY: the recording list and borrowed live resources.
            unsafe { list.ResourceBarrier(&barriers) };
        }
        true
    }

    /// Composite: the zones' outputs into the source's output, outside in -- the periphery, the outer ring, the inner
    /// ring, the centre -- each a rectangle with a soft edge, or (`round`) its circle round the focus cut to it; each
    /// zone's edge in its own colour when `boundary` ("Show zones").
    pub fn composite(&self, list: &ID3D12GraphicsCommandList, src: &Source, boundary: bool, round: bool) -> bool {
        let mut pre = Vec::with_capacity(4);
        self.push_output_transitions(
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            &mut pre,
        );
        if !pre.is_empty() {
            // SAFETY: the recording list and borrowed live resources.
            unsafe { list.ResourceBarrier(&pre) };
        }
        if !self.composite_zones_dispatch(list, src, Masks::default(), [0, 0], boundary, round) {
            // PR #361 audit fix: restore the outputs back to UNORDERED_ACCESS if dispatch bailed
            // early (e.g. bind/keep failure) so subsequent frames never see stale NON_PIXEL_SHADER_RESOURCE state.
            let mut undo = Vec::with_capacity(4);
            self.push_output_transitions(
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                &mut undo,
            );
            if !undo.is_empty() {
                unsafe { list.ResourceBarrier(&undo) };
            }
            return false;
        }
        let mut post = Vec::with_capacity(25);
        post.push(uav_barrier(src.output));
        self.push_output_transitions(
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            &mut post,
        );
        let count = self.lock().ring_count();
        for which in [Pass::Center, Pass::Periphery, Pass::Ring0, Pass::Ring1].into_iter().take(2 + count) {
            self.push_pass_transitions(which, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, &mut post);
        }
        // SAFETY: the recording list and borrowed live resources.
        unsafe { list.ResourceBarrier(&post) };
        true
    }

    /// Updates the central crop's origin and render-pixel motion shift (`cropShift`) without reallocating resources.
    /// (0.2.7's crop movement; the next centre Prepare takes the shift.)
    pub fn move_center(&self, center: Region, shift: [f32; 2]) {
        let mut s = self.lock();
        if center.input_w == s.center.region.input_w
            && center.input_h == s.center.region.input_h
            && center.width == s.center.region.width
            && center.height == s.center.region.height
        {
            s.center.region = center;
            s.center_shift = shift;
        }
    }

    /// FOV-01 part b: a ring moved with the focus, its size kept (anything else is ignored); its next Prepare shifts
    /// the motion by the move, in the ring's own (reconstructed) pixels.
    pub fn move_ring(&self, ring: usize, moved: Zone) {
        let mut s = self.lock();
        let Some(&z) = s.ring_zones.get(ring) else { return };
        if !z.enabled || !moved.enabled || moved.crop_w != z.crop_w || moved.crop_h != z.crop_h {
            return;
        }
        let r = s.rings[ring].region;
        s.ring_shift[ring][0] += (i64::from(moved.crop_x) - i64::from(z.crop_x)) as f32 * r.input_w as f32 / z.crop_w as f32;
        s.ring_shift[ring][1] += (i64::from(moved.crop_y) - i64::from(z.crop_y)) as f32 * r.input_h as f32 / z.crop_h as f32;
        let z = &mut s.ring_zones[ring];
        (z.crop_x, z.crop_y, z.out_x, z.out_y) = (moved.crop_x, moved.crop_y, moved.out_x, moved.out_y);
    }

    /// FOV-01 part b: where every zone's circle is centred, output pixels.
    pub fn set_focus(&self, x: f32, y: f32) {
        self.lock().focus = [x, y];
    }

    /// The ring's zone as it is now (disabled: no such ring).
    pub fn ring_zone(&self, ring: usize) -> Zone {
        self.lock().ring_zones.get(ring).copied().unwrap_or_default()
    }

    /// The port's (0.2.8.5: foveated FSR asks by `central`): the centre's or the periphery's.
    pub fn prepared(&self, central: bool) -> (Region, [*mut c_void; 4]) {
        self.prepared_pass(if central { Pass::Center } else { Pass::Periphery })
    }
    /// The pass's region and resources (each one more reference, or null).
    pub fn prepared_pass(&self, which: Pass) -> (Region, [*mut c_void; 4]) {
        let s = self.lock();
        let pass = s.pass(which);
        let take = |r: &Option<ID3D12Resource>| r.clone().map_or(core::ptr::null_mut(), Interface::into_raw);
        (pass.region, [take(&pass.color), take(&pass.depth), take(&pass.motion), take(&pass.output)])
    }

    /// Raw pointers to the pass's private reactive and transparency textures (borrowed from `Gpu`).
    /// When no separate transparency texture was allocated, returns the reactive pointer for both.
    pub fn prepared_masks_raw(&self, central: bool) -> (*mut c_void, *mut c_void) {
        let s = self.lock();
        let pass = if central { &s.center } else { &s.periphery };
        let r = raw(&pass.reactive);
        let t = if pass.transparency.is_some() { raw(&pass.transparency) } else { r };
        (r, t)
    }
}

// ---- the scope's reactive mask (AMD): FidelityFX takes no separate history hint, so the eyes' scope history masks
// (optics.rs, the glass redrawn into an R8 mask at the velocity target's size) join the engine's reactive mask, the
// pixel's maximum, in a private R8 texture the upscaler is handed in its place. Reactive 1 is FidelityFX's "take the
// current frame", the same request DLSS's colour-bias hint makes.

const MERGE_SHADER: &str = r#"
Texture2D<float> Reactive : register(t0);
Texture2D<float> Scope0 : register(t1);
Texture2D<float> Scope1 : register(t2);
RWTexture2D<float> Merged : register(u0);
cbuffer Constants : register(b0) { uint2 size; uint flags; uint unused; }
[numthreads(8,8,1)] void Merge(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= size)) return;
    const int3 p = int3(id.xy, 0);
    float r = (flags & 1u) != 0u ? Reactive.Load(p) : 0.0;
    if ((flags & 2u) != 0u) r = max(r, Scope0.Load(p));
    if ((flags & 4u) != 0u) r = max(r, Scope1.Load(p));
    Merged[id.xy] = r;
}
"#;

struct MergeBinding {
    sources: [usize; 4],
    _held: Vec<ID3D12Resource>,
    heap: ID3D12DescriptorHeap,
}
#[derive(Default)]
struct MergeState {
    device: Option<ID3D12Device>,
    root: Option<ID3D12RootSignature>,
    pipeline: Option<ID3D12PipelineState>,
    /// Per unit (an eye, or both halves of a side-by-side frame as unit 0): the merged mask, resting in
    /// NON_PIXEL_SHADER_RESOURCE between uses, and its size.
    merged: [Option<(ID3D12Resource, u32, u32)>; 2],
    bindings: Vec<MergeBinding>,
    stride: u32,
    failed: bool,
}
// SAFETY: free-threaded D3D12 objects under the mutex.
unsafe impl Send for MergeState {}

/// The scope masks merged into the engine's reactive mask for one FidelityFX dispatch.
#[derive(Default)]
pub struct ReactiveMerge {
    state: Mutex<MergeState>,
}

impl MergeState {
    fn initialize(&mut self, device: &ID3D12Device) -> bool {
        if self.device.as_ref().is_some_and(|d| d.as_raw() == device.as_raw()) && self.pipeline.is_some() {
            return true;
        }
        if self.failed {
            return false;
        }
        *self = MergeState::default();
        self.failed = true;
        let ranges = [
            D3D12_DESCRIPTOR_RANGE { RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV, NumDescriptors: 3, ..Default::default() },
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_UAV,
                NumDescriptors: 1,
                OffsetInDescriptorsFromTableStart: 3,
                ..Default::default()
            },
        ];
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: 2, pDescriptorRanges: ranges.as_ptr() },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: 4 },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: 2,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 0,
            pStaticSamplers: core::ptr::null(),
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let (mut blob, mut error): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
        // SAFETY (whole block): the description's arrays outlive the calls; the live device.
        let root: Option<ID3D12RootSignature> = unsafe {
            if D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, Some(&mut error)).is_err() {
                log!("[foveated] reactive merge: root signature failed\n");
                return false;
            }
            let Some(blob) = blob else { return false };
            device
                .CreateRootSignature(0, core::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize()))
                .ok()
        };
        let Some(root) = root else { return false };
        let Some(code) = compile_source(MERGE_SHADER, c"Merge") else { return false };
        let code = crate::dxil::Code::Hlsl(code);
        let pso = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            // SAFETY: the same pointer without an AddRef; the field is ManuallyDrop.
            pRootSignature: unsafe { core::mem::transmute_copy(&root) },
            CS: code.bytecode(),
            ..Default::default()
        };
        // SAFETY: the live device and a description whose pointers outlive the call.
        let Ok(pipeline) = (unsafe { device.CreateComputePipelineState::<ID3D12PipelineState>(&pso) }) else {
            log!("[foveated] reactive merge: pipeline failed\n");
            return false;
        };
        self.device = Some(device.clone());
        self.root = Some(root);
        self.pipeline = Some(pipeline);
        // SAFETY: the live device.
        self.stride = unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) };
        self.failed = false;
        true
    }
    /// The unit's merged mask at `w` x `h`, made (or remade) in NON_PIXEL_SHADER_RESOURCE.
    fn merged(&mut self, unit: usize, w: u32, h: u32) -> Option<ID3D12Resource> {
        if let Some((r, mw, mh)) = &self.merged[unit] {
            if (*mw, *mh) == (w, h) {
                return Some(r.clone());
            }
        }
        // A replaced mask lives on in the lists that used it (command_resources); its views go.
        if let Some((old, _, _)) = self.merged[unit].take() {
            let old = old.as_raw() as usize;
            self.bindings.retain(|b| b.sources[3] != old);
        }
        let device = self.device.clone()?;
        let d = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: w as u64,
            Height: h,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT_R8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut r: Option<ID3D12Resource> = None;
        // SAFETY: the live device; descriptions on the stack.
        unsafe {
            device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &d, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, None, &mut r)
                .ok()?;
        }
        let r = r?;
        // SAFETY: a live resource.
        let _ = unsafe { r.SetName(windows::core::w!("CVR scope reactive mask")) };
        self.merged[unit] = Some((r.clone(), w, h));
        Some(r)
    }
    fn bind(&mut self, reactive: *mut c_void, scopes: [*mut c_void; 2], merged: &ID3D12Resource) -> Option<ID3D12DescriptorHeap> {
        let key = [reactive as usize, scopes[0] as usize, scopes[1] as usize, merged.as_raw() as usize];
        if let Some(b) = self.bindings.iter().find(|b| b.sources == key) {
            return Some(b.heap.clone());
        }
        let device = self.device.clone()?;
        let desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: 4,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 0,
        };
        let mut held = Vec::with_capacity(4);
        // SAFETY (whole block): the live device; the sources are the caller's live resources or null.
        unsafe {
            let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&desc).ok()?;
            let mut cpu = heap.GetCPUDescriptorHandleForHeapStart();
            for t in [reactive, scopes[0], scopes[1]] {
                let texture = borrowed(&t);
                // A null view reads 0.
                let format = texture.map_or(DXGI_FORMAT_R8_UNORM, |t| view_format(t.GetDesc().Format));
                let srv = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: format,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                };
                device.CreateShaderResourceView(texture, Some(&srv), cpu);
                if let Some(t) = texture {
                    held.push(t.clone());
                }
                cpu.ptr += self.stride as usize;
            }
            let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: DXGI_FORMAT_R8_UNORM,
                ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                ..Default::default()
            };
            device.CreateUnorderedAccessView(merged, None, Some(&uav), cpu);
            held.push(merged.clone());
            if self.bindings.len() >= 8 {
                self.bindings.remove(0);
            }
            self.bindings.push(MergeBinding { sources: key, _held: held, heap: heap.clone() });
            Some(heap)
        }
    }
}

impl ReactiveMerge {
    /// The scope masks (in RENDER_TARGET, returned to it) merged with the engine's reactive mask (`reactive`, readable by
    /// compute, or null) into the unit's private mask at `width` x `height`, which is left in NON_PIXEL_SHADER_RESOURCE
    /// (FidelityFX's COMPUTE_READ) and returned; None records nothing. Every texture is read at the merged pixel's own
    /// coordinates (the masks and the reactive mask share the colour's pixel grid); outside a texture it reads 0.
    pub fn record(
        &self,
        list: &ID3D12GraphicsCommandList,
        unit: usize,
        reactive: *mut c_void,
        scopes: [Option<&ID3D12Resource>; 2],
        width: u32,
        height: u32,
    ) -> Option<ID3D12Resource> {
        if unit > 1 || width == 0 || height == 0 || scopes.iter().all(Option::is_none) {
            return None;
        }
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: the recording list.
        unsafe { list.GetDevice(&mut device) }.ok()?;
        let device = device?;
        let mut s = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if !s.initialize(&device) {
            return None;
        }
        let merged = s.merged(unit, width, height)?;
        let scope_raw = scopes.map(|m| m.map_or(core::ptr::null_mut(), Interface::as_raw));
        let heap = s.bind(reactive, scope_raw, &merged)?;
        let (Some(root), Some(pipeline)) = (s.root.clone(), s.pipeline.clone()) else { return None };
        let mut keep = vec![heap.as_raw(), merged.as_raw(), root.as_raw(), pipeline.as_raw()];
        keep.extend([reactive, scope_raw[0], scope_raw[1]].into_iter().filter(|p| !p.is_null()));
        if !crate::command_resources::keep(list, &keep) {
            return None;
        }
        let flags = (!reactive.is_null() as u32) | ((scopes[0].is_some() as u32) << 1) | ((scopes[1].is_some() as u32) << 2);
        let constants = [width, height, flags, 0u32];
        let mut before = vec![transition_barrier(
            &merged,
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
        )];
        let mut after = vec![transition_barrier(
            &merged,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
        )];
        for m in scopes.into_iter().flatten() {
            before.push(transition_barrier(m, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE));
            after.push(transition_barrier(m, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_RENDER_TARGET));
        }
        // SAFETY (whole block): the recording list and live objects.
        unsafe {
            list.ResourceBarrier(&before);
            list.SetDescriptorHeaps(&[Some(heap.clone())]);
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(&pipeline);
            list.SetComputeRootDescriptorTable(0, heap.GetGPUDescriptorHandleForHeapStart());
            list.SetComputeRoot32BitConstants(1, 4, constants.as_ptr() as *const c_void, 0);
            list.Dispatch(width.div_ceil(8), height.div_ceil(8), 1);
            list.ResourceBarrier(&after);
        }
        Some(merged)
    }
}
