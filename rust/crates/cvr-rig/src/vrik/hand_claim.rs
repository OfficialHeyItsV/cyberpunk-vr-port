//! VRHandClaim (r57, RCH-01; the Link's and the perk-shard box's HND-01): a hand a CET add-on holds something in.
//!
//! The Rust Reach takes with a free hand only (cvr-ffi mechanics/reach.rs `holds`: the port's own grips and the hand's
//! weapon slot) and asks no CET mod, and VRVehicleHandClaim cannot carry an add-on's claim: the vehicle hands rewrite
//! it every frame. An add-on that holds a thing in a hand (the Link's plug, the shard box, the shard) renews this claim
//! every frame it holds it. A claim is a lease of 250 ms, so one an add-on forgets (a reload, an error) ends by itself.
//! While it lasts, the Reach neither marks nor takes with that hand, and the physical hand's grip squeeze does not close
//! on loose things (physhands step). VRHandHolds does not report it, so an add-on that asks VRHandHolds about its own
//! hand still hears only what the port holds there.
use core::ffi::c_void;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
use red4ext_abi::stack::StackFrame;

/// How long one claim lasts without being renewed.
pub const LEASE_MS: u64 = 250;

/// Each hand's lease (0 left, 1 right): the tick it ends at, 0 for none.
static UNTIL: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
}

fn now() -> u64 {
    // SAFETY: a plain clock read.
    unsafe { GetTickCount64() }
}

/// Claims `side` (0 left, 1 right) for LEASE_MS from now (`on`), or gives it back at once.
pub fn claim(side: i32, on: bool) {
    if !(0..=1).contains(&side) {
        return;
    }
    let t = now();
    let was = UNTIL[side as usize].swap(if on { t + LEASE_MS } else { 0 }, Relaxed);
    let held = was != 0 && t < was;
    if on != held {
        cvr_host::log!(
            "[hand-claim] {} hand {} by a script\n",
            if side == 1 { "right" } else { "left" },
            if on { "claimed" } else { "given back" }
        );
    }
}

/// True while a script's lease holds `side` (0 left, 1 right).
pub fn claimed(side: usize) -> bool {
    side < 2 && {
        let until = UNTIL[side].load(Relaxed);
        until != 0 && now() < until
    }
}

/// VRHandClaim(side, on): that hand (0 left, 1 right) a script's for 250 ms (on, renewed each frame), or given back.
#[no_mangle]
pub unsafe extern "C" fn VRHandClaim(_this: *mut c_void, frame: *mut StackFrame, _out: *mut c_void, _: i64) {
    let (mut side, mut on) = (-1i32, false);
    if let Some(frame) = frame.as_mut() {
        frame.get_parameter(&mut side);
        frame.get_parameter(&mut on);
        frame.finish_params();
    }
    claim(side, on);
}
