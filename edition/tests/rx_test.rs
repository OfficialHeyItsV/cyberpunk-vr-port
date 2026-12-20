fn medication(i:u16)->&'static Model{data::MODELS.iter().find(|m|drug(m)==i).unwrap()}
fn reset_rx(){AT_LEFT.set(ZERO);COUNT.set(2);BITES.set(0);AT.set(ZERO);HAND.set(ZERO);FLYING.set(false);REFUSE.set(false)}
fn open_rx(i:u16)->State{
    reset_rx();
    let m=medication(i);
    let mut s=new(m,42,FOOD);
    let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
    assert_eq!(fixed_side(m),Some(0));assert!(locked(h));
    let cap=strip(m).unwrap();
    HAND.set(touch_point(cap));
    buttons(&mut s,0.,0.,false,0.05);buttons(&mut s,0.,1.,false,0.05);
    assert_eq!(s.second.as_ref().unwrap().part.mask,cap.bits);
    assert_eq!(s.held[0].as_ref().unwrap().glass.mask & cap.bits,0);
    buttons(&mut s,0.,0.,false,0.05);
    assert!(s.second.is_some() && !FLYING.get());
    buttons(&mut s,0.,1.,false,0.05);
    assert!(s.second.is_some());
    buttons(&mut s,0.,0.,false,0.05);
    assert!(s.second.is_none() && FLYING.get());assert_eq!(COUNT.get(),2);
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
#[test]fn three_pouch_outlets_require_a_committed_opening(){
 for (i,mask,clip) in [(59,1,"twist_open"),(163,3,"plastic_tear"),(172,3,"plastic_tear")] {
  reset_rx();
  let m=data::MODELS.iter().find(|m|pose_number(m)==i).unwrap();
  let mut s=new(m,42,FOOD);s.held.swap(0,1);
  let a=accessory(m).unwrap();
  assert_eq!(a.bits,mask);assert!(hand_fit(m,mask,0,1,false).is_some());
  assert_eq!(opening_clip(m).unwrap(),format!("VRConsume/{clip}.wav"));
  let h=s.held[1].as_mut().unwrap();
  assert!(locked(h));assert_eq!(h.glass.mask & mask,mask);
  h.local=Some((ZERO,Q0));h.path=None;
  let tip=snack_point(m,0).unwrap();
  assert!(super::belt::dist(tip,touch_point(a))<0.018);
  bite(&mut s,&(),1);assert_eq!(BITES.get(),0);
  HAND.set(touch_point(a));
  for t in [0.,1.,0.,1.,0.]{buttons(&mut s,t,0.,false,0.03);}
  assert!(s.second.is_none());
  for j in 0..=3 {
   let h=s.held[1].as_mut().unwrap();dress(h);
   assert!(!locked(h));assert_eq!(h.glass.mask & mask,0);
   assert_eq!(h.bites,j);assert_eq!(h.done,j==3);
   if j<3 {bite(&mut s,&(),1);}
  }
  assert_eq!(BITES.get(),1);
 }
}
#[test]fn inhaled_meds_cue_only_on_success_without_a_heal_charge(){
 for i in [217,219,220] {
  for refused in [true,false] {
   reset_rx();HEAL_FX.set(0);INHALER_SOUND.set(0);DEFAULT_FOOD_SOUNDS.set(0);USES.set(0);
   let mut s=new(medication(i),42,FOOD);
   REFUSE.set(refused);
   bite(&mut s,&(),0);bite(&mut s,&(),0);
   assert_eq!(HEAL_FX.get(),usize::from(!refused));assert_eq!(INHALER_SOUND.get(),HEAL_FX.get());
   assert_eq!(USES.get(),0);assert_eq!(DEFAULT_FOOD_SOUNDS.get(),0);
   assert_eq!(COUNT.get(),if refused{2}else{1});
  }
 }
 reset_rx();
}
#[test]fn nozzle_must_be_near_before_trigger_press(){
 for i in [217,219,220]{
    reset_rx();HEAL_FX.set(0);INHALER_SOUND.set(0);let m=medication(i);let mut s=new(m,42,FOOD);s.held.swap(0,1);
    let h=s.held[1].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
    assert_eq!(fixed_side(m),Some(1));
    let step=|s:&mut State,t|held_frame(s,&(),1,t,false,0.08,false);
    step(&mut s,0.);step(&mut s,1.);
    AT.set(sub(mouth_world().unwrap(),snack_point(m,0).unwrap()));
    step(&mut s,1.);for _ in 0..18{step(&mut s,0.)}
    assert_eq!(BITES.get(),0);assert_eq!(INHALER_SOUND.get(),0);assert_eq!(HEAL_FX.get(),0);
    step(&mut s,1.);step(&mut s,1.);step(&mut s,0.);step(&mut s,1.);
    assert_eq!(INHALER_SOUND.get(),1);assert_eq!(HEAL_FX.get(),1);
    assert_eq!(BITES.get(),1);assert!(s.held[1].as_ref().unwrap().done);
    AT.set(ZERO);for t in [0.,1.,0.]{step(&mut s,t)}
    assert!(s.held[1].is_some());held_frame(&mut s,&(),1,0.,true,0.01,false);assert!(s.held[1].is_none());assert_eq!(COUNT.get(),1);
 }
}
#[test]fn medication_pills_and_nugs_must_leave_the_package(){
 for i in [218,221,223,224,225]{
  let mut s=open_rx(i);let m=medication(i);
  let total=if i==221{3}else{1};
  for k in 0..total{
    AT.set(ZERO);let a=rx_pick(m,k).unwrap();
    HAND.set(touch_point(a));bite(&mut s,&(),0);assert_eq!(COUNT.get(),if k==0{2}else{1});
    for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.04);}
    let h=s.held[0].as_ref().unwrap();assert!(h.portion);assert_eq!(h.glass.mask & a.bits,0);
    assert_eq!(s.second.as_ref().unwrap().part.mask,a.bits);
    for _ in 0..14{buttons(&mut s,0.,0.,false,0.08);}
    let (p,q)=s.second.as_ref().unwrap().local.unwrap();
    AT.set(sub(mouth_world().unwrap(),add(p,qrot(q,mul(add(a.min,a.max),0.5)))));
    for _ in 0..12{buttons(&mut s,0.,0.,false,0.08);}
    assert!(s.second.is_none());assert_eq!(s.held[0].as_ref().unwrap().done,k+1==total);
    if k+1<total{assert_eq!(BITES.get(),1);assert!(LAST.get());assert_eq!(COUNT.get(),1)}
  }
  assert_eq!(COUNT.get(),1);assert!(LAST.get());assert_eq!(BITES.get(),1);
 }
}
#[test]fn kit_and_needle_have_independent_lifetimes(){
 let mut s=open_rx(226);let a=accessory(medication(226)).unwrap();
 HAND.set(touch_point(a));buttons(&mut s,0.,1.,false,0.04);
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
#[test]
fn attached_nozzle_stows_with_unspent_keg_on_either_shoulder() {
    let m=data::MODELS.iter().find(|m|keg(m)).unwrap();
    for sign in [-1.,1.] {
        for bites in 0..=3 {
            reset_rx();
            let mut s=new(m,42,3);
            let h=s.held[0].as_mut().unwrap();
            h.local=Some((ZERO,Q0));
            h.path=None;
            assert!(tap_frame(&mut s,&(),0.,false));
            assert!(s.tap.is_some() && s.held[0].as_ref().unwrap().portion);
            s.held[0].as_mut().unwrap().bites=bites;
            let pose=Some(([sign*0.22,-0.18,-0.07],[0.,1.,0.]));
            CUES.set([0;2]);
            let stock=COUNT.get();
            for _ in 0..10 {assert!(!backpack_frame(&mut s,0,pose,false));}
            assert_eq!(CUES.get()[0],if bites==0 {1} else {0});
            assert_eq!(backpack_frame(&mut s,0,pose,true),bites==0);
            assert_eq!(s.held[0].is_none(),bites==0);
            assert_eq!(s.tap.is_none(),bites==0);
            assert_eq!(COUNT.get(),stock);
        }
    }
}

#[test]fn keg_requires_three_distinct_presses_and_redocks_on_drop(){
 reset_rx();let m=data::MODELS.iter().find(|m|keg(m)).unwrap();let mut s=new(m,42,3);
 assert_eq!(fixed_side(m),Some(0));
 let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
 for t in [0.,1.]{assert!(tap_frame(&mut s,&(),t,false))}
 assert_eq!(s.tap.as_ref().unwrap().spans.len(),SECTIONS);
 let (p,q)=s.tap.as_ref().unwrap().local.unwrap();
 AT.set(sub(mouth_world().unwrap(),add(p,qrot(q,[0.107,-0.049,0.159]))));tap_frame(&mut s,&(),1.,false);
 assert_eq!(BITES.get(),0);
 for n in 1..=3{
    for t in [0.,1.,1.,1.]{tap_frame(&mut s,&(),t,false);}
    assert_eq!(s.held[0].as_ref().unwrap().bites,n);assert_eq!(COUNT.get(),1);
 }
 let h=s.held[0].as_mut().unwrap();assert!(h.done);h.path=Some(smoke_toss::Path);
 throw(&mut s,&(),0);assert!(s.tap.is_none());assert_eq!(s.dropped[0].held.glass.mask,!KEG_LINK);
}

#[test]fn bubbles_pulse_once_and_rearm_on_exit(){
 reset_rx(); CUES.set([0,0]);
 let m=medication(226);
 let mut s=new(m,42,FOOD);
 let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
 let top=strip(m).unwrap();
 HAND.set(add(top.max,[0.048,0.,0.]));
 for _ in 0..10{buttons(&mut s,0.,0.,false,0.01);}
 assert_eq!(CUES.get(),[0,1]);
 let entry=LAST_PULSE.get()[1];assert!(entry.0>=0.55 && entry.1>=40);
 buttons(&mut s,1.,0.,true,0.01);
 assert!(!s.held[0].as_ref().unwrap().opened);
 HAND.set([1.,1.,1.]);buttons(&mut s,0.,0.,false,0.01);
 HAND.set(touch_point(top));buttons(&mut s,0.,0.,false,0.01);
 assert_eq!(CUES.get(),[0,2]);
 buttons(&mut s,0.,1.,false,0.01);
 assert!(s.held[0].as_ref().unwrap().opened);
 assert!(CUES.get()[1]>=3);
 let action=LAST_PULSE.get()[1];assert!(action.0>entry.0 && action.1>entry.1);
}
#[test]fn trigger_grabs_syringe_but_only_skin_contact_administers(){
 let mut s=open_rx(226);
 HAND.set(touch_point(accessory(medication(226)).unwrap()));
 buttons(&mut s,0.,0.,true,0.015);
 assert!(s.held[1].is_none());
 for t in [0.,1.,0.] {buttons(&mut s,0.,t,false,0.015);}
 assert!(s.held[1].as_ref().unwrap().syringe);
 grip_step(&mut s,[false,false],false);
 assert!(s.held[1].as_ref().unwrap().syringe && s.dropped.is_empty());
 for t in [0.,1.,0.] {held_frame(&mut s,&(),1,t,false,0.05,false);}
 assert!(s.held[1].is_some());assert_eq!(BITES.get(),0);
 for _ in 0..5{grip_step(&mut s,[false,true],false);assert!(s.dropped.is_empty());}
 grip_step(&mut s,[false,false],false);
 assert!(s.held[1].is_none() && s.dropped.len()==1);
}
#[test]fn trigger_does_not_drop_or_unseal_when_blocked(){
 reset_rx();let m=data::MODELS.iter().find(|m|accessory(m).is_some_and(|a|a.kind==AccessKind::Tab)).unwrap();
 let mut s=new(m,42,FOOD);s.held.swap(0,1);
 let h=s.held[1].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
 HAND.set(touch_point(accessory(m).unwrap()));
 for t in [0.,1.]{let g=grip_frame(&mut s,[false;2],true);offhand_frame(&mut s,&(),[t,0.],g,0.01,true);}
 for t in [0.,1.,0.] {
     buttons(&mut s,1.,t,false,0.015);
     held_frame(&mut s,&(),1,t,false,0.015,false);
 }
 assert!(!s.held[1].as_ref().unwrap().opened);
 for t in [0.,1.]{buttons(&mut s,t,0.,false,0.015);}
 assert!(s.held[1].as_ref().unwrap().opened);
 held_frame(&mut s,&(),1,0.,true,0.015,false);
 assert!(s.held[1].is_none());assert_eq!(s.dropped.len(),1);
}
#[test]fn neck_heal_releases_on_first_grip_up_even_during_load_or_pause(){
 for model in [&INHALER,&INJECTOR] {for side in 0..2 {for blocked in [false,true] {
  reset_rx();let mut s=new(model,42,HEAL);
  if side==1 {s.held.swap(0,1);}
  let mut down=[false;2];down[side]=true;s.grip=down;
  for _ in 0..5{grip_step(&mut s,down,false);assert!(s.held[side].is_some());}
  assert!(s.input.armed_drop[side].is_none());
  if blocked {s.held[side].as_mut().unwrap().local=None;}
  LAST_PULSE.set([(0.,0);2]);
  medical_grip_up(&mut s, side, blocked);
  assert!(s.held[side].is_none());
  assert_eq!(s.dropped.len(),usize::from(!blocked));
  assert_eq!(LAST_PULSE.get()[side],(0.90,60));
  LAST_PULSE.set([(0.,0);2]);
  grip_step(&mut s,[false;2],false);assert_eq!(LAST_PULSE.get()[side],(0.,0));
 }}}
}
#[test]fn kit_back_rests_on_left_palm_and_lid_opens_outwards(){
 let m=medication(226);let p=palm(0).unwrap();let t=catalogue_take(m,&p).unwrap();
 let (origin,q)=con::origin(t.p,t.q,t.centre);
 let at=|y|add(origin,qrot(q,[0.,y,0.076]));
 assert_eq!(fixed_side(m),Some(0));
 assert_eq!(t.hold,con::PALM);
 assert!(super::belt::dist(at(0.0205),add(p.skin,mul(p.d,0.027)))<0.0001);
 assert!(super::belt::dist(qrot(q,[0.,0.,1.]),p.d)<0.0001);
 assert!(super::belt::dist(sub(at(-0.027),at(0.0205)),mul(p.n,0.0475))<0.0001);
}
#[test]fn rotated_cap_and_wrist_offset(){
 let a=strip(medication(223)).unwrap();
 let q=[0.7071067811865476,0.,0.,0.7071067811865476];
 let origin=[0.3,0.25,1.22];
 let center=add(origin,qrot(q,mul(touch_point(a),0.87)));
 let wrist=add(center,[0.14,0.,0.]);
 assert!(target_gap(a,origin,q,0.87,wrist,None)>0.103);
 assert!(target_gap(a,origin,q,0.87,wrist,Some([center,center]))<0.103);
 assert!(target_gap(a,origin,q,0.87,ZERO,Some([center,center]))>0.103);
}
#[test]fn same_trigger_sets_down_finger_food_then_grip_recovers_it(){
 let mut s=open_rx(218);
 HAND.set(touch_point(rx_pick(medication(218),0).unwrap()));
 buttons(&mut s,0.,0.,true,0.01);assert!(s.second.is_none());
 buttons(&mut s,0.,1.,false,0.01);assert!(s.second.is_some());
 buttons(&mut s,0.,0.,false,0.01);assert!(s.second.is_some());
 for _ in 0..4{buttons(&mut s,0.,0.,true,0.01);assert!(s.second.is_some());}
 buttons(&mut s,0.,0.,false,0.01);
 assert!(s.second.is_some());
 buttons(&mut s,0.,1.,false,0.01);assert!(s.second.is_some());
 buttons(&mut s,0.,0.,false,0.01);
 assert!(s.second.is_none());assert!(s.held[0].as_ref().unwrap().portion);
 assert_eq!(BITES.get(),0);assert_eq!(COUNT.get(),2);
 assert!(s.loose.iter().any(|x|x.spec.kind.portion()));
 s.clock+=0.3;
 // The mock toss has one pose for all entities, remove its earlier lid.
 s.loose.retain(|x|x.spec.kind.portion());
 let g=grip_frame(&mut s,[false,true],false);
 assert!(transfer_frame(&mut s,&(),g,false)[1]);
 offhand_frame(&mut s,&(),[0.,0.],g,0.015,false);
 let x=s.second.as_ref().unwrap();
 assert!(x.recovered && x.spec.kind.portion());
 assert_eq!(BITES.get(),0);
 assert!(s.loose.is_empty());
 let (p,q)=x.local.unwrap();let point=mul(add(x.spec.min,x.spec.max),0.5);
 for _ in 0..12{buttons(&mut s,0.,0.,false,0.08);}
 AT.set(sub(mouth_world().unwrap(),add(p,qrot(q,point))));
 for _ in 0..12{buttons(&mut s,0.,0.,false,0.08);}
 assert!(s.second.is_none());assert_eq!(COUNT.get(),1);
}

// A single grip release can span multiple frames. Advance the mock
// timestamps without sleeping. The live release decision still runs twice.
fn medical_grip_up(s: &mut State, side: usize, blocked: bool) {
    let pinned = s.held[side].as_ref().unwrap().contact.pin.is_some();
    grip_step(s, [false; 2], blocked);
    if blocked {
        assert!(s.held[side].is_none());
        return;
    }
    assert!(s.held[side].is_some(), "one missing grip sample dropped the item");
    let start = s.input.medical_up[side].expect("release pending");
    let ms = if pinned { 72 } else { 38 };
    s.input.medical_up[side] = Some(start - std::time::Duration::from_millis(ms));
    grip_step(s, [false; 2], false);
}

fn grip_step(s:&mut State,down:[bool;2],blocked:bool){
 let g=grip_frame(s,down,blocked);
 offhand_frame(s,&(),[0.,0.],g,0.015,blocked);
 for side in 0..2{held_frame(s,&(),side,0.,g[side]==GripAction::Drop,0.015,blocked);}
}
#[test]fn drop_only_on_matching_release_and_pickup_is_sticky(){
 for side in 0..2 {
  reset_rx();
  let mut s=new(medication(217),42,FOOD);
  s.held.swap(0,side);
  let h=s.held[side].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
  let mut down=[false;2];down[side]=true;
  for _ in 0..30 {grip_step(&mut s,down,false);assert!(s.held[side].is_some() && s.dropped.is_empty());}
  grip_step(&mut s,[false;2],false);
  assert!(s.held[side].is_none());assert_eq!(s.dropped.len(),1);
  assert!(LAST_PULSE.get()[side].0>=0.60);
  grip_step(&mut s,[false;2],false);assert_eq!(s.dropped.len(),1);
  if side==1 {
   s.clock+=0.4;
   assert_eq!(grip_frame(&mut s,down,false)[side],GripAction::Press);
   assert!(recover(&mut s,&(),side,0));
   s.held[side].as_mut().unwrap().local=Some((ZERO,Q0));
   grip_step(&mut s,[false;2],false);
   assert!(s.held[side].is_some() && s.dropped.is_empty());
  }
 }
}
#[test]fn pause_or_replacement_cancels_drop(){
 reset_rx();let mut s=new(medication(217),42,FOOD);
 s.held[0].as_mut().unwrap().local=Some((ZERO,Q0));
 for (down,blocked) in [(true,false),(true,true),(true,false),(false,false),(true,false),(false,true),(false,false)] {
  grip_step(&mut s,[down,false],blocked);assert!(s.held[0].is_some());
 }
 grip_step(&mut s,[true,false],false);
 s.held[0].as_mut().unwrap().glass.id+=1;
 grip_step(&mut s,[false,false],false);
 assert!(s.held[0].is_some() && s.dropped.is_empty());
}
#[test]fn independent_hands_and_trigger_only_cover(){
 reset_rx();let m=medication(223);let mut s=new(m,42,FOOD);
 s.held[0].as_mut().unwrap().local=Some((ZERO,Q0));
 HAND.set(touch_point(strip(m).unwrap()));
 buttons(&mut s,0.,0.,false,0.02);
 buttons(&mut s,0.,1.,false,0.02);
 for down in [true,true,false] {
  let g=grip_frame(&mut s,[true,down],false);
  offhand_frame(&mut s,&(),[0.,1.],g,0.02,false);
  assert!(s.second.is_some() && s.held[0].is_some() && !FLYING.get());
 }
 grip_step(&mut s,[true,false],false);
 assert!(s.second.is_some() && !FLYING.get());
 let g=grip_frame(&mut s,[true,false],false);
 offhand_frame(&mut s,&(),[0.,1.],g,0.02,false);
 assert!(s.second.is_some());
 grip_step(&mut s,[true,false],false);
 assert!(s.second.is_none() && FLYING.get() && s.held[0].is_some());
 grip_step(&mut s,[false,false],false);
 assert!(s.held[0].is_none() && s.dropped.len()==1);
}
#[test]fn mouth_haptics_are_stronger_on_success(){
 for sip in [true,false] {
  reset_rx();let m=data::MODELS.iter().find(|m|m.sip==sip && !keg(m) && drug(m)==0 && accessory(m).is_none()).unwrap();
  let mut s=new(m,42,FOOD);
  let mut cue=Cue::default();
  cue.near(999,0,0.,0.05,0.08);
  let enter=LAST_PULSE.get()[0];assert!(enter.0>=0.50 && enter.1>=40);
  bite(&mut s,&(),0);
  let success=LAST_PULSE.get()[0];
  assert!(success.0>enter.0 && success.1>enter.1);
 }
}

#[test]fn one_proximity_and_four_deliberate_edges(){
 reset_rx();CUES.set([0,0]);
 let m=medication(226);let mut s=new(m,42,FOOD);
 s.held[0].as_mut().unwrap().local=Some((ZERO,Q0));
 HAND.set(touch_point(strip(m).unwrap()));
 for (step,t) in [0.,1.,0.,1.,0.].into_iter().enumerate(){
  buttons(&mut s,0.,t,false,0.016);
  assert_eq!(CUES.get(),[0,step as u32+1]);
  assert_eq!(s.second.is_some(),(1..4).contains(&step));
  assert_eq!(FLYING.get(),step==4);
  if step<4{
   for _ in 0..12{buttons(&mut s,0.,t,false,0.01);}
   assert_eq!(CUES.get()[1],step as u32+1);
  }
 }
 assert_eq!(COUNT.get(),2);
}
#[test]fn paused_trigger_cannot_drop_cover(){
 let mut hold=TriggerHold::Taking;
 assert!(!hold.step(0,false,true,false));
 assert!(!hold.step(0,true,false,false));
 assert!(!hold.step(0,false,false,true));
 assert!(!hold.step(0,false,true,false));
 assert!(!hold.step(0,true,false,false));
 assert!(hold.step(0,false,true,false));
}
#[test]fn opening_audio_only_on_commit(){
 let mut counts=[0;4];
 for model in &data::MODELS {
  let Some(clip)=opening_clip(model) else{continue};
  let a=strip(model).or_else(||accessory(model)).unwrap();
  if a.kind==AccessKind::Tab {assert_eq!(clip,"VRConsume/can_open.wav");continue;}
  assert!(!a.kind.portion());
  let k=match clip {
   "VRConsume/bottle_open.wav"=>0,
   "VRConsume/stopper_open.wav"=>1,
   "VRConsume/twist_open.wav"=>2,
   "VRConsume/plastic_tear.wav"=>3,
   _=>panic!("unknown clip")
  };
  counts[k]+=1;
  reset_rx();CRACKS.set(0);OPENED.set("");
  let mut s=new(model,42,FOOD);
  let parent=if a.kind.right() {0} else {1};
  if parent==1 {s.held.swap(0,1);}
  let h=s.held[parent].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
  let tap=|s:&mut State,t| if parent==1 {buttons(s,t,0.,false,0.016)} else {buttons(s,0.,t,false,0.016)};
  HAND.set([0.8,0.,0.]);for t in [0.,1.,0.]{tap(&mut s,t);}
  assert_eq!(CRACKS.get(),0);
  HAND.set(touch_point(a));
  for t in [0.,1.,1.,0.,1.,0.]{tap(&mut s,t);}
  let h=s.held[parent].as_mut().unwrap();
  assert!(h.opened,"{}",model.mesh);
  expose(h,0,1.,&());
  assert_eq!(CRACKS.get(),1,"{}",model.mesh);
  assert_eq!(OPENED.get(),clip);
 }
 assert_eq!(counts,[5,20,22,42]);
}

#[test]fn chip_crunch_is_one_per_accepted_piece(){
 let chips=data::MODELS.iter().find(|m|pose_number(m)==60).unwrap();
 assert_eq!(data::MODELS.iter().filter(|m|bite_clip(m).is_some()).count(),1);
 for refused in [true,false] {
  reset_rx();CRACKS.set(0);DEFAULT_FOOD_SOUNDS.set(0);
  let mut s=new(chips,42,FOOD);
  bite(&mut s,&(),0);assert_eq!(CRACKS.get(),0);
  let h=s.held[0].as_mut().unwrap();
  expose(h,0,1.,&());assert_eq!(OPENED.get(),"VRConsume/plastic_tear.wav");CRACKS.set(0);
  bite(&mut s,&(),0);assert_eq!(CRACKS.get(),0);
  REFUSE.set(refused);
  for n in 1..=3 {
   s.held[0].as_mut().unwrap().portion=true;
   bite(&mut s,&(),0);
   if refused {assert_eq!(CRACKS.get(),0);break}
   assert_eq!(OPENED.get(),"VRConsume/chip_crunch.wav");assert_eq!(CRACKS.get(),n);
   s.held[0].as_mut().unwrap().portion=false;
   bite(&mut s,&(),0);assert_eq!(CRACKS.get(),n);
  }
  assert_eq!(DEFAULT_FOOD_SOUNDS.get(),0);
 }
 reset_rx();let mut s=new(chips,42,FOOD);
 let h=s.held[0].as_mut().unwrap();h.opened=true;h.portion=true;
 VOICE_FREE.set(false);bite(&mut s,&(),0);VOICE_FREE.set(true);
 assert_eq!(DEFAULT_FOOD_SOUNDS.get(),1);
}

#[test]fn pill_lids_and_tear_off_medicine_strips_have_different_sounds(){
 for m in &data::MODELS {
  match drug(m) {
   218|221=>assert_eq!(opening_clip(m),Some("VRConsume/plastic_tear.wav")),
   222..=225=>assert_eq!(opening_clip(m),Some("VRConsume/twist_open.wav")),
   226=>assert_eq!(opening_clip(m),None),
   _=>{}
  }
 }
}
#[test]fn each_tab_cracks_once_and_only_in_reach(){
 let mut n=0;
 for model in &data::MODELS{
  let Some(a)=accessory(model).filter(|a|a.kind==AccessKind::Tab)else{continue};
  reset_rx();CRACKS.set(0);let mut s=new(model,42,FOOD);s.held.swap(0,1);
  s.held[1].as_mut().unwrap().local=Some((ZERO,Q0));
  HAND.set([0.8,0.,0.]);for t in [0.,1.,0.]{buttons(&mut s,t,0.,false,0.016);}
  assert_eq!(CRACKS.get(),0);
  HAND.set(touch_point(a));
  for t in [0.,1.,1.,0.,1.,0.]{buttons(&mut s,t,0.,false,0.016);}
  assert_eq!(CRACKS.get(),1);
  assert!(s.second.is_none());n+=1;
 }
 assert_eq!(n,24);
}
#[test]fn every_catalogue_grasp_has_a_finite_seat_in_each_hand(){
 let mut n=0;
 for model in &data::MODELS{
  if contact_zone(model).is_none(){continue}
  n+=1;
  for sign in [-1.,1.]{
   let p=con::Palm{skin:ZERO,n:[sign,0.,0.],d:[0.,1.,0.],t:[0.,0.,1.]};
   let take=catalogue_take(model,&p).unwrap();
   assert!(take.half.into_iter().all(|x|x.is_finite() && x>0.));
   assert!(take.p.into_iter().all(f64::is_finite));
   assert!((take.q.into_iter().map(|x|x*x).sum::<f64>()-1.).abs()<0.001);
   for j in 0..3{assert!((model.min[j] as f64-0.003..model.max[j] as f64+0.003).contains(&take.centre[j]),"{}",model.mesh);}
  }
 }
 assert_eq!(n,171);
}
#[test]fn syringe_flange_and_piston_share_the_grasp_frame(){
 let t=rx_grip(&palm(1).unwrap(),226).unwrap();
 let (o,q)=con::origin(t.p,t.q,t.centre);
 let at=|x,z|add(o,qrot(q,[x,-0.010,z]));
 assert!(super::belt::dist(at(0.,0.104),[0.059066269, 0.054282608, 0.025511063])<0.00001);
 assert!((super::belt::dist(at(0.,0.1385),at(0.,0.1105))-0.028).abs()<1e-6);
 assert!((super::belt::dist(at(0.019,0.104),at(-0.019,0.104))-0.038).abs()<1e-6);
}
#[test]fn fluid_volume_preserves_bounds_through_sip_and_recovery(){
 let mut n=[0,0];
 for m in &data::MODELS{
  let Some(layout)=pour(m)else{continue};
  let mut s=new(m,42,FOOD);
  let h=s.held[0].as_mut().unwrap();
  h.liquid=liquid_for(&(),m,0);
  for j in 0..3 {
   h.bites=j;dress(h);
   match layout {
    Pour::Inside(stages,_)=>{
     assert_eq!(h.liquid.is_some(),pose_number(m)==195);
     assert_eq!(h.glass.mesh,stages[j as usize]);
     if let Some(top)=strip(m) {
        h.opened=true;dress(h);
        if j==0 || !m.mesh.ends_with("pic_comrade_kolyas_premium_black_caviar.mesh"){
          assert_eq!(h.glass.mask&top.bits,0);
        }
     }
     if j==0{n[0]+=1;}
    }
    Pour::Separate(stages)=>{
     let l=h.liquid.as_ref().unwrap();
     assert_eq!(l.mesh,stages[j as usize]);assert_eq!(l.look,"default");
     if j==0{n[1]+=1;}
    }
   }
  }
  assert!(liquid_for(&(),m,3).is_none());
  h.liquid=None;h.bites=3;dress(h);
  assert!(!h.glass.mesh.contains("sealed_"));
 }
 assert_eq!(n,[48,83]);
}

#[test]fn quick_edges_are_separated_and_pause_flushes_pending_pulses(){
 let mut q=PulseQueue::default();
 for ms in [65,78,44,52,56]{q.add(0.9,ms);}
 let mut events=Vec::new();
 for frame in 0..75{if let Some((_,ms))=q.advance(0.01,false){events.push((frame,ms));}}
 assert_eq!(events.iter().map(|q|q.1).collect::<Vec<_>>(),[65,78,44,52,56]);
 for pair in events.windows(2){assert!((pair[1].0-pair[0].0)*10>=pair[0].1+20);}
 q.add(0.9,65);q.advance(0.01,true);assert_eq!(q.advance(0.25,false),None);
}

#[test]
fn mantis_reach_bonus_does_not_bypass_an_occupied_hand() {
    for side in 0..2 {
        for (blade, occupied, distance, expected) in [
            (false, false, NECK + 0.04, false),
            (true, false, NECK + 0.04, true),
            (true, true, NECK + 0.04, false),
            (true, false, NECK + 0.07, false),
        ] {
            reset_rx();
            EQUIP.set(2);
            super::belt::MANTIS_SLOT.set(blade.then_some(WEAPON_SLOT[1 - side]));
            BUSY_HAND.set(occupied.then_some(side));
            let mut state = State { clock: 1., ..Default::default() };
            HAND.set([distance, 0., 0.]);
            let mut used = [true; 2];
            used[side] = false;
            let mut down = [false; 2];
            down[side] = true;
            let grip = grip_frame(&mut state, down, false);
            neck_frame(&mut state, &(), grip, used);
            assert_eq!(state.held[side].is_some(), expected, "side={side} blade={blade} occupied={occupied} d={distance}");
            super::belt::MANTIS_SLOT.set(None);
            BUSY_HAND.set(None);
        }
    }
}
#[test]fn neck_entry_draw_and_first_release_are_distinct(){
 for side in 0..2 {for kind in [1,2] {
  reset_rx();EQUIP.set(kind);
  let mut s=State{clock:1.,..Default::default()};
  let mut used=[true;2];used[side]=false;
  CUES.set([0;2]);HAND.set([0.3,0.,0.]);
  neck_frame(&mut s,&(),[GripAction::Idle;2],used);
  assert_eq!(CUES.get()[side],0);
  HAND.set([NECK-0.01,0.,0.]);
  for _ in 0..8 {neck_frame(&mut s,&(),[GripAction::Idle;2],used);}
  assert_eq!(CUES.get()[side],1);
  let mut down=[false;2];down[side]=true;
  let g=grip_frame(&mut s,down,false);
  neck_frame(&mut s,&(),g,used);
  assert_eq!(CUES.get()[side],2);
  let m=s.held[side].as_ref().unwrap().model;
  assert!(std::ptr::eq(m,if kind==1{&INHALER}else{&INJECTOR}));
  grip_step(&mut s,down,false);
  assert_eq!(CUES.get()[side],2);
  assert!(s.held[side].as_ref().unwrap().local.is_some());
  medical_grip_up(&mut s, side, false);
  assert_eq!(CUES.get()[side],3);
  // The additional grace frames finish showing this prop. A visible
  // device with a sampled path is dropped once and remains recoverable.
  assert!(s.held[side].is_none());
  assert_eq!(s.dropped.len(), 1);
  assert_eq!(s.dropped[0].held.kind, HEAL);
  assert!(std::ptr::eq(s.dropped[0].held.model, m));
 }}
}

#[test]fn liquid_mask_follows_gravity_at_every_level_and_never_steals_the_lid(){
 let mut count=0;
 for m in &data::MODELS {
  let Some(layout)=pour(m) else{continue};
  let mut s=new(m,42,FOOD);
  let h=s.held[0].as_mut().unwrap();
  h.liquid=liquid_for(&(),m,0);
  for j in 0..3 {
   h.bites=j; dress(h);
   let k=match layout{Pour::Inside(_,first)=>first[j as usize],_=>0};
   assert!(k as usize + UP_VECTORS.len()<=64);
   let mask=|h:&Held| if pose_number(m)==195 { h.glass.mask } else { h.liquid.as_ref().unwrap_or(&h.glass).mask };
   let fixed=mask(h)&!(FILLS<<k);
   for (i,[x,y,z]) in UP_VECTORS.into_iter().enumerate(){
    let a=(2.*(1.+z)).sqrt();
    let q=if a>0.0001 {[y/a,-x/a,0.,a*0.5]}else{[1.,0.,0.,0.]};
    level_liquid(h,q);
    let hidden=matches!(pose_number(m),75..=77|112|114|117|160);
    if hidden {assert_eq!(h.glass.mesh,match layout{Pour::Inside(stage,_)=>stage[0],_=>panic!()});}
    let index=if hidden {0}else{i};
    if pose_number(m)==195 {
        let layer=h.liquid.as_ref().unwrap();
        assert_eq!(layer.mesh,MASH[j as usize]);
        assert_eq!(layer.mask,1u64<<index);
        assert_eq!(k,1);
    }
    assert_eq!(mask(h),fixed|(1u64<<(k as usize+index)),"{} {i}",m.mesh);
    count+=1;
   }
  }
 }
 assert_eq!(count,19650);
}

#[test]fn every_catalogue_model_has_a_fitted_grip_for_both_hands(){
 let mut count=0;
 for m in data::MODELS.iter().chain([&INHALER,&INJECTOR]) {
  for j in 0..=3 {
   for side in 0..2 {
    let mut p=palm(side).unwrap();
    p.n=[if side==0 {1.}else{-1.},0.,0.];
    let mut t=con::take(con::UP,v3(m.min),v3(m.max),&p,false).unwrap();
    let f=hand_fit(m,0,j,side,j!=0).unwrap_or_else(||panic!("{} {}",m.mesh,m.look));
    let (pos,q)=f.place(&p,side,&mut t).unwrap();
    assert!(pos.into_iter().all(|x|x.is_finite() && x.abs()<0.20));
    let axes=[p.n,p.d,p.t];
    for (n,&axis) in f.axes.iter().enumerate() {
     let mut basis=ZERO;basis[n]=1.;
     let actual=qrot(q,basis);
     let expected=mul(axes[axis.unsigned_abs()as usize-1],axis.signum()as f64 * if side==0 && n==f.mirror {-1.}else{1.});
     assert!(super::belt::dist(actual,expected)<0.00001,"{} {}",m.mesh,side);
    }
    count+=1;
   }
  }
  for a in [strip(m),accessory(m)].into_iter().flatten(){
   if a.bits!=0 && !(drug(m)==226 && a.kind==AccessKind::Dose) {
    assert!(hand_fit(m,a.bits,0,1,true).is_some(),"{} {}",m.mesh,a.bits);
   }
  }
 }
 for fit in &HAND_FITS{
  for q in &fit.joints {
   let length=q.iter().map(|&v|(v as f64/32767.).powi(2)).sum::<f64>();
   assert!((length-1.).abs()<0.00008);
  }
 }
 assert_eq!(count,246*8);
}
#[test]fn both_hands_can_pass_drop_and_recover_every_catalogue_entry_without_reapplying_effects(){
 for m in &data::MODELS {
  for dst in 0..2 {
   reset_rx();
   let src=1-dst;
   let mut s=new(m,42,FOOD);
   s.held.swap(0,src);
   let h=s.held[src].as_mut().unwrap();
   h.local=Some((ZERO,Q0));h.bites=1;h.opened=true;h.served=3;
   h.liquid=liquid_for(&(),m,1);dress(h);
   let point=mul(add(v3(h.bounds.0),v3(h.bounds.1)),0.5);
   let id=h.glass.id;let mesh=h.glass.mesh;
   HAND.set(point);
   let mut down=[false;2];down[dst]=true;
   let g=grip_frame(&mut s,down,false);
   assert!(transfer_frame(&mut s,&(),g,false)[dst],"{}",m.mesh);
   assert!(s.held[src].is_none());
   let h=s.held[dst].as_mut().unwrap();h.local=Some((ZERO,Q0));h.glass.shown=true;
   assert_eq!(grip_frame(&mut s,[false;2],false)[dst],GripAction::Idle);
   assert_eq!(grip_frame(&mut s,down,false)[dst],GripAction::Press);
   assert_eq!(grip_frame(&mut s,[false;2],false)[dst],GripAction::Drop);
   s.held[dst].as_mut().unwrap().path=Some(smoke_toss::Path);
   throw(&mut s,&(),dst);s.clock+=0.36;
   down.swap(0,1);
   let g=grip_frame(&mut s,down,false);
   assert!(transfer_frame(&mut s,&(),g,false)[src]);
   let h=s.held[src].as_ref().unwrap();
   assert_eq!((h.glass.id,h.glass.mesh,h.bites,h.opened,h.served),(id,mesh,1,true,3));
   assert_eq!(BITES.get(),0);assert!(s.dropped.is_empty());
  }
 }
}
#[test]fn transferred_can_uses_the_new_free_hand_and_ignores_stale_grips(){
 reset_rx();
 let m=data::MODELS.iter().find(|m|accessory(m).is_some_and(|a|a.kind==AccessKind::Tab)).unwrap();
 let mut s=new(m,42,FOOD);
 let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));
 HAND.set(touch_point(accessory(m).unwrap()));
 for x in [0.,1.,0.]{buttons(&mut s,0.,x,false,0.016);}
 assert!(s.held[0].as_ref().unwrap().opened);
 assert_eq!(s.held[0].as_ref().unwrap().glass.look,"open");
 let g=grip_frame(&mut s,[false,true],true);
 assert_eq!(transfer_frame(&mut s,&(),g,true),[false;2]);
 assert!(s.held[1].is_none());
}

fn portion_after_parent_is_set_down() -> State {
    let mut s=open_rx(218);
    s.loose.clear();
    HAND.set(touch_point(rx_pick(medication(218),0).unwrap()));
    buttons(&mut s,0.,1.,false,0.01);
    buttons(&mut s,0.,0.,false,0.01);
    assert!(s.held[0].as_ref().unwrap().portion);
    held_frame(&mut s,&(),0,0.,true,0.02,false);
    assert!(s.held[0].is_none() && s.dropped.len()==1);
    buttons(&mut s,0.,0.,false,0.01);
    assert!(s.second.is_some() && s.dropped[0].held.portion);
    s
}
fn eat_detached_portion(s:&mut State){
    let x=s.second.as_ref().unwrap();
    let (p,q)=x.local.unwrap();
    let hand=x.hand;
    let point=mul(add(x.spec.min,x.spec.max),0.5);
    for _ in 0..12 {buttons(s,0.,0.,false,0.08);}
    let head=sub(mouth_world().unwrap(),add(p,qrot(q,point)));
    if hand==0 {AT_LEFT.set(head);} else {AT.set(head);}
    for _ in 0..12 {buttons(s,0.,0.,false,0.08);}
    assert!(s.second.is_none());
    assert_eq!(COUNT.get(),1);
    assert!(s.dropped[0].held.done && !s.dropped[0].held.portion);
}
#[test]fn trade_a_detached_bite_and_finish_it_with_its_pack_on_the_floor(){
    let mut s=portion_after_parent_is_set_down();
    // Keep the resting pack at the origin, move the hands out of pickup range.
    AT.set([0.7,0.,0.]);
    let x=s.second.as_ref().unwrap();
    let (p,q)=x.local.unwrap();
    HAND.set(add(AT.get(),add(p,qrot(q,touch_point(x.spec)))));
    let g=grip_frame(&mut s,[true,false],false);
    assert_eq!(transfer_frame(&mut s,&(),g,false),[true;2]);
    offhand_frame(&mut s,&(),[0.;2],g,0.015,false);
    assert_eq!(s.second.as_ref().unwrap().hand,0);
    let g=grip_frame(&mut s,[false;2],false);
    offhand_frame(&mut s,&(),[0.;2],g,0.015,false);
    // Eating from the resting pack must never change a different item in the other hand.
    let mut other=new(medication(217),104,FOOD);
    other.held[0].as_mut().unwrap().glass.id=901;
    s.held[1]=other.held[0].take();
    eat_detached_portion(&mut s);
    assert_eq!(s.held[1].as_ref().unwrap().bites,0);
    assert_eq!(s.held[1].as_ref().unwrap().tdbid,104);
}
#[test]fn recover_a_dropped_portion_while_the_package_is_also_resting(){
    let mut s=portion_after_parent_is_set_down();
    buttons(&mut s,0.,1.,false,0.01);
    buttons(&mut s,0.,0.,false,0.01);
    assert!(s.second.is_none() && s.loose.len()==1);
    s.clock+=0.4;
    HAND.set(touch_point(s.loose[0].spec));
    let g=grip_frame(&mut s,[false,true],false);
    assert!(transfer_frame(&mut s,&(),g,false)[1]);
    offhand_frame(&mut s,&(),[0.;2],g,0.015,false);
    assert_eq!(s.second.as_ref().unwrap().hand,1);
    assert!(s.loose.is_empty() && s.dropped.len()==1);
    eat_detached_portion(&mut s);
}

#[test]fn zero_remaining_stock_allows_multiple_drops_and_finishing_in_either_hand(){
 for (rec,k) in data::ITEMS {
    let m=&data::MODELS[k as usize];
    if sushi(m).is_some() || drug(m)!=0 || !m.sip { continue }
    reset_rx();COUNT.set(1);DISCARD.set(0);
    let mut s=new(m,rec,2);
    let h=s.held[0].as_mut().unwrap();
    h.opened=true;h.portion=keg(m);dress(h);
    for i in 0..3 {
        let side=i%2;
        if keg(m){s.held[side].as_mut().unwrap().portion=true;}
        bite(&mut s,&(),side);
        assert_eq!(COUNT.get(),0,"{}",m.mesh);
        assert_eq!(BITES.get(),1);
        if i==2 {break}
        let h=s.held[side].as_mut().unwrap();
        assert_eq!(h.bites,i as u8+1);
        h.path=Some(smoke_toss::Path);
        throw(&mut s,&(),side);
        s.clock+=300.;dropped_frame(&mut s,&(),false);
        assert!(recover(&mut s,&(),1-side,0));
        assert_eq!(DISCARD.get(),0);
    }
 }
}
#[test]fn another_copy_of_the_same_record_is_fresh_and_cannot_consume_the_first_twice(){
 reset_rx();
 let model=&data::MODELS[70];
 let mut s=new(model,42,2);
 s.held[0].as_mut().unwrap().opened=true;
 bite(&mut s,&(),0);throw(&mut s,&(),0);
 assert_eq!(COUNT.get(),1);
 assert!(begin(&mut s,&(),1,[42,0],2,model));
 assert_eq!(s.dropped.len(),1);
 let fresh=s.held[1].as_mut().unwrap();
 assert!(stocked(fresh) && !fresh.opened && fresh.bites==0);
 fresh.opened=true;
 bite(&mut s,&(),1);
 assert_eq!(COUNT.get(),0);
 assert!(recover(&mut s,&(),0,0));
 for side in 0..2 {for _ in 0..2{bite(&mut s,&(),side);}}
 assert_eq!(BITES.get(),2);assert_eq!(COUNT.get(),0);
}

#[test]fn world_records_have_the_same_fresh_models_and_masks_as_the_wheel_and_vendor(){
    use std::fmt::Write;
    let mut rows=String::new();
    for line in include_str!("../world-records.tsv").lines().skip(1) {
        let mut fields=line.split('\t');
        let name=fields.next().unwrap();
        let hash=u64::from_str_radix(fields.next().unwrap(),16).unwrap();
        let category=fields.next().unwrap().parse::<i32>().unwrap();
        let model=purchased_model(hash,category);
        let same=|m:&Model|m.mesh==model.mesh || hash==0x16C30F8A8D;
        assert!(model.mesh.starts_with("betapatch\\"),"{name}: {}",model.mesh);
        assert!(same(data::food_draw(hash,category)));
        let m=if hash==0x16C30F8A8D{&data::MODELS[80]}else{model};
        let mut s=new(m,hash,category);
        let h=s.held[0].as_mut().unwrap();
        h.liquid=liquid_for(&(),m,0);
        dress(h);
        let (liquid,bits)=h.liquid.as_ref().map_or(("",0),|l|(l.mesh,l.mask));
        writeln!(rows,"{name}\t{hash:X}\t{category}\t{}\t{}\t{}\t{}\t{liquid}\t{bits}",m.mesh,h.glass.mesh,h.glass.look,h.glass.mask).unwrap();
    }
    assert_eq!(rows.lines().count(),169);
    std::fs::write("build/actual-world.tsv",&rows).unwrap();
    let expected=include_str!("../world-records.tsv").lines().skip(1).collect::<Vec<_>>().join("\n");
    assert_eq!(expected,rows.trim_end());
}

#[test]fn wrapped_snacks_require_a_tear_and_never_respawn_film_on_a_bite(){
    let mut n=0;
    for m in data::MODELS.iter().filter(|m| wrapped_bar(m)){
        n+=1;
        reset_rx();
        let mut s=new(m,42,FOOD);
        let h=s.held[0].as_mut().unwrap();
        assert!(locked(h));
        assert_eq!(h.glass.mask,if pose_number(m)==61 {463}else{15});
        expose(h,0,1.,&());
        assert!(!locked(h));
        assert_eq!(h.glass.mask,!15);
        for _ in 1..3 {
            bite(&mut s,&(),0);
            assert_eq!(s.held[0].as_ref().unwrap().glass.mask,u64::MAX);
        }
        assert_eq!(BITES.get(),1);
    }
    assert_eq!(n,14);
}
#[test]fn wrapped_foods_leave_a_discardable_bag_and_the_treat_owns_the_only_effect(){
    let mut n=0;
    for m in data::MODELS.iter().filter(|m| snack_bag(m)){
        n+=1;
        assert_eq!(fixed_side(m),Some(0));
        for bit in [1,2,snack_bits(m)] {assert!(hand_fit(m,bit,0,1,true).is_some());}
        if burrito(m) {assert_eq!(accessory(m).unwrap().bits,28);}
        reset_rx();COUNT.set(2);BITES.set(0);AT.set(ZERO);
        let mut s=new(m,42,FOOD);
        let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
        assert!(locked(h));assert_eq!(h.glass.mask,3|snack_bits(m));
        HAND.set(touch_point(strip(m).unwrap()));
        for t in [0.,1.,0.,1.,0.]{buttons(&mut s,0.,t,false,0.03);}
        let h=s.held[0].as_ref().unwrap();
        assert!(h.opened && locked(h));assert_eq!(h.glass.mask,2|snack_bits(m));
        assert!(s.second.is_none());
        HAND.set(touch_point(accessory(m).unwrap()));
        for t in [0.,1.,0.]{buttons(&mut s,0.,t,false,0.03);}
        assert!(s.second.is_none());
        let empty=s.held[0].as_ref().unwrap();assert!(empty.done && empty.tdbid==0);assert_eq!(empty.glass.mask,2);
        let candy=s.held[1].as_ref().unwrap();assert!(candy.extracted && !locked(candy));assert_eq!(candy.glass.mask,snack_bits(m));
        assert_eq!(BITES.get(),0);
        for _ in 0..3{bite(&mut s,&(),1);assert_eq!(BITES.get(),1);}
        if pose_number(m)==135 {
            let stick=s.held[1].as_ref().unwrap();
            assert!(stick.done && stick.glass.mesh.ends_with("sour_planet_eaten3.mesh"));
        }else{assert!(s.held[1].is_none());}
        assert_eq!(s.held[0].as_ref().unwrap().glass.mask,2);
    }
    assert_eq!(n,5);
}

#[test]fn explicit_world_draws_match_the_wheel_without_spending_inventory(){
 let mut rows=0;
 for first in [0,1] {
 FIRST_HAND.set(first);
 for line in include_str!("../world-records.tsv").lines().skip(1) {
  let cells=line.split('\t').collect::<Vec<_>>();
  let rec=u64::from_str_radix(cells[1],16).unwrap();
  let kind=cells[2].parse::<i32>().unwrap();let id=[rec,0];
  reset_rx();WORLD_ID.set(Some(id));WORLD_KIND.set(kind);
  let mut w=State::default();let mut s=State::default();
  assert_eq!(draw_choice(&mut w,&(),id,kind,first,true),DrawResult::Done);
  assert!(world_frame(&mut s,&()));assert_eq!(WORLD_ID.get(),None);
  for side in 0..2 {
   let a=&w.held[side];let b=&s.held[side];
   assert_eq!(a.is_some(),b.is_some());
   if let (Some(a),Some(b))=(a,b){
    assert_eq!(b.tdbid,rec);assert_eq!(b.bites,0);
    if rec!=0x16C30F8A8D {assert_eq!(a.model.mesh,b.model.mesh);assert_eq!(a.glass.mask,b.glass.mask);}
    assert_eq!(locked(a),locked(b));
   }
  }
  // A second world selection is not the wheel's put-away shortcut.
  WORLD_ID.set(Some(id));s.clock+=0.2;world_frame(&mut s,&());
  assert_eq!(s.held.iter().flatten().count(),1);
  assert_eq!(draw_choice(&mut s,&(),id,kind,first,true),DrawResult::Done);
  assert_eq!(s.held.iter().flatten().count(),0);
  assert_eq!(BITES.get(),0);assert_eq!(COUNT.get(),2);rows+=1;
 }
 }
 assert_eq!(rows,338);
}
#[test]fn road_ready_world_draw_waits_for_slot_then_first_sip(){
 reset_rx();let id=[0x0E53EE8644,0];
 let mut s=State::default();WORLD_ID.set(Some(id));WORLD_KIND.set(2);
 STOWS.set(0);BUSY_HAND.set(Some(1));COUNT.set(0);
 world_frame(&mut s,&());assert_eq!(STOWS.get(),0);
 COUNT.set(1);
 for _ in 0..4{s.clock+=0.2;world_frame(&mut s,&());}
 assert_eq!(STOWS.get(),1);assert_eq!(WORLD_ID.get(),Some(id));
 assert!(s.held.iter().all(Option::is_none));
 BUSY_HAND.set(None);s.clock+=0.2;world_frame(&mut s,&());assert_eq!(WORLD_ID.get(),None);
 let h=s.held[1].as_mut().unwrap();assert_eq!(pose_number(h.model),59);assert!(locked(h));
 expose(h,0,1.,&());assert_eq!(COUNT.get(),1);assert_eq!(BITES.get(),0);
 for _ in 0..3 {bite(&mut s,&(),1);assert_eq!(COUNT.get(),0);assert_eq!(BITES.get(),1);}
}
#[test]fn sip_only_from_the_exposed_end_of_a_rotated_pouch(){
 for (i,axis) in [(59,[-0.611,0.,0.792]),(163,[1.,0.,0.]),(172,[1.,0.,0.])] {
  let model=data::MODELS.iter().find(|m|pose_number(m)==i).unwrap();
  for side in [0,1] {
   for q in [Q0,[0.,1.,0.,0.],[0.5,-0.5,0.5,0.5]] {
    reset_rx();
    let mut s=new(model,42,FOOD);
    s.held.swap(0,side);
    s.held[side].as_mut().unwrap().local=Some((ZERO,q));
    let line=qrot(q,axis);
    let tip=qrot(q,snack_point(model,0).unwrap());
    let approach=|s:&mut State,d:f64|{
     let at=sub(mouth_world().unwrap(),add(tip,mul(line,d)));
     if side==0 {AT_LEFT.set(at)} else {AT.set(at)}
     for _ in 0..16 {held_frame(s,&(),side,0.,false,0.05,false);}
    };
    approach(&mut s,0.18);approach(&mut s,0.02);
    assert_eq!(BITES.get(),0);
    expose(s.held[side].as_mut().unwrap(),side,s.clock,&());
    for j in 0..3 {
     approach(&mut s,0.18);approach(&mut s,0.08);approach(&mut s,-0.04);
     assert_eq!(s.held[side].as_ref().unwrap().bites,j);
     approach(&mut s,0.03);approach(&mut s,-0.04);approach(&mut s,0.03);
     assert_eq!(s.held[side].as_ref().unwrap().bites,j+1);
     assert_eq!(BITES.get(),1);
    }
    assert!(s.held[side].as_ref().unwrap().done);
   }
  }
 }
}

#[test]fn fitted_drinks_face_the_player_in_either_hand_and_retain_the_grasp(){
 let mut cans=0;
 let mut vessels=0;
 for model in data::MODELS.iter().filter(|m|m.spout.is_some() && (59..217).contains(&pose_number(m))) {
  let id=pose_number(model);
  if id==111 { continue; } // The fuel can seats on the handle, with an offset opening.
  let can=accessory(model).is_some_and(|a|a.kind==AccessKind::Tab);
  if can {cans+=1;}
  vessels+=1;
  let spout=f64::from(model.spout.unwrap());
  for side in 0..2 {
   let mut p=palm(side).unwrap();
   p.n=[if side==0 {1.}else{-1.},0.,0.];
   for stage in 0..=3 {
    let mut t=catalogue_take(model,&p).unwrap();
    assert_eq!(t.hold,con::UP,"{id}");
    let fit=hand_fit(model,0,stage,side,stage!=0).unwrap();
    let (centre,q)=fit.place(&p,side,&mut t).unwrap();
    let local=con::origin(centre,q,t.centre);
    for n in 0..24 {
     let a=n as f64*std::f64::consts::TAU/24.;
     let dir=[a.cos(),a.sin(),0.];
     let v=[0.32*dir[0],0.32*dir[1],0.25];
     let yaw=drink_facing(model,spout,q,Some(v),Some(p)).unwrap();
     let (at,rot)=con::turned(local,t.centre,yaw);
     assert!(super::belt::dist(centre,add(at,qrot(rot,t.centre)))<1e-6);
     assert!(super::belt::dist(qrot(q,[0.,0.,1.]),qrot(rot,[0.,0.,1.]))<1e-6);
     let front=qrot(rot,[spout.cos(),spout.sin(),0.]);
     let limit=match id {
      64|66|78|79|115|116|151|156=>0.7070,
      102|152|155|209|212|213=>-1e-5,
      _=>0.99999
     };
     assert!(sp::dot(front,dir)>=limit,"{id} {side} {n}");
     if can || matches!(id,75..=77|112|114|117|160) {
      let mut tip=snack_point(model,stage).unwrap();
      assert!(tip[2]>0.12 && tip[0] < -0.01);
      tip[2]=0.;
      assert!(sp::dot(qrot(rot,sp::norm(tip)),dir)>0.99999);
     }
    }
    let fallback=drink_facing(model,spout,q,None,Some(p)).unwrap();
    assert_eq!(Some(fallback),drink_facing(model,spout,q,Some([0.,0.,0.5]),Some(p)));
   }
  }
 }
 assert_eq!(cans,24);
 assert_eq!(vessels,72);
}

#[test]
fn printed_faces_follow_the_grip_and_unwrapped_portions_keep_their_fit() {
    let mut seen = std::collections::BTreeSet::new();
    for model in &data::MODELS {
        let id = pose_number(model);
        if !matches!(id, 59..=226 | 301..=303) { continue; }
        seen.insert(id);
        for side in 0..2 {
            let sign = if side == 0 { 1. } else { -1. };
            let p = con::Palm { skin: ZERO, n: [1.,0.,0.], d: [0.,1.,0.], t: [0.,0.,sign] };
            for bites in 0..=3 {
                let mut t = catalogue_take(model,&p).unwrap();
                let part = if snack_bag(model) { 2 } else { 0 };
                let fit = hand_fit(model,part,bites,side,bites!=0).unwrap();
                let (seat,q) = fit.place(&p,side,&mut t).unwrap();
                let local = con::origin(seat,q,t.centre);
                let pose = |target| face_label(model,bites,false,t.hold,t.centre,local,target,p,side);
                for target in [None,Some(ZERO),Some([0.,0.,0.5]),Some([f64::NAN,0.,0.])] {
                    let (at,rot) = pose(target);
                    assert!(at.iter().chain(rot.iter()).all(|v| v.is_finite()),"{id}");
                    assert!((rot.iter().map(|v|v*v).sum::<f64>()-1.).abs()<1e-5);
                }
                let flat = wrapped_bar(model) || snack_bag(model) || matches!(id,131|132|148|226);
                let v = if flat { [0.37,-0.12,0.13*sign] } else { [0.22,-0.29,0.19*sign] };
                let (at,rot) = pose(Some(v));
                let score = |face| sp::dot(qrot(rot,face),sp::norm(v));
                let front = score([0.,-1.,0.]);
                let top = score([0.,0.,1.]);
                let left = score([-1.,0.,0.]);
                assert_eq!(face_label(model,bites,true,t.hold,t.centre,local,Some(v),p,side),local);
                if wrapped_bar(model) && bites>0 {
                    assert_eq!((at,rot),local);
                    continue;
                }
                if model.spout.is_some() && t.hold == con::UP {
                    assert!(super::belt::dist(add(at,qrot(rot,t.centre)),seat)<1e-6);
                    continue;
                }
                let ok = match id {
                    97|219|220|223..=225 => front>0.85,
                    187|188|205 => left>0.85,
                    217 => left>0.7 && front>0.4,
                    59|60|62|71|110|118|128..=130|133|134|136..=139|149|163|172|
                    180..=182|184|185|189|193|197|198|218|221|222|226 => front>0.5,
                    111 => left.abs()>0.60,
                    126 => left>0.5,
                    61|86|87|131|132|135|140..=144|146..=148|150|174..=178|186|190 => top>0.8,
                    _ => (at,rot)==local,
                };
                assert!(ok,"{id} hand {side} at {bites}: front {front} top {top} left {left}");
            }
        }
    }
    assert_eq!(seen,(59..=226).chain(301..=303).collect());
}

#[test]
fn facing_is_chosen_at_attachment_not_recomputed_while_held() {
    for id in [60,71,86,113,131,140,180,217,218,219,220,221,222,223,224,225,226] {
        reset_rx();
        let model=data::MODELS.iter().find(|m|pose_number(m)==id).unwrap();
        let mut s=new(model,42,FOOD);
        AT_LEFT.set([-0.27,0.34,1.30]);
        held_frame(&mut s,&(),0,0.,false,0.015,false);
        let start=s.held[0].as_ref().unwrap().local.unwrap();
        AT_LEFT.set([0.31,-0.32,1.25]);
        held_frame(&mut s,&(),0,0.,false,0.015,false);
        assert_eq!(s.held[0].as_ref().unwrap().local,Some(start),"{id}");
        assert_eq!(BITES.get(),0);
    }
    reset_rx();
}

#[test]
fn both_hands_pick_a_supported_turn_and_keep_sip_openings_in_reach() {
    for model in &data::MODELS {
        let id=pose_number(model);
        for side in [0,1] {
            let mask=allowed_turns(id,side);
            assert_eq!(mask&1,1);
            assert_eq!(mask>>60,0);
            let rim=accessory(model).is_some_and(|a|a.kind==AccessKind::Tab)
                || matches!(id,75..=77|112|114|117);
            if rim {assert_eq!(mask,(1u64<<60)-1,"{id} hand {side}");}
            for k in -120..=120 {
                let requested=k as f64*0.49;
                let selected=nearest_turn(mask,requested);
                assert_ne!(mask&(1<<selected),0);
                let gap=|s:u32| ((requested-s as f64+30.).rem_euclid(60.)-30.).abs();
                let error=gap(selected);
                if rim {assert!(error<=0.50001);}
                for bit in 0..60 {
                    if mask & (1<<bit)!=0 {assert!(error<=gap(bit)+1e-7);}
                }
            }
        }
    }
}

#[test]
fn opening_film_changes_contacts_without_losing_the_held_item() {
    for id in [61,86,87,128,129,130,133,134,140,141,142,143,144,147,150,174,177,178,184,185,189,190,222] {
        for side in [0,1] {
            reset_rx();
            let model=data::MODELS.iter().find(|m|pose_number(m)==id).unwrap();
            let mut s=new(model,42,FOOD);
            if side==1 {s.held.swap(0,1);}
            held_frame(&mut s,&(),side,0.,false,0.01,false);
            let h=s.held[side].as_mut().unwrap();
            let (_,rot)=h.local.unwrap();
            let sealed=hand_fit(model,0,0,side,false).unwrap();
            let open=hand_fit(model,0,0,side,true).unwrap();
            assert_ne!(sealed.offset,open.offset,"{id} {side}");
            expose(h,side,s.clock,&());
            assert!(h.opened);
            assert_eq!(h.local.unwrap().1,rot);
            let mut t=h.take.unwrap();
            let (seat,_)=open.place(&palm(side).unwrap(),side,&mut t).unwrap();
            assert!(super::belt::dist(h.take.unwrap().p,seat)<1e-6,"{id} {side}");
            assert_eq!(h.bites,0);
            assert_eq!(COUNT.get(),2);
        }
    }
    reset_rx();
}

#[test]
fn arrival_needs_new_stock_and_never_confuses_an_existing_stack_for_a_receipt() {
    assert!(!received(0,None));
    assert!(!received(0,Some(0)));
    assert!(!received(5,Some(5)));
    assert!(!received(5,Some(4)));
    assert!(!received(-1,Some(0)));
    assert!(received(0,Some(1)));
    assert!(received(5,Some(6)));
}

#[test]
fn pull_all_world_records_into_either_hand_then_pack_once() {
    let mut n=0;
    for row in include_str!("../world-records.tsv").lines().skip(1) {
        let mut cols=row.split('\t');
        let name=cols.next().unwrap();
        let id=[u64::from_str_radix(cols.next().unwrap(),16).unwrap(),435];
        let kind=cols.next().unwrap().parse::<i32>().unwrap();
        for k in 0..2 {
            reset_rx();
            let mut s=State::default();
            assert!(catch_in_hand(&mut s,&(),id,kind,k),"{name} {k}");
            assert_eq!(s.held[k].as_ref().unwrap().id,id);
            assert!(s.held[1-k].is_none());
            assert!(!catch_in_hand(&mut s,&(),id,kind,1-k));
            assert_eq!(s.input.armed_drop[k],None);
            let pose=Some(([(k as f64-0.5)*0.48,-0.18,-0.1],[0.,1.,0.]));
            CUES.set([0;2]);
            for _ in 0..12 {assert!(!backpack_frame(&mut s,k,pose,false));}
            assert_eq!(CUES.get()[k],1);
            assert_eq!(LAST_PULSE.get()[k],(1.0,82));
            assert_eq!(grip_frame(&mut s,[false;2],false)[k],GripAction::Idle);
            assert!(backpack_frame(&mut s,k,pose,true));
            assert!(!backpack_frame(&mut s,k,pose,true));
            assert!(s.held[k].is_none());
            assert_eq!(COUNT.get(),2);
            assert_eq!(BITES.get(),0);
            n+=1;
        }
    }
    assert_eq!(n,338);
}

#[test]
fn shoulder_is_yaw_relative_with_hysteresis_and_excludes_mouth_neck_and_chest() {
    for degrees in 0..360 {
        let a=(degrees as f64).to_radians();
        let (x,y)=a.sin_cos();
        for sign in [-1.,1.] {
            let v=|s:f64,b:f64,h|[sign*s*y-b*x,-sign*s*x-b*y,h];
            let f=[x*0.5,y*0.5,-0.8660254];
            assert!(over_shoulder(v(0.18,0.08,0.),f,false));
            assert!(!over_shoulder(v(0.18,0.04,0.),f,false));
            assert!(over_shoulder(v(0.18,0.04,0.),f,true));
            for p in [v(0.,0.,-0.1),v(0.14,-0.02,-0.1),v(0.25,0.1,-0.44),v(0.18,0.12,0.28)]{
                assert!(!over_shoulder(p,f,true));
            }
        }
    }
    assert!(!over_shoulder([0.2,-0.1,0.],[0.,0.,1.],false));
}
#[test]
fn shoulder_tracking_gap_neither_repeats_haptics_nor_authorizes_a_blind_release() {
    reset_rx();
    let mut s = State::default();
    assert!(catch_in_hand(&mut s, &(), [42, 18], 2, 0));
    let inside = Some(([-0.24, -0.18, -0.1], [0., 1., 0.]));
    let outside = Some(([0., 0.2, -0.1], [0., 1., 0.]));
    CUES.set([0; 2]);
    for pose in [inside, None, inside] {
        assert!(!backpack_frame(&mut s, 0, pose, false));
    }
    assert_eq!(CUES.get()[0], 1);
    assert!(!backpack_frame(&mut s, 0, outside, false));
    assert!(!backpack_frame(&mut s, 0, inside, false));
    assert_eq!(CUES.get()[0], 2);
    assert!(!backpack_frame(&mut s, 0, None, true));
    assert!(s.held[0].is_some());
    assert_eq!(s.input.backpack[0], None);
    assert_eq!(BITES.get(), 0);
}

#[test]
fn pull_never_replaces_occupied_hand_or_refunds_spent_items() {
    reset_rx();
    let mut s=State::default();
    let id=[42,18];
    BUSY_HAND.set(Some(0));
    assert!(!catch_in_hand(&mut s,&(),id,2,0));
    BUSY_HAND.set(None);
    assert!(!catch_in_hand(&mut s,&(),id,0,0));
    assert!(!catch_in_hand(&mut s,&(),id,HEAL,0));
    assert!(catch_in_hand(&mut s,&(),id,2,0));
    assert!(!catch_in_hand(&mut s,&(),[43,0],1,0));
    let pos=Some(([-0.19,-0.2,-0.1],[0.,1.,0.]));
    for i in 0..6 {
        let h=s.held[0].as_mut().unwrap();
        h.bites=if i==0 {1}else{0};
        h.served=if i==1 {1}else{0};
        h.done=i==2;h.portion=i==3;h.extracted=i==4;
        h.kind=if i==5 {HEAL}else{2};
        assert!(!backpack_frame(&mut s,0,pos,true));
        assert_eq!(s.input.backpack[0],None);
    }
    assert!(s.held[0].is_some());
}
#[test]
fn leaving_shoulder_preserves_regular_drop_and_recovery() {
    reset_rx();
    let mut s=State::default();
    let id=[42,1];
    assert!(catch_in_hand(&mut s,&(),id,2,1));
    let h=s.held[1].as_mut().unwrap();
    h.local=Some((ZERO,Q0));h.path=Some(smoke_toss::Path);
    let back=Some(([-0.18,-0.1,0.0],[0.,1.,0.]));
    let front=Some(([-0.18,0.1,0.0],[0.,1.,0.]));
    assert!(!backpack_frame(&mut s,1,back,false));
    assert!(!backpack_frame(&mut s,1,front,true));
    assert_eq!(grip_frame(&mut s,[false;2],false)[1],GripAction::Idle);
    assert_eq!(grip_frame(&mut s,[false,true],false)[1],GripAction::Press);
    assert_eq!(grip_frame(&mut s,[false;2],false)[1],GripAction::Drop);
    throw(&mut s,&(),1);
    assert_eq!(s.dropped.len(),1);
    assert!(!catch_in_hand(&mut s,&(),id,2,0));
    assert!(recover(&mut s,&(),0,0));
    assert_eq!(s.held[0].as_ref().unwrap().id,id);
    assert!(backpack_frame(&mut s,0,back,true));
    assert_eq!(COUNT.get(),2);
}

#[test]
fn injected_wrist_rotates_with_the_same_body_part() {
    let raw=f3(reload_core::raw_hand(0).unwrap());
    let s=seated_injector(0,0.);
    let mut pin=s.held[0].as_ref().unwrap().contact.pin.unwrap();
    let site=skin_site(&(),0,[0.,0.15,1.18],[0.,-1.,0.],Some(pin.part)).unwrap();
    let centre=site.at(pin.t);
    let local=sub(pin.pose.0,centre);
    for degree in [1_f64,10.,30.,65.,90.,125.,180.,270.,359.] {
        let a=degree.to_radians()/2.;
        let q=[0.,0.,a.sin(),a.cos()];
        reload_core::CHEST_ROT.set(q);
        let moved=add(centre,qrot(q,sub(raw,centre)));
        assert!(pin.follow(site,moved,1.0));
        assert!(belt::dist(pin.pose.0,add(centre,qrot(q,local)))<1e-6);
        assert_eq!(pin.pose.1,q);
    }
    reload_core::CHEST_ROT.set(Q0);
}

#[test]
fn adjacent_pickup_targets_are_one_continuous_hover() {
    reset_rx();CUES.set([0;2]);
    let mut s=new(&data::MODELS[70],42,2);
    throw(&mut s,&(),0);
    let mut second=new(&data::MODELS[70],43,2);
    second.held[0].as_mut().unwrap().glass.id=910;
    throw(&mut second,&(),0);
    s.dropped.append(&mut second.dropped);
    s.clock+=1.;
    for _ in 0..180 {
        s.dropped.swap(0,1);
        transfer_frame(&mut s,&(),[GripAction::Idle;2],false);
        neck_frame(&mut s,&(),[GripAction::Idle;2],[true;2]);
        s.clock+=0.012;
    }
    assert_eq!(CUES.get(),[1,1]);
}
