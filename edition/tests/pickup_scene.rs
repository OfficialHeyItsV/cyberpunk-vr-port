#![allow(dead_code)]
use std::cell::Cell;
#[derive(Clone)]
struct Handle {
    instance: usize,
}
const PL: Handle = Handle { instance: 11 };
thread_local! {
    static STOCK:Cell<i32>=Cell::new(5);
    static REPLY:Cell<i32>=Cell::new(1);
    static LIVE:Cell<bool>=Cell::new(true);
    static CHANGED:Cell<bool>=Cell::new(false);
    static SENT:Cell<usize>=Cell::new(0);
    static DRAWN:Cell<Vec<usize>>=const{Cell::new(Vec::new())};
    static LOOK:Cell<u64>=Cell::new(0);
    static PROMPT:Cell<(Option<u64>,bool)>=Cell::new((None,false));
}
mod consume {
    use super::*;
    const FOOD: i32 = 1;
    const ALCOHOL: i32 = 3;
    enum A<'a> {
        H(&'a Handle),
        I([u64; 2]),
    }
    fn item(id: &[u64; 2]) -> A<'_> {
        A::I(*id)
    }
    fn script_num(name: &str, a: &[A]) -> Option<f64> {
        assert_eq!(name, "VRConPull");
        assert!(matches!(
            a,
            [
                A::H(Handle { instance: 11 }),
                A::H(Handle { instance: 52 }),
                A::I([78, 101])
            ]
        ));
        SENT.set(SENT.get() + 1);
        Some(REPLY.get() as f64)
    }
    fn with<T>(_: &Handle, f: impl FnOnce(&mut ()) -> T) -> T {
        f(&mut ())
    }
    fn stock(_: &Handle, _: &[u64; 2]) -> Option<i32> {
        Some(STOCK.get())
    }
    fn blocked() -> bool {
        false
    }
    fn there(_: &mut ()) -> bool {
        true
    }
    pub(super) fn kind_of(_: &[u64; 2]) -> i32 {
        2
    }
    fn catch_free(_: &mut (), _: &Handle, _: &[u64; 2], _: usize) -> bool {
        true
    }
    fn catch_in_hand(_: &mut (), _: &Handle, id: [u64; 2], kind: i32, side: usize) -> bool {
        assert_eq!(id, [78, 101]);
        assert_eq!(kind, 2);
        let mut v = DRAWN.take();
        v.push(side);
        DRAWN.set(v);
        true
    }
    /*callbacks*/
}

mod reach {
    use super::*;
    type V3 = [f64; 3];
    type Q = [f64; 4];
    const SNUB: f64 = 0.5;
    macro_rules! log {
        ($($tt:tt)*) => {};
    }
    #[derive(Clone, Copy)]
    struct Edible {
        item: [u8; 16],
    }
    #[derive(Clone)]
    struct Thing {
        id: u64,
        entity: Handle,
        item: bool,
        edible: Option<Edible>,
    }
    #[derive(Default)]
    struct World {
        target: Option<()>,
        time: f64,
        eating: Option<Eating>,
        uses: u32,
        edible: std::collections::HashMap<u64, Edible>,
        snubbed: std::collections::HashMap<u64, f64>,
    }
    fn food() -> Edible {
        let mut item = [0; 16];
        item[0] = 78;
        item[8] = 101;
        Edible { item }
    }
    fn edible_of(_: &Handle) -> Option<Option<Edible>> {
        Some((!CHANGED.get()).then_some(food()))
    }
    fn placed_now(_: &Thing) -> Option<(V3, Q)> {
        Some(([1., 2., 3.], [0., 0., 0., 1.]))
    }
    fn place(_: &Handle, p: V3, _: Q) {
        assert_eq!(p, [1., 2., 3.])
    }
    fn alive(_: &Handle) -> bool {
        LIVE.get()
    }
    fn detach(_: &Handle) {
        panic!("never attach the original")
    }
    fn haptic(_: usize) {
        panic!("legacy haptic")
    }
    fn aim(_: &mut World, _: Option<V3>) {}
    fn where_of(_: &Thing) -> Option<V3> {
        Some([0.; 3])
    }
    fn offers() -> (Option<u64>, bool) {
        PROMPT.get()
    }
    fn looking(_: &Handle) -> Option<(Handle, u64)> {
        Some((PL, LOOK.get()))
    }
    fn use_(w: &mut World) {
        w.uses += 1
    }
    /*arrival*/
    fn arrival(side: usize) -> World {
        let mut w = World::default();
        let t = Thing {
            id: 42,
            entity: Handle { instance: 52 },
            item: true,
            edible: Some(food()),
        };
        hold_food(&mut w, &PL, side, &t, None);
        w
    }
    #[test]
    fn delayed_credit_after_drop_disappears_equips_only_once() {
        let mut w = arrival(2);
        LIVE.set(false);
        for i in 1..90 {
            w.time = i as f64 / 90.;
            eat_frame(&mut w, &PL);
        }
        assert_eq!(SENT.get(), 1);
        assert!(DRAWN.take().is_empty());
        STOCK.set(6);
        for _ in 0..5 {
            eat_frame(&mut w, &PL);
        }
        assert_eq!(w.uses, 0);
        assert_eq!(DRAWN.take(), [1]);
        assert!(w.eating.is_none());
    }
    #[test]
    fn wrong_owner_and_unidentified_hub_are_never_pressed() {
        REPLY.set(0);
        let mut w = arrival(1);
        for prompt in [(Some(98), true), (Some(98), false), (None, true)] {
            PROMPT.set(prompt);
            eat_frame(&mut w, &PL);
        }
        assert_eq!(w.uses, 0);
        LOOK.set(42);
        for _ in 0..10 {
            eat_frame(&mut w, &PL);
        }
        assert_eq!(w.uses, 1);
        STOCK.set(8);
        eat_frame(&mut w, &PL);
        assert_eq!(DRAWN.take(), [0]);
        assert_eq!(SENT.get(), 1);
    }
    #[test]
    fn cancelled_and_denied_acquisition_cannot_consume_preowned_item() {
        CHANGED.set(true);
        let stale = arrival(1);
        assert!(stale.eating.is_none());
        assert_eq!(SENT.get(), 0);
        CHANGED.set(false);
        REPLY.set(-1);
        let w = arrival(1);
        assert!(w.eating.is_none());
        assert_eq!(w.uses, 0);
        assert!(DRAWN.take().is_empty());
    }
    #[test]
    fn no_confirmed_prompt_restores_item_without_using_input() {
        REPLY.set(0);
        let mut w = arrival(2);
        w.time = 0.56;
        PROMPT.set((Some(42), false));
        eat_frame(&mut w, &PL);
        assert_eq!(w.uses, 0);
        assert!(w.eating.is_none());
    }
    #[test]
    fn stale_receipts_never_cross_worlds_or_accept_late_stock() {
        let mut a = arrival(1);
        let mut b = arrival(1);
        a.time = 1.6;
        STOCK.set(6);
        eat_frame(&mut a, &PL);
        eat_frame(&mut b, &Handle { instance: 12 });
        assert!(a.eating.is_none() && b.eating.is_none());
        assert!(DRAWN.take().is_empty());
    }
}
