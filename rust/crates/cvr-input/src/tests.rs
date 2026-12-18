//! The groups of tools/analog_input_tests/main.cpp, case for case.
extern crate std;

use super::keypad::{self, Cursor, Point};
use super::stick::*;
use super::trigger::WeaponTrigger;

const NAN: f32 = f32::NAN;
const INF: f32 = f32::INFINITY;

fn p(x: f32, y: f32) -> Point {
    Point { x, y }
}

#[test]
fn curve() {
    for sign in [-1.0f32, 1.0] {
        assert_eq!(analog_axis(sign * 0.14, 0.15, 0.9), 0.0, "centre drift escapes deadzone");
        assert_eq!(analog_axis(sign * 0.15, 0.15, 0.9), 0.0, "deadzone boundary moves");
        assert!((analog_axis(sign * 0.525, 0.15, 0.9) - sign * 0.5).abs() < 1e-6, "half usable travel");
        assert_eq!(analog_axis(sign * 0.9, 0.15, 0.9), sign, "outer threshold does not give full input");
        assert_eq!(analog_axis(sign * 1.1, 0.15, 0.9), sign, "overshoot exceeds full input");
    }
}

#[test]
fn ranges() {
    for dead in [0.0f32, 0.05, 0.15, 0.30] {
        for full in [0.8f32, 0.9, 1.0] {
            let mut previous = -1.0f32;
            for i in -1000..=1000 {
                let raw = i as f32 * 0.001;
                let out = analog_axis(raw, dead, full);
                assert!(out.is_finite() && out.abs() <= 1.0, "analog output outside range");
                assert!(out >= previous, "stick speed is not monotonic");
                previous = out;
                assert!((out + analog_axis(-raw, dead, full)).abs() < 1e-6, "asymmetric response");
            }
        }
    }
}

#[test]
fn gestures() {
    for dead in [0.0f32, 0.15, 0.30] {
        for full in [0.8f32, 0.9, 1.0] {
            assert_eq!(analog_axis(full, dead, full), 1.0, "full travel mapping lost");
            assert!(!at_full_travel(full - 0.001, true, full, false), "partial travel activates sprint/dash");
            assert!(at_full_travel(full, true, full, false), "full raw threshold missed");
            assert!(at_full_travel(-full, true, full, true), "crouch threshold differs from forward");
            assert!(!at_full_travel(0.0, true, full, false), "consumed scanner axis activates sprint");
        }
    }
    assert!(!at_full_travel(0.9, false, 0.8, false) && at_full_travel(0.901, false, 1.0, false));
}

#[test]
fn invalid() {
    for value in [NAN, INF, -INF] {
        assert_eq!(analog_axis(value, 0.15, 0.9), 0.0, "invalid axis is not neutral");
        assert!(!at_full_travel(value, true, 0.9, false), "invalid axis activates a gesture");
        assert!(deadzone(value) == 0.15 && full_input(value) == 0.9, "invalid settings lack safe defaults");
    }
    assert!(deadzone(-0.1) == 0.15 && deadzone(0.31) == 0.15, "deadzone bounds not validated");
    assert!(full_input(0.79) == 0.9 && full_input(1.01) == 0.9, "full threshold bounds not validated");
}

#[test]
fn default_mode() {
    assert!(!use_analog_movement(0, false), "fixed default replaced with analog");
    assert!(use_analog_movement(1, false), "analog switch has no effect on foot");
    assert!(!use_analog_movement(1, true), "analog tuning changes driving");
    assert!(!use_analog_movement(-1, false) && !use_analog_movement(2, false), "unknown movement mode accepted");
}

#[test]
fn keypad_curve() {
    let mut previous = 0.0f32;
    for i in 0..=1000 {
        let raw = i as f32 / 1000.0;
        let value = keypad::cursor_axis(raw, 0.15);
        assert!(value >= previous && value <= 0.5, "keypad cursor is not bounded and proportional");
        assert_eq!(keypad::cursor_axis(-raw, 0.15), -value, "keypad cursor direction is asymmetric");
        if raw <= 0.15 {
            assert_eq!(value, 0.0, "keypad centre drifts");
        }
        previous = value;
    }
    let partial = keypad::cursor_axis(0.575, 0.15);
    assert!(partial > 0.249 && partial < 0.251, "partial keypad push became full movement");
    assert_eq!(keypad::cursor_axis(NAN, 0.15), 0.0, "invalid keypad input moves cursor");
    assert!(!keypad::input_fresh(0, 1000) && keypad::input_fresh(1000, 1350) && !keypad::input_fresh(1000, 1351));
    assert!(!keypad::input_fresh(1000, 999), "clock rollback keeps keypad input claimed");
}

#[test]
fn keypad_cursor() {
    let size = p(600.0, 1066.0);
    let centre = p(300.0, 533.0);
    for fps in [30, 45, 60, 90, 120, 144] {
        let mut cursor = Cursor::default();
        assert!(!cursor.update(false, p(0.0, 0.0), p(0.0, 0.0), size, 0.02), "panel without a hit was claimed");
        assert!(cursor.update(true, centre, p(0.0, 0.0), size, 0.0), "initial head hit failed");
        for _ in 0..fps {
            cursor.update(false, p(0.0, 0.0), p(0.1, 0.0), size, 1.0 / fps as f32);
        }
        assert!((cursor.position.x - 390.0).abs() < 0.02, "stick speed depends on FPS or gaze");
        let held = cursor.position;
        cursor.update(false, p(0.0, 0.0), p(0.0, 0.0), size, 0.03);
        assert_eq!(cursor.position.x, held.x, "cursor moves after releasing the stick");
        cursor.update(true, p(50.0, 50.0), p(0.0, 0.0), size, 0.02);
        assert_eq!(cursor.position.x, held.x, "returning gaze teleports the held cursor");
        cursor.update(true, p(55.0, 57.0), p(0.0, 0.0), size, 0.02);
        assert!((cursor.position.x - held.x - 5.0).abs() < 0.001 && (cursor.position.y - held.y - 7.0).abs() < 0.001);
    }
    for axis in [-0.5f32, 0.5] {
        let mut cursor = Cursor::default();
        cursor.update(true, centre, p(0.0, 0.0), size, 0.0);
        for _ in 0..1000 {
            cursor.update(false, p(0.0, 0.0), p(axis, axis), size, 0.02);
        }
        let pos = cursor.position;
        assert!(pos.x >= 1.0 && pos.x <= 599.0 && pos.y >= 1.0 && pos.y <= 1065.0, "cursor escaped panel");
        let edge = cursor.position;
        cursor.update(false, p(0.0, 0.0), p(-axis, -axis), size, 0.02);
        assert!((cursor.position.x - edge.x).abs() > 8.9, "edge overtravel delays reversal");
    }
    let mut cursor = Cursor::default();
    cursor.update(true, centre, p(0.0, 0.0), size, 0.0);
    cursor.update(false, p(0.0, 0.0), p(0.5, 0.0), size, 10.0);
    assert!((cursor.position.x - 322.5).abs() < 0.001, "hitch jumped across keypad");
    let before = cursor.position;
    cursor.update(true, p(NAN, NAN), p(NAN, NAN), size, NAN);
    assert_eq!(cursor.position, before, "invalid pose/input moved cursor");
    assert!(!cursor.update(true, centre, p(0.0, 0.0), p(0.0, 1066.0), 0.01) && !cursor.initialized);
    cursor.update(true, p(75.0, 80.0), p(0.0, 0.0), size, 0.0);
    assert_eq!(cursor.position, p(75.0, 80.0), "next device inherits old cursor");
}

#[test]
fn weapon_trigger() {
    let mut t = WeaponTrigger::default();
    assert!(!t.update(true, 0.0), "rest fired");
    // SEMI_PISTOL: remap (0.08..0.94), break 0.72 (~0.699 raw), reset 0.48 (~0.493 raw).
    for v in [0.2f32, 0.5, 0.69] {
        assert!(!t.update(true, v), "early break");
    }
    assert!(t.update(true, 0.72), "break missed");
    for _ in 0..100 {
        assert!(t.update(true, 1.0), "automatic hold interrupted");
    }
    for v in [0.70f32, 0.55, 0.50, 0.9] {
        assert!(t.update(true, v), "hold reset early");
    }
    assert!(!t.update(true, 0.48), "short reset missed");
    for _ in 0..100 {
        assert!(t.update(true, 0.74), "rapid re-press missed");
        assert!(!t.update(true, 0.46), "rapid reset missed");
    }
    assert!(!t.update(false, 1.0), "inactive fired");
    assert!(!t.update(true, 1.0) && !t.update(true, 0.55), "reentry with held trigger fired");
    assert!(!t.update(true, 0.45) && t.update(true, 0.75), "reentry did not rearm");
    assert!(!t.update(true, NAN), "invalid input fired");
    assert!(!t.update(true, 1.0), "tracking recovery auto-fired");
}

#[test]
fn mirrored_part_follows_the_bindings() {
    use crate::handedness::mirrored_part;
    assert_eq!(mirrored_part("left_trigger", 0), "right_trigger");
    assert_eq!(mirrored_part("left_thumbstick", 1), "left_thumbstick");
    assert_eq!(mirrored_part("left_thumbstick", 2), "right_thumbstick");
    assert_eq!(mirrored_part("left_shoulder", 2), "left_shoulder");
    assert_eq!(mirrored_part("ls_click", 2), "rs_click");
    assert_eq!(mirrored_part("a", 0), "a");
    assert_eq!(mirrored_part("a", 1), "x");
    assert_eq!(mirrored_part("y_hold", 1), "b_hold");
    assert_eq!(mirrored_part("b_disabled", 2), "y_disabled");
    assert_eq!(mirrored_part("y_wide", 2), "y_wide");
    assert_eq!(mirrored_part("menu", 2), "menu");
}

// ---- main's tools/vrik_tests/weapon_controls_test.cpp, analog_input_tests/dual_wield_rapid_test.cpp and
// scanner_input_tests/main.cpp (the input state machines), case for case.

#[test]
fn gameplay_secondary_follows_the_bindings() {
    use crate::handedness::{mirrored_buttons, trades_buttons, trades_sticks};
    use crate::secondary::GameplaySecondary;
    for bindings in 0..3 {
        let mut secondary = GameplaySecondary::default();
        let mirror = trades_buttons(bindings);
        let source = if mirror { 0 } else { 1 };
        let mut press = |secondary: &mut GameplaySecondary, eligible: bool, buttons: u16| {
            let logical = mirrored_buttons(buttons, mirror, trades_sticks(bindings));
            secondary.update(eligible, logical & 0x2000 != 0, source)
        };
        let (b, other) = if mirror { (0x8000u16, 0x2000u16) } else { (0x2000, 0x8000) };
        assert!(!press(&mut secondary, true, b), "equip while held");
        assert!(!press(&mut secondary, true, other) && press(&mut secondary, true, b), "mirrored magazine button");
        assert!(!press(&mut secondary, false, b) && !press(&mut secondary, true, b), "held overlay exit leaked to gameplay");
        assert!(!press(&mut secondary, true, 0) && press(&mut secondary, true, b), "new press after close");
        assert!(!secondary.update(true, true, 1 - source), "held button survived binding swap");
    }
}

#[test]
fn finger_pulls_press_once_per_pull() {
    use crate::trigger::{FingerAction, FingerButton, FingerPull};
    let mut finger = FingerPull::default();
    let mut button = FingerButton::default();
    let mut poll = |finger: &mut FingerPull, button: &mut FingerButton, value: f32, weapon: u64| {
        let pull = finger.sample(true, value);
        button.poll(true, weapon, pull)
    };
    assert!(!poll(&mut finger, &mut button, 0.0, 1), "initial release");
    for _ in 0..12 {
        assert!(poll(&mut finger, &mut button, 0.85, 1) && poll(&mut finger, &mut button, 0.55, 1), "break or hold lost");
        assert!(!poll(&mut finger, &mut button, 0.45, 1), "short reset lost");
    }
    assert!(poll(&mut finger, &mut button, 1.0, 1), "press before asynchronous reset");
    finger.sample(true, 0.40);
    finger.sample(true, 0.85);
    assert!(!poll(&mut finger, &mut button, 0.60, 1) && poll(&mut finger, &mut button, 0.60, 1), "XR reset and re-press coalesced by game polls");
    finger.sample(true, 0.0);
    finger.sample(true, 1.0);
    assert!(!poll(&mut finger, &mut button, 1.0, 1) && !poll(&mut finger, &mut button, 0.0, 1) && !poll(&mut finger, &mut button, 0.0, 1),
        "replayed a pull already released");
    assert!(poll(&mut finger, &mut button, 1.0, 1) && !poll(&mut finger, &mut button, 1.0, 2) && !poll(&mut finger, &mut button, 1.0, 2),
        "equip inherited a held trigger");
    assert!(!poll(&mut finger, &mut button, 0.0, 2) && poll(&mut finger, &mut button, 1.0, 2), "new pull after equip");
    let paused = finger.sample(false, 1.0);
    assert!(!button.poll(false, 2, paused), "pause leaked to gameplay");
    assert!(!poll(&mut finger, &mut button, 1.0, 2) && !poll(&mut finger, &mut button, 1.0, 2), "resume while held");
    assert!(!poll(&mut finger, &mut button, 0.0, 2) && poll(&mut finger, &mut button, 1.0, 2), "new pull after resume");
    for _ in 0..100 {
        assert!(poll(&mut finger, &mut button, 0.60, 2), "continuous hold interrupted");
    }

    let mut action = FingerAction::default();
    assert!(action.sample(4, false, 10) == 0 && action.sample(4, true, 11) == 0, "blocked pull inherited on resume");
    assert!(action.sample(0, false, 12) == 0 && action.sample(5, true, 13) == 5, "first fresh action after resume");
    assert!(action.sample(5, true, 113) == 5 && action.sample(5, true, 114) == 0, "expired action became fresh");
    assert!(action.sample(6, true, 115) == 6 && action.sample(6, false, 116) == 0 && action.sample(6, true, 117) == 0,
        "reload gate repeated an interrupted action");
    assert!(action.sample(0, true, 118) == 0, "released action queued");
}

#[test]
fn short_reset_double_tap_and_revolver_sa() {
    use crate::trigger::{FingerAction, FingerPull, TriggerEvent, TriggerProfile};
    let mut fp = FingerPull::default();
    let mut act = FingerAction::default();
    let prof = TriggerProfile::SEMI_PISTOL;
    // Start with finger off trigger so first_grab_locked arms cleanly.
    assert_eq!(fp.sample_with(true, 0.0, prof), (0, TriggerEvent::None));
    // Double-tap with partial release to 0.44 (never returning to 0.20!) must produce 2 breaks + reset haptic event!
    let (s1, e1) = fp.sample_with(true, 0.78, prof);
    assert!(s1 == 1 && e1 == TriggerEvent::Break);
    let (_, e_rst) = fp.sample_with(true, 0.44, prof);
    assert_eq!(e_rst, TriggerEvent::Reset);
    let (s2, e2) = fp.sample_with(true, 0.78, prof);
    assert!(s2 == 2 && e2 == TriggerEvent::Break);
    // Fast sub-frame tap released immediately must survive in the 90 ms buffer!
    assert_eq!(act.sample_buffered(0, 1, true, 50), 0); // weapon 1 equipped with no prior break
    fp.sample_with(true, 0.0, prof);
    assert_eq!(fp.last_break_serial, 2);
    assert_eq!(act.sample_buffered(fp.last_break_serial, 1, true, 100), 2);
    assert_eq!(act.sample_buffered(fp.last_break_serial, 1, true, 185), 2);
    assert_eq!(act.sample_buffered(fp.last_break_serial, 1, true, 195), 0);
    // Pause/menu/weapon-swap cancels immediately and never fires stale serial on resume!
    assert_eq!(act.sample_buffered(3, 1, true, 200), 3);
    assert_eq!(act.sample_buffered(3, 1, false, 210), 0);
    assert_eq!(act.sample_buffered(3, 1, true, 220), 0);
    // Revolver SA hair-trigger breaks at 0.35 raw (remapped ~0.30 >= 0.28)!
    let mut rev = FingerPull::default();
    assert_eq!(rev.sample_with(true, 0.0, TriggerProfile::REVOLVER_SA).0, 0);
    let (rs, re) = rev.sample_with(true, 0.35, TriggerProfile::REVOLVER_SA);
    assert!(rs == 1 && re == TriggerEvent::Break);
    // Revolver DA does NOT break at 0.35, requires ~0.82 remapped (~0.80 raw)
    let mut rev_da = FingerPull::default();
    assert_eq!(rev_da.sample_with(true, 0.0, TriggerProfile::REVOLVER_DA).0, 0);
    assert_eq!(rev_da.sample_with(true, 0.35, TriggerProfile::REVOLVER_DA).0, 0);
    assert_eq!(rev_da.sample_with(true, 0.88, TriggerProfile::REVOLVER_DA).0, 1);
}

#[test]
fn dual_wield_rapid_cadence() {
    use crate::dual_wield::DualWieldRapidFire;
    let mut g = DualWieldRapidFire::default();
    assert!(!g.update(true, true, false, 100), "one trigger fired hurricane");
    g.update(true, false, false, 120);
    assert!(!g.update(true, false, true, 250), "one pair fired hurricane");
    g.update(true, false, false, 270);
    assert!(!g.update(true, true, false, 400), "missing second right press accepted");
    g.update(true, false, false, 420);
    assert!(g.update(true, false, true, 550), "rapid alternating pulls missed");
    assert!(g.update(true, false, true, 749), "request disappeared before state machine can consume it");
    assert!(!g.update(true, true, true, 750), "held request never expired");
    for t in 751..1800 {
        assert!(!g.update(true, true, true, t), "held automatic triggers repeated hurricane");
    }
    g = DualWieldRapidFire::default();
    let mut t = 0;
    while t < 1000 {
        assert!(!g.update(true, true, false, t), "one fast hand triggered hurricane");
        g.update(true, false, false, t + 30);
        t += 100;
    }
    g = DualWieldRapidFire::default();
    assert!(!g.update(true, true, true, 100), "simultaneous first shot triggered hurricane");
    g.update(true, false, false, 150);
    assert!(g.update(true, true, true, 400), "rapid paired pulls missed");
    assert!(!g.update(false, true, true, 410), "menu did not cancel request");
    assert!(!g.update(true, true, true, 420), "menu exit replayed gesture");
    g = DualWieldRapidFire::default();
    g.update(true, true, true, 100);
    g.update(true, false, false, 150);
    assert!(!g.update(true, true, true, 701), "slow ordinary fire triggered hurricane");
    g.update(true, false, false, 720);
    assert!(g.update(true, true, true, 900), "fresh rapid pair after stale input missed");
}

#[test]
fn scanner_click_owns_its_press_and_release() {
    use crate::scanner::{DeferredLeftStickClick, ScannerClick, ScannerEarZone, ScannerRequest};
    let zone = ScannerEarZone::default();
    assert!(zone.contains(-0.25, -0.10, 0.15, false));
    assert!(zone.contains(-0.20, -0.18, 0.12, false));
    assert!(zone.contains(-0.20, 0.0, -0.05, false));
    assert!(!zone.contains(-0.18, -0.28, 0.08, false)); // 0.20 m below ear: outside tightened 0.17 m radius
    assert!(!zone.contains(-0.20, -0.30, -0.40, false)); // ordinary hand rest / weapon position
    assert!(!zone.contains(0.10, -0.03, 0.06, false)); // other side of the head
    let mut click = ScannerClick::default();
    let mut deferred = DeferredLeftStickClick::default();
    let mut sprint_clicks = 0u32;
    let mut tick = |click: &mut ScannerClick, deferred: &mut DeferredLeftStickClick, sprint: &mut u32, down: bool, at_ear: bool, enabled: bool,
                    valid: bool, dt: f64, dpad: bool| {
        let claim = click.update(enabled, down, valid, if at_ear { -0.18 } else { 0.0 }, -0.08, 0.08, dt, &zone, 80, 250);
        if deferred.update(down, claim || dpad) {
            *sprint += 1;
        }
        claim
    };
    macro_rules! t {
        ($down:expr) => { tick(&mut click, &mut deferred, &mut sprint_clicks, $down, true, true, true, 20.0, false) };
        ($down:expr, $ear:expr) => { tick(&mut click, &mut deferred, &mut sprint_clicks, $down, $ear, true, true, 20.0, false) };
        ($down:expr, $ear:expr, $en:expr) => { tick(&mut click, &mut deferred, &mut sprint_clicks, $down, $ear, $en, true, 20.0, false) };
        ($down:expr, $ear:expr, $en:expr, $valid:expr) => { tick(&mut click, &mut deferred, &mut sprint_clicks, $down, $ear, $en, $valid, 20.0, false) };
        ($down:expr, $ear:expr, $en:expr, $valid:expr, $dt:expr, $dpad:expr) => {
            tick(&mut click, &mut deferred, &mut sprint_clicks, $down, $ear, $en, $valid, $dt, $dpad)
        };
    }
    for _ in 0..6 {
        assert!(!t!(true)); // held from startup, even once the zone settles
    }
    assert!(click.presses() == 0 && !click.held());
    assert!(!t!(false)); // release the unclaimed ordinary L3
    assert_eq!(sprint_clicks, 1);
    assert!(t!(true) && click.presses() == 1 && click.held()); // fresh at the ear, immediate
    for _ in 0..20 {
        assert!(t!(true));
    }
    assert_eq!(click.presses(), 1); // holding never toggles twice
    assert!(t!(false));
    assert!(!click.held());
    assert_eq!(sprint_clicks, 1); // the release consumed too
    assert!(t!(true) && click.presses() == 2); // release and re-arm permit closing
    for _ in 0..20 {
        assert!(t!(true, false)); // a consumed hold carried out of the zone
    }
    assert!(!click.held());
    assert!(t!(false, false));
    assert_eq!(sprint_clicks, 1);
    assert!(!t!(false, false));
    assert!(!t!(true, false));
    for _ in 0..10 {
        assert!(!t!(true, true)); // an ordinary L3 carried into the ear never scans
    }
    assert_eq!(click.presses(), 2);
    assert!(!t!(false));
    assert_eq!(sprint_clicks, 2);
    assert!(t!(true) && click.presses() == 3);
    assert!(t!(true, true, false));
    assert!(t!(false, true, false));
    assert_eq!(sprint_clicks, 2);
    // Pressing during a menu or a disabled state cannot turn into a scanner click after resuming.
    assert!(!t!(true, true, false));
    for _ in 0..10 {
        assert!(!t!(true));
    }
    assert_eq!(click.presses(), 3);
    assert!(!t!(false));
    let ordinary = sprint_clicks;
    assert!(t!(true));
    for _ in 0..20 {
        assert!(t!(true, true, true, false)); // invalid tracking cannot repeat
    }
    assert_eq!(click.presses(), 4);
    assert!(t!(false));
    assert_eq!(sprint_clicks, ordinary);
    assert!(!t!(false));
    // No press during the exit grace: the current pose, not just the armed latch, must be inside.
    assert!(!t!(true, false));
    assert_eq!(click.presses(), 4);
    assert!(!t!(false, false));
    // Ordinary D-pad use outside the ear still suppresses its deferred sprint.
    let before_dpad = sprint_clicks;
    assert!(!t!(true, false, true, true, 20.0, true));
    assert!(!t!(false, false));
    assert_eq!(sprint_clicks, before_dpad);
    // Settling after an early press must not manufacture a fresh edge.
    let mut early = ScannerClick::default();
    let mut e = |early: &mut ScannerClick, down: bool, dt: f64| early.update(true, down, true, -0.18, -0.08, 0.08, dt, &zone, 80, 250);
    assert!(!e(&mut early, false, 20.0));
    assert!(!e(&mut early, true, 20.0));
    assert!(!e(&mut early, true, 100.0));
    assert_eq!(early.presses(), 0);
    e(&mut early, false, 20.0);
    assert!(e(&mut early, true, 20.0));
    assert!(e(&mut early, false, 20.0));
    assert!(!e(&mut early, true, 1000.0)); // resume while held: not a fresh edge
    assert!(!e(&mut early, true, 100.0));
    assert_eq!(early.presses(), 1);
    e(&mut early, false, 20.0);
    assert!(e(&mut early, true, 20.0));
    assert_eq!(early.presses(), 2);
    assert!(!zone.contains(f32::NAN, 0.0, 0.0, false));
    let mut request = ScannerRequest::default();
    let mut held = true;
    request.update(&mut held, 0, 1000);
    assert!(held);
    request.update(&mut held, 0, 1749);
    assert!(held);
    request.update(&mut held, 0, 1750);
    assert!(!held); // a rejected opening releases LB
    held = true;
    request.update(&mut held, 0, 2000);
    request.update(&mut held, 1, 2040);
    request.update(&mut held, 1, 10000);
    assert!(held); // an accepted hold can last indefinitely
    request.update(&mut held, 0, 10020);
    assert!(!held); // a game-driven exit releases the latch
}

#[test]
fn scanner_request_tolerates_missing_reports_but_expires_or_exits_immediately() {
    let mut request = crate::scanner::ScannerRequest::default();
    let mut held = true;
    request.update(&mut held, 1, 50);
    request.update(&mut held, 1, 20_000);
    request.update(&mut held, -1, 20_480);
    assert!(held);
    request.update(&mut held, 1, 20_510);
    request.update(&mut held, -1, 21_259);
    assert!(held);
    request.update(&mut held, -1, 21_260);
    assert!(!held);
    held = true;
    request.update(&mut held, 1, 22_000);
    request.update(&mut held, 0, 22_010);
    assert!(!held);
    held = true;
    request.update(&mut held, 1, 23_000);
    held = false;
    request.update(&mut held, -1, 23_001);
    assert_eq!(request, crate::scanner::ScannerRequest::default());
}

#[test]
fn scanner_hand_physics_generations() {
    use crate::scanner::ScannerHandPhysics;
    let p = ScannerHandPhysics::new();
    let idle = p.epoch();
    assert!(!p.active() && p.accepts(idle));
    p.publish(1);
    assert!(p.active() && p.scanner_active() && !p.accepts(p.epoch()));
    p.time_scale(0.5);
    p.publish(0);
    assert!(p.active() && !p.scanner_active(), "the time scale still holds the hands");
    p.time_scale(1.0);
    let resumed = p.epoch();
    assert!(!p.active() && p.accepts(resumed) && !p.accepts(idle), "work from before the slowdown is stale");
    p.publish(-1);
    assert_eq!(p.epoch(), resumed, "no sample changes nothing");
}

#[test]
fn stick_pulse_taps_once_per_push() {
    let mut pulse = StickPulse::default();
    assert!(pulse.update(true, 1.0, 1000, 100, true));
    assert!(pulse.update(true, 1.0, 1099, 100, true));
    assert!(!pulse.update(true, 1.0, 1100, 100, true), "a held stick is one tap");
    assert!(!pulse.update(false, 0.7, 1200, 100, true) && !pulse.update(true, 1.0, 1210, 100, true), "re-armed above half travel");
    assert!(!pulse.update(false, 0.4, 1300, 100, true) && pulse.update(true, 1.0, 1310, 100, true), "re-armed under half travel");
    let mut blocked = StickPulse::default();
    assert!(!blocked.update(true, 1.0, 0, 100, false), "a blocked context presses");
    assert!(!blocked.update(true, 1.0, 50, 100, true), "leaving the context pressed by itself");
    assert!(!blocked.update(false, 0.0, 60, 100, true) && blocked.update(true, 1.0, 70, 100, true));
}

#[test]
fn grenade_stick_claims_its_hand() {
    use crate::grenade_stick::GrenadeStick;
    let mut g = GrenadeStick::default();
    assert_eq!(g.update(0, true, true, false), 0);
    assert_eq!(g.update(0, true, true, false), 0, "held stays claimed");
    assert_eq!(g.update(0, true, false, false), -1, "released");
    assert_eq!(g.update(1, true, false, true), 1);
    assert_eq!(g.update(1, true, false, false), -1);
    assert_eq!(g.update(1, true, true, true), -1, "both clicks are the overlay's");
    assert_eq!(g.update(1, true, false, false), -1);
    assert_eq!(g.update(0, false, true, false), -1, "not eligible");
    assert_eq!(g.update(0, true, true, false), -1, "a held click never becomes the grenade's");
}

// ---- the D-pad's and the menu swipe's modifier (2026-11-24): the thumbrest held past 0.2 s on a Touch controller, the
// left stick held in elsewhere.
#[test]
fn modifier_by_thumbrest_or_stick() {
    use crate::modifier::*;
    // a controller that never reported a thumbrest: the left stick's click is the modifier
    publish([false, false], true, 1_000);
    assert!(!thumbrest_controller());
    assert!(held(1_000));
    publish([false, false], false, 1_010);
    assert!(!held(1_010));
    // a thumbrest touched: the thumbrest scheme from now on, held only past 0.2 s
    publish([true, false], false, 2_000);
    assert!(thumbrest_controller());
    assert!(!held(2_100));
    publish([true, false], false, 2_150);
    assert!(!held(2_199));
    assert!(held(2_200));
    // the click no longer counts, the release ends the hold at once
    publish([false, false], true, 2_300);
    assert!(!held(2_300));
    // the right thumbrest alone is no modifier
    publish([false, true], false, 3_000);
    assert!(!held(3_500));
    // a left-hander's traded sticks: the right thumbrest is, the left one is not
    publish_side([false, true], 1, false, 4_000);
    assert!(held(4_200));
    publish_side([true, false], 1, false, 4_300);
    assert!(!held(4_600));
    // back to the left: a touch held on the right before does not count
    publish_side([true, true], 0, false, 5_000);
    assert!(!held(5_100));
    assert!(held(5_200));
    publish([false, false], false, 5_300);
}

// ---- the combat gadget's chord (2026-11-24): the grip held and the stick pressed in, half a second, RB until released.
#[test]
fn gadget_chord_holds_rb() {
    use crate::gadget_hold::*;
    let mut g = GadgetHold::new();
    // the click with the grip held: the chord's at once, RB after half a second, until either lets go
    let held = |rb: bool| GadgetResult { claimed: true, rb, tap: false };
    assert_eq!(g.step(true, 1.0, true, 1_000), held(false));
    assert_eq!(g.step(true, 1.0, true, 1_499), held(false));
    assert_eq!(g.step(true, 1.0, true, 1_500), held(true));
    assert_eq!(g.step(true, 0.6, true, 2_000), held(true), "a grip easing a little holds");
    assert_eq!(g.step(false, 1.0, true, 2_100), GadgetResult::default(), "the click's release throws, and is no tap");
    // a short press with the grip held is the click it was: R3 for a moment after the release
    let mut t = GadgetHold::new();
    assert_eq!(t.step(true, 1.0, true, 10_000), held(false));
    assert_eq!(t.step(false, 1.0, true, 10_100), GadgetResult { claimed: false, rb: false, tap: true });
    assert_eq!(t.step(false, 1.0, true, 10_150), GadgetResult { claimed: false, rb: false, tap: true });
    assert_eq!(t.step(false, 1.0, true, 10_300), GadgetResult::default(), "the tap is over");
    // a click without the grip is the game's, and the grip coming later does not take it
    assert_eq!(g.step(true, 0.0, true, 3_000), GadgetResult::default());
    assert_eq!(g.step(true, 1.0, true, 3_600), GadgetResult::default());
    assert_eq!(g.step(false, 1.0, true, 3_700), GadgetResult::default());
    // the grip let go mid-hold: RB released, the click still the chord's (no stray quick melee) until released
    g.step(true, 1.0, true, 4_000);
    assert!(g.step(true, 1.0, true, 4_600).rb);
    assert_eq!(g.step(true, 0.0, true, 4_700), held(false));
    assert_eq!(g.step(true, 1.0, true, 5_400), held(false), "no new hold without a new click");
    assert_eq!(g.step(false, 0.0, true, 5_500), GadgetResult::default(), "the gadget was used: no tap");
    // not allowed (a menu): never claimed
    g.step(false, 0.0, true, 6_000);
    assert_eq!(g.step(true, 1.0, false, 6_100), GadgetResult::default());
}

mod prompts_tests {
    use crate::prompts::*;
    const FOOT: Place = Place { menu: false, mounted: false, click_sprint: false };
    const MENU: Place = Place { menu: true, mounted: false, click_sprint: false };
    const CAR: Place = Place { menu: false, mounted: true, click_sprint: false };
    #[test]
    fn the_dpad_is_a_sticks_push_and_rb_the_sticks_click() {
        assert_eq!(chord_part("dpad_up", "UseConsumable", false, FOOT), Some(("right_axis_up".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_down_hold", "", false, FOOT), Some(("right_axis_down".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_left_right", "", false, MENU), Some(("right_axis_leftright".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_up_down_hold", "", true, FOOT), Some(("left_axis_updown".into(), CHORD_DPAD)));
        assert_eq!(chord_part("right_shoulder_hold", "UseCombatGadget", false, FOOT), Some(("right_thumb".into(), CHORD_GADGET)));
        assert_eq!(chord_part("right_shoulder_hold", "UseCombatGadget", false, MENU), Some(("right_thumb".into(), CHORD_GADGET)));
        assert_eq!(chord_part("left_shoulder", "VisionHold", false, FOOT), None);
        assert_eq!(chord_part("a", "", false, FOOT), None);
    }
    #[test]
    fn the_shoulders_are_the_grips_in_a_menu() {
        assert_eq!(chord_part("right_shoulder", "next_menu", false, MENU), Some(("right_shoulder".into(), GRIP_RIGHT)));
        assert_eq!(chord_part("left_shoulder", "prior_menu", false, MENU), Some(("left_shoulder".into(), GRIP_LEFT)));
    }
    #[test]
    fn the_scanner_has_its_own_controls() {
        assert_eq!(chord_part("dpad_left", "QH_MoveLeft", false, FOOT), Some(("right_axis_left".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_up", "UseConsumable", false, FOOT), Some(("right_axis_up".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_up", "ZoomIn", false, FOOT), Some(("right_axis_up".into(), CHORD_ZOOM)));
        assert_eq!(chord_part("right_shoulder", "DescriptionChange", false, FOOT), Some(("y".into(), 0)));
        assert_eq!(chord_part("right_thumb", "TagButton", false, FOOT), None);
    }
    #[test]
    fn the_moves_are_the_sticks() {
        assert_eq!(chord_part("b", "UI_FakeDodge", false, FOOT), Some(("right_axis_up".into(), 0)));
        assert_eq!(chord_part("right_thumb", "ToggleCrouch", false, FOOT), Some(("right_axis_down".into(), 0)));
        assert_eq!(chord_part("b_hold", "ToggleCrouch", false, FOOT), Some(("right_axis_down".into(), 0)));
        assert_eq!(chord_part("left_thumb", "ToggleSprint", false, FOOT), Some(("left_axis_up".into(), 0)));
        let click = Place { click_sprint: true, ..FOOT };
        assert_eq!(chord_part("left_thumb", "ToggleSprint", false, click), None);
        assert_eq!(chord_part("b", "Exit", false, CAR), None);
        assert_eq!(chord_part("b", "", false, FOOT), None);
    }
    #[test]
    fn a_car_has_its_own_controls() {
        assert_eq!(chord_part("right_shoulder_hold", "VehicleInsideWheel", false, CAR), Some(("right_axis_left".into(), CHORD_DPAD)));
        assert_eq!(chord_part("right_shoulder", "ShootPrimary", false, CAR), Some(("right_trigger".into(), 0)));
        // the phone's tabs: the D-pad's chord, in a car too (both of its D-pad's sides switch the one other tab)
        assert_eq!(chord_part("right_shoulder", "popup_next", false, CAR), Some(("right_axis_right".into(), CHORD_DPAD)));
        assert_eq!(chord_part("left_shoulder", "popup_prior", false, FOOT), Some(("right_axis_left".into(), CHORD_DPAD)));
        assert_eq!(chord_part("left_shoulder", "popup_prior", true, FOOT), Some(("left_axis_left".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_left_hold", "VehicleVisualCustomization", false, CAR), Some(("dpad_left_hold".into(), UNREACHABLE)));
        assert_eq!(chord_part("dpad_left_hold", "PocketRadio", false, FOOT), Some(("right_axis_left".into(), CHORD_DPAD)));
        assert_eq!(chord_part("dpad_up", "UseConsumable", false, CAR), Some(("right_axis_up".into(), CHORD_DPAD)));
    }
}

#[test]
fn the_left_click_held_in_a_car_is_the_games() {
    use crate::scanner::DeferredLeftStickClick;
    let mut d = DeferredLeftStickClick::default();
    let mut step = |down: bool, used: bool, car: bool, now: u64| (d.update(down, used), d.hold(car, now));
    // a short click is the deferred one
    assert_eq!(step(true, false, true, 1_000), (false, false));
    assert_eq!(step(true, false, true, 1_300), (false, false));
    assert_eq!(step(false, false, true, 1_350), (true, false));
    // held: L3 from 0.4 s, and no click on its release
    assert_eq!(step(true, false, true, 2_000), (false, false));
    assert_eq!(step(true, false, true, 2_400), (false, true));
    assert_eq!(step(true, false, true, 3_000), (false, true));
    assert_eq!(step(false, false, true, 3_100), (false, false));
    // the D-pad's chord takes it: never held
    assert_eq!(step(true, false, true, 4_000), (false, false));
    assert_eq!(step(true, true, true, 4_200), (false, false));
    assert_eq!(step(true, false, true, 4_800), (false, false));
    assert_eq!(step(false, false, true, 4_900), (false, false));
    // on foot it stays the deferred click
    assert_eq!(step(true, false, false, 5_000), (false, false));
    assert_eq!(step(true, false, false, 6_000), (false, false));
    assert_eq!(step(false, false, false, 6_100), (true, false));
}

/// The parts of vrport\ui\vr_hud_hints.inkatlas (tools/controls_icons/make_hud_hints.py) the joysticks are.
const ATLAS_STICKS: &[&str] = &[
    "ls", "ls_up", "ls_down", "ls_vertical", "ls_press", "ls_left", "ls_right", "ls_horizontal", "rs", "rs_up", "rs_down",
    "rs_left", "rs_right", "rs_horizontal", "rs_vertical", "rs_press",
];
#[test]
fn every_stick_glyph_of_the_pad_atlas_is_a_joystick_of_the_ports_atlas() {
    use crate::prompts::{is_stick_part, stick_glyph};
    let mut seen = alloc::vec::Vec::new();
    for stick in ["left", "right"] {
        for rest in ["axis_up", "axis_down", "axis_left", "axis_right", "axis_updown", "axis_leftright", "axis_all", "thumb"] {
            for hold in ["", "_hold"] {
                let part = alloc::format!("{stick}_{rest}{hold}");
                assert!(is_stick_part(&part), "{part}");
                let glyph = stick_glyph(&part).unwrap_or_else(|| panic!("{part} has no joystick"));
                assert!(ATLAS_STICKS.contains(&glyph), "{part} -> {glyph}");
                assert_eq!(glyph.starts_with('l'), stick == "left", "{part} -> {glyph}");
                seen.push(glyph);
            }
        }
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), ATLAS_STICKS.len());
}
#[test]
fn the_other_pad_glyphs_are_no_sticks() {
    use crate::prompts::{is_stick_part, stick_glyph};
    for part in ["dpad_up", "dpad_left_hold", "a", "x_hold", "left_shoulder", "right_trigger", "left_trigger_hold", "back", "kb_f"] {
        assert!(!is_stick_part(part), "{part}");
        assert_eq!(stick_glyph(part), None, "{part}");
    }
}
#[test]
fn every_part_a_chord_shows_for_a_stick_has_a_joystick() {
    use crate::prompts::*;
    // what chord_part gives the D-pad, the zoom, the gadget, the dash, the crouch and the sprint: each a joystick
    let foot = Place { menu: false, mounted: false, click_sprint: false };
    let car = Place { menu: false, mounted: true, click_sprint: false };
    for (part, action, at) in [
        ("dpad_up", "", foot),
        ("dpad_left_right", "", foot),
        ("dpad_down_hold", "", car),
        ("dpad_up", "ZoomIn", foot),
        ("right_shoulder", "UseCombatGadget", foot),
        ("b", "Dodge", foot),
        ("b", "ToggleCrouch", foot),
        ("left_thumb", "ToggleSprint", foot),
    ] {
        for mirrored in [false, true] {
            let (mapped, _) = chord_part(part, action, mirrored, at).unwrap_or_else(|| panic!("{part} {action}"));
            assert!(is_stick_part(&mapped) && stick_glyph(&mapped).is_some(), "{part} {action} -> {mapped}");
        }
    }
}

// ---- CMP-01 / CMP-03 (r105): the computer pointer's freshness and the click's latch (pointer::fresh, pointer::Latch)
/// The polls of a merge at 90 Hz from `t0`: (pointing, on_screen, trigger) per poll, the answers in order.
fn pointer_run(latch: &mut crate::pointer::Latch, t0: u64, polls: &[(bool, bool, f32)]) -> std::vec::Vec<crate::pointer::Click> {
    polls.iter().enumerate().map(|(i, &(pointing, on_screen, trigger))| latch.step(pointing, on_screen, trigger, t0 + 11 * i as u64)).collect()
}
/// A latch that has seen one idle poll at `t0 - 11` (the merge was running, the trigger up).
fn pointer_idle(t0: u64) -> crate::pointer::Latch {
    let mut latch = crate::pointer::Latch::default();
    latch.step(false, false, 0.0, t0 - 11);
    latch
}
#[test]
fn pointer_is_fresh_for_150_ms_and_never_without_a_report() {
    use crate::pointer::{fresh, STALE_MS};
    assert_eq!(STALE_MS, 150);
    assert!(!fresh(0, 0) && !fresh(0, 1000), "no report counts as a pointer");
    assert!(fresh(1000, 1000) && fresh(1000, 1150), "a report does not count for 150 ms");
    assert!(!fresh(1000, 1151), "a report counts after 150 ms");
    assert!(!fresh(1000, 999), "a clock that went back keeps the pointer");
}
#[test]
fn pointer_click_begins_on_the_screen_and_ends_with_the_trigger() {
    use crate::pointer::Click;
    let mut latch = pointer_idle(5000);
    let got = pointer_run(&mut latch, 5000, &[(true, true, 0.0), (true, true, 0.5), (true, true, 0.66), (true, true, 1.0), (true, true, 0.36), (true, true, 0.35), (true, true, 0.0)]);
    let x: std::vec::Vec<bool> = got.iter().map(|c| c.x).collect();
    assert_eq!(x, [false, false, true, true, true, false, false], "press past 0.65, held past 0.35, released at 0.35");
    assert!(got.iter().all(|c| c.takes_trigger), "on the screen the trigger is the pointer's on every poll");
    assert_eq!(got[2], Click { x: true, takes_trigger: true });
}
#[test]
fn pointer_pull_that_begins_off_the_screen_never_clicks() {
    let mut latch = pointer_idle(5000);
    // pulled beside the screen, then the ray is moved onto it with the trigger still held, then held for a long time
    let mut polls = std::vec![(true, false, 0.0), (true, false, 1.0), (true, false, 1.0), (true, true, 1.0), (true, true, 0.8)];
    polls.extend(std::iter::repeat((true, true, 1.0)).take(200));
    let got = pointer_run(&mut latch, 5000, &polls);
    assert!(got.iter().all(|c| !c.x), "a pull that began off the screen clicked");
    assert!(!got[1].takes_trigger && !got[2].takes_trigger, "off the screen with no click held the trigger is the game's");
    assert!(got[3].takes_trigger, "on the screen the trigger is the pointer's even when this pull cannot click");
    // let go and pulled again on the screen: that one clicks
    let again = pointer_run(&mut latch, 5000 + 11 * polls.len() as u64, &[(true, true, 0.2), (true, true, 0.9)]);
    assert!(!again[0].x && again[1].x, "a new pull on the screen does not click");
}
#[test]
fn pointer_pull_held_from_before_the_computer_never_clicks() {
    let mut latch = pointer_idle(5000);
    // the trigger is held while no computer is in use (a shot), then the use begins with the ray on the screen
    let got = pointer_run(&mut latch, 5000, &[(false, false, 1.0), (false, false, 1.0), (true, true, 1.0), (true, true, 1.0), (true, true, 0.5)]);
    assert!(got.iter().all(|c| !c.x), "a pull from before the use clicked");
    assert!(!got[0].takes_trigger && !got[1].takes_trigger, "with no computer in use the trigger was taken");
}
#[test]
fn pointer_click_holds_when_the_ray_leaves_the_screen_and_ends_where_the_trigger_is_let_go() {
    let mut latch = pointer_idle(5000);
    let got = pointer_run(&mut latch, 5000, &[(true, true, 1.0), (true, false, 1.0), (true, false, 0.5), (true, false, 0.2), (true, false, 0.0)]);
    let x: std::vec::Vec<bool> = got.iter().map(|c| c.x).collect();
    assert_eq!(x, [true, true, true, false, false], "a drag did not hold off the screen, or did not end with the trigger");
    let takes: std::vec::Vec<bool> = got.iter().map(|c| c.takes_trigger).collect();
    assert_eq!(takes, [true, true, true, false, false], "the trigger is the pointer's while the click is held, the game's after");
}
#[test]
fn pointer_leaving_the_computer_with_the_trigger_held_releases_x_at_once() {
    let mut latch = pointer_idle(5000);
    let got = pointer_run(&mut latch, 5000, &[(true, true, 1.0), (true, true, 1.0), (false, false, 1.0), (false, false, 1.0), (false, false, 0.0), (true, true, 0.0)]);
    assert!(got[0].x && got[1].x, "the click was not held");
    assert_eq!(got[2], crate::pointer::Click { x: false, takes_trigger: false }, "the first poll after the computer is left still holds X or the trigger");
    assert!(!got[3].x && !got[3].takes_trigger && !got[4].x);
    // the same pull does not click on the next computer either
    let mut latch = pointer_idle(9000);
    let got = pointer_run(&mut latch, 9000, &[(true, true, 1.0), (false, false, 1.0), (true, true, 1.0), (true, true, 1.0)]);
    assert!(got[0].x && !got[1].x && !got[2].x && !got[3].x, "a pull that outlived its computer clicked on the next");
}
#[test]
fn pointer_gone_stale_gives_the_trigger_back_within_the_staleness_time() {
    use crate::pointer::{fresh, Latch, STALE_MS};
    // the mechanic's last report at 1000 with the ray on the screen; the merge polls every 11 ms with the trigger held
    let (stamp, mut latch) = (1000u64, Latch::default());
    latch.step(false, false, 0.0, 989);
    let mut last_taken = 0;
    let mut last_x = 0;
    for now in (1000..1400).step_by(11) {
        let click = latch.step(fresh(stamp, now), true, 1.0, now);
        if click.takes_trigger {
            last_taken = now;
        }
        if click.x {
            last_x = now;
        }
    }
    assert!(last_x >= 1000 && last_x <= stamp + STALE_MS, "X outlived the pointer: {last_x}");
    assert!(last_taken >= 1000 && last_taken <= stamp + STALE_MS, "the trigger was not the game's again within 150 ms: {last_taken}");
    // and a report taken away (the computer left: the stamp cleared) ends it on the very next poll
    let mut latch = Latch::default();
    latch.step(false, false, 0.0, 989);
    assert!(latch.step(fresh(1000, 1000), true, 1.0, 1000).x);
    assert_eq!(latch.step(fresh(0, 1011), true, 1.0, 1011), crate::pointer::Click::default());
}
#[test]
fn pointer_merge_that_was_away_does_not_click_with_a_trigger_found_held() {
    use crate::pointer::{Latch, AWAY_MS};
    // never polled before: a trigger found held on the screen is no pull
    let mut latch = Latch::default();
    assert!(!latch.step(true, true, 1.0, 7000).x && !latch.step(true, true, 1.0, 7011).x);
    // a click held, then the merge is away (a menu) for longer than AWAY_MS and comes back with the trigger still held
    let mut latch = pointer_idle(5000);
    assert!(latch.step(true, true, 1.0, 5000).x);
    let back = 5000 + AWAY_MS + 1;
    assert!(!latch.step(true, true, 1.0, back).x && !latch.step(true, true, 1.0, back + 11).x, "a trigger found held after a menu clicked");
    assert!(!latch.step(true, true, 0.0, back + 22).x && latch.step(true, true, 1.0, back + 33).x, "the next real pull does not click");
    // a short gap (a hitch) keeps a held click
    let mut latch = pointer_idle(5000);
    assert!(latch.step(true, true, 1.0, 5000).x && latch.step(true, true, 1.0, 5000 + AWAY_MS).x, "a hitch dropped the click");
}
#[test]
fn pointer_bad_trigger_values_are_no_pull() {
    let mut latch = pointer_idle(5000);
    let got = pointer_run(&mut latch, 5000, &[(true, true, NAN), (true, true, -1.0), (true, true, 0.65), (true, true, INF)]);
    assert_eq!(got.iter().map(|c| c.x).collect::<std::vec::Vec<_>>(), [false, false, false, true], "NaN, a negative travel or exactly 0.65 pressed, or a full pull did not");
    let mut latch = pointer_idle(5000);
    let got = pointer_run(&mut latch, 5000, &[(true, true, 1.0), (true, true, NAN), (true, true, 1.0)]);
    assert_eq!(got.iter().map(|c| c.x).collect::<std::vec::Vec<_>>(), [true, false, true], "NaN did not end the click");
}
#[test]
fn pointer_takes_the_trigger_and_adds_x_only_inside_its_state() {
    use crate::pointer::Latch;
    // every poll of a long pseudo-random play: X only while pointing; the trigger taken exactly while pointing and
    // (on the screen or the click held); a click only from a pull that rose on the screen while pointing
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut latch = Latch::default();
    let (mut pointing, mut on_screen, mut trigger) = (false, false, 0.0f32);
    let mut now = 10_000u64;
    let mut was_x = false;
    let mut prev: Option<(bool, f32)> = None;
    let mut clicks = 0;
    for _ in 0..200_000 {
        let r = next();
        if r % 97 == 0 {
            pointing = !pointing;
        }
        if r % 53 == 1 {
            on_screen = !on_screen;
        }
        if r % 11 == 2 {
            trigger = ((r >> 20) % 101) as f32 / 100.0;
        }
        // mostly 11 ms polls, now and then a gap longer than the away time
        let step = if r % 4099 == 3 { 1000 } else { 11 };
        now += step;
        let click = latch.step(pointing, on_screen, trigger, now);
        assert!(!click.x || pointing, "X without a computer pointed at");
        assert_eq!(click.takes_trigger, pointing && (on_screen || click.x), "the trigger's owner");
        if click.x && !was_x {
            clicks += 1;
            let (was_down, _) = prev.expect("a click on the first poll");
            assert!(step == 11 && !was_down && trigger > 0.65 && on_screen && pointing, "a click that did not begin as a pull on the screen");
        }
        if click.x {
            assert!(trigger > 0.35, "X held with the trigger let go");
        }
        was_x = click.x;
        prev = Some((latch.down, trigger));
    }
    assert!(clicks > 100, "the play made too few clicks to prove anything: {clicks}");
}
// ---- CMP-06 (r106): the cursor at the drawn picture's place (pointer::picture_cursor, window_size, screen_map and
// the generated table screen_maps::SCREEN_MAPS)
const MONITOR_D: u64 = 0x0F5B_9341_0EF7_E3F8;
fn pointer_row(path: u64, vertices: u32) -> &'static crate::pointer::ScreenMap {
    crate::pointer::screen_map(&crate::screen_maps::SCREEN_MAPS, path, vertices).expect("the row is in the table")
}
/// The picker's own record for hit uv (u, v) on a W x H window with the render scale: cursor, local.
fn pointer_picked(u: f32, v: f32, size: [f32; 2], scale: [f32; 2], mirrored: bool) -> ([f32; 2], [f32; 2]) {
    let cursor = [if mirrored { 1.0 - u } else { u } * size[0], (1.0 - v) * size[1]];
    (cursor, [cursor[0] * scale[0], cursor[1] * scale[1]])
}
#[test]
fn pointer_picture_cursor_is_the_pickers_without_a_row_and_with_an_identity_row() {
    use crate::pointer::picture_cursor;
    let (size, scale) = ([1920.0f32, 1080.0], [0.5f32, 0.5]);
    let tablet = pointer_row(0x7696_C9FE_AAB8_D54B, 4);
    assert!(tablet.same() && tablet.name == "tablet_c_neo_military", "Computer Anywhere's tablet is an identity row");
    for (u, v) in [(0.0f32, 0.0f32), (0.1234, 0.9876), (0.5, 0.5), (1.0, 1.0), (0.999_999, 0.000_001)] {
        for mirrored in [false, true] {
            let (cursor, local) = pointer_picked(u, v, size, scale, mirrored);
            for map in [None, Some(tablet)] {
                let got = picture_cursor(map, cursor, local, size, scale, mirrored);
                assert!(!got.moved, "a pick with no row, or the identity, was moved");
                assert_eq!((got.cursor[0].to_bits(), got.cursor[1].to_bits()), (cursor[0].to_bits(), cursor[1].to_bits()), "the cursor is not the picker's bit for bit");
                assert_eq!((got.local[0].to_bits(), got.local[1].to_bits()), (local[0].to_bits(), local[1].to_bits()), "the local is not the picker's bit for bit");
                assert!((got.uv[0] - u).abs() < 1e-5 && (got.uv[1] - v).abs() < 1e-5, "the hit uv read back from the cursor: {:?} for {u}, {v}", got.uv);
            }
        }
    }
}
#[test]
fn pointer_picture_cursor_is_the_drawn_pictures_place_at_the_contact() {
    use crate::pointer::picture_cursor;
    let d = pointer_row(MONITOR_D, 364);
    assert!(!d.same() && d.name == "monitor_device_d_screen_a");
    let (size, scale) = ([2560.0f32, 1080.0], [0.75f32, 0.75]);
    // a contact at the picture's place (U, V): the picker's hit uv there is ((U - a) / b), and the cursor written
    // must be (U x W, (1 - V) x H) -- the glyph under the laser's end
    for (pu, pv) in [(0.0f32, 0.0f32), (0.1, 0.9), (0.25, 0.25), (0.5, 0.5), (0.9, 0.1), (1.0, 1.0)] {
        let (u, v) = ((pu - d.u[0]) / d.u[1], (pv - d.v[0]) / d.v[1]);
        assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v), "the picture is not inside the hit shape at {pu}, {pv}");
        let (cursor, local) = pointer_picked(u, v, size, scale, false);
        let got = picture_cursor(Some(d), cursor, local, size, scale, false);
        assert!(got.moved, "the row was not applied");
        assert!((got.cursor[0] - pu * size[0]).abs() < 0.05 && (got.cursor[1] - (1.0 - pv) * size[1]).abs() < 0.05, "the cursor {:?} is not the picture's place {pu}, {pv}", got.cursor);
        assert_eq!(got.local, [got.cursor[0] * scale[0], got.cursor[1] * scale[1]], "local is not the cursor x the render scale");
    }
    // the r105 cursor stood nearer the middle than the contact: 10 % from the picture's left edge the picker's
    // cursor is right of the picture's place, 10 % from its right edge left of it; the same up and down
    let (cursor, local) = pointer_picked((0.1 - d.u[0]) / d.u[1], (0.1 - d.v[0]) / d.v[1], size, scale, false);
    let got = picture_cursor(Some(d), cursor, local, size, scale, false);
    assert!(cursor[0] > got.cursor[0] + 5.0 && cursor[1] < got.cursor[1] - 5.0, "near the left and the bottom the picker's cursor was not toward the middle");
    let (cursor, local) = pointer_picked((0.9 - d.u[0]) / d.u[1], (0.9 - d.v[0]) / d.v[1], size, scale, false);
    let got = picture_cursor(Some(d), cursor, local, size, scale, false);
    assert!(cursor[0] < got.cursor[0] - 5.0 && cursor[1] > got.cursor[1] + 5.0, "near the right and the top the picker's cursor was not toward the middle");
}
#[test]
fn pointer_picture_cursor_rests_at_the_pictures_edge_for_a_contact_beside_the_picture() {
    use crate::pointer::picture_cursor;
    let (size, scale) = ([1920.0f32, 1080.0], [1.0f32, 1.0]);
    for row in crate::screen_maps::SCREEN_MAPS.iter().filter(|m| !m.same()) {
        // the hit shape's own edges lie beside the picture: the cursor is kept at the picture's edge, inside the window
        for (u, v, want) in [(0.0f32, 0.5f32, [Some(0.0f32), None]), (1.0, 0.5, [Some(size[0]), None]), (0.5, 0.0, [None, Some(size[1])]), (0.5, 1.0, [None, Some(0.0)])] {
            let (cursor, local) = pointer_picked(u, v, size, scale, false);
            let got = picture_cursor(Some(row), cursor, local, size, scale, false);
            assert!(got.moved);
            for k in 0..2 {
                if let Some(edge) = want[k] {
                    assert_eq!(got.cursor[k], edge, "{}: the hit shape's edge ({u}, {v}) is not written at the picture's edge", row.name);
                }
                assert!(got.cursor[k] >= 0.0 && got.cursor[k] <= size[k], "{}: the cursor left the window", row.name);
            }
        }
    }
}
#[test]
fn pointer_picture_cursor_for_a_ray_from_behind_maps_the_unmirrored_u() {
    use crate::pointer::picture_cursor;
    let d = pointer_row(MONITOR_D, 364);
    let (size, scale) = ([2000.0f32, 1000.0], [1.0f32, 1.0]);
    for (u, v) in [(0.1f32, 0.2f32), (0.5, 0.5), (0.8, 0.9)] {
        let (front, front_local) = pointer_picked(u, v, size, scale, false);
        let (back, back_local) = pointer_picked(u, v, size, scale, true);
        let a = picture_cursor(Some(d), front, front_local, size, scale, false);
        let b = picture_cursor(Some(d), back, back_local, size, scale, true);
        assert!(a.moved && b.moved);
        assert!((a.uv[0] - b.uv[0]).abs() < 1e-5 && (a.uv[0] - u).abs() < 1e-5, "the hit u read from a mirrored cursor is not the unmirrored one");
        assert!((b.cursor[0] - (size[0] - a.cursor[0])).abs() < 0.01, "the mirrored cursor is not the mirror of the picture's place: {} against {}", b.cursor[0], a.cursor[0]);
        assert!((b.cursor[1] - a.cursor[1]).abs() < 1e-3, "the mirror changed the cursor's Y");
    }
}
#[test]
fn pointer_picture_cursor_leaves_a_pick_alone_when_its_numbers_do_not_hold_together() {
    use crate::pointer::{picture_cursor, ScreenMap};
    let d = pointer_row(MONITOR_D, 364);
    let (size, scale) = ([1920.0f32, 1080.0], [0.5f32, 0.5]);
    let (cursor, local) = pointer_picked(0.3, 0.6, size, scale, false);
    let bad_row = ScreenMap { u: [NAN, 1.0], ..*d };
    let cases: [(Option<&ScreenMap>, [f32; 2], [f32; 2], [f32; 2], [f32; 2], &str); 10] = [
        (Some(d), cursor, local, [0.0, 0.0], scale, "no window size"),
        (Some(d), cursor, local, [NAN, 1080.0], scale, "a NaN size"),
        (Some(d), cursor, local, [1920.0, -5.0], scale, "a negative size"),
        (Some(d), [NAN, cursor[1]], local, size, scale, "a NaN cursor"),
        (Some(d), [size[0] + 40.0, cursor[1]], local, size, scale, "a cursor right of the window"),
        (Some(d), [cursor[0], -3.0], local, size, scale, "a cursor above the window"),
        (Some(d), cursor, [local[0] + 1.0, local[1]], size, scale, "a local that is not cursor x scale"),
        (Some(d), cursor, local, size, [0.0, 0.5], "a zero render scale"),
        (Some(d), cursor, local, size, [NAN, 0.5], "a NaN render scale"),
        (Some(&bad_row), cursor, local, size, scale, "a NaN in the row"),
    ];
    for (map, c, l, sz, sc, what) in cases {
        let got = picture_cursor(map, c, l, sz, sc, false);
        assert!(!got.moved, "{what}: the cursor was moved");
        assert_eq!((got.cursor[0].to_bits(), got.cursor[1].to_bits(), got.local[0].to_bits(), got.local[1].to_bits()), (c[0].to_bits(), c[1].to_bits(), l[0].to_bits(), l[1].to_bits()), "{what}: the pick was changed");
    }
    assert!(picture_cursor(Some(d), cursor, local, size, scale, false).moved, "the sound pick itself was not moved");
}
#[test]
fn pointer_window_size_is_the_pickers_whole_numbers_and_its_4k_cap() {
    use crate::pointer::window_size;
    assert_eq!(window_size(1920.0, 1080.0), [1920.0, 1080.0]);
    assert_eq!(window_size(1920.9, 1080.2), [1920.0, 1080.0], "the sides are truncated");
    assert_eq!(window_size(3840.0, 2160.0), [3840.0, 2160.0], "exactly 4K is not brought down");
    assert_eq!(window_size(7680.0, 4320.0), [3840.0, 2160.0]);
    assert_eq!(window_size(5000.0, 1000.0), [3840.0, 768.0], "too wide: both sides by 3840 / W");
    assert_eq!(window_size(1000.0, 4000.0), [540.0, 2160.0], "too high: both sides by 2160 / H");
    for (w, h) in [(0.0f32, 1080.0f32), (1920.0, 0.0), (-1920.0, 1080.0), (NAN, 1080.0), (1920.0, INF), (0.5, 0.5)] {
        assert_eq!(window_size(w, h), [0.0, 0.0], "{w} x {h} is no window");
    }
}
#[test]
fn pointer_screen_map_needs_the_path_and_the_hit_shapes_vertex_count() {
    use crate::pointer::screen_map;
    let table = &crate::screen_maps::SCREEN_MAPS;
    assert_eq!(screen_map(table, MONITOR_D, 364).map(|m| m.name), Some("monitor_device_d_screen_a"));
    assert!(screen_map(table, MONITOR_D, 363).is_none() && screen_map(table, MONITOR_D, 4).is_none(), "another hit shape under the same path got the row");
    assert!(screen_map(table, MONITOR_D + 1, 364).is_none(), "another mesh with the same vertex count got the row");
    assert!(screen_map(table, 0, 364).is_none() && screen_map(table, MONITOR_D, 0).is_none() && screen_map(table, 0, 0).is_none(), "no path or no hit shape got a row");
    // the path is the game's hash of the mesh's depot path: FNV-1a 64
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in "base\\environment\\decoration\\electronics\\devices\\monitor_device\\monitor_device_d_screen_a.mesh".bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    assert_eq!(h, MONITOR_D, "the row's path is not the hash of the mesh's path");
}
#[test]
fn pointer_screen_maps_table_is_sound() {
    let table = &crate::screen_maps::SCREEN_MAPS;
    let mut moving = std::vec::Vec::new();
    for (i, m) in table.iter().enumerate() {
        assert!(m.path != 0 && m.vertices > 0 && !m.name.is_empty(), "row {i} has no path, hit shape or name");
        assert!(table.iter().filter(|o| o.path == m.path).count() == 1, "{}: its path is in two rows", m.name);
        assert!(m.u.iter().chain(m.v.iter()).all(|k| k.is_finite()) && m.corners.iter().flatten().all(|k| k.is_finite()), "{}: a number is not finite", m.name);
        if !m.same() {
            moving.push(m.name);
            // the picture inside the hit shape: both edges of the picture are met inside the hit uv's 0..1, and the
            // line is within a tenth of the identity (what was measured: 3 to 10 %)
            for (a, b) in [(m.u[0], m.u[1]), (m.v[0], m.v[1])] {
                assert!(b > 1.0 && b < 1.2 && a < 0.0 && a > -0.1, "{}: the line {a} + {b} x is not a picture inside its hit shape", m.name);
                assert!((0.0 - a) / b >= 0.0 && (1.0 - a) / b <= 1.0, "{}: the picture's edge is outside the hit shape", m.name);
            }
        }
    }
    moving.sort_unstable();
    assert_eq!(moving, ["monitor_device_c_screen_a", "monitor_device_d_screen_a", "monitor_device_e_screen_a"], "the rows that move the cursor are not the three monitors measured");
}
#[test]
fn pointer_picture_cursor_stays_in_the_window_and_in_order_on_every_row() {
    use crate::pointer::picture_cursor;
    let (size, scale) = ([1920.0f32, 1080.0], [0.5f32, 0.5]);
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f32 / (1u64 << 53) as f32
    };
    for row in crate::screen_maps::SCREEN_MAPS.iter() {
        let mut last: Option<([f32; 2], [f32; 2])> = None;
        for _ in 0..400 {
            let (u, v) = (next(), next());
            let (cursor, local) = pointer_picked(u, v, size, scale, false);
            let got = picture_cursor(Some(row), cursor, local, size, scale, false);
            assert_eq!(got.moved, !row.same(), "{}", row.name);
            assert!(got.cursor[0] >= 0.0 && got.cursor[0] <= size[0] && got.cursor[1] >= 0.0 && got.cursor[1] <= size[1], "{}: the cursor left the window", row.name);
            // further right on the hit shape is never further left on the picture, further up never further down
            if let Some((was_uv, was)) = last {
                assert!((u >= was_uv[0]) == (got.cursor[0] >= was[0]) || got.cursor[0] == was[0], "{}: the order across is lost", row.name);
                assert!((v >= was_uv[1]) == (got.cursor[1] <= was[1]) || got.cursor[1] == was[1], "{}: the order up and down is lost", row.name);
            }
            last = Some(([u, v], got.cursor));
        }
    }
}
