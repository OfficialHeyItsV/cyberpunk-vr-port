//! HUD-01, HUD-02, HUD-05 on 0.2.7 (r90): where our panels on the hands stand, and where the eyes meet the main panel.
//! Until 0.2.6 these were XR quads of their own in hud_quad.rs (the ammo counter's, the phone's, the watch's); 0.2.7
//! draws every HUD panel into the picture itself (cvr-render hud_frame.rs, cvr-body hud_place.rs) and removed that
//! file, so the places moved here unchanged and hud_frame draws them as 0.2.7's panels are drawn. Pure, but for the
//! clean HUD's published gaze point (written by the drawing side, read by the HUD natives' walk).
/// HUD-02: the ammo counter, on the back of the right wrist or by the gun (cvr_settings::hud_layout::ammo_place).
pub const AMMO: u32 = cvr_gpu::hud_panel::AMMO;
/// HUD-05: the phone's screens and the game's car and radio lists, in the right hand (cvr_settings::hud_layout::phone_hand).
pub const PHONE: u32 = cvr_gpu::hud_panel::PHONE;
/// HUD-03: the watch above the left hand (crate::hud_watch).
pub const WATCH: u32 = cvr_gpu::hud_panel::WATCH;

/// HUD-02: a quad's place against a hand (our fork's include/Runtimes/HudClean.hpp PlaceOnHand and
/// include/Runtimes/HudWatch.hpp Place), from the head's pose in the tracking space and the hand's in the head's frame
/// (OpenXR's grip: +X out of the left palm and into the right one, +Y from the grip back along the forearm).
pub mod on_hand {
    use cvr_body::xr::{multiply_quat, rotate_vector, Quat, Vec3};

    /// A quad's place for the frame, in the tracking space; `facing`: the cosine between its face and the way to the eyes.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Placed {
        pub position: Vec3,
        pub orientation: Quat,
        pub width: f32,
        pub height: f32,
        pub facing: f32,
        pub valid: bool,
    }

    /// clean::FromBasis: the rotation whose columns are these axes.
    pub fn from_basis(x: Vec3, y: Vec3, z: Vec3) -> Quat {
        let trace = x.x + y.y + z.z;
        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            return Quat { x: (y.z - z.y) / s, y: (z.x - x.z) / s, z: (x.y - y.x) / s, w: 0.25 * s };
        }
        if x.x > y.y && x.x > z.z {
            let s = (1.0 + x.x - y.y - z.z).sqrt() * 2.0;
            return Quat { x: 0.25 * s, y: (y.x + x.y) / s, z: (z.x + x.z) / s, w: (y.z - z.y) / s };
        }
        if y.y > z.z {
            let s = (1.0 + y.y - x.x - z.z).sqrt() * 2.0;
            return Quat { x: (y.x + x.y) / s, y: 0.25 * s, z: (z.y + y.z) / s, w: (z.x - x.z) / s };
        }
        let s = (1.0 + z.z - x.x - y.y).sqrt() * 2.0;
        Quat { x: (z.x + x.z) / s, y: (z.y + y.z) / s, z: 0.25 * s, w: (x.y - y.x) / s }
    }
    fn length(v: Vec3) -> f32 {
        (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
    }
    fn unit_quat(q: Quat) -> bool {
        let n = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
        n.is_finite() && (n - 1.0).abs() <= 0.05
    }

    /// THE AMMO COUNTER BY THE GUN (HudClean.hpp): a small display just above the weapon hand, turned to face the eyes
    /// and level with the head, so it reads the same however the grip is held; metres.
    pub const BY_GUN_WIDTH: f32 = 0.10;
    pub const BY_GUN_ABOVE: f32 = 0.075;
    pub const BY_GUN_TOWARD: f32 = 0.03;
    /// clean::PlaceOnHand. `hand`: the controller in the head's frame.
    pub fn by_the_gun(head_position: Vec3, head: Quat, hand: Vec3, aspect: f32) -> Placed {
        let mut d = Placed::default();
        if !hand.x.is_finite() || !hand.y.is_finite() || !hand.z.is_finite() || !aspect.is_finite() || !(aspect > 0.0) {
            return d;
        }
        let reach = length(hand);
        if !(reach > 0.1) || !(reach < 2.0) {
            return d;
        }
        let k = 1.0 - BY_GUN_TOWARD / reach;
        let local = Vec3 { x: hand.x * k, y: hand.y * k + BY_GUN_ABOVE, z: hand.z * k };
        let n = length(local);
        // the display's face, toward the eyes; right = head up x face
        let z = Vec3 { x: -local.x / n, y: -local.y / n, z: -local.z / n };
        let side = (z.z * z.z + z.x * z.x).sqrt();
        if !(side > 0.05) {
            return d; // straight overhead or underfoot
        }
        let x = Vec3 { x: z.z / side, y: 0.0, z: -z.x / side };
        let y = Vec3 { x: z.y * x.z - z.z * x.y, y: z.z * x.x - z.x * x.z, z: z.x * x.y - z.y * x.x };
        let world = rotate_vector(head, local);
        d.position = Vec3 { x: head_position.x + world.x, y: head_position.y + world.y, z: head_position.z + world.z };
        d.orientation = multiply_quat(head, from_basis(x, y, z));
        d.width = BY_GUN_WIDTH;
        d.height = BY_GUN_WIDTH / aspect.clamp(0.5, 8.0);
        d.facing = 1.0;
        d.valid = true;
        d
    }

    /// THE AMMO COUNTER ON THE RIGHT WRIST, ON THE SKIN (HUD-02): flush on the back of the wrist, where the left
    /// forearm's readout is on the skin -- HudWatch.hpp's Place on the back of the wrist: 7 cm from the grip back along
    /// the forearm, 3.5 cm off it (over the skin), upright for the eyes in the skin's plane whichever way the arm is
    /// rolled; metres.
    pub const WRIST_BACK: f32 = 0.07;
    pub const WRIST_LIFT: f32 = 0.035;
    pub const WRIST_MAX_REACH: f32 = 0.85;
    pub const WRIST_AMMO_WIDTH: f32 = 0.08;
    /// Shown while the back of the wrist faces the eyes at least this much (the cosine), hidden under the second, so an
    /// arm held near the edge does not flicker.
    pub const WRIST_SHOW_FACING: f32 = 0.30;
    pub const WRIST_HIDE_FACING: f32 = 0.15;
    /// watch::Place. `hand`, `grip`: the controller in the head's frame; `back_of_wrist`: on top of the wrist (a watch
    /// face's side) instead of its inside.
    pub fn on_wrist(head_position: Vec3, head: Quat, hand: Vec3, grip: Quat, left_hand: bool, back_of_wrist: bool, width: f32, aspect: f32) -> Placed {
        let mut p = Placed::default();
        if !hand.x.is_finite() || !hand.y.is_finite() || !hand.z.is_finite() || !aspect.is_finite() || !(aspect > 0.0) || !unit_quat(grip) {
            return p;
        }
        let axis_x = rotate_vector(grip, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        let back = rotate_vector(grip, Vec3 { x: 0.0, y: 1.0, z: 0.0 });
        let face = if left_hand != back_of_wrist { axis_x } else { Vec3 { x: -axis_x.x, y: -axis_x.y, z: -axis_x.z } };
        let c = Vec3 {
            x: hand.x + back.x * WRIST_BACK + face.x * WRIST_LIFT,
            y: hand.y + back.y * WRIST_BACK + face.y * WRIST_LIFT,
            z: hand.z + back.z * WRIST_BACK + face.z * WRIST_LIFT,
        };
        let reach = length(c);
        if !(reach > 0.08) || !(reach < WRIST_MAX_REACH) {
            return p;
        }
        p.facing = -(face.x * c.x + face.y * c.y + face.z * c.z) / reach;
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
        let world = rotate_vector(head, c);
        p.position = Vec3 { x: head_position.x + world.x, y: head_position.y + world.y, z: head_position.z + world.z };
        p.orientation = multiply_quat(head, from_basis(right, up, face));
        p.valid = true;
        p
    }
    /// Whether the wrist's face is shown: with the hysteresis above.
    pub fn wrist_shown(was: bool, facing: f32) -> bool {
        facing >= if was { WRIST_HIDE_FACING } else { WRIST_SHOW_FACING }
    }
}
/// HUD-01: where the eyes meet the main HUD panel, for the clean HUD's reveal (our fork's include/Runtimes/HudClean.hpp
/// GazeOnPanel, PublishGaze, ReadGaze): the XR thread writes it as it places the panel, the HUD natives' walk on the
/// game thread reads it (cvr-ffi mechanics/hud_clean.rs).
pub mod clean_gaze {
    use core::sync::atomic::{AtomicU64, Ordering};
    use cvr_body::xr::{rotate_vector, Quat, Vec3};

    /// THE GAZE, in the head's view space (OpenXR: +x right, +y up, -z forward): the eye gaze (FOV-01's readers, eye_gaze_fov, with
    /// the player's eye-tracking offset) while a sample is at most 100 ms old, as the old HudQuad.cpp 540's
    /// ReadViewDirection(view, 100); HEAD GAZE, the head's own forward, otherwise (r59 merge).
    pub fn view_direction() -> Option<[f32; 3]> {
        Some(crate::eye_gaze_fov::view_direction(100).map_or([0.0, 0.0, -1.0], |d| [d.x, d.y, d.z]))
    }
    /// clean::GazeOnPanel: where the gaze meets a panel, u right and v down, 0..1 on it (outside that: off it).
    pub fn on_panel(head_position: Vec3, head: Quat, view: [f32; 3], panel_position: Vec3, panel: Quat, width: f32, height: f32) -> Option<(f32, f32)> {
        if !(width > 0.0) || !(height > 0.0) {
            return None;
        }
        let d = rotate_vector(head, Vec3 { x: view[0], y: view[1], z: view[2] });
        let x = rotate_vector(panel, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        let y = rotate_vector(panel, Vec3 { x: 0.0, y: 1.0, z: 0.0 });
        let n = rotate_vector(panel, Vec3 { x: 0.0, y: 0.0, z: 1.0 });
        let facing = d.x * n.x + d.y * n.y + d.z * n.z;
        if !(facing < -1e-3) {
            return None; // looking away from the panel's face
        }
        let o = Vec3 { x: panel_position.x - head_position.x, y: panel_position.y - head_position.y, z: panel_position.z - head_position.z };
        let t = (o.x * n.x + o.y * n.y + o.z * n.z) / facing;
        if !(t > 0.0) || !t.is_finite() {
            return None;
        }
        let hit = Vec3 { x: d.x * t - o.x, y: d.y * t - o.y, z: d.z * t - o.z };
        let u = (hit.x * x.x + hit.y * x.y + hit.z * x.z) / width + 0.5;
        let v = 0.5 - (hit.x * y.x + hit.y * y.y + hit.z * y.z) / height;
        (u.is_finite() && v.is_finite()).then_some((u, v))
    }
    /// u, v as two 32-bit floats; when (GetTickCount64), 0 for not on the panel.
    static PANEL_GAZE: AtomicU64 = AtomicU64::new(0);
    static PANEL_GAZE_MS: AtomicU64 = AtomicU64::new(0);
    pub fn publish(u: f32, v: f32, now: u64) {
        PANEL_GAZE.store(u64::from(u.to_bits()) | (u64::from(v.to_bits()) << 32), Ordering::Relaxed);
        PANEL_GAZE_MS.store(now, Ordering::Release);
    }
    pub fn clear() {
        PANEL_GAZE_MS.store(0, Ordering::Release);
    }
    /// The newest point, if it is at most 150 ms old.
    pub fn read(now: u64) -> Option<(f32, f32)> {
        let at = PANEL_GAZE_MS.load(Ordering::Acquire);
        if at == 0 || now < at || now - at > 150 {
            return None;
        }
        let packed = PANEL_GAZE.load(Ordering::Relaxed);
        Some((f32::from_bits(packed as u32), f32::from_bits((packed >> 32) as u32)))
    }
}
/// HUD-05: THE PHONE'S SCREENS IN THE RIGHT HAND (our fork's include/Runtimes/HudClean.hpp PlacePhoneInHand,
/// PlacePhoneInFront, kPhone*, handListHeight): a small phone held in the right hand, turned to the eyes from its own
/// middle; in front of the eyes while the right hand is not tracked. A list of the game's (the car list, the radio
/// list) is as high as what it holds (the HUD natives' HandListHeight, published here); the phone's own screens are
/// HAND_HEIGHT high whatever they hold.
pub mod phone_place {
    use super::on_hand::{by_the_gun, from_basis, Placed, BY_GUN_ABOVE, BY_GUN_TOWARD};
    use core::sync::atomic::{AtomicU32, Ordering};
    use cvr_body::xr::{multiply_quat, rotate_vector, Quat, Vec3};

    /// kPhoneFrontDistance, kPhoneFrontHeight, kPhoneFrontDrop, kPhoneHandHeight; metres.
    pub const FRONT_DISTANCE: f32 = 0.9;
    pub const FRONT_HEIGHT: f32 = 0.36;
    pub const FRONT_DROP: f32 = 0.10;
    pub const HAND_HEIGHT: f32 = 0.22;

    fn length(v: Vec3) -> f32 {
        (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
    }
    fn along(a: Vec3, d: Vec3, k: f32) -> Vec3 {
        Vec3 { x: a.x + d.x * k, y: a.y + d.y * k, z: a.z + d.z * k }
    }
    /// clean::PlacePhoneInFront: 90 cm ahead and a little below the eyes, facing them, 36 cm high.
    pub fn in_front(head_position: Vec3, head: Quat, aspect: f32) -> Placed {
        let mut d = Placed::default();
        if !aspect.is_finite() || !(aspect > 0.0) {
            return d;
        }
        let w = rotate_vector(head, Vec3 { x: 0.0, y: -FRONT_DROP * FRONT_DISTANCE, z: -FRONT_DISTANCE });
        d.position = Vec3 { x: head_position.x + w.x, y: head_position.y + w.y, z: head_position.z + w.z };
        d.orientation = head;
        d.height = FRONT_HEIGHT;
        d.width = FRONT_HEIGHT * aspect.clamp(0.25, 3.0);
        d.facing = 1.0;
        d.valid = true;
        d
    }
    /// The turn clean::PlaceOnHand gives a display at `at` (the head's frame): z toward the eyes, x level with the head,
    /// y up.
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
    /// clean::PlacePhoneInHand. `hand`: the controller in the head's frame; `height`: the picture's (HAND_HEIGHT for
    /// the phone's own screens). A taller picture grows upward, its lower edge where the phone's is, at the hand, and is
    /// turned to the eyes from its own middle (r24: "a little more angled towards me like the phone projection").
    pub fn in_hand(head_position: Vec3, head: Quat, hand: Vec3, aspect: f32, height: f32) -> Placed {
        let mut d = by_the_gun(head_position, head, hand, aspect); // the phone's place: is there a hand to hold it
        if !d.valid {
            return d;
        }
        d.valid = false;
        let height = if height > 0.0 && height.is_finite() { height } else { HAND_HEIGHT };
        // The phone's middle in the head's frame, as PlaceOnHand has it, and from it the phone's lower edge.
        let k = 1.0 - BY_GUN_TOWARD / length(hand);
        let phone = Vec3 { x: hand.x * k, y: hand.y * k + BY_GUN_ABOVE, z: hand.z * k };
        let Some((mut x, mut y, mut z)) = basis(phone) else { return d };
        let low = along(phone, y, -HAND_HEIGHT * 0.5);
        for _ in 0..3 {
            // the middle is half the height up from the lower edge, in the picture's own plane
            let Some(b) = basis(along(low, y, height * 0.5)) else { return d };
            (x, y, z) = b;
        }
        let middle = along(low, y, height * 0.5);
        let world = rotate_vector(head, middle);
        d.position = Vec3 { x: head_position.x + world.x, y: head_position.y + world.y, z: head_position.z + world.z };
        d.orientation = multiply_quat(head, from_basis(x, y, z));
        d.height = height;
        d.width = height * aspect.clamp(0.25, 3.0); // the list alone is tall; with a message open beside it, wide
        d.valid = true;
        d
    }
    /// clean::handListHeight: the height the list in the hand is shown at now, metres (the HUD natives write it as they
    /// publish the phone's channel); 0 while the hand holds the phone's own screens.
    static HAND_LIST_HEIGHT: AtomicU32 = AtomicU32::new(0);
    pub fn set_hand_list_height(height: f32) {
        HAND_LIST_HEIGHT.store(height.to_bits(), Ordering::Relaxed);
    }
    pub fn hand_list_height() -> f32 {
        f32::from_bits(HAND_LIST_HEIGHT.load(Ordering::Relaxed))
    }
}
