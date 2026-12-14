"""Exercise the production contact solver using the captured hand chains.
The math helpers here stand in for the game DLL quaternion exports.
"""
from pathlib import Path
import subprocess
root=Path(__file__).resolve().parents[2]
build=root/'edition/build'
build.mkdir(exist_ok=True)
g=root/'rust/crates/cvr-rig/src/vrik/grasp'
mod=(g/'mod.rs').read_text()
close=(g/'close.rs').read_text()
con=(root/'rust/crates/cvr-ffi/src/mechanics/consume.rs').read_text()
def part(s,a,b):
    i=s.index(a)
    return s[i:s.index(b,i)]
src=r"""
#![allow(dead_code)]
type V3=[f32;3];
type Q=[f32;4];
const ID:Q=[0.,0.,0.,1.];
fn sqrt(x:f32)->f32{x.sqrt()}
fn max(x:f32,y:f32)->f32{x.max(y)}
fn min(x:f32,y:f32)->f32{x.min(y)}
fn qnorm(q:&mut Q){let n=q.iter().map(|x|x*x).sum::<f32>().sqrt();for x in q{*x/=n;}}
fn conj(q:&Q)->Q{[-q[0],-q[1],-q[2],q[3]]}
fn qmul(a:&Q,b:&Q)->Q{
 let p=[a[0],a[1],a[2]];let q=[b[0],b[1],b[2]];
 let v=mad(&mad(&cross(&p,&q),&p,b[3]),&q,a[3]);
 [v[0],v[1],v[2],a[3]*b[3]-dot(&p,&q)]
}
fn rot(q:&Q,p:&V3)->V3{
 let v=qmul(&qmul(q,&[p[0],p[1],p[2],0.]),&conj(q));[v[0],v[1],v[2]]
}
fn unrot(q:&Q,p:&V3)->V3{rot(&conj(q),p)}
fn from_to(a:&V3,b:&V3)->Q{
 let c=cross(a,b);let mut q=[c[0],c[1],c[2],1.+dot(a,b)];
 qnorm(&mut q);q
}
"""
src+=part(mod,'#[derive(Clone, Copy, Debug, PartialEq)]\npub(crate) struct Pose','fn neg(')
src+=part(mod,'fn compose(','/// A point into frame')
src+='#[derive(Clone,Copy)]\n'+part(mod,'struct ChainBones {','unsafe fn chain_of(')
src+=r"""
fn hypot(a:f32,b:f32)->f32{a.hypot(b)}
fn clamp(v:f32,a:f32,b:f32)->f32{v.clamp(a,b)}
fn cos(a:f32)->f32{a.cos()}
fn sin(a:f32)->f32{a.sin()}
fn asin(a:f32)->f32{a.asin()}
fn atan2(a:f32,b:f32)->f32{a.atan2(b)}
"""
src+=part(mod,'pub(crate) const K_BOX:', '#[derive(Clone, Copy, Debug, PartialEq)]\npub(crate) struct Pose')
src+=part(mod,'fn neg(','fn rot(')
src+=part(mod,'fn to_frame(','unsafe fn local(')
src+=part(mod,'fn sdf(','unsafe fn chain_of(').split('struct ChainBones')[0].rsplit('#[derive',1)[0]
src+=part(mod,'fn joints(','unsafe fn slot_frame(')
src+=part(mod,'fn long_axis(','fn approach(')
src+=part(mod,'struct Thing {','fn now_s(')
src+="""fn check_finger(c:ChainBones,f:&Finger,th:&Thing,pm:&Palm,out:&mut[Q;3],deg:&mut[f32;3],closed:&mut Closed,cap:Option<&[f32;3]>)->i32{
 let spread=0.;let spread_about:Option<&V3>=None;let limit=1.;let curl:Option<&[f32;3]>=None;
"""
src+=part(close,'    let mut rot0 =','#[derive(Clone, Copy)]\nstruct ThumbAngles')
src+=part(close,'#[derive(Clone, Copy)]\nstruct ThumbAngles', 'pub(super) unsafe fn solve_thumb')
# Substitute captured local bones for the native engine reader. Only the
# separate NPC hand-web sampling is unavailable in the standalone harness.
src+="""
fn check_thumb(c:ChainBones,pm:&Palm,th:&Thing,plunger:Option<V3>,fingers:&[Closed;4],
               out:&mut[Q;3],deg:&mut[f32;4])->bool{
 let kind=Kind::Wrap;let axis=2;let item=true;let person=false;
"""
solver=close[close.index('pub(super) unsafe fn solve_thumb('):]
src+=part(solver,'    let rot0 =','    if person {')+part(solver,'    // The metacarpal','    CyberpunkVR_DebugGraspThumb[')+part(solver,'    *deg =','/// The fingers')
src+=close[close.index('fn fit_contact('):]
src+=part(con,'fn device_contacts(','fn medical_grasp(')
src+=r"""
fn main(){
 let rig=include_str!("../../tools/grasp_tests/rig.txt");
 let mut slots=[[0;19];2];let mut bone=[POSE0;620];let mut parent=[0;620];
 for line in rig.lines(){
  let mut t=line.split_whitespace();
  match t.next(){
   Some("bone")=>{
    let id:usize=t.next().unwrap().parse().unwrap();
    parent[id]=t.next().unwrap().parse::<usize>().unwrap();t.next();
    let vals=t.map(|x|x.parse().unwrap()).collect::<Vec<f32>>();
    bone[id]=Pose{p:vals[0..3].try_into().unwrap(),q:vals[3..7].try_into().unwrap()};
   }
   Some("fingers")=>{
    let side:usize=t.next().unwrap().parse().unwrap();
    for (k,n) in t.enumerate(){slots[side][k]=n.parse().unwrap();}
   }
   _=>{}
  }
 }
 for (side,f) in slots.iter().enumerate(){
  let knuckle=[6,7,8,9].map(|k|compose(&bone[parent[f[k]]],&bone[f[k]]).p);
  let mut d=knuckle[1];assert!(unit(&mut d));
  let mut t=sub(&knuckle[0],&knuckle[3]);t=mad(&t,&d,-dot(&t,&d));assert!(unit(&mut t));
  let n=mad(&[0.;3],&cross(&d,&t),if side==0{1.}else{-1.});
  let skin=knuckle.iter().fold(mad(&[0.;3],&n,0.014),|p,k|mad(&p,k,0.125));
  let chain_for=|seq:[usize;3]|->ChainBones {
   let k=seq[0];
   let ids=seq.map(|s|f[s]);
   let i=ids[2];
   let tip=(0..620).find(|&x|parent[x]==i && len(&bone[x].p)>0.004).map_or(mad(&[0.;3],&bone[i].p,0.75),|x|bone[x].p);
   ChainBones{bones:[0;3],base:if k==0{POSE0}else{bone[parent[ids[0]]]},local:ids.map(|i|bone[i]),tip}
  };
   let chain=chain_for(THUMB_SLOTS);
   let mid=mad(&mad(&mad(&skin,&n,0.047),&d,0.055),&t,0.014);
   let axis=mad(&mad(&mad(&[0.;3],&n,0.25),&d,-0.35),&t,0.9027735);
   let mut wing=mad(&t,&axis,-dot(&t,&axis));assert!(unit(&mut wing));

    let base=mad(&skin,&n,-PALM_SKIN);
    let pm=Palm{skin,n,d,t,knuckle:mad(&[0.;3],&base,2.),base,
       half_d:dot(&base,&d),half_t:len(&sub(&knuckle[0],&knuckle[3]))*0.5+0.008,
       index:knuckle[0],pinky:knuckle[3],..Default::default()};
    for spent in [false,true]{
     let th=Thing{shape:K_CYLINDER,half:[0.009,0.009,0.022],lathe:Default::default(),
       pose:Pose{q:from_to(&e_axis(2),&axis),p:mad(&mid,&axis,-0.024)}};
     let mut closed=[CLOSED0;4];let mut rotations=[[ID;3];4];let mut degs=[[0.;3];4];
     let mut gots=[0;4];
     for i in 0..4{
        gots[i]=check_finger(chain_for(FINGERS[i].slot),&FINGERS[i],&th,&pm,&mut rotations[i],&mut degs[i],&mut closed[i],None);
     }
"""
coupling=part(close,'    for _pass in 0..2 {','            CyberpunkVR_DebugGraspCoupled')
src+=coupling[:coupling.index('            gots[i] = close_finger')]+r"""
        gots[i]=check_finger(chain_for(FINGERS[i].slot),&FINGERS[i],&th,&pm,&mut rotations[i],&mut degs[i],&mut closed[i],Some(&cap));
       }
     }
     for i in 0..2{
       let finger=chain_for(FINGERS[i].slot);
       let pad=device_contacts(226,spent)[i+1].unwrap();
       let target=mad(&mad(&mid,&axis,pad[2]-0.104),&wing,pad[0]);
       let turns=&mut rotations[i];
       let start=joints(&finger,turns).0;
       fit_contact(&finger,turns,&target);
       let solved=joints(&finger,turns).0;
       let error=len(&sub(&solved[3],&target));
       assert!(error<0.0015);
       println!("hand {side}, wing {i}, residual {:.2} mm",error*1000.);
       for k in 0..3{
         let l=|v:&[V3;4]|len(&sub(&v[k],&v[k+1]));
         assert!((l(&start)-l(&solved)).abs()<0.0001);
         closed[i].a[k]=mad(&closed[i].a[k],&sub(&solved[k],&start[k]),1.);
         closed[i].b[k]=mad(&closed[i].b[k],&sub(&solved[k+1],&start[k+1]),1.);
       }
       closed[i].j=solved;
     }
     let target=mad(&mid,&axis,device_contacts(226,spent)[0].unwrap()[2]-0.104);
     let mut turns=[ID;3];let mut deg=[0.;4];
     let (j,fr)=joints(&chain,&chain.local.map(|p|p.q));
     let hinge=hinges(&j,&fr,&sub(&skin,&j[1])).unwrap();
     assert!(check_thumb(chain,&pm,&th,Some(target),&closed,&mut turns,&mut deg));
     let (pp,g)=joints(&chain,&turns);
     let seg=sub(&pp[3],&pp[2]);
     let mut normal=cross(&rot(&g[2].q,&hinge[2]),&seg);assert!(unit(&mut normal));
     let slice=&THUMB_TIP[2];
     let pad=mad(&mad(&pp[2],&seg,slice.u),&normal,slice.pad);
     let gap=len(&sub(&pad,&target));let facing=-dot(&normal,&axis);

     assert!(gap<0.0015 && facing>0.94);
     assert!((0.0..=51.).contains(&deg[2]) && (0.0..=61.).contains(&deg[3]));
     println!("hand {side}, spent {spent}, pad {:.2} mm, facing {:.3}, joint angles {deg:.1?}, normal {:.2?}",gap*1000.,facing,[dot(&normal,&d),dot(&normal,&n),dot(&normal,&t)]);
    }
 }
}
"""
target=build/'digit_check.rs'
target.write_text(src)
exe=build/'digit_check.exe'
subprocess.run(['rustc','--edition','2021','-O','-Awarnings',str(target),'-o',str(exe)],check=True)
subprocess.run([str(exe)],check=True)
