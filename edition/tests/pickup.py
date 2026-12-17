"""Exercise actual reach arrival and transaction callbacks without REDengine."""
from pathlib import Path
import subprocess

edition=Path(__file__).resolve().parents[1]
me=edition.parent/'rust/crates/cvr-ffi/src/mechanics'
reach=(me/'reach.rs').read_text()
cons=(me/'consume.rs').read_text()
def section(s,a,b):
    i=s.index(a)
    return s[i:s.index(b,i)]
def fn(s,name):
    return section(s,'fn '+name+'(','\n}')+'\n}\n'

receipt=section(reach,'fn eat_frame(w:', '\n    if !alive(&e) {')
assert 'finish_pull' in receipt and 'use_(w)' in receipt and 'swallow' not in receipt
arrival=(section(reach,'fn aligned_item(', 'impl Edible')+
         section(reach,'struct Eating {','/// What the game is to put')+
         fn(reach,'hold_food')+fn(reach,'let_food_go')+
         receipt+'\n    panic!("unexpected legacy path");\n}\n')
callbacks=('pub(super) '+fn(cons,'request_pull')+
           'pub(super) '+fn(cons,'finish_pull')+fn(cons,'received'))
code=(edition/'tests/pickup_scene.rs').read_text().replace('/*arrival*/',arrival).replace('/*callbacks*/',callbacks)
build=edition/'build'
build.mkdir(exist_ok=True)
src=build/'pickup.rs'
exe=build/'pickup.exe'
src.write_text(code)
subprocess.run(['rustc','--edition','2021','--test',str(src),'-o',str(exe)],check=True)
subprocess.run([str(exe),'--test-threads=1'],check=True)
