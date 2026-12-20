"""Compile the staged Rust handlers unchanged with a small deterministic game double."""
from pathlib import Path
import subprocess,sys,re
D=Path(__file__).resolve().parents[1]
kit=D.parent/'rust/crates'
(D/'build').mkdir(exist_ok=True)
src=(kit/'cvr-ffi/src/mechanics/consume.rs').read_text()
def part(a,b):
 i=src.index(a);return src[i:src.index(b,i)]
def func(name):
 i=src.index('fn '+name+'(');return src[i:src.index('\n}',i)+2]
g=part('// CON-19. Lengths','/// A bite or a sip:')
assert 'injection_input(h,pl,side,trig' in g
assert 'fn needle_contact(' in src
assert 'kind == HEAL' in part('    if h.kind == HEAL {\n        heal_frame','    // A trigger can activate')
raw=part('const NO_STAGE:', '/// One drawn entity')+part('struct Held {','/// The fingers on a held thing')+part('// CON-20. Keep ownership','/// A bite or a sip:')+func('held_frame')+'\n'+func('bite')+'\n'+func('bite_at')+'\n'+func('dress')+'\n'+func('record')+part('// The exporter measures','// ---------------------------------------------------------------- the neck,')
raw+='\n'.join(re.findall(r'^const (?:WEAPON_SLOT|NECK|NEAR_UP|LOAD_WAIT|NEAR_BOX|ARM|FREE|USE_NEAR|USE_GAP|LEVELS|PULSE_TAKE|PULSE_GO|SIDE):.*$',src,re.M))
for f in ['consume_holds.rs','consume_poses.rs','consume_pours.rs','consume_injector.rs']:
 raw=raw.replace('include!("'+f+'");',(kit/'cvr-ffi/src/mechanics'/f).read_text())
raw+='\n'+func('liquid_for')+'\n'+func('begin')+'\n'+func('begin_in')+'\n'+func('received')+'\n'+func('catch_free')+'\n'+func('catch_in_hand')+'\n'+func('hand_free')+'\n'+func('available')+'\n'+func('neck_frame')+'\n'+func('purchased_model')+'\n'+func('put_away')
raw+='\n'+part('fn draw_hand(s:', 'pub(super) fn free_hand(')
h=(D/'tests/harness.rs').read_text().replace('/*staged*/',raw).replace('/*data*/',(kit/'cvr-ffi/src/mechanics/consume_data.rs').as_posix()).replace('/*host*/',str(kit/'cvr-host/src/consume.rs').replace('\\','/'))
arm=(kit/'cvr-rig/src/vrik/arm.rs').read_text()
pins=arm[arm.index('// The healing device needs'):arm.index('/// HAND STOP: a hand position')]
h=h.replace('/*injector_pins*/',pins)
import json
ids=[(r,m['id'])for m in json.loads((D/'tests/meds.json').read_bytes())for r in m['ids']]
h=h.replace('/*rx_test*/',(D/'tests/rx_test.rs').read_text().replace('/*records*/',','.join('(%s,%d)'%q for q in ids)))
(D/'build/exercise.rs').write_text(h)
subprocess.run(['rustc','--edition','2021','--test','build/exercise.rs','-o','build/exercise.exe'],cwd=D,check=True)
subprocess.run([str(D/'build/exercise.exe'),'--test-threads=1'],cwd=D,check=True)
