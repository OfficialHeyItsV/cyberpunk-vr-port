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
    assert!(s.held[1].is_some());held_frame(&mut s,&(),1,0.,true,0.01,false);assert!(s.held[1].is_none());assert_eq!(COUNT.get(),1);
 }
}
#[test]fn medication_pills_and_nugs_must_leave_the_package(){
 for i in [218,221,223,224,225]{
  let mut s=open_rx(i);let m=medication(i);
  let total=if i==221{3}else{1};
  for k in 0..total{
    AT.set(ZERO);let a=rx_pick(m,k).unwrap();
    HAND.set(touch_point(a));bite(&mut s,&(),0);assert_eq!(COUNT.get(),2);
    for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.04);}
    let h=s.held[0].as_ref().unwrap();assert!(h.portion);assert_eq!(h.glass.mask & a.bits,0);
    assert_eq!(s.second.as_ref().unwrap().part.mask,a.bits);
    for _ in 0..14{buttons(&mut s,0.,0.,false,0.08);}
    AT.set(sub(mouth_world().unwrap(),touch_point(a)));
    for _ in 0..12{buttons(&mut s,0.,0.,false,0.08);}
    assert!(s.second.is_none());assert_eq!(s.held[0].as_ref().unwrap().done,k+1==total);
    if k+1<total{assert_eq!(BITES.get(),1);assert!(!LAST.get())}
  }
  assert_eq!(COUNT.get(),1);assert!(LAST.get());assert_eq!(BITES.get(),if total==3{2}else{1});
 }
}
#[test]fn kit_and_needle_have_independent_lifetimes(){
 let mut s=open_rx(226);let a=accessory(medication(226)).unwrap();
 HAND.set(touch_point(a));buttons(&mut s,0.,0.,true,0.04);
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
#[test]fn syringe_needs_grip_and_cannot_be_used_by_trigger(){
 let mut s=open_rx(226);
 HAND.set(touch_point(accessory(medication(226)).unwrap()));
 for t in [0.,1.,0.] {buttons(&mut s,0.,t,false,0.015);}
 assert!(s.held[1].is_none());
 buttons(&mut s,0.,0.,true,0.015);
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
  grip_step(&mut s,[false;2],blocked);
  assert!(s.held[side].is_none() && s.dropped.is_empty());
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
#[test]fn same_trigger_takes_and_returns_finger_food(){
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
 assert!(s.second.is_none());assert!(!s.held[0].as_ref().unwrap().portion);
 assert_eq!(BITES.get(),0);assert_eq!(COUNT.get(),2);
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
#[test]fn bottle_audio_only_on_commit(){
 let mut counts=[0;3];
 for model in &data::MODELS {
  let Some(clip)=opening_clip(model) else{continue};
  let a=accessory(model).unwrap();
  if a.kind==AccessKind::Tab {assert_eq!(clip,"VRConsume/can_open.wav");continue;}
  let k=match clip {
   "VRConsume/bottle_open.wav"=>0,
   "VRConsume/stopper_open.wav"=>1,
   "VRConsume/twist_open.wav"=>2,
   _=>panic!("unknown clip")
  };
  counts[k]+=1;
  reset_rx();CRACKS.set(0);OPENED.set("");
  let mut s=new(model,42,FOOD);s.held.swap(0,1);
  s.held[1].as_mut().unwrap().local=Some((ZERO,Q0));
  HAND.set([0.8,0.,0.]);for t in [0.,1.,0.]{buttons(&mut s,t,0.,false,0.016);}
  assert_eq!(CRACKS.get(),0);
  HAND.set(touch_point(a));
  for t in [0.,1.,1.,0.,1.,0.,1.,0.]{buttons(&mut s,t,0.,false,0.016);}
  assert_eq!(CRACKS.get(),1,"{}",model.mesh);
  assert_eq!(OPENED.get(),clip);
  assert!(s.held[1].as_ref().unwrap().opened);
 }
 assert_eq!(counts,[5,20,10]);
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
#[test]fn syringe_thumb_follows_piston_and_fingers_stay_on_wings(){
 let a=device_contacts(226,false);let b=device_contacts(226,true);
 assert!(a[0].unwrap()[2]>b[0].unwrap()[2]);assert_eq!(a[1..],b[1..]);
 let t=rx_grip(&palm(1).unwrap(),226).unwrap();
 let at=|j:usize|qrot(t.q,sub(a[j].unwrap(),t.centre));
 let wing=sub(at(1),at(2));
 assert!(wing[2]>0. && at(0)[2]>0.);
 assert!(qrot(t.q,[0.,0.,1.])[2]>0.90);
 let under=add(t.p,at(0));
 assert!(super::belt::dist(under,[0.055625,0.042925,0.045146])<0.0001);
 assert!((super::belt::dist(a[0].unwrap(),b[0].unwrap())-0.028).abs()<1e-6);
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
    Pour::Inside(stages)=>{
     assert!(h.liquid.is_none());
     assert_eq!(h.glass.mesh,stages[j as usize]);
     if let Some(top)=strip(m) {
        h.opened=true;dress(h);
        if j==0 || !m.mesh.ends_with("pic_comrade_kolyas_premium_black_caviar.mesh"){
          assert_eq!(h.glass.mask&top.bits,0);
        }
     }
     if j==0{n[0]+=1;}
    }
    Pour::Separate(mesh)=>{
     let l=h.liquid.as_ref().unwrap();
     assert_eq!(l.mesh,mesh);assert_eq!(l.look,pour_look(j));
     if j==0{n[1]+=1;}
    }
   }
  }
  assert!(liquid_for(&(),m,3).is_none());
  h.liquid=None;h.bites=3;dress(h);
  assert!(!h.glass.mesh.contains("inside_"));
 }
 assert_eq!(n,[48,46]);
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
  grip_step(&mut s,[false;2],false);
  assert_eq!(CUES.get()[side],3);
  assert!(s.held[side].is_none() && s.dropped.is_empty());
 }}
}
