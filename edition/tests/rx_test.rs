fn medication(i:u16)->&'static Model{data::MODELS.iter().find(|m|drug(m)==i).unwrap()}
fn reset_rx(){COUNT.set(2);BITES.set(0);AT.set(ZERO);HAND.set(ZERO);FLYING.set(false);REFUSE.set(false)}
fn open_rx(i:u16)->State{
    reset_rx();
    let m=medication(i);
    let mut s=new(m,42,FOOD);
    let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
    assert_eq!(fixed_side(m),Some(0));assert!(locked(h));
    let cap=strip(m).unwrap();
    HAND.set(touch_point(cap));
    offhand_frame(&mut s,&(),0.,true,0.05,false);
    assert_eq!(s.second.as_ref().unwrap().part.mask,cap.bits);
    assert_eq!(s.held[0].as_ref().unwrap().glass.mask & cap.bits,0);
    offhand_frame(&mut s,&(),0.,false,0.05,false);
    assert!(s.second.is_none());assert_eq!(COUNT.get(),2);
    s
}
#[test]fn specific_medication_records_only(){
    for (r,i) in [/*records*/]{
        assert_eq!(wheel_kind(r,1),7);assert_eq!(wheel_kind(r,0),0);
        assert_eq!(med_id(r),i);assert_eq!(drug(data::food_draw(r,1)),i)
    }
    assert_eq!(wheel_kind(123,1),1);
    assert_eq!(wheel_kind(456,2),2);
    assert_eq!(med_id(0),0)
}
#[test]fn nozzle_must_be_near_before_trigger_press(){
 for i in [217,219,220]{
    reset_rx();let m=medication(i);let mut s=new(m,42,FOOD);s.held.swap(0,1);
    let h=s.held[1].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
    assert_eq!(fixed_side(m),Some(1));
    let step=|s:&mut State,t|held_frame(s,&(),1,t,false,0.08,false);
    step(&mut s,0.);step(&mut s,1.);
    AT.set(sub(mouth_world().unwrap(),snack_point(m,0).unwrap()));
    step(&mut s,1.);for _ in 0..18{step(&mut s,0.)}
    assert_eq!(BITES.get(),0);step(&mut s,1.);step(&mut s,1.);step(&mut s,0.);step(&mut s,1.);
    assert_eq!(BITES.get(),1);assert!(s.held[1].as_ref().unwrap().done);
    AT.set(ZERO);for t in [0.,1.,0.]{step(&mut s,t)}
    assert!(s.held[1].is_none());assert_eq!(COUNT.get(),1);
 }
}
#[test]fn medication_pills_and_nugs_must_leave_the_package(){
 for i in [218,221,223,224,225]{
  let mut s=open_rx(i);let m=medication(i);
  let total=if i==221{3}else{1};
  for k in 0..total{
    AT.set(ZERO);let a=rx_pick(m,k).unwrap();
    HAND.set(touch_point(a));bite(&mut s,&(),0);assert_eq!(COUNT.get(),2);
    for g in [false,true]{offhand_frame(&mut s,&(),0.,g,0.04,false);}
    let h=s.held[0].as_ref().unwrap();assert!(h.portion);assert_eq!(h.glass.mask & a.bits,0);
    assert_eq!(s.second.as_ref().unwrap().part.mask,a.bits);
    for _ in 0..14{offhand_frame(&mut s,&(),0.,false,0.08,false);}
    AT.set(sub(mouth_world().unwrap(),touch_point(a)));
    for _ in 0..12{offhand_frame(&mut s,&(),0.,false,0.08,false);}
    assert!(s.second.is_none());assert_eq!(s.held[0].as_ref().unwrap().done,k+1==total);
    if k+1<total{assert_eq!(BITES.get(),1);assert!(!LAST.get())}
  }
  assert_eq!(COUNT.get(),1);assert!(LAST.get());assert_eq!(BITES.get(),if total==3{2}else{1});
 }
}
#[test]fn kit_and_needle_have_independent_lifetimes(){
 let mut s=open_rx(226);let a=accessory(medication(226)).unwrap();
 HAND.set(touch_point(a));offhand_frame(&mut s,&(),0.,true,0.04,false);
 assert!(s.second.is_none());
 let h=s.held[0].as_mut().unwrap();assert!(!stocked(h));assert_eq!(h.glass.mask&a.bits,0);
 h.path=Some(smoke_toss::Path);throw(&mut s,&(),0);
 let dose=s.held[1].as_ref().unwrap();assert_eq!(held_side(dose),Some(1));assert!(dose.syringe&&stocked(dose));
 assert_eq!(dose.glass.mask,a.bits);s.clock+=0.4;
 held_frame(&mut s,&(),1,0.,false,0.01,false);
 held_frame(&mut s,&(),1,1.,false,0.01,false);assert_eq!(BITES.get(),0);
 let q=[-0.7071067811865476,0.,0.,0.7071067811865476];
 let tip=qrot(q,[0.,-0.010,0.010]);
 s.held[1].as_mut().unwrap().local=Some((ZERO,q));
 for y in [0.24,0.151,0.151,0.151]{
   AT.set(sub([0.,y,1.22],tip));
   held_frame(&mut s,&(),1,1.,false,0.01,false);
 }
 let dose=s.held[1].as_ref().unwrap();assert!(dose.done);assert_eq!(dose.glass.mask,a.bits);
 assert_eq!(BITES.get(),1);assert_eq!(COUNT.get(),1);
}
#[test]fn hose_has_no_gaps_as_controller_distance_changes(){
 for x in [-1.,-0.5,0.,0.001,0.1,0.35,0.7,1.24]{for y in [-0.2,0.,0.7]{for z in [-0.9,0.,0.15,0.48]{
   let a=[0.17,0.1,0.7];let b=add(a,[x,y,z]);let c=hose_curve(a,b,[1.,0.,0.]);
   assert_eq!(c[0],a);assert_eq!(c[SECTIONS],b);
   for i in 0..SECTIONS{
     let d=sub(c[i+1],c[i]);let end=qrot(hose_orientation(d),[0.,0.,hose_len(d)]);
     assert!(hose_len(sub(d,end))<1e-6);
   }
 }}}
}
#[test]fn keg_requires_three_distinct_presses_and_redocks_on_drop(){
 reset_rx();let m=data::MODELS.iter().find(|m|keg(m)).unwrap();let mut s=new(m,42,3);
 assert_eq!(fixed_side(m),Some(0));
 let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
 for t in [0.,1.]{assert!(tap_frame(&mut s,&(),t,false))}
 assert_eq!(s.tap.as_ref().unwrap().spans.len(),SECTIONS);
 AT.set(sub(mouth_world().unwrap(),[0.107,-0.049,0.159]));tap_frame(&mut s,&(),1.,false);
 assert_eq!(BITES.get(),0);
 for n in 1..=3{
    for t in [0.,1.,1.,1.]{tap_frame(&mut s,&(),t,false);}
    assert_eq!(s.held[0].as_ref().unwrap().bites,n);assert_eq!(COUNT.get(),if n==3{1}else{2});
 }
 let h=s.held[0].as_mut().unwrap();assert!(h.done);h.path=Some(smoke_toss::Path);
 throw(&mut s,&(),0);assert!(s.tap.is_none());assert_eq!(s.dropped[0].held.glass.mask,!KEG_LINK);
}
