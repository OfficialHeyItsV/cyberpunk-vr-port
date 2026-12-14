"""Check the compiled syringe grip on both captured finger chains.
Write bone transforms for the optional local skinned-hand inspection renderer.
Game vertex data is not required for this test.
"""
from pathlib import Path
import json
import math
import re
import subprocess

root=Path(__file__).resolve().parents[2]
build=root/'edition/build'
build.mkdir(exist_ok=True)
g=root/'rust/crates/cvr-rig/src/vrik/grasp'
mod=(g/'mod.rs').read_text('utf8')
grip=(g/'syringe.rs').read_text('utf8')
con=(root/'rust/crates/cvr-ffi/src/mechanics/consume.rs').read_text('utf8')
def part(s,a,b):
    start=s.index(a)
    return s[start:s.index(b,start)]
src="""
#![allow(dead_code)]
type Q=[f32;4];
const ID:Q=[0.,0.,0.,1.];
"""
src+=re.search(r'const SLOTS: usize = \d+;',mod)[0]+'\n'
src+=part(mod,'struct Finger {','const THUMB_RADIUS')
src+=part(grip,'const THUMB:', 'pub fn syringe_grip(')
src+="""
fn main(){
    let ready=syringe_deltas(false);
    let pressed=syringe_deltas(true);
    for (s,q) in ready.iter().enumerate(){
        for v in [*q,pressed[s]] {
            assert!((v.iter().map(|x|x*x).sum::<f32>()-1.).abs()<0.00001);
        }
        if !THUMB_SLOTS.contains(&s){ assert_eq!(*q,pressed[s]); }
    }
    assert_ne!(ready[THUMB_SLOTS[0]],pressed[THUMB_SLOTS[0]]);
    for delta in [ready,pressed] {
        for finger in [THUMB_SLOTS,FINGERS[0].slot,FINGERS[1].slot,FINGERS[2].slot,FINGERS[3].slot] {
            for s in finger {
                let q=delta[s];
                assert!(q[3].abs()>=0.56);
                println!("{s} {q:?}");
            }
        }
    }
}
"""
(build/'digit_check.rs').write_bytes(src.encode())
subprocess.run(['rustc','--edition','2021','build/digit_check.rs','-o','build/digit_check.exe'],cwd=root/'edition',check=True)
records=subprocess.check_output([str(build/'digit_check.exe')],text=True).splitlines()
assert len(records)==30 and len(set(int(x.split()[0]) for x in records))==15
def mul(q,r):
    x,y,z,w=q
    a,b,c,d=r
    return [w*a+x*d+y*c-z*b,w*b-x*c+y*d+z*a,w*c+x*b-y*a+z*d,w*d-x*a-y*b-z*c]
rig=(root/'tools/grasp_tests/rig.txt').read_text().splitlines()
refs={int(l.split()[1]):list(map(float,l.split()[7:])) for l in rig if l.startswith('bone ')}
hands=[list(map(int,l.split()[2:])) for l in rig if l.startswith('fingers ')]
assert len(hands)==2
def delta(line):
    slot,q=line.split(' ',1)
    return int(slot),json.loads(q)
config=part(con,'let axis=hand([','// Keep the collision proxy')
z,x,c=[json.loads(v) for v in re.findall(r'hand\((\[.*?\])\)',config)]
assert abs(sum(a*b for a,b in zip(z,x)))<1e-5
for v in (z,x):assert abs(math.hypot(*v)-1.)<1e-5
result=[]
for side,slots in enumerate(hands):
    for j in range(2):
        pose={}
        for line in records[j*15:j*15+15]:
            slot,q=delta(line)
            bone=slots[slot]
            pose[bone]=mul(refs[bone],q)
            assert abs(math.hypot(*pose[bone])-1.)<1e-5
        result.append(dict(hand=side,spent=j,position=c,axis=z,wing=x,pose=pose))
(build/'syringe-bones.json').write_text(json.dumps(result))
print('Syringe joints passed for both hands, ready and pressed.')
