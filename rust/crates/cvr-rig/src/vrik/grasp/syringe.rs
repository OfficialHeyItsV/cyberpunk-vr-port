//! Relative rotations on the captured first-person hand. The four fingers
//! retain their curl through the entire stroke. Only the thumb follows the
//! piston, so the index and middle pads stay underneath the flange.
use super::*;

const THUMB: [Q; 3] = [
    [0.179760868, -0.189707494, 0.022105578, 0.964991420],
    [0.000000000, 0.000000000, -0.175338185, 0.984508264],
    [0.000000000, 0.000000000, -0.058569302, 0.998283345],
];
const INDEX: [Q; 3] = [
    [-0.204182355, 0.066202654, -0.339737091, 0.915699450],
    [0.000000000, 0.000000000, -0.296843724, 0.954926072],
    [0.000000000, 0.000000000, -0.134919383, 0.990856579],
];
const MIDDLE: [Q; 3] = [
    [0.084321862, -0.100846528, -0.542445590, 0.829742480],
    [0.000000000, 0.000000000, -0.300842698, 0.953673776],
    [0.000000000, 0.000000000, -0.034923296, 0.999389996],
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
    [0.230895395, -0.134360952, -0.233106575, 0.935037847],
    [0.000000000, 0.000000000, 0.009380310, 0.999956004],
    [0.000000000, 0.000000000, 0.000087266, 0.999999996],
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
