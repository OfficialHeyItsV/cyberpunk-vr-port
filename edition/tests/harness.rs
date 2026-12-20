#![allow(dead_code,non_upper_case_globals,unused_variables,non_snake_case)]
#[path="/*host*/"] mod con;
#[path="/*data*/"] mod data;
use con::{V3,Q,qrot};
use data::{Model,Stage};
use std::cell::Cell;
type Handle=();
const ZERO:V3=[0.;3];
const Q0:Q=[0.,0.,0.,1.];
thread_local! {
    static FLYING:Cell<bool>=Cell::new(false);
    static COUNT:Cell<i32>=Cell::new(2);
    static DISCARD:Cell<i32>=Cell::new(0);
    static USES:Cell<i32>=Cell::new(0);
    static RAW_OFFSET:Cell<V3>=Cell::new(ZERO);
    static HEAL_RESULT:Cell<f64>=Cell::new(1.);
    static BITES:Cell<i32>=Cell::new(0);
    static LAST:Cell<bool>=Cell::new(false);
    static SAVED:Cell<i32>=Cell::new(-1);
    static REFUSE:Cell<bool>=Cell::new(false);
}
mod sp{
    use super::*;
    pub fn dot(x:V3,y:V3)->f64{(0..3).map(|i|x[i]*y[i]).sum()}
    pub fn norm(x:V3)->V3{mul(x,1./dot(x,x).sqrt().max(1e-8))}
}
fn add(x:V3,y:V3)->V3{[0,1,2].map(|i|x[i]+y[i])}
fn mul(x:V3,s:f64)->V3{x.map(|v|v*s)}
fn sub(x:V3,y:V3)->V3{add(x,mul(y,-1.))}
fn v3(x:[f32;3])->V3{x.map(f64::from)}
fn f3(x:[f32;4])->V3{[0,1,2].map(|i| x[i] as f64)}
#[derive(Default)]struct Null;
impl Null{fn is_null(&self)->bool{true}}
mod melee {
    pub fn melee_trace_on() -> bool { false }
}
// Only the new neck-reach check consults the equipment type in these replays.
mod belt{
    thread_local! { pub static MANTIS_SLOT: std::cell::Cell<Option<&'static str>> = std::cell::Cell::new(None); }
    pub fn in_slot(_: &(), slot: &str) -> bool { MANTIS_SLOT.get() == Some(slot) }
    pub fn item_id(present: &bool) -> Option<&'static str> { present.then_some("Cyb_MantisBlades") }
 use super::*;
 pub fn v4(p:V3,x:f64)->[f32;4]{[p[0] as f32,p[1] as f32,p[2] as f32,x as f32]}
 pub fn dist(a:V3,b:V3)->f64{sp::dot(sub(a,b),sub(a,b)).sqrt()}
}
mod vrik_state_exports{
 pub const g_VRHipsIdx:i32=2;pub const g_VRHeadBoneIdx:i32=22;pub const g_VRNeckIdx:i32=16;
 pub const g_VRLeftUpperArmIdx:i32=17;pub const g_VRRightUpperArmIdx:i32=18;
 pub const g_VRLeftForeArmIdx:i32=20;pub const g_VRRightForeArmIdx:i32=21;
 pub const g_VRLeftBoneIdx:i32=23;pub const g_VRRightBoneIdx:i32=24;
 pub const g_VRLeftUpLegIdx:i32=3;pub const g_VRRightUpLegIdx:i32=4;
 pub const g_VRLeftLegIdx:i32=5;pub const g_VRRightLegIdx:i32=6;
 pub const g_VRLeftFootIdx:i32=7;pub const g_VRRightFootIdx:i32=8;
}
mod reload_core{
 use super::*;
 pub fn bone_pos(i:i32)->Option<[f32;4]>{
    let s=if [3,5,7,17,20,23].contains(&i){-1.}else{1.};
    let p=match i{
    2=>[0.,0.,0.94],13=>[0.,0.,1.37],16=>[0.,0.,1.54],22=>[0.,0.,1.67],
    17|18=>[s*0.22,0.,1.4],20|21=>[s*0.5,0.,1.4],23|24=>[s*0.76,0.,1.4],
    3|4=>[s*0.105,0.,0.91],5|6=>[s*0.13,0.,0.48],7|8=>[s*0.14,0.,0.08],_=>return None};
    Some(belt::v4(p,1.))
 }
 pub fn slot_world(_: &Null,_:&str)->Option<(V3,Q)>{None}
 thread_local!{pub static CHEST_ROT:Cell<Q>=Cell::new(Q0);}
 pub fn bone_rot(i:i32)->Option<Q>{Some(if i==13{CHEST_ROT.get()}else{Q0})}
 pub fn raw_hand(k:usize)->Option<[f32;4]>{Some(belt::v4(add(f3(bone_pos(23+k as i32)?),RAW_OFFSET.get()),1.))}
 pub fn pad_model(k:usize)->Option<V3>{Some([if k==0{-0.86}else{0.86},0.,1.4])}
 pub fn place_ent(_: &Handle,_:V3,_:Q)->bool{true}
}
mod smoke_toss{
 use super::*;pub struct Path;
 impl Path{pub fn start(_:usize)->Self{Path} pub fn sample(&mut self,_:&Handle,_:V3,_:Q){}}
 pub type Body=();
 pub fn body(_: &'static str,_:V3,_:V3,_:Option<V3>,_:f64,_:f64,_:f64,_:f64,_:f64,_:V3)->&'static Body{&()}
 pub fn reclaim(_:u64)->bool{FLYING.replace(false)}
 pub fn fly(_:Path,_:&Body,_:u64,_:bool)->bool{FLYING.set(true);true}
 pub fn food_pose(_:u64)->Option<(V3,Q)>{FLYING.get().then_some((ZERO,Q0))}
}
mod reach{pub fn choice_hub_up()->bool{false}}
mod holster{pub fn near_other_holster(_:usize,_:Option<usize>)->bool{false}pub fn grip_consumed(_:usize)->bool{false}}
mod reload{pub fn mag_held_by(_:usize)->bool{false}}
mod hand_collision{pub fn holding(_:usize)->bool{false}}
mod blade_protocol{pub mod traversal{pub fn climbing(_:usize)->bool{false}}}
mod vr_healing{pub fn holding_hand(_:usize)->bool{false}}
mod vr_perks{pub fn finisher_action_active()->bool{false}}
mod smoke{pub fn hand_owns_grip(_:&super::Handle,_:bool)->bool{false} pub fn haptic(_:i32,_:usize){}}
mod cvr_rig{pub mod vrik{
 pub mod arm {
    /*injector_pins*/
    #[test]
    fn injector_pin_is_per_hand_rejects_bad_input_and_expires() {
        let q=[0.,0.,0.,1.];
        injector_pin(0,Some(([0.,0.,1.],q)), true);
        injector_pin(1,Some(([1.,0.,0.],q)), true);
        assert_eq!(injector_target(0).unwrap().at,[0.,0.,1.]);
        assert_eq!(injector_target(1).unwrap().turn,[0.,0.,0.,1.]);
        injector_pin(0,None, false);
        assert!(injector_target(0).is_none());
        assert!(injector_target(1).is_some());
        injector_pin(0,Some(([f64::NAN;3],q)), true);
        assert!(injector_target(0).is_none());
        injector_pin(0,Some(([0.;3],[0.;4])), true);
        assert!(injector_target(0).is_none());
        INJECTOR_POSES.lock().unwrap()[1].as_mut().unwrap().sent-=std::time::Duration::from_millis(150);
        assert!(injector_target(1).is_none());
        injector_pin(1,None, false);
    }
 }
 pub mod port_sound {pub fn preload(_:&str)->bool{true}} pub mod reach{pub fn hand_holds(_:i32)->bool{false}}
 pub mod hand_claim{pub fn claimed(side:usize)->bool{crate::CLAIMED.get()==Some(side)} pub fn claim(_:i32,_:bool){}}}}
macro_rules! vlog {($($t:tt)*)=>{{}}}
mod cvr_host{pub(crate) use vlog;pub(crate) use vlog as log;}
#[derive(Default)]struct Prop{id:u64,entity:Handle,mask:u64,scale:[f32;3],dirty:bool,shown:bool,mesh:&'static str,look:&'static str}
fn prop_frame(_: &mut Prop)->bool{true}
fn prop_drop(_:Prop){}
fn prop_detach(_: &mut Prop){}
fn prop_model(p:&mut Prop,m:&'static str,look:&'static str){p.mesh=m;p.look=look}
fn prop_show(p:&mut Prop,on:bool){p.shown=on}
thread_local!{static CUES:Cell<[u32;2]>=Cell::new([0,0]);}
thread_local!{static LAST_PULSE:Cell<[(f32,i32);2]>=Cell::new([(0.,0);2]);}
fn pulse(side:usize,amp:f32,ms:i32){
 assert!(amp>0. && amp<=1. && (1..=1000).contains(&ms));
 let mut last=LAST_PULSE.get();last[side]=(amp,ms);LAST_PULSE.set(last);
 let mut c=CUES.get();c[side]+=1;CUES.set(c)}
enum Value{Ptr(*const std::ffi::c_void)}
fn native<T:Copy>(_:&str,p:&[Value])->Option<T>{
 let Value::Ptr(ptr)=p[0];
 let a=unsafe{*ptr.cast::<[f32;4]>()};
 let p=[a[0],a[1],a[2],1f32];
 assert_eq!(std::mem::size_of::<T>(),16);Some(unsafe{std::mem::transmute_copy(&p)})
}
fn slots(_: &Handle)->Null{Null}
fn mouth_world()->Option<V3>{Some([0.,0.,1.59])}
thread_local!{static AT_LEFT:Cell<V3>=Cell::new(ZERO);static AT:Cell<V3>=Cell::new(ZERO);static HAND:Cell<V3>=Cell::new(ZERO);}
fn hand_world(_:usize)->Option<V3>{Some(HAND.get())}
enum A<'a>{H(&'a Handle),N(f64),B(bool),Id}
fn item(_: &[u64;2])->A<'_>{A::Id}
thread_local!{
 static WORLD_ID:Cell<Option<[u64;2]>>=Cell::new(None);
 static WORLD_KIND:Cell<i32>=Cell::new(0);
 static CLAIMED:Cell<Option<usize>>=Cell::new(None);
 static BUSY_HAND:Cell<Option<usize>>=Cell::new(None);
 static FIRST_HAND:Cell<usize>=Cell::new(1);
 static STOWS:Cell<usize>=Cell::new(0);
}
mod menu_wheel{
 pub fn dominant()->usize{super::FIRST_HAND.get()+1}
 pub fn holster_for_draw(_: &super::Handle)->bool{super::STOWS.set(super::STOWS.get()+1);true}
}
fn script_item(name: &str,_:&Handle)->Option<[u64;2]>{
 if name=="VRConWorldPending" {WORLD_ID.get()} else {Some([42,0])}
}
thread_local!{static DEFAULT_FOOD_SOUNDS:Cell<usize>=Cell::new(0);}
fn script(name: &str,_:&[A]){
 if name=="VRConWorldTaken" {WORLD_ID.set(None);}
 if name=="VRConSound" {DEFAULT_FOOD_SOUNDS.set(DEFAULT_FOOD_SOUNDS.get()+1);}
}
fn m<T:Default>(_:&Handle, n:&str,_:&[Value])->Result<T,()>{assert_eq!(n,"IsInCombat");Ok(T::default())}
thread_local!{static EQUIP:Cell<i32>=Cell::new(1);}
fn neck()->Option<V3>{Some(ZERO)}
fn script_num(n:&str,a:&[A])->Option<f64>{
 Some(match n{
 "VRConHealKind"=>EQUIP.get() as f64,
 "VRConKind"=>WORLD_KIND.get() as f64,
 "VRConCount"=>COUNT.get() as f64,
 "VRConDiscard"=>{DISCARD.set(DISCARD.get()+1);COUNT.set(COUNT.get()-1);1.},
 "VRConHealUse"=>{USES.set(USES.get()+1);HEAL_RESULT.get()},
 "VRConBite"=>{if REFUSE.get(){return Some(-1.)} BITES.set(BITES.get()+1);LAST.set(matches!(a[2],A::B(true)));
 if let A::N(mask)=a[3]{SAVED.set(mask as i32)}else{panic!("Missing effect mask")}
 if LAST.get(){COUNT.set(COUNT.get()-1);0.}else{assert_eq!(SAVED.get(),0);4.}},
 _=>panic!("{}",n)})
}
mod test_world{
 use super::*;
 #[derive(Default)]
 struct State{grasp:[Option<()>;2],loose:Vec<Offhand>,grip:[bool;2],tap:Option<KegTap>,second:Option<Offhand>,lid_bodies:std::collections::HashMap<(&'static str,u64),&'static smoke_toss::Body>,input:Interaction,held:[Option<Held>;2],clock:f64,world_poll:f64,stowing_for:Option<[u64;2]>,next_heal:f64,dropped:Vec<Dropped>,opened:std::collections::HashMap<u64,bool>}
 fn grasp_off(_:&mut State,_:usize){}
 fn body_of(_:&mut State,_:&Held)->&'static (){&()}
 fn slot_busy_for(_:&Handle,k:usize,_:bool)->bool{BUSY_HAND.get()==Some(k)}
 fn say(_:&mut State,_:&str){}

 fn turn_to_mouth(_:&mut Held,_:&Handle,_:usize)->Option<f64>{None}
 fn slot_busy(_:&Handle,_:usize)->bool{false}
 fn slot_pose(_:&Handle,k:usize)->Option<(V3,Q)>{Some((if k==1{AT.get()}else{AT_LEFT.get()},Q0))}
 fn prop_spawn(_:&Handle,m:&'static str,look:&'static str)->Option<Prop>{Some(Prop{mesh:m,id:802,look,mask:u64::MAX,..Default::default()})}
 fn prop_attach(_:&mut Prop,_:&Handle,_:usize,_:V3,_:Q)->bool{true}
 fn palm(_:usize)->Option<con::Palm>{Some(con::Palm{skin:ZERO,n:[1.,0.,0.],d:[0.,1.,0.],t:[0.,0.,1.]})}
 fn seat(_:usize,t:&con::Take)->Option<(V3,Q)>{Some((t.centre,Q0))}
 fn qmul(_:Q,b:Q)->Q{b}
 fn grasp_set(_:&mut State,_:usize,_:&con::Take,_:V3,_:Q){}
 thread_local!{
   static HEAL_FX:Cell<usize>=Cell::new(0);
   static CRACKS:Cell<usize>=Cell::new(0);
 }
 thread_local!{static INHALER_SOUND:Cell<usize>=Cell::new(0);}
 fn inhaler_audio(_:&Handle){INHALER_SOUND.set(INHALER_SOUND.get()+1);}
 fn health_monitor(_:&Handle){HEAL_FX.set(HEAL_FX.get()+1);}
 thread_local!{static OPENED:Cell<&'static str>=Cell::new("");}
 thread_local!{static VOICE_FREE:Cell<bool>=Cell::new(true);}
 fn play_item_sound(name:&'static str)->bool{
   if !VOICE_FREE.get(){return false}
   OPENED.set(name);CRACKS.set(CRACKS.get()+1);true
 }
 fn cradle_case(_:usize){}
 fn apply_fit(_:usize,_:&HandFit){}
 fn syringe_grip(_:usize,_:bool){}
 fn set_digits(_:usize,_:(V3,Q),_:[Option<V3>;3]){}
 fn is_type(id: &&str, name: &str) -> bool { *id == name }
    /*staged*/
 #[test]
 fn medical_draw_respects_an_occupied_palm_and_the_other_hand_stays_free() {
     for hand in 0..2 {
         for equip in [1,2] {
             let mut s=State::default();
             HAND.set(ZERO);
             EQUIP.set(equip);
             let mut grips=[GripAction::Idle;2];
             grips[hand]=GripAction::Press;
             BUSY_HAND.set(Some(hand));
             neck_frame(&mut s,&(),grips,[false;2]);
             assert!(s.held.iter().all(Option::is_none));
             assert!(available(&s,&(),1-hand,true));
             BUSY_HAND.set(None);
             CLAIMED.set(Some(hand));
             s.grasp[hand]=Some(());
             neck_frame(&mut s,&(),grips,[false;2]);
             assert!(s.held.iter().all(Option::is_none));
             assert!(available(&s,&(),1-hand,true));
             CLAIMED.set(None);
             s.grasp[hand]=None;
             neck_frame(&mut s,&(),grips,[false;2]);
             assert_eq!(s.held[hand].as_ref().unwrap().kind,HEAL);
             assert!(!available(&s,&(),hand,true));
             grips[1-hand]=GripAction::Press;
             neck_frame(&mut s,&(),grips,[false;2]);
             assert!(s.held[1-hand].is_none());
         }
     }
 }

 fn pickup(s:&mut State,pl:&Handle,side:usize,hand:V3)->bool{
     pickup_target(s,[hand;3],0.090).is_some_and(|(k,_)|recover(s,pl,side,k))
 }
 fn buttons(s:&mut State,l:f64,r:f64,grip:bool,dt:f64)->[bool;2]{
     let grips=grip_frame(s,[false,grip],false);
     offhand_frame(s,&(),[l,r],grips,dt,false)
 }
 /*rx_test*/
 fn new(m:&'static Model,id:u64,kind:i32)->State{
  let mut s=State{clock:1.,..Default::default()};
  let mut h=Held{syringe:false,extracted:false,opened:false,portion:false,served:0,sushi_slot:0,id:[id,0],tdbid:id,kind,model:m,hold:m.hold,bites:0,done:false,glass:Prop{shown:true,id:801,..Default::default()},liquid:None,
   since:0.,take:None,local:None,mouth:Default::default(),scale:1.,cut:[0.;3],bounds:(m.min,m.max),ready:false,path:Some(smoke_toss::Path),used:-99.,contact:Contact::default()};
  dress(&mut h);s.held[0]=Some(h);s
 }
 #[test] fn all_openers_require_contact_and_fresh_press(){
    let mut totals=[0;2];
    for model in &data::MODELS{
      let Some(a)=accessory(model) else{continue};
      if a.kind.portion(){continue}
      totals[usize::from(a.kind==AccessKind::Top)]+=1;
      BITES.set(0);COUNT.set(2);FLYING.set(false);AT.set(ZERO);
      let mut s=new(model,922,FOOD);s.held.swap(0,1);
      let h=s.held[1].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
      assert_eq!(fixed_side(model),Some(1));
      bite(&mut s,&(),1);assert_eq!(BITES.get(),0);
      HAND.set([0.9,0.,0.]);
      for t in [0.,1.]{buttons(&mut s,t,0.,false,0.016);}
      HAND.set(touch_point(a));buttons(&mut s,1.,0.,false,0.016);
      assert!(!s.held[1].as_ref().unwrap().opened);
      buttons(&mut s,0.,0.,false,0.016);
      buttons(&mut s,1.,0.,false,0.016);
      let h=s.held[1].as_ref().unwrap();
      assert!(h.opened && h.bites==0 && BITES.get()==0);
      if a.kind==AccessKind::Top {
        let held=s.second.as_ref().unwrap();
        assert_eq!(held.side(),0);assert_eq!(held.part.mask,a.bits);assert_eq!(h.glass.mask & a.bits,0);
        let fills=match pour(h.model){Some(Pour::Inside(_,k))=>FILLS<<k[0],_=>0};
        assert_eq!(h.glass.mask | fills,if wrapped_bar(model){!15}else{!a.bits});
        buttons(&mut s,0.,0.,false,0.016);
        assert!(s.second.is_some() && !FLYING.get());
        buttons(&mut s,1.,0.,false,0.016);
        assert!(s.second.is_some() && !FLYING.get());
        buttons(&mut s,0.,0.,false,0.016);
        assert!(s.second.is_none() && FLYING.get());
      }else{assert!(s.second.is_none());assert_eq!(h.glass.look,"open");}
      bite(&mut s,&(),1);assert_eq!(BITES.get(),1);
      let h=s.held[1].as_mut().unwrap();
      if model.mesh.contains("comrade_kolya"){
          let Some(Pour::Inside(_,k))=pour(model) else{panic!()};
          assert_eq!(h.glass.mask|(FILLS<<k[1]),u64::MAX);
      }
      h.path=Some(smoke_toss::Path);throw(&mut s,&(),1);s.clock+=0.3;
      assert!(recover(&mut s,&(),1,0));
      let h=s.held[1].as_ref().unwrap();assert!(h.opened && h.bites==1);
      bite(&mut s,&(),1);bite(&mut s,&(),1);assert_eq!(COUNT.get(),1);
    }
    assert_eq!(totals,[24,72]);
 }
 #[test] fn beans_need_a_right_hand_for_each_portion(){
   let mut count=0;
   for model in &data::MODELS{
    let Some(a)=accessory(model)else{continue};if snack_bag(model)||a.kind==AccessKind::Dose||!a.kind.portion()||sushi(model).is_some(){continue}
    count+=1;BITES.set(0);COUNT.set(2);AT.set(ZERO);
    let mut s=new(model,402,FOOD);
    let h=s.held[0].as_mut().unwrap();h.local=Some((ZERO,Q0));h.path=None;
    assert_eq!(h.glass.mask,if a.kind==AccessKind::Fish{u64::MAX}else{!a.bits});
    if let Some(st)=strip(model){
      HAND.set(touch_point(st));
      for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
      assert_eq!(s.second.as_ref().unwrap().part.mask,1);
      assert!(s.held[0].as_ref().unwrap().opened);
      assert_eq!(BITES.get(),0);
      buttons(&mut s,0.,0.,false,0.03);
      assert!(s.second.is_some());
      for t in [1.,0.] {buttons(&mut s,0.,t,false,0.03);}
      assert!(s.second.is_none());assert_eq!(s.held[0].as_ref().unwrap().glass.mask&1,0);
    }
    bite(&mut s,&(),0);assert_eq!(BITES.get(),0);
    for q in 1..=3{
      HAND.set([1.,1.,1.]);AT.set(ZERO);
      for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
      HAND.set(touch_point(a));buttons(&mut s,0.,1.,false,0.03);assert!(s.second.is_none());
      for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
      assert_eq!(s.second.as_ref().unwrap().side(),1);assert_eq!(s.second.as_ref().unwrap().part.mask,a.bits);
      for _ in 0..18{buttons(&mut s,0.,1.,false,0.08);}
      AT.set(mouth_world().unwrap());
      for _ in 0..10{buttons(&mut s,0.,1.,false,0.08);}
      assert!(s.second.is_none());assert_eq!(BITES.get(),1);assert_eq!(s.held[0].as_ref().unwrap().bites,q as u8);
    }
    assert_eq!(COUNT.get(),1);assert!(s.held[0].as_ref().unwrap().done);
    assert_eq!(s.held[0].as_ref().unwrap().glass.mask,if strip(model).is_some(){!1u64}else{u64::MAX});
   }
   assert_eq!(count,11)
 }
 #[test]fn sushi_and_drink_records_use_the_right_interactions(){
  for (id,name) in [(0x16C4624E94,"pic_norimaki.mesh"),(0x165D6B1F2E,"pic_nigiri.mesh")]{
   let model=data::food_draw(id,FOOD);
   assert!(model.mesh.ends_with(name));assert_eq!(fixed_side(model),Some(0));
   assert_eq!(sushi(model).unwrap().len(),6);assert!(model.keeps && !model.sip);
   assert_eq!(model.hold,con::PALM);
   let mut s=new(model,id,FOOD);
   s.held[0].as_mut().unwrap().portion=true;
   REFUSE.set(true);BITES.set(0);COUNT.set(2);
   bite(&mut s,&(),0);REFUSE.set(false);
   assert!(s.opened.is_empty());assert_eq!(BITES.get(),0);assert_eq!(COUNT.get(),2)
  }
  for (name,opens) in [("pic_sain_ruisseau.mesh",false),("pic_donaghys.mesh",true)] {
   let m=data::MODELS.iter().find(|m|m.mesh.ends_with(name)).unwrap();
   assert!(m.sip && m.keeps && m.hold==con::UP);
   assert_eq!(fixed_side(m),if opens{Some(1)}else{None});
   let mut s=new(m,872,2);BITES.set(0);COUNT.set(2);
   bite(&mut s,&(),0);assert_eq!(BITES.get(),if opens{0}else{1});
  }
 }
 #[test]fn six_sushi_in_any_order(){
   let mut trays=0;
   for model in &data::MODELS {
    let Some(slots)=sushi(model) else{continue};
    trays+=1;
    assert_eq!(fixed_side(model),Some(0));
    for order in [[4,1,5,0,3,2],[5,4,3,2,1,0],[0,2,4,1,3,5]]{
     let mut s=new(model,709,FOOD);
     BITES.set(0);COUNT.set(2);LAST.set(false);DISCARD.set(0);
     let mut hidden=0;let mut eaten=0u8;
     for (j,n) in order.into_iter().enumerate(){
      let h=s.held[0].as_mut().unwrap();
      h.local=Some((ZERO,Q0));h.path=None;h.glass.shown=true;
      assert_eq!(h.glass.mask,!hidden);
      bite(&mut s,&(),0);assert_eq!(BITES.get(),if j==0{0}else{1});
      AT.set(ZERO);HAND.set([1.,1.,1.]);
      for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
      HAND.set(touch_point(slots[n]));
      buttons(&mut s,0.,1.,false,0.03);
      assert!(s.second.is_none());
      for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
      let x=s.second.as_ref().unwrap();
      assert_eq!(x.side(),1);assert_eq!(x.part.mask,slots[n].bits);
      assert_eq!(s.held[0].as_ref().unwrap().glass.mask,!(hidden|slots[n].bits));
      if j==0 {
       end_second(&mut s);
       assert_eq!(s.held[0].as_ref().unwrap().glass.mask,u64::MAX);
       assert_eq!(BITES.get(),0);
       for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
      }
      for _ in 0..18{buttons(&mut s,0.,1.,false,0.08);}
      AT.set(mouth_world().unwrap());
      for _ in 0..10{buttons(&mut s,0.,1.,false,0.08);}
      assert!(s.second.is_none());hidden|=slots[n].bits;eaten|=1<<n;
      let h=s.held[0].as_ref().unwrap();assert_eq!(h.served,eaten);
      assert_eq!(h.done,j==5);assert_eq!(h.bites,(j as u8+1)/2);
      assert!(!stocked(h));assert_eq!(COUNT.get(),1);
      assert_eq!(SAVED.get(),0);assert!(LAST.get());assert_eq!(BITES.get(),1);
      if j<5 {
       assert_eq!(h.glass.mask,!hidden);
       assert!(s.opened.is_empty());
      }
      if j==0||j==3 {
       s.held[0].as_mut().unwrap().path=Some(smoke_toss::Path);
       throw(&mut s,&(),0);s.clock+=0.4;
       assert!(!pickup(&mut s,&(),1,[2.,0.,0.]));
       assert!(pickup(&mut s,&(),0,ZERO));
       assert_eq!(s.held[0].as_ref().unwrap().served,eaten);
      }
     }
     let h=s.held[0].as_ref().unwrap();assert_eq!(h.glass.mesh,model.stages[2].mesh);
     assert!(s.opened.is_empty());assert_eq!(DISCARD.get(),0);
     for g in [false,true]{buttons(&mut s,0.,if g{1.}else{0.},false,0.03);}
     assert!(s.second.is_none());assert_eq!(COUNT.get(),1);
    }
   }
   assert_eq!(trays,2)
 }
 #[test]fn every_tray_subset_survives_redressing(){
  for model in &data::MODELS {
   let Some(parts)=sushi(model)else{continue};
   for prior in 0u8..63{
    for slot in 0..6u8{
     let mut s=new(model,808,FOOD);
     let h=s.held[0].as_mut().unwrap();
     h.served=prior;h.sushi_slot=slot;h.portion=true;
     h.bites=prior.count_ones() as u8/2;
     BITES.set(0);COUNT.set(2);dress(h);
     let next=prior|(1<<slot);
     for (n,p) in parts.iter().enumerate(){
      assert_eq!(h.glass.mask&p.bits,if next&(1<<n)==0{p.bits}else{0});
     }
     bite(&mut s,&(),0);
     let h=s.held[0].as_ref().unwrap();
     assert_eq!(h.served,next);assert_eq!(h.done,next==63);
     assert_eq!(COUNT.get(),if prior==0{1}else{2});
     assert_eq!(BITES.get(),if prior==0{1}else{0});
    }
   }
  }
 }
 #[test]fn first_contact_effect_then_single_inventory_charge(){
   for model in &data::MODELS {
    if keg(model)||!model.mesh.contains("vr_cellar")||accessory(model).is_some()||model.stages[0].mesh.is_empty(){continue}
    let mut s=new(model,707,if model.sip{2}else{FOOD});
    BITES.set(0);COUNT.set(2);
    bite(&mut s,&(),0);
    assert_eq!(BITES.get(),1);assert!(LAST.get());assert_eq!(COUNT.get(),1);
    assert!(s.opened.is_empty());assert!(!stocked(s.held[0].as_ref().unwrap()));
    for _ in 0..3{
     bite(&mut s,&(),0);assert_eq!(BITES.get(),1);assert_eq!(COUNT.get(),1);assert_eq!(SAVED.get(),0);
    }
   }
 }
 #[test]fn both_hands_grip_the_barrels(){
   for sign in [-1.,1.]{
    let p=con::Palm{skin:ZERO,n:[sign,0.,0.],d:[0.,1.,0.],t:[0.,0.,1.]};
    for inject in [true,false]{
     let g=medical_grasp(&p,inject).unwrap();assert_eq!(g.shape,con::CYLINDER);assert!(g.half[0]<0.023);
     let end=con::qrot(g.q,sub(if inject{TIP}else{OUTLET},g.centre));
     assert!(end[2] < -g.half[2]);if !inject{assert!(end[1]< -0.035)}
    }
   }
 }
 #[test]fn both_arms_body_and_legs(){
  let axis=[0.,-1.,0.];
  for side in 0..2{for sign in [-1.,1.]{
   for (x,z,radius) in [(0.0,1.22,0.151),(0.,0.94,0.151),(0.,1.67,0.106),(0.22,1.40,0.087),(0.37,1.4,0.068),(0.61,1.4,0.05),(0.118,0.73,0.105),(0.136,0.29,0.072)]{
    let mut t=Contact::default();
    let pt=|dy|skin(&(),side,[sign*x,radius+dy,z],axis);
    assert!(!t.step(pt(0.)));assert!(!t.step(pt(0.08)));
    assert!(t.step(pt(0.)), "failed side {side}, x {x} z {z}, {:?}",pt(0.));
    assert!(!t.step(pt(-0.005)));assert!(!t.step(pt(0.)));
   }
  }}
 }
 #[test]fn no_brush_or_lost_tracking(){
  let mut c=Contact::default();
  for input in [Some((0.12,1.)),Some((0.,0.)),Some((0.,1.)),Some((0.12,1.)),Some((0.,-1.)),Some((0.08,1.)),None,Some((0.,1.))]{
   assert!(!c.step(input))
  }
 }

fn seated_injector(side: usize, held: f64) -> State {
    reset_rx();
    USES.set(0);
    HEAL_FX.set(0);
    HEAL_RESULT.set(1.);
    RAW_OFFSET.set(ZERO);
    let mut s = new(&INJECTOR, 42, HEAL);
    s.held.swap(0, side);
    inject_at(&mut s, side, held, 0.24, false);
    inject_at(&mut s, side, held, 0.15, false);
    assert!(s.held[side].as_ref().unwrap().contact.pin.is_some());
    assert_eq!(USES.get(), 0);
    assert_eq!(LAST_PULSE.get()[side], (0.98, 72));
    s
}
fn inject_at(s: &mut State, side: usize, trig: f64, d: f64, block: bool) {
    s.clock += 0.02;
    let q = con::turn(2, [0., 1., 0.], 0, [1., 0., 0.]).unwrap();
    let p = sub([0., d, 1.18], qrot(q, TIP));
    heal_frame(s, &(), side, trig, p, q, block);
}
#[test]
fn injector_takes_one_fresh_trigger_per_insertion() {
    for side in 0..2 {
        let mut s = seated_injector(side, 1.);
        for _ in 0..30 {
            inject_at(&mut s, side, 1., 0.15, false);
        }
        assert_eq!(USES.get(), 0);
        for v in [0., 0.5, 0.23, 1.] {
            inject_at(&mut s, side, v, 0.15, false);
        }
        assert_eq!(LAST_PULSE.get()[side], (1., 145));
        assert_eq!(HEAL_FX.get(), 1);
        assert_eq!(USES.get(), 1);
        for _ in 0..5 {
            inject_at(&mut s, side, 1., 0.15, false);
        }
        assert!((s.held[side].as_ref().unwrap().contact.press - 1.).abs() < 1e-5);
        for _ in 0..60 {
            for t in [0., 1.] {
                inject_at(&mut s, side, t, 0.15, false);
            }
        }
        for _ in 0..5 {
            inject_at(&mut s, side, 0., 0.15, false);
        }
        assert_eq!(USES.get(), 1);
        assert_eq!(s.held[side].as_ref().unwrap().contact.press, 0.);
        assert!(s.held[side].as_ref().unwrap().contact.pin.unwrap().dosed);
        // A small outward wobble no longer unseats a dosed injector.
        RAW_OFFSET.set([0., 0.06, 0.]);
        inject_at(&mut s, side, 1., 0.15, false);
        assert!(s.held[side].as_ref().unwrap().contact.pin.is_some());
        RAW_OFFSET.set([0., 0.13, 0.]);
        for _ in 0..4 {
            inject_at(&mut s, side, 0., 0.15, false);
        }
        assert!(s.held[side].as_ref().unwrap().contact.pin.is_none());
        assert_eq!(LAST_PULSE.get()[side], (0.83, 52));
        RAW_OFFSET.set(ZERO);
        inject_at(&mut s, side, 0., 0.25, false);
        inject_at(&mut s, side, 0., 0.15, false);
        assert_eq!(USES.get(), 1);
        inject_at(&mut s, side, 1., 0.15, false);
        assert_eq!(HEAL_FX.get(), 2);
        assert_eq!(USES.get(), 2);
    }
}
#[test]
fn injector_withdrawal_pause_and_tracking_loss_cancel_before_trigger() {
    for i in 0..5 {
        let mut s = seated_injector(0, 0.);
        RAW_OFFSET.set(match i {
            0 => [0., 0.17, 0.],
            1 => [0.21, 0., 0.],
            2 => [f64::NAN; 3],
            3 => [0., -0.34, 0.],
            _ => ZERO,
        });
        // Brief motion is ignored. For a real pull, let the unseating
        // window elapse before a fresh trigger. A tracking loss is immediate.
        if i < 2 {
            for _ in 0..4 {
                inject_at(&mut s, 0, 0., 0.15, false);
            }
            assert!(s.held[0].as_ref().unwrap().contact.pin.is_none());
        }
        inject_at(&mut s, 0, 1., 0.15, i == 4);
        RAW_OFFSET.set(ZERO);
        for _ in 0..50 {
            inject_at(&mut s, 0, 1., 0.15, false);
        }
        assert_eq!(USES.get(), 0);
        assert!(s.held[0].as_ref().unwrap().contact.pin.is_none());
        assert_eq!(HEAL_FX.get(), 0);
    }
}
#[test]
fn injector_refused_charge_cannot_retry_on_held_trigger() {
    let mut s = seated_injector(1, 0.);
    HEAL_RESULT.set(-1.);
    inject_at(&mut s, 1, 1., 0.15, false);
    assert_eq!(LAST_PULSE.get()[1], (0.3, 40));
    HEAL_RESULT.set(1.);
    for _ in 0..70 {
        inject_at(&mut s, 1, 1., 0.15, false);
    }
    assert_eq!(USES.get(), 1);
    assert_eq!(HEAL_FX.get(), 0);
    for t in [0., 1.] {
        inject_at(&mut s, 1, t, 0.15, false);
    }
    assert_eq!(HEAL_FX.get(), 1);
}
#[test]
fn seated_injector_follows_the_original_part_and_releases_on_grip_up() {
    for side in 0..2 {
        let mut s = seated_injector(side, 0.);
        let pin = s.held[side].as_ref().unwrap().contact.pin.unwrap();
        let movement = [0.025, 0.01, 0.03];
        let mut site =
            skin_site(&(), side, [0., 0.15, 1.18], [0., -1., 0.], Some(pin.part)).unwrap();
        site.a = add(site.a, movement);
        site.b = add(site.b, movement);
        let raw = f3(reload_core::raw_hand(side).unwrap());
        let mut shifted = pin;
        assert!(shifted.follow(site, add(raw, movement), 1.0));
        assert!(belt::dist(shifted.pose.0, add(pin.pose.0, movement)) < 1e-6);
        site.part += 1;
        assert!(!shifted.follow(site, raw, 1.02));
        s.grip[side] = true;
        medical_grip_up(&mut s, side, false);
        assert!(s.held[side].is_none());
        assert_eq!(USES.get(), 0);
    }
}
#[test]
fn injector_stays_latched_despite_minor_controller_motion() {
    for side in 0..2 {
        let mut s = seated_injector(side, 0.);
        let p = s.held[side].as_ref().unwrap().contact.pin.unwrap().pose;
        for i in 0..120 {
            let f = i as f64;
            RAW_OFFSET.set([0.018 * f.sin(), 0.022 * f.cos(), 0.008 * f.sin()]);
            inject_at(&mut s, side, 0., 0.15, false);
            assert_eq!(s.held[side].as_ref().unwrap().contact.pin.unwrap().pose, p);
        }
        assert_eq!(USES.get(), 0);
    }
}
#[test]
fn every_body_region_can_latch_from_either_hand_without_spending() {
    for side in 0..2 {
        for sign in [-1., 1.] {
            for (x, z, radius) in [
                (0., 1.22, 0.151),
                (0., 0.94, 0.151),
                (0., 1.67, 0.106),
                (0.22, 1.40, 0.087),
                (0.37, 1.4, 0.068),
                (0.61, 1.4, 0.05),
                (0.118, 0.73, 0.105),
                (0.136, 0.29, 0.072),
            ] {
                let mut s = new(&INJECTOR, 42, HEAL);
                s.held.swap(0, side);
                let q = con::turn(2, [0., 1., 0.], 0, [1., 0., 0.]).unwrap();
                for dy in [0.08, 0.] {
                    heal_frame(
                        &mut s,
                        &(),
                        side,
                        0.,
                        sub([sign * x, radius + dy, z], qrot(q, TIP)),
                        q,
                        false,
                    );
                }
                assert!(
                    s.held[side].as_ref().unwrap().contact.pin.is_some(),
                    "{side} {x} {z}"
                );
                assert_eq!(USES.get(), 0);
            }
        }
    }
}
#[test]
fn dropped_hover_pulses_once_across_neck_checks_then_rearms() {
    for side in 0..2 {
        for hz in [20., 60., 90., 120., 240.] {
            reset_rx();
            let mut s = new(&data::MODELS[70], 42, 2);
            throw(&mut s, &(), 0);
            s.clock += 0.4;
            CUES.set([0; 2]);
            let tick = |s: &mut State, pt: V3| {
                HAND.set(pt);
                AT.set(pt);
                AT_LEFT.set(pt);
                s.clock += 1. / hz;
                let mut used = transfer_frame(s, &(), [GripAction::Idle; 2], false);
                for k in 0..2 {
                    used[k] |= s.input.nearby[k];
                }
                neck_frame(s, &(), [GripAction::Idle; 2], used);
            };
            for _ in 0..300 {
                tick(&mut s, ZERO);
            }
            assert_eq!(CUES.get()[side], 1);
            assert_eq!(LAST_PULSE.get()[side], (0.74, 54));
            tick(&mut s, [0.6, 0., 0.]);
            tick(&mut s, ZERO);
            assert_eq!(CUES.get()[side], 1);
            for _ in 0..30 {
                tick(&mut s, [0.6, 0., 0.]);
            }
            tick(&mut s, ZERO);
            assert_eq!(CUES.get()[side], 2);
            assert!(s.input.nearby[side]);
            let mut grips = [GripAction::Idle; 2];
            grips[side] = GripAction::Press;
            assert!(transfer_frame(&mut s, &(), grips, false)[side]);
            assert!(s.held[side].is_some());
        }
    }
}

 #[test]fn inhaler_needs_fresh_press_near_nozzle(){
  let mut s=new(&INHALER,42,HEAL);let p=sub(mouth_world().unwrap(),OUTLET);
  for (t,at) in [(0.,ZERO),(1.,ZERO),(1.,p)]{heal_frame(&mut s,&(),0,t,at,Q0,false)}
  assert_eq!(USES.get(),0);
  for t in [0.,1.,1.]{heal_frame(&mut s,&(),0,t,p,Q0,false)}
  assert_eq!(USES.get(),1)
 }
 #[test]fn one_fruit_per_draw_and_two_visible_bites(){
    for index in [80,231,232,233,80]{
     let m=data::food_draw(0x16C30F8A8D,FOOD);
     assert!(std::ptr::eq(m,&data::MODELS[index]));
     assert!(!m.keeps && !m.sip);
     assert!(m.stages[0].mesh.contains("eaten1") && m.stages[1].mesh.contains("eaten2") && m.stages[2].mesh.is_empty());
    }
 }
 #[test]fn tray_and_hawt_dawg_models(){
    for (id,index) in [(0x165A06DB37,225),(0x147284888F,226),(0x14F36F4E0D,227),(0x15CC1A66CF,228),(0x15A1C85973,229),(0x15439CC6EC,230)] {
     let m=data::food_draw(id,FOOD);
     assert!(std::ptr::eq(m,&data::MODELS[index]));
     assert_eq!(m.keeps,index==225);
     assert_eq!(m.stages[2].mesh.is_empty(),index!=225);
    }
    for index in [120,166] {
     let m=&data::MODELS[index];
     assert!(m.keeps && !m.sip && m.stages[2].mesh.contains("eaten3"));
    }
 }
 #[test]fn pills_are_one_final_action(){
  for id in [0x193387DDF1,0x1E6230701A,0x1F57999C85,0x12B5A9AF44]{
   BITES.set(0);COUNT.set(2);let m=data::model_of(id,1);assert!(!m.keeps);
   assert!(m.stages.iter().all(|s|s.mesh==""));
   let mut s=new(m,id,FOOD);bite(&mut s,&(),0);assert_eq!(BITES.get(),1);assert!(LAST.get()&&s.opened.is_empty()&&s.held[0].is_none());assert_eq!(COUNT.get(),1)
  }
 }
 #[test]fn recover_exact_portion_in_opposite_hand(){
  let m=data::MODELS.iter().find(|x|x.sip&&x.mesh.contains("vr_cellar")&&accessory(x).is_none()&&!x.stages[2].mesh.is_empty()).unwrap();
  let mut s=new(m,24,2);bite(&mut s,&(),0);throw(&mut s,&(),0);
  assert_eq!(COUNT.get(),1);s.clock+=0.34;assert!(!pickup(&mut s,&(),1,[1.,0.,0.]));
  assert!(pickup(&mut s,&(),1,[0.,0.,0.05]));assert!(!pickup(&mut s,&(),0,ZERO));assert!(!FLYING.get());
  let h=s.held[1].as_ref().unwrap();assert_eq!(h.bites,1);let expected=match pour(m){Some(Pour::Inside(p,_))=>p[1],_=>m.stages[0].mesh};
  assert_eq!(h.glass.mesh,expected);assert!(!stocked(h));assert!(!h.ready);
  bite(&mut s,&(),1);bite(&mut s,&(),1);assert_eq!(BITES.get(),1);assert_eq!(COUNT.get(),1);assert_eq!(DISCARD.get(),0);
  s.held[1].as_mut().unwrap().path=Some(smoke_toss::Path);throw(&mut s,&(),1);FLYING.set(false);dropped_frame(&mut s,&(),false);
  assert_eq!(COUNT.get(),1);assert_eq!(DISCARD.get(),0)
 }
 #[test]fn external_sale_or_cleanup_never_charges_a_started_item(){
  for used in [true,false]{
   for sale in [true,false]{
    let mut s=new(&data::MODELS[70],77,2);COUNT.set(2);DISCARD.set(0);REFUSE.set(false);BITES.set(0);
    if used {s.held[0].as_mut().unwrap().opened=true;bite(&mut s,&(),0);}
    throw(&mut s,&(),0);
    if sale {COUNT.set(COUNT.get()-1)}else{FLYING.set(false)}
    s.clock+=1.;dropped_frame(&mut s,&(),false);dropped_frame(&mut s,&(),false);
    assert_eq!(s.dropped.len(),usize::from(used && sale));
    assert_eq!(DISCARD.get(),i32::from(!used && !sale));assert_eq!(COUNT.get(),if used && sale{0}else{1});
   }
  }
 }

}
