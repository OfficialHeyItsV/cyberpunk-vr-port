//! Keep a confirmed VR Flash and Thunderclap jump under player control.
//! MeleeLeap ends around the apex. Both the base game and Takedown System
//! can claim the descent independently, after that state has already exited.
use super::{entity_id, melee_trace_on, psm_bool, Call, Handle, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Flight {
    player: u64,
    start: Instant,
    airborne: bool,
    landed: Option<Instant>,
}

// A single local player. Never store engine handles or call into the VM under
// the lock. Expiry only covers missing ground updates and interrupted loads.
static FLIGHT: Mutex<Option<Flight>> = Mutex::new(None);

impl Flight {
    fn expired(self, now: Instant) -> bool {
        // The interaction component can offer the same automatic action
        // again on the first grounded frames. Cover that retry only until
        // the next takeoff. Explicit actions never pass through this gate.
        if let Some(at) = self.landed {
            return now.saturating_duration_since(at) >= Duration::from_millis(250);
        }
        let limit = if self.airborne {
            Duration::from_secs(5)
        } else {
            Duration::from_millis(850)
        };
        now.saturating_duration_since(self.start) >= limit
    }

    fn sample(&mut self, player: u64, grounded: bool, now: Instant) -> bool {
        if self.player != player || self.expired(now) {
            return false;
        }
        if let Some(at) = self.landed {
            // PSM can pulse false again for a frame between adjustment and
            // foot contact, even at zero vertical speed. Ignore that bounce,
            // without renewing the deadline on each subsequent contact.
            return grounded || now.saturating_duration_since(at) < Duration::from_millis(65);
        }
        if self.airborne && grounded {
            self.landed = Some(now);
        }
        self.airborne |= !grounded;
        true
    }
}

pub(super) fn start(player: u64) {
    *FLIGHT.lock().unwrap_or_else(|p| p.into_inner()) = Some(Flight {
        player,
        start: Instant::now(),
        airborne: false,
        landed: None,
    });
    if melee_trace_on() {
        cvr_host::log!("[flash] controlling descent\n");
    }
}

pub(super) fn clear() {
    *FLIGHT.lock().unwrap_or_else(|p| p.into_inner()) = None;
}

pub(super) fn tick(player: &Handle) {
    let Some(flight) = *FLIGHT.lock().unwrap_or_else(|p| p.into_inner()) else {
        return;
    };
    let id = entity_id(player);
    let grounded = psm_bool(player, "IsOnGround");
    let now = Instant::now();
    let mut state = FLIGHT.lock().unwrap_or_else(|p| p.into_inner());
    let Some(current) = state.as_mut() else {
        return;
    };
    if current.start != flight.start || current.sample(id, grounded, now) {
        return;
    }
    *state = None;
    drop(state);
    if melee_trace_on() {
        let elapsed = now.saturating_duration_since(flight.start).as_secs_f32();
        cvr_host::log!(
            "[flash] descent finished after {elapsed:.3}s ground={grounded} airborne={}\n",
            flight.airborne
        );
    }
}

fn active(include_retry: bool) -> bool {
    FLIGHT
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .is_some_and(|f| (include_retry || f.landed.is_none()) && !f.expired(Instant::now()))
}

// This helper queues the proximity-triggered LeapToTarget and spends its RPG
// action together. Leave the generic takedown and finisher queues untouched.
pub(super) fn auto_drop(call: &mut Call) {
    if active(true) {
        call.skip();
        if melee_trace_on() {
            cvr_host::log!("[flash] skipped automatic aerial takedown\n");
        }
    }
}

fn manual_mode(mode: i32) -> Option<i32> {
    // XnTkAboveMode: Automatic = 0, WithKey = 1, HoldKey = 2.
    (mode == 0).then_some(1)
}

// The optional mod re-reads AboveMode before accepting an automatic offer.
// Keep actual key presses and user-selected hold mode. Never write settings.
pub(in crate::mechanics) fn above_mode(call: &mut Call) {
    if !active(false) {
        return;
    }
    let Some((p, ty)) = call.result() else { return };
    // SAFETY: After hook, verified Int32 return slot owned by this invocation.
    if ty.name().text() == "Int32" && ty.size() == 4 {
        if let Some(mode) = manual_mode(unsafe { p.cast::<i32>().read_unaligned() }) {
            call.set_result_from(std::ptr::from_ref(&mode).cast());
            if melee_trace_on() {
                cvr_host::log!("[flash] aerial offer requires manual input\n");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn launch() -> Flight {
        Flight {
            player: 42,
            start: Instant::now(),
            airborne: false,
            landed: None,
        }
    }

    #[test]
    fn descent_covers_the_grounded_retry_then_expires() {
        let mut f = launch();
        let t = f.start;
        assert!(f.sample(42, true, t));
        assert!(f.sample(42, false, t + Duration::from_millis(90)));
        assert!(f.sample(42, false, t + Duration::from_millis(620)));
        assert!(f.sample(42, true, t + Duration::from_millis(690)));
        assert!(f.sample(42, true, t + Duration::from_millis(735)));
        assert!(!f.sample(42, true, t + Duration::from_millis(940)));
    }

    #[test]
    fn ignore_a_contact_bounce_but_release_on_a_fresh_takeoff() {
        let mut f = launch();
        let t = f.start;
        assert!(f.sample(42, false, t));
        assert!(f.sample(42, true, t + Duration::from_millis(460)));
        assert!(f.sample(42, false, t + Duration::from_millis(476)));
        assert!(f.sample(42, true, t + Duration::from_millis(492)));
        assert!(!f.sample(42, false, t + Duration::from_millis(525)));
        assert!(f.expired(t + Duration::from_millis(710)));
    }

    #[test]
    fn interrupted_and_stale_flights_expire() {
        let mut f = launch();
        let t = f.start;
        assert!(!f.sample(43, false, t));
        assert!(!f.sample(42, true, t + Duration::from_secs(1)));
        assert!(f.sample(42, false, t));
        assert!(f.sample(42, false, t + Duration::from_secs(3)));
        assert!(!f.sample(42, false, t + Duration::from_secs(5)));
    }

    #[test]
    fn only_automatic_offers_become_manual() {
        assert_eq!(manual_mode(0), Some(1));
        for mode in [1, 2, -1, 3] {
            assert_eq!(manual_mode(mode), None);
        }
    }
}
