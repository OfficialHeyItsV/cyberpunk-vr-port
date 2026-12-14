//! HUD-03 and MAP-01: THE WATCH ON THE LEFT WRIST (our fork's include/Runtimes/HudWatch.hpp, r39, 2026-11-19). With the
//! Clean HUD on and V on foot, the minimap, the quest tracker, the wanted stars and the D-pad's buttons (phone, car,
//! radio) are one face, the WATCH channel. It is projected in the air above the free hand while that wrist is raised,
//! its inside turned to the face and the palm rolled up (MAP-01), or while the eyes rest on it. In a vehicle nothing
//! here runs: the minimap stays upstream's VEHICLE_MINIMAP projection.
//!
//! Pure: the watch's panel (cvr-render hud_frame.rs on 0.2.7; hud_quad.rs's layer before) asks where it is and whether it shows; the HUD natives (cvr-ffi
//! hud_natives.rs) lay the face out with the buttons' column. Its tests are r39's watch_test.cpp and the watch checks
//! of tools/hud_tests/main.cpp.
use crate::hud_hands::on_hand::from_basis;
use cvr_body::xr::{multiply_quat, rotate_vector, Quat, Vec3};

/// THE WRIST'S OWN POINT: 7 cm from the grip back along the forearm, 3.5 cm off it, the watch 8.5 cm wide; metres.
pub const BACK: f32 = 0.07;
pub const LIFT: f32 = 0.035;
pub const WIDTH: f32 = 0.085;
/// The face: the map, the quest text under it (a gap, then a band of half the map's height), the stars' column left of
/// the map and the buttons' right of it, each three tenths of the map's width.
pub const QUEST_GAP: f32 = 0.04;
pub const QUEST_BAND: f32 = 0.5;
pub const STAR_COLUMN: f32 = 0.30;
pub const PROMPT_COLUMN: f32 = 0.30;
pub const FACE_WIDTH: f32 = WIDTH * (1.0 + STAR_COLUMN + PROMPT_COLUMN);
/// The map's middle on the face, as fractions of it (u right, v down).
pub const MAP_U: f32 = (STAR_COLUMN + 0.5) / (1.0 + STAR_COLUMN + PROMPT_COLUMN);
pub const MAP_V: f32 = 0.5 / (1.0 + QUEST_GAP + QUEST_BAND);
/// RAISED: the inside of the wrist turned to the eyes (the cosine; shown from the first, hidden under the second), in
/// view (the cosine from straight ahead) and within reach.
pub const SHOW_FACING: f32 = 0.72;
pub const HIDE_FACING: f32 = 0.50;
pub const IN_VIEW: f32 = 0.60;
pub const MAX_REACH: f32 = 0.85;
/// LOOKED AT: the gaze within 9 degrees of the wrist's point, the wrist turned a little toward the eyes at least.
pub const GAZE_DEG: f32 = 9.0;
pub const GAZE_MIN_FACING: f32 = 0.15;
pub const PALM_SHOW_DEG: f32 = 45.0;
pub const PALM_HIDE_DEG: f32 = 35.0;

fn length(v: Vec3) -> f32 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}
fn unit_quat(q: Quat) -> bool {
    let n = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
    n.is_finite() && (n - 1.0).abs() <= 0.05
}

/// MAP-01: how far the palm is rolled up about the forearm, in degrees above level in the room: a thumb-up grip reads
/// 0, a flat palm up 90, the back of the hand up -90. `head`: the head's turn in the tracking space; `grip`: the
/// controller's in the head's frame (OpenXR's grip: +X out of the left palm and into the right one). -90 for a grip
/// that is no rotation.
pub fn palm_up(head: Quat, grip: Quat, left_hand: bool, back_of_wrist: bool) -> f32 {
    if !unit_quat(grip) {
        return -90.0;
    }
    let x = rotate_vector(grip, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
    let palm = rotate_vector(head, if left_hand != back_of_wrist { x } else { Vec3 { x: -x.x, y: -x.y, z: -x.z } });
    let n = length(palm);
    if !n.is_finite() || !(n > 0.5) {
        return -90.0;
    }
    (palm.y / n).clamp(-1.0, 1.0).asin().to_degrees()
}

/// The watch's place for the frame, in the tracking space, and how the wrist is held.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub position: Vec3,
    pub orientation: Quat,
    pub width: f32,
    pub height: f32,
    /// The cosine between the wrist's face and the way to the eyes.
    pub facing: f32,
    /// The cosine between straight ahead and the way to the wrist.
    pub in_view: f32,
    /// MAP-01: palm_up's degrees.
    pub palm_up: f32,
    pub gaze_on: bool,
    pub valid: bool,
}

/// watch::Place: the face on the wrist. `hand`, `grip`: the controller in the head's frame; `view`: the gaze in the
/// head's frame, if any; `aspect`: the face's picture, width over height; `back_of_wrist`: on top of the wrist instead
/// of its inside; `map_u`, `map_v`: where on the face the wrist's own point is (0.5, 0.5: its middle).
#[allow(clippy::too_many_arguments)]
pub fn place(
    head_position: Vec3,
    head: Quat,
    hand: Vec3,
    grip: Quat,
    left_hand: bool,
    view: Option<[f32; 3]>,
    aspect: f32,
    back_of_wrist: bool,
    width: f32,
    map_u: f32,
    map_v: f32,
) -> Pose {
    let mut p = Pose::default();
    if !hand.x.is_finite() || !hand.y.is_finite() || !hand.z.is_finite() || !aspect.is_finite() || !(aspect > 0.0) || !unit_quat(grip) {
        return p;
    }
    let axis_x = rotate_vector(grip, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
    let back = rotate_vector(grip, Vec3 { x: 0.0, y: 1.0, z: 0.0 });
    let face = if left_hand != back_of_wrist { axis_x } else { Vec3 { x: -axis_x.x, y: -axis_x.y, z: -axis_x.z } };
    let c = Vec3 {
        x: hand.x + back.x * BACK + face.x * LIFT,
        y: hand.y + back.y * BACK + face.y * LIFT,
        z: hand.z + back.z * BACK + face.z * LIFT,
    };
    let reach = length(c);
    if !(reach > 0.08) || !(reach < MAX_REACH) {
        return p;
    }
    p.facing = -(face.x * c.x + face.y * c.y + face.z * c.z) / reach;
    p.in_view = -c.z / reach;
    // Upright for the eyes whichever way the arm is rolled: the head's up, laid onto the face.
    let along = face.y;
    let mut up = Vec3 { x: -face.x * along, y: 1.0 - face.y * along, z: -face.z * along };
    let mut n = length(up);
    if n < 0.1 {
        up = Vec3 { x: -back.x, y: -back.y, z: -back.z };
        n = 1.0;
    }
    up = Vec3 { x: up.x / n, y: up.y / n, z: up.z / n };
    let right = Vec3 { x: up.y * face.z - up.z * face.y, y: up.z * face.x - up.x * face.z, z: up.x * face.y - up.y * face.x };
    p.width = width;
    p.height = width / aspect.clamp(0.25, 8.0);
    let (dx, dy) = ((0.5 - map_u) * p.width, (map_v - 0.5) * p.height);
    let middle = Vec3 { x: c.x + right.x * dx + up.x * dy, y: c.y + right.y * dx + up.y * dy, z: c.z + right.z * dx + up.z * dy };
    let world = rotate_vector(head, middle);
    p.position = Vec3 { x: head_position.x + world.x, y: head_position.y + world.y, z: head_position.z + world.z };
    p.orientation = multiply_quat(head, from_basis(right, up, face));
    if let Some(view) = view {
        let l = (view[0] * view[0] + view[1] * view[1] + view[2] * view[2]).sqrt();
        let cosine = if l > 0.0 { (view[0] * c.x + view[1] * c.y + view[2] * c.z) / (l * reach) } else { -1.0 };
        p.gaze_on = p.facing >= GAZE_MIN_FACING && cosine >= GAZE_DEG.to_radians().cos();
    }
    p.palm_up = palm_up(head, grip, left_hand, back_of_wrist);
    p.valid = true;
    p
}

pub const PROJECTION: f32 = 3.0;
pub const ABOVE_HAND: f32 = 0.09;
/// z toward the eyes, x level with the head (head up x z), y up; None straight overhead or underfoot.
fn basis(at: Vec3) -> Option<(Vec3, Vec3, Vec3)> {
    let n = length(at);
    if !(n > 0.05) {
        return None;
    }
    let z = Vec3 { x: -at.x / n, y: -at.y / n, z: -at.z / n };
    let side = (z.z * z.z + z.x * z.x).sqrt();
    if !(side > 0.05) {
        return None;
    }
    let x = Vec3 { x: z.z / side, y: 0.0, z: -z.x / side };
    let y = Vec3 { x: z.y * x.z - z.z * x.y, y: z.z * x.x - z.x * x.z, z: z.x * x.y - z.y * x.x };
    Some((x, y, z))
}
/// watch::Above.
pub fn above(head_position: Vec3, head: Quat, hand: Vec3, grip: Quat, left_hand: bool, view: Option<[f32; 3]>, aspect: f32) -> Pose {
    // The wrist's own point, in the head's frame: whether it is raised and looked at.
    let mut p = place(Vec3::default(), Quat::IDENTITY, hand, grip, left_hand, view, aspect, false, FACE_WIDTH * PROJECTION, 0.5, 0.5);
    if !p.valid {
        return p;
    }
    p.valid = false;
    p.palm_up = palm_up(head, grip, left_hand, false); // level is the room's, not the head's
    let r = length(hand);
    let Some((_, y, _)) = basis(hand) else { return p };
    let dy = ABOVE_HAND + p.height * 0.5;
    let mut middle = Vec3 { x: hand.x + y.x * dy, y: hand.y + y.y * dy, z: hand.z + y.z * dy };
    let m = length(middle);
    if !(m > 0.05) {
        return p;
    }
    middle = Vec3 { x: middle.x * r / m, y: middle.y * r / m, z: middle.z * r / m }; // at the hand's distance from the eyes
    let Some((x, y, z)) = basis(middle) else { return p };
    p.in_view = p.in_view.max(-middle.z / r); // looked at, the picture is in view though the wrist is below it
    let world = rotate_vector(head, middle);
    p.position = Vec3 { x: head_position.x + world.x, y: head_position.y + world.y, z: head_position.z + world.z };
    p.orientation = multiply_quat(head, from_basis(x, y, z));
    p.valid = true;
    p
}

///
/// A button's place in the window's picture, 0..1 (u right, v down).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Button {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}
/// watch::InPicture: a rectangle in the buttons' root's units, from the root's corner, put into the window's texture:
/// the root's place in its window, the crop's offset, the HUD's scale (units to pixels) and the texture's size.
#[allow(clippy::too_many_arguments)]
pub fn in_picture(x0: f32, y0: f32, x1: f32, y1: f32, origin_x: f32, origin_y: f32, crop_x: f32, crop_y: f32, scale: f32, texture_w: f32, texture_h: f32) -> Button {
    if !(texture_w > 0.0) || !(texture_h > 0.0) {
        return Button::default();
    }
    let u = |x: f32| ((origin_x + x - crop_x) * scale / texture_w).clamp(0.0, 1.0);
    let v = |y: f32| ((origin_y + y - crop_y) * scale / texture_h).clamp(0.0, 1.0);
    Button { u0: u(x0), v0: v(y0), u1: u(x1), v1: v(y1) }
}
/// A widget's rectangle, in its root's units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Box {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}
/// watch::ListAxis: whether these places are a list of buttons: alike in size (within a tenth) and in one line, none
/// over another. 0: no list; 1: side by side; 2: one above another.
pub fn list_axis(places: &[Box]) -> i32 {
    if places.len() < 2 {
        return 0;
    }
    let (mut widest, mut tallest) = (0.0f32, 0.0f32);
    for b in places {
        widest = widest.max(b.x1 - b.x0);
        tallest = tallest.max(b.y1 - b.y0);
    }
    if !(widest > 1.0) || !(tallest > 1.0) {
        return 0;
    }
    let (mut row, mut column) = (true, true);
    for (i, a) in places.iter().enumerate() {
        if a.x1 - a.x0 < widest * 0.9 || a.y1 - a.y0 < tallest * 0.9 {
            return 0;
        }
        for b in &places[i + 1..] {
            row = row && (a.x1 <= b.x0 + 1.0 || b.x1 <= a.x0 + 1.0);
            column = column && (a.y1 <= b.y0 + 1.0 || b.y1 <= a.y0 + 1.0);
        }
    }
    if row {
        1
    } else if column {
        2
    } else {
        0
    }
}
/// A widget this faint (its opacity times its tint's alpha) is not drawn: a button's decor at a tenth still counts.
pub const FAINT: f32 = 0.03;

/// Where one button's copy of the window is drawn on the face (x, y, width, height, in the face's pixels) and the clip
/// that keeps only that button of it (x, y, width, height).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub clip: [f32; 4],
}
pub const BUTTONS_MOST: usize = 6;
/// The air between two buttons, as a share of their mean height.
pub const BUTTON_GAP: f32 = 0.10;
/// watch::Column: the buttons one above another in the column (its left edge, width and height, from the face's top),
/// in the order given, all at one scale, as large as the column allows, the stack in the middle of its height. Each
/// cell's clip takes in its button and half the air to its neighbours in the picture, never part of another button.
/// The count of cells written (at most BUTTONS_MOST, and out's length).
#[allow(clippy::too_many_arguments)]
pub fn column(buttons: &[Button], window_w: f32, window_h: f32, column_x: f32, column_w: f32, column_h: f32, out: &mut [Cell]) -> usize {
    if !(window_w > 1.0) || !(window_h > 1.0) || !(column_w > 1.0) || !(column_h > 1.0) {
        return 0;
    }
    let buttons = &buttons[..buttons.len().min(BUTTONS_MOST).min(out.len())];
    let count = buttons.len();
    let (mut widest, mut sum) = (0.0f32, 0.0f32);
    for b in buttons {
        let (w, h) = ((b.u1 - b.u0) * window_w, (b.v1 - b.v0) * window_h);
        if !(w > 0.5) || !(h > 0.5) {
            return 0;
        }
        widest = widest.max(w);
        sum += h;
    }
    if count == 0 {
        return 0;
    }
    let gap = BUTTON_GAP * sum / count as f32;
    let stack = sum + gap * (count - 1) as f32;
    let scale = (column_w * 0.88 / widest).min(column_h * 0.96 / stack);
    let (cx, w, h) = (column_x + column_w * 0.5, window_w * scale, window_h * scale);
    let mut top = (column_h - stack * scale) * 0.5;
    for (i, b) in buttons.iter().enumerate() {
        let (bw, bh) = ((b.u1 - b.u0) * w, (b.v1 - b.v0) * h);
        let cy = top + bh * 0.5;
        let c = &mut out[i];
        c.x = cx - (b.u0 + b.u1) * 0.5 * w;
        c.y = cy - (b.v0 + b.v1) * 0.5 * h;
        c.width = w;
        c.height = h;
        let mut air = gap * scale * 0.5;
        for (j, o) in buttons.iter().enumerate() {
            if j == i {
                continue;
            }
            let dx = (o.u0 - b.u1).max(b.u0 - o.u1) * w;
            let dy = (o.v0 - b.v1).max(b.v0 - o.v1) * h;
            air = air.min(dx.max(dy).max(0.0) * 0.5);
        }
        let x0 = column_x.max(cx - bw * 0.5 - air);
        let x1 = (column_x + column_w).min(cx + bw * 0.5 + air);
        c.clip = [x0, cy - bh * 0.5 - air, x1 - x0, bh + 2.0 * air];
        top += bh + gap * scale;
    }
    count
}
/// A window the game is fading (the buttons' own fade above them) is brought back, three times at most; one that is
/// whole or gone is left as it is.
pub fn fade_gain(fade: f32) -> f32 {
    if fade > 0.02 && fade < 1.0 {
        (1.0 / fade).min(3.0)
    } else {
        1.0
    }
}

/// THE FREE HAND ONLY: no watch on a hand that holds the gun with the other (two-handed), closes on it, or is beside
/// the gun hand (within 30 cm) while a gun is out.
pub const ON_GUN_APART: f32 = 0.30;
pub fn on_the_gun(two_hand_hold: bool, gun_out: bool, grip_closed: bool, apart: f32) -> bool {
    if two_hand_hold {
        return true;
    }
    if !gun_out {
        return false;
    }
    grip_closed || (apart >= 0.0 && apart < ON_GUN_APART)
}

/// watch::Reveal: when the watch shows. Raised (MAP-01's palm rolled up, in view, the wrist turned to the face) it
/// shows, and stays 200 ms after; looked at for 180 ms with the palm up it stays 1.2 s more. It grows from seven
/// tenths to its size in 120 ms as it appears.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reveal {
    raised: bool,
    shown: bool,
    palm_is_up: bool,
    last_raised: u64,
    gaze_since: u64,
    linger_until: u64,
    shown_at: u64,
}
impl Reveal {
    pub const HOLD_MS: u64 = 200;
    pub const DWELL_MS: u64 = 180;
    pub const LINGER_MS: u64 = 1200;
    pub const GROW_MS: u64 = 120;
    /// One frame: whether the watch is shown, and its scale (0.7 to 1). `palm_up`: palm_up's degrees (90 for a caller
    /// that does not ask the palm; a NaN shows nothing).
    pub fn step(&mut self, facing: f32, in_view: f32, gaze_on: bool, now: u64, palm_up: f32) -> (bool, f32) {
        self.palm_is_up = palm_up >= if self.palm_is_up { PALM_HIDE_DEG } else { PALM_SHOW_DEG };
        self.raised = self.palm_is_up && in_view >= IN_VIEW && facing >= if self.raised { HIDE_FACING } else { SHOW_FACING };
        if self.raised {
            self.last_raised = now;
        }
        if gaze_on && self.palm_is_up {
            if self.gaze_since == 0 {
                self.gaze_since = now;
            }
            if now.wrapping_sub(self.gaze_since) >= Self::DWELL_MS {
                self.linger_until = now + Self::LINGER_MS;
            }
        } else {
            self.gaze_since = 0;
        }
        if !self.palm_is_up {
            self.linger_until = 0;
        }
        let show = (self.last_raised != 0 && now.wrapping_sub(self.last_raised) < Self::HOLD_MS) || now < self.linger_until;
        if show && !self.shown {
            self.shown_at = now;
        }
        self.shown = show;
        let t = if self.shown { (now.wrapping_sub(self.shown_at) as f32 / Self::GROW_MS as f32).min(1.0) } else { 0.0 };
        (self.shown, 0.7 + 0.3 * t * (2.0 - t))
    }
    pub fn reset(&mut self) {
        self.raised = false;
        self.shown = false;
        self.palm_is_up = false;
        self.last_raised = 0;
        self.gaze_since = 0;
        self.linger_until = 0;
    }
    pub fn shown(&self) -> bool {
        self.shown
    }
}

#[cfg(test)]
mod tests {
    //! r39's watch_test.cpp (MAP-01, 288 checks there) and the watch checks of tools/hud_tests/main.cpp (HUD-03).
    use super::*;
    use cvr_body::xr::conjugate_quat;

    fn n(v: Vec3) -> Vec3 {
        let l = length(v);
        Vec3 { x: v.x / l, y: v.y / l, z: v.z / l }
    }
    fn cross(a: Vec3, b: Vec3) -> Vec3 {
        Vec3 { x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x }
    }
    fn dot(a: Vec3, b: Vec3) -> f32 {
        a.x * b.x + a.y * b.y + a.z * b.z
    }
    fn add(a: Vec3, b: Vec3, k: f32) -> Vec3 {
        Vec3 { x: a.x + b.x * k, y: a.y + b.y * k, z: a.z + b.z * k }
    }
    fn scaled(a: Vec3, k: f32) -> Vec3 {
        Vec3 { x: a.x * k, y: a.y * k, z: a.z * k }
    }
    fn axis_angle(axis: Vec3, deg: f32) -> Quat {
        let a = n(axis);
        let h = deg * 0.008_726_646;
        let s = h.sin();
        Quat { x: a.x * s, y: a.y * s, z: a.z * s, w: h.cos() }
    }
    const D: f32 = 0.017_453_292;
    /// A grip whose +X is the palm's normal for the left hand (out of it) and the reverse for the right, +Y back along
    /// the forearm a little leaned: as OpenXR's grip sits in a fist around the controller.
    fn hold(fore: Vec3, palm: Vec3, left_hand: bool, lean: f32) -> Quat {
        let fore = n(fore);
        let palm = n(add(palm, fore, -dot(palm, fore)));
        let x = if left_hand { palm } else { scaled(palm, -1.0) };
        let thumb0 = n(cross(x, fore));
        let thumb = n(add(scaled(thumb0, (lean * D).cos()), fore, (lean * D).sin()));
        let z = scaled(thumb, -1.0);
        let y = cross(z, x);
        from_basis(x, y, z)
    }
    /// The palm's normal for a forearm `fore`, rolled `roll` degrees from thumb up toward the palm up.
    fn rolled(fore: Vec3, left_hand: bool, roll: f32) -> Vec3 {
        let fore = n(fore);
        let up = n(add(Vec3 { x: 0.0, y: 1.0, z: 0.0 }, fore, -fore.y));
        let mut mid = n(cross(fore, up));
        if !left_hand {
            mid = scaled(mid, -1.0);
        }
        n(add(scaled(up, (roll * D).cos()), mid, (roll * D).sin()))
    }
    const LEVEL: Quat = Quat::IDENTITY;

    #[test]
    fn geometry_of_the_test_poses() {
        let fore = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
        assert!(rolled(fore, true, 0.0).y > 0.99);
        assert!(rolled(fore, true, 90.0).x > 0.99);
        assert!(rolled(fore, false, 90.0).x < -0.99);
        let g = hold(fore, rolled(fore, true, 90.0), true, 15.0);
        assert!(rotate_vector(g, Vec3 { x: 0.0, y: 0.0, z: -1.0 }).y > 0.9, "neutral: the thumb is up");
        let flat = hold(fore, Vec3 { x: 0.0, y: 1.0, z: 0.0 }, true, 15.0);
        assert!(rotate_vector(flat, Vec3 { x: 0.0, y: 0.0, z: -1.0 }).x < -0.9, "the left palm flat up: the thumb points out");
    }

    #[test]
    fn a_neutral_grip_reads_level_for_both_hands() {
        for left in [true, false] {
            for up in [-20.0f32, 0.0, 30.0, 60.0, 85.0] {
                for yaw in [0.0f32, 35.0, -35.0] {
                    for lean in [5.0f32, 15.0, 25.0] {
                        let turn = axis_angle(Vec3 { x: 0.0, y: 1.0, z: 0.0 }, if left { -yaw } else { yaw });
                        let fore = rotate_vector(turn, n(Vec3 { x: 0.0, y: (up * D).sin(), z: -(up * D).cos() }));
                        let a = palm_up(LEVEL, hold(fore, rolled(fore, left, 90.0), left, lean), left, false);
                        assert!(a.abs() < 1.0 && a.abs() < PALM_HIDE_DEG, "left {left} up {up} yaw {yaw} lean {lean}: {a}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_roll_is_the_palm_up() {
        let fore = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
        for roll in [0.0f32, 30.0, 44.0, 45.0, 46.0, 60.0, 90.0, 135.0, 180.0, -30.0, -45.0] {
            let a = palm_up(LEVEL, hold(fore, rolled(fore, true, roll), true, 15.0), true, false);
            assert!((a - (90.0 - roll.abs())).abs() < 0.5, "roll {roll}: {a}");
        }
    }

    #[test]
    fn level_is_the_rooms_not_the_heads() {
        let fore = n(Vec3 { x: 0.3, y: -0.1, z: -1.0 });
        let room = hold(fore, rolled(fore, true, 30.0), true, 15.0);
        let want = palm_up(LEVEL, room, true, false);
        assert!((want - 60.0).abs() < 2.0, "{want}");
        let look_down = axis_angle(Vec3 { x: 1.0, y: 0.0, z: 0.0 }, -40.0);
        let heads = [
            LEVEL,
            look_down,
            axis_angle(Vec3 { x: 0.0, y: 1.0, z: 0.0 }, 70.0),
            multiply_quat(axis_angle(Vec3 { x: 0.0, y: 1.0, z: 0.0 }, -40.0), axis_angle(Vec3 { x: 1.0, y: 0.0, z: 0.0 }, 20.0)),
        ];
        for head in heads {
            let a = palm_up(head, multiply_quat(conjugate_quat(head), room), true, false);
            assert!((a - want).abs() < 0.3, "{a} against {want}");
        }
        let in_the_heads_frame = palm_up(LEVEL, multiply_quat(conjugate_quat(look_down), room), true, false);
        assert!((in_the_heads_frame - want).abs() > 10.0, "the head's frame alone is not level");
    }

    #[test]
    fn above_in_use_opens_from_45_degrees() {
        let head_position = Vec3 { x: 0.0, y: 1.6, z: 0.0 };
        let hand_room = Vec3 { x: -0.12, y: 1.25, z: -0.32 };
        let fore = n(Vec3 { x: 0.45, y: 0.0, z: -1.0 });
        let look_down = axis_angle(Vec3 { x: 1.0, y: 0.0, z: 0.0 }, -40.0);
        let rel = Vec3 { x: hand_room.x - head_position.x, y: hand_room.y - head_position.y, z: hand_room.z - head_position.z };
        let h_head = rotate_vector(conjugate_quat(look_down), rel);
        let at = |roll: f32| {
            let g_room = hold(fore, rolled(fore, true, roll), true, 15.0);
            let g_head = multiply_quat(conjugate_quat(look_down), g_room);
            above(head_position, look_down, h_head, g_head, true, None, 1.0)
        };
        let p = at(45.0);
        assert!(p.valid && (p.palm_up - 45.0).abs() < 0.5, "{}", p.palm_up);
        assert!(p.facing >= SHOW_FACING && p.in_view >= IN_VIEW, "facing {} in view {}", p.facing, p.in_view);
        let mut reveal = Reveal::default();
        let mut c = 1000u64;
        let p = at(44.0);
        assert!((p.palm_up - 46.0).abs() < 0.5, "{}", p.palm_up);
        assert!(reveal.step(p.facing, p.in_view, false, c, p.palm_up).0);
        reveal.reset();
        let p = at(90.0);
        assert!(!reveal.step(p.facing, p.in_view, false, c, p.palm_up).0, "thumb up: no map");
        let flat = at(0.0);
        c += 16;
        assert_eq!(reveal.step(flat.facing, flat.in_view, false, c, flat.palm_up).0, flat.facing >= SHOW_FACING);
        reveal.reset();
        assert!(at(-45.0).facing < flat.facing);
    }

    #[test]
    fn a_raised_forearm_reads_its_rise() {
        for up in [30.0f32, 45.0, 60.0, 80.0] {
            let fore = Vec3 { x: 0.0, y: (up * D).sin(), z: -(up * D).cos() };
            let a = palm_up(LEVEL, hold(fore, Vec3 { x: 0.0, y: 0.0, z: 1.0 }, true, 15.0), true, false);
            assert!((a - (90.0 - up)).abs() < 0.5, "up {up}: {a}");
        }
    }

    #[test]
    fn the_reveal_opens_at_45_and_closes_under_35() {
        let mut r = Reveal::default();
        let clock = core::cell::Cell::new(1000u64);
        let step = |r: &mut Reveal, facing: f32, gaze: bool, palm: f32| {
            clock.set(clock.get() + 16);
            r.step(facing, 0.9, gaze, clock.get(), palm).0
        };
        assert!(!step(&mut r, 0.9, false, 20.0));
        for _ in 0..30 {
            assert!(!step(&mut r, 0.9, false, 44.0));
        }
        assert!(step(&mut r, 0.9, false, 45.0));
        for _ in 0..20 {
            assert!(step(&mut r, 0.9, false, 36.0), "held between 35 and 45");
        }
        step(&mut r, 0.9, false, 34.0);
        assert!((0..20).any(|_| !step(&mut r, 0.9, false, 34.0)), "closed under 35");
        assert!(!step(&mut r, 0.9, false, 40.0), "and not open again under 45");
        assert!(step(&mut r, 0.9, false, 50.0));
        r.reset();
        clock.set(clock.get() + 2000);
        for _ in 0..30 {
            assert!(!step(&mut r, 0.3, true, 5.0), "looked at with the thumb up: nothing");
        }
        for _ in 0..14 {
            step(&mut r, 0.3, true, 70.0);
        }
        assert!(step(&mut r, 0.3, true, 70.0), "looked at with the palm up: it opens");
        assert!(step(&mut r, 0.3, false, 70.0), "and lingers");
        step(&mut r, 0.3, false, 10.0);
        let mut last = true;
        for _ in 0..20 {
            last = step(&mut r, 0.3, false, 10.0);
        }
        assert!(!last, "the thumb up again ends the linger");
    }

    #[test]
    fn a_caller_that_does_not_ask_the_palm() {
        let mut r = Reveal::default();
        assert!(!r.step(0.2, 0.9, false, 1000, 90.0).0);
        assert!(r.step(0.8, 0.9, false, 1016, 90.0).0);
    }

    #[test]
    fn nonsense_shows_nothing() {
        assert_eq!(palm_up(LEVEL, Quat::ZERO, true, false), -90.0);
        assert_eq!(palm_up(LEVEL, Quat { x: f32::NAN, y: 0.0, z: 0.0, w: 1.0 }, false, false), -90.0);
        let mut r = Reveal::default();
        assert!(!r.step(0.9, 0.9, true, 1000, f32::NAN).0);
    }

    #[test]
    fn the_face_on_the_wrist() {
        // A left hand up in front of the chest, the palm turned to the face: +X (out of the left palm) back at the eyes.
        let s = 0.5f32.sqrt();
        let palm_to_face = Quat { x: 0.0, y: -s, z: 0.0, w: s };
        let x = rotate_vector(palm_to_face, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        assert!((x.z - 1.0).abs() < 1e-3);
        let hand_at = Vec3 { x: -0.05, y: -0.2, z: -0.35 };
        let p = place(Vec3::default(), LEVEL, hand_at, palm_to_face, true, None, 1.0, false, WIDTH, 0.5, 0.5);
        assert!(p.valid && p.facing > SHOW_FACING && p.in_view > IN_VIEW, "a wrist turned to the face counts as raised");
        let up = rotate_vector(p.orientation, Vec3 { x: 0.0, y: 1.0, z: 0.0 });
        let face = rotate_vector(p.orientation, Vec3 { x: 0.0, y: 0.0, z: 1.0 });
        let right = rotate_vector(p.orientation, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        assert!(up.y > 0.9 && right.y.abs() < 1e-3, "upright for the eyes");
        assert!((dot(face, x) - 1.0).abs() < 1e-3, "its face is the inside of the wrist");
        assert!((p.width - WIDTH).abs() < 1e-5);
        assert!((place(Vec3::default(), LEVEL, hand_at, palm_to_face, true, None, 0.65, false, WIDTH, 0.5, 0.5).height - WIDTH / 0.65).abs() < 1e-4);
        let d = Vec3 { x: p.position.x - hand_at.x, y: p.position.y - hand_at.y, z: p.position.z - hand_at.z };
        assert!((length(d) - (BACK * BACK + LIFT * LIFT).sqrt()).abs() < 1e-4 && BACK < 0.09, "over the wrist");
        assert!((FACE_WIDTH - WIDTH * 1.60).abs() < 1e-5 && STAR_COLUMN == PROMPT_COLUMN);
        let aspect = 1.6 / 1.54;
        let whole = place(Vec3::default(), LEVEL, hand_at, palm_to_face, true, None, aspect, false, FACE_WIDTH, MAP_U, MAP_V);
        let r = rotate_vector(whole.orientation, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        let u = rotate_vector(whole.orientation, Vec3 { x: 0.0, y: 1.0, z: 0.0 });
        let (mx, my) = ((MAP_U - 0.5) * whole.width, (0.5 - MAP_V) * whole.height);
        let map_at = add(add(whole.position, r, mx), u, my);
        assert!(whole.valid && length(Vec3 { x: map_at.x - p.position.x, y: map_at.y - p.position.y, z: map_at.z - p.position.z }) < 2e-4);
        assert!((MAP_U - 0.5).abs() < 1e-6 && MAP_V < 0.34 && MAP_V > 0.31 && whole.position.y < p.position.y - 0.015);
        assert!(whole.facing == p.facing && whole.in_view == p.in_view);
        // The projection above the hand: three times the size, at the hand's distance, turned to the eyes, upright.
        let big = above(Vec3::default(), LEVEL, hand_at, palm_to_face, true, None, aspect);
        let (w, h) = (FACE_WIDTH * PROJECTION, FACE_WIDTH * PROJECTION / aspect);
        assert!(big.valid && (big.width - w).abs() < 1e-5 && (big.height - h).abs() < 1e-4 && (w / 1.6 - 0.255).abs() < 1e-4);
        let rm = length(big.position);
        assert!((length(hand_at) - rm).abs() < 1e-4);
        let bz = rotate_vector(big.orientation, Vec3 { x: 0.0, y: 0.0, z: 1.0 });
        assert!((bz.x + big.position.x / rm).abs() < 1e-3 && (bz.y + big.position.y / rm).abs() < 1e-3 && (bz.z + big.position.z / rm).abs() < 1e-3);
        let bx = rotate_vector(big.orientation, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        let by = rotate_vector(big.orientation, Vec3 { x: 0.0, y: 1.0, z: 0.0 });
        assert!(bx.y.abs() < 1e-3 && by.y > 0.8);
        // The gaze: straight at the wrist's point it is on, thirty degrees off it is not.
        let looked = place(Vec3::default(), LEVEL, hand_at, palm_to_face, true, Some([p.position.x, p.position.y, p.position.z]), 1.0, false, WIDTH, 0.5, 0.5);
        assert!(looked.gaze_on);
        let away = place(Vec3::default(), LEVEL, hand_at, palm_to_face, true, Some([0.0, 0.0, -1.0]), 1.0, false, WIDTH, 0.5, 0.5);
        assert!(!away.gaze_on);
    }

    #[test]
    fn the_free_hand_only() {
        assert!(on_the_gun(true, false, false, -1.0) && on_the_gun(false, true, true, 0.6) && on_the_gun(false, true, false, 0.2));
        assert!(!on_the_gun(false, true, false, 0.5) && !on_the_gun(false, true, false, -1.0) && !on_the_gun(false, false, true, 0.1));
    }

    #[test]
    fn the_buttons_column() {
        // Recorded 2026-11-19: the root 930 x 300 units, the texture 1750 x 218 px at the HUD's scale .7292; two small
        // groups one above the other on the left, and a row of two buttons.
        let k = 0.7292;
        let pic = |x0, y0, x1, y1| in_picture(x0, y0, x1, y1, 0.0, 0.0, 0.0, 0.0, k, 1750.0, 218.0);
        let (a, b, c1, c2) = (pic(2.0, -1.0, 163.0, 85.0), pic(2.0, 94.0, 163.0, 180.0), pic(210.0, 48.0, 333.0, 273.0), pic(343.0, 48.0, 466.0, 273.0));
        assert!((c1.u0 * 1750.0 - 153.1).abs() < 0.5 && (c1.u1 * 1750.0 - 242.8).abs() < 0.5 && (c1.v0 * 218.0 - 35.0).abs() < 0.5 && (c1.v1 * 218.0 - 199.1).abs() < 0.5);
        assert!(a.v0 == 0.0 && a.u0 > 0.0, "what lies above the picture is cut at its edge");
        let moved = in_picture(100.0, 50.0, 200.0, 150.0, 40.0, 10.0, -20.0, -30.0, 0.5, 1000.0, 500.0);
        assert!((moved.u0 - (100.0 + 40.0 + 20.0) * 0.5 / 1000.0).abs() < 1e-6 && (moved.v1 - (150.0 + 10.0 + 30.0) * 0.5 / 500.0).abs() < 1e-6);
        assert_eq!(in_picture(0.0, 0.0, 10.0, 10.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0).u1, 0.0);
        let bx = |x0, y0, x1, y1| Box { x0, y0, x1, y1 };
        let row_of_two = [bx(210.0, 48.0, 333.0, 273.0), bx(353.0, 48.0, 476.0, 273.0)];
        let row_of_four = [bx(210.0, 48.0, 333.0, 273.0), bx(343.0, 48.0, 466.0, 273.0), bx(476.0, 48.0, 599.0, 273.0), bx(609.0, 48.0, 732.0, 273.0)];
        let stacked = [bx(2.0, -1.0, 163.0, 85.0), bx(2.0, 94.0, 163.0, 180.0)];
        assert!(list_axis(&row_of_two) == 1 && list_axis(&row_of_four) == 1 && list_axis(&stacked) == 2);
        assert_eq!(list_axis(&[bx(-4.0, -1.0, 71.0, 81.0), bx(71.0, -1.0, 159.0, 81.0)]), 0, "a chip's glyph and icon are one button");
        assert_eq!(list_axis(&[bx(0.0, 0.0, 100.0, 100.0), bx(30.0, 110.0, 70.0, 150.0)]), 0);
        assert_eq!(list_axis(&[bx(0.0, 0.0, 100.0, 100.0), bx(50.0, 50.0, 150.0, 150.0)]), 0);
        assert_eq!(list_axis(&row_of_two[..1]), 0);
        assert_eq!(list_axis(&[bx(2.0, -1.0, 163.0, 85.0), bx(2.0, 94.0, 163.0, 180.0), bx(210.0, 65.0, 466.0, 268.0)]), 0);
        assert!(FAINT > 0.0 && FAINT < 0.1);

        let all = [a, b, c1, c2];
        let mut cells = [Cell::default(); BUTTONS_MOST];
        let (col_x, col_w, col_h) = (523.0f32, 121.0f32, 408.0f32);
        let count = column(&all, 1750.0, 218.0, col_x, col_w, col_h, &mut cells);
        assert_eq!(count, 4);
        let (mut tallest, mut first_top, mut last_bottom) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..count {
            let c = cells[i];
            let (left, right) = (c.x + all[i].u0 * c.width, c.x + all[i].u1 * c.width);
            let (top, bottom) = (c.y + all[i].v0 * c.height, c.y + all[i].v1 * c.height);
            let (cl, ct, cr, cb) = (c.clip[0], c.clip[1], c.clip[0] + c.clip[2], c.clip[1] + c.clip[3]);
            if i == 0 {
                first_top = top;
            }
            if i == count - 1 {
                last_bottom = bottom;
            }
            tallest = tallest.max(bottom - top);
            assert!(left >= col_x && right <= col_x + col_w && ((left + right) * 0.5 - (col_x + col_w * 0.5)).abs() < 0.01 && top >= 0.0 && bottom <= col_h, "in the column");
            assert!(cl <= left + 0.01 && cr >= right - 0.01 && ct <= top + 0.01 && cb >= bottom - 0.01 && cl >= col_x - 0.01 && cr <= col_x + col_w + 0.01, "drawn whole");
            assert!((c.width - cells[0].width).abs() < 0.01 && (c.height - cells[0].height).abs() < 0.01, "one scale");
            if i + 1 < count {
                let next_top = cells[i + 1].y + all[i + 1].v0 * cells[i + 1].height;
                assert!(next_top > bottom + 1.0 && cb <= cells[i + 1].clip[1] + 0.01, "one above another, with air between");
            }
            for (j, o) in all.iter().enumerate().take(count) {
                if j != i {
                    let (ol, or) = (c.x + o.u0 * c.width, c.x + o.u1 * c.width);
                    let (ot, ob) = (c.y + o.v0 * c.height, c.y + o.v1 * c.height);
                    assert!(or <= cl + 0.01 || ol >= cr - 0.01 || ob <= ct + 0.01 || ot >= cb - 0.01, "alone: no part of another button");
                }
            }
        }
        assert!(((first_top + last_bottom) * 0.5 - col_h * 0.5).abs() < 0.5, "the stack in the middle of the column");
        assert!(tallest > col_h * 0.28, "as large as the column allows");
        let one = column(&[c1], 1750.0, 218.0, col_x, col_w, col_h, &mut cells);
        assert!(one == 1 && cells[0].clip[2] > 0.0 && (cells[0].y + (c1.v0 + c1.v1) * 0.5 * cells[0].height - col_h * 0.5).abs() < 0.01);
        assert_eq!(column(&[], 1750.0, 218.0, col_x, col_w, col_h, &mut cells), 0);
        let many: [Button; 8] = core::array::from_fn(|i| Button { u0: i as f32 * 0.1, v0: 0.0, u1: i as f32 * 0.1 + 0.1, v1: 0.1 });
        assert_eq!(column(&many, 1000.0, 500.0, 400.0, 120.0, 300.0, &mut cells), BUTTONS_MOST);
        assert!(fade_gain(1.0) == 1.0 && fade_gain(0.0) == 1.0 && (fade_gain(0.5) - 2.0).abs() < 1e-6 && fade_gain(0.1) == 3.0);
    }
}
