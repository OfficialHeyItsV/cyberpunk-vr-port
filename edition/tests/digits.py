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
src+=part(mod,'struct ChainBones {','unsafe fn chain_of(')
src+=part(mod,'fn joints(','/// Each joint')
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
  for (k,seq) in [[0,5,10],[6,11,15],[7,12,16]].into_iter().enumerate(){
   let ids=seq.map(|s|f[s]);
   let i=ids[2];
   let tip=(0..620).find(|&x|parent[x]==i && len(&bone[x].p)>0.004).map_or(mad(&[0.;3],&bone[i].p,0.75),|x|bone[x].p);
   let chain=ChainBones{bones:[0;3],base:if k==0{POSE0}else{bone[parent[ids[0]]]},local:ids.map(|i|bone[i]),tip};
   // A moderately curled starting pose. The live rig uses its normal grasp as the seed.
   let mut turns=chain.local.map(|p|qmul(&p.q,&[0.,0.,-0.309017,0.9510565]));
   for spent in [false,true] {
    let pad=device_contacts(226,spent)[k].unwrap();
    let target=mad(&mad(&mad(&skin,&n,0.043),&d,0.046+0.104-pad[2]),&t,0.018+pad[0]);
    let start=joints(&chain,&turns).0;
    let before=len(&sub(&start[3],&target));
    fit_contact(&chain,&mut turns,&target);
    let solved=joints(&chain,&turns).0;
    let error=len(&sub(&solved[3],&target));
    for i in 0..3 {
     let l=|v:&[V3;4]|len(&sub(&v[i],&v[i+1]));
     assert!((l(&start)-l(&solved)).abs()<0.0001);
    }
    println!("hand {side}, digit {k}, spent {spent}, residual {:.2} mm",error*1000.);
    assert!(error<=before+1e-6 && error<0.0015);
   }
  }
 }
}
"""
target=build/'digit_check.rs'
target.write_text(src)
exe=build/'digit_check.exe'
subprocess.run(['rustc','--edition','2021',str(target),'-o',str(exe)],check=True)
subprocess.run([str(exe)],check=True)
