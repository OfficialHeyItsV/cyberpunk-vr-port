"""Build the Flash ring and sound from the port's WolvenKit marker JSON exports."""
import sys,struct,math,base64,json,wave
from pathlib import Path
from math import sin,cos,pi
src,out,sound=map(Path,sys.argv[1:])
out.mkdir(exist_ok=True,parents=True)
def load(ext):
    return json.loads((src/('vr_finisher_marker.'+ext+'.json')).read_bytes())
def save(o,ext):
    (out/('vr_flash_lock.'+ext+'.json')).write_text(json.dumps(o,indent=2),encoding='utf-8')
def polar(a,r):
    return sin(a)*r,cos(a)*r
def path(halo):
    # Four tapered rails with negative space on the reticle axes.
    for j in range(4):
        def edge(i,sign):
            t=i/19
            a=(j+.087+.826*t)*pi/2
            w=(.025+.022*(1-t))*(2.15 if halo else 1)
            return polar(a,.814+sign*w)
        for i in range(19):
            yield edge(i,-1),edge(i+1,-1),edge(i+1,1),edge(i,1)
    # Four fine ticks and four inner accents, on the inside of the rails.
    for j in range(4):
        for start,end,w in [(.761,.917,.024),(.589,.644,.013)]:
            a=j*pi/2
            w*=1.9 if halo else 1.
            yield polar(a-w,start),polar(a+w,start),polar(a+w,end),polar(a-w,end)
    # Filled focus point.
    for j in range(17):
        a=j*2*pi/17
        r=.135 if halo else .091
        yield (0.,0.),polar(a+2*pi/17,r),polar(a+pi/17,r),polar(a,r)
e=load('ent')
c=e['Data']['RootChunk']['components'][-1]
assert c['name']['$value']=='pounce_ready'
c['mesh']['DepotPath']['$value']=r'vrport\ui\vr_flash_lock.mesh'
c['chunkMask']='3'
c['visualScale']['X']=c['visualScale']['Z']=2.4
save(e,'ent')
m=load('mesh')
mesh=m['Data']['RootChunk']
blob=mesh['renderResourceBlob']['Data']
hdr=blob['header']
buf=bytearray(base64.b64decode(blob['renderBuffer']['Bytes']))
for j,c in enumerate(hdr['renderChunkInfos'][:2]):
    quads=list(path(j))
    assert (4*len(quads),6*len(quads))==(c['numVertices'],c['numIndices'])
    off=c['chunkVertices']['byteOffsets']['Elements'][0]
    for quad in quads:
        for u,v in quad:
            struct.pack_into('<4h',buf,off,round(32767*u),0,round(32767*v),32767)
            off+=8
blob['renderBuffer']['Bytes']=base64.b64encode(buf).decode()
for app in mesh['appearances']:
    mats=app['Data']['chunkMaterials']
    mats[:2]=mats[-2:]
for mat in mesh['externalMaterials'][-4:]:
    depot=mat['DepotPath']
    old=depot['$value'].split('\\')[-1]
    variant=old.replace('pounce_ready_','flash_')
    depot['$value']='vrport\\ui\\'+variant
    mi=json.loads((src.parent/'lock_mat'/(old+'.json')).read_bytes())
    for item in mi['Data']['RootChunk']['values']:
        for field in ['Color','Second_Color']:
            if field in item:
                item[field].update(Red=255,Green=167 if 'line' in old else 122,Blue=57 if 'line' in old else 23)
        if 'ColorMultiplier' in item:item['ColorMultiplier']*=.77
    (out/(variant+'.json')).write_text(json.dumps(mi,indent=2),encoding='utf-8')
save(m,'mesh')
# Short rising two-note confirm. Soft attack and tail, no external sample.
rate=48000
def note(t,f):
    if t<0:return 0.
    env=(1-math.exp(-t/.003))*math.exp(-t/.052)
    return env*(sin(2*pi*f*t)+.19*sin(4*pi*f*t+.35)+.13*sin(2*pi*f*1.5*t))
def sound_at(t):
    return (.47*note(t,831)+.54*note(t-.055,1246))*min(1.,(.27-t)/.018)
with wave.open(str(sound),'wb') as wav:
    wav.setparams((1,2,rate,0,'NONE','NONE'))
    wav.writeframes(b''.join(struct.pack('<h',round(32767*sound_at(i/rate))) for i in range(round(rate*.27))))
