"""Run the live drop solver against deterministic scene rays and motion samples."""
from pathlib import Path
import subprocess

edition=Path(__file__).resolve().parents[1]
me=edition.parent/'rust/crates/cvr-ffi/src/mechanics'
toss=(me/'smoke_toss.rs').read_text()
belt=(me/'belt.rs').read_text()
def section(text,a,b):
    i=text.index(a)
    return text[i:text.index(b,i)]

math=section(toss,'fn dot(a:', 'fn qnorm(')+section(belt,'fn qrot(', 'pub(super) fn qmul')
constants='\n'.join(s for s in toss.splitlines() if s.startswith(('const MAX_V:', 'const MAX_W:', 'const STEP:')))
code=(edition/'tests/impact_scene.rs').read_text().replace('/*math*/',math+constants)
code=code.replace('/*source*/',(me/'drop_impacts.rs').as_posix())
build=edition/'build'
build.mkdir(exist_ok=True)
src=build/'impacts.rs'
exe=build/'impacts.exe'
src.write_text(code)
subprocess.run(['rustc','--edition','2021','--test',str(src),'-o',str(exe)],check=True)
subprocess.run([str(exe),'--test-threads=1'],check=True)
