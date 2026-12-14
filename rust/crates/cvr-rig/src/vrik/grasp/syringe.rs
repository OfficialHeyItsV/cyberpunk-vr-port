//! Relative rotations on the captured first-person hand. The four fingers
//! retain their curl through the entire stroke. Only the thumb follows the
//! piston, so the index and middle pads stay underneath the flange.
use super::*;

const THUMB: [Q; 3] = [
    [0.180234080, -0.189661590, 0.021538132, 0.964925006],
    [-0.000000000, -0.000000000, -0.176528494, 0.984295530],
    [0.000000000, -0.000000000, -0.060230208, 0.998184513],
];
const INDEX: [Q; 3] = [
    [-0.204583340, 0.065641158, -0.338631123, 0.916059964],
    [-0.000000000, 0.000000000, -0.300723475, 0.953711377],
    [0.000000000, 0.000000000, -0.139512788, 0.990220269],
];
const MIDDLE: [Q; 3] = [
    [0.084384676, -0.100800524, -0.542285071, 0.829846602],
    [0.000000000, 0.000000000, -0.300717592, 0.953713232],
    [0.000000000, 0.000000000, -0.034899509, 0.999390827],
];
const RING: [Q; 3] = [
    [0.020558736, -0.005037297, -0.577984695, 0.815773043],
    [0.000000000, 0.000000000, 0.766227091, -0.642569875],
    [0.000000000, 0.000000000, -0.404893703, 0.914363762],
];
const PINKY: [Q; 3] = [
    [0.012172319, 0.007963275, -0.529312504, 0.848302242],
    [0.000000000, 0.000000000, 0.741018759, -0.671484326],
    [0.000000000, 0.000000000, -0.431342146, 0.902188424],
];
const PRESSED: [Q; 3] = [
    [0.229357093, -0.135166855, -0.230437271, 0.935961489],
    [-0.000000000, -0.000000000, -0.000023933, 1.000000000],
    [0.000000000, 0.000000000, -0.000000000, 1.000000000],
];

fn syringe_deltas(spent: bool) -> [Q; SLOTS] {
    let mut delta = [ID; SLOTS];
    let finger = [if spent { PRESSED } else { THUMB }, INDEX, MIDDLE, RING, PINKY];
    for (i, group) in finger.into_iter().enumerate() {
        let slots = if i == 0 { THUMB_SLOTS } else { FINGERS[i - 1].slot };
        for j in 0..3 {
            delta[slots[j]] = group[j];
        }
    }
    delta
}

pub fn syringe_grip(side: usize, spent: bool) {
    if side >= 2 { return; }
    let mut st = lock(side);
    if !st.active || st.person { return; }
    st.item_pads = None;
    st.req.baked = true;
    st.req.baked_kind = Kind::Tripod as i32;
    st.req.baked_delta = syringe_deltas(spent);
    st.rev = st.rev.wrapping_add(1);
}
