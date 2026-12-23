# Genera recursos/gpus.tsv desde Jr23xd23/gpu-database (Apache-2.0, Hugging Face: data/all-gpus.json en /tmp/gdb/all.json).
# Uso: python3 gpus_generar.py  (y luego ajusta las portátiles: puntaje = 0,82 x el de escritorio). CAZU.
import json,math,sys
d=json.load(open('/tmp/gdb/all.json'))
by={g['name']:g for g in d}
# Rendimiento relativo en juegos 1080p aprox (GTX 1050 Ti = 100)
A={'GeForce GTX 1050 Ti':100,'GeForce GTX 1060 6 GB':150,'GeForce GTX 960':75,'GeForce GTX 970':115,'GeForce GTX 1070':195,'GeForce GTX 1080':240,'GeForce GTX 1080 Ti':310,
'GeForce GTX 1650':110,'GeForce GTX 1660 SUPER':190,'GeForce RTX 2060':220,'GeForce RTX 2070 SUPER':300,'GeForce RTX 2080 Ti':400,
'GeForce RTX 3050 8 GB':175,'GeForce RTX 3060 12 GB':270,'GeForce RTX 3070':400,'GeForce RTX 3080':520,'GeForce RTX 3090':580,
'GeForce RTX 4060':300,'GeForce RTX 4070':460,'GeForce RTX 4080':720,'GeForce RTX 4090':900,'GeForce RTX 5090':1150,'GeForce RTX 5070':540,
'Radeon RX 580':155,'Radeon RX 570':135,'Radeon RX 5600 XT':250,'Radeon RX 5700 XT':300,'Radeon RX 6600':270,'Radeon RX 6700 XT':380,'Radeon RX 6800 XT':560,
'Radeon RX 7600':300,'Radeon RX 7800 XT':560,'Radeon RX 7900 XTX':820,'Radeon RX 9070 XT':800,
'Arc A770':300,'Arc A750':280,'Arc B580':340,
'Radeon 780M':110,'Radeon 680M':95,'Radeon Vega 8':35,'Iris Xe Graphics G7 96EU':42,'UHD Graphics 620':14,'HD Graphics 4000':6,'GeForce MX450':60,'GeForce GTX 750 Ti':55,'Radeon R9 290':140,'GeForce GTX 660':50}
miss=[k for k in A if k not in by]; print('faltan',miss,file=sys.stderr)
def feats(g):
    fp=g.get('fp32') or 0; tex=g.get('textureRate') or 0; px=g.get('pixelRate') or 0
    bw=g.get('memoryBandwidth') or 0
    arch=(g.get('architecture') or '')
    if fp and fp>=1000: fp/=1000  # algunos en GFLOPS
    # FP32 doble que no rinde doble en juegos
    if arch in('Ampere','Ada Lovelace','Blackwell 2.0','Blackwell') : fp*=0.62
    if arch.startswith('RDNA 3') or arch.startswith('RDNA 4'): fp*=0.6
    shared = (g.get('memoryType') or '').startswith('System') or g.get('slot')=='IGP'
    if shared or not bw: bw=90 if (g.get('releaseDate') or '0')>='2022' else 45
    if (g.get('l2Cache') or 0)>=16 or arch.startswith('RDNA 2') : bw*=1.6  # caché grande (Ada / Infinity Cache)
    return fp,tex,px,bw
def raw(g,w):
    f=feats(g)
    if min(f)<=0: return None
    return math.exp(sum(wi*math.log(x) for wi,x in zip(w,f)))
import itertools
best=None
for w in itertools.product([0.2,0.3,0.4,0.5],[0,0.1,0.2,0.3],[0,0.1,0.2,0.3],[0.1,0.2,0.3,0.4]):
    if abs(sum(w)-1)>1e-6: continue
    xs=[(math.log(raw(by[k],w)),math.log(v)) for k,v in A.items() if k in by and raw(by[k],w)]
    # ajustar escala c: log v = log raw + c
    c=sum(b-a for a,b in xs)/len(xs); err=sum((a+c-b)**2 for a,b in xs)/len(xs)
    if not best or err<best[0]: best=(err,w,c)
err,w,c=best; print('err',math.sqrt(err),w,c,file=sys.stderr)
for k,v in A.items():
    if k in by: print(f'{k:28s} {v:5d} {raw(by[k],w)*math.exp(c):7.0f}',file=sys.stderr)
json.dump({'w':w,'c':c},open('/tmp/work/modelo.json','w'))

# --- factores por arquitectura (residuo medio de los anclajes, suavizado) y tope suave
from collections import defaultdict
res=defaultdict(list)
def base(g):
    r=raw(g,w); return r*math.exp(c) if r else None
for k,v in A.items():
    if k in by and base(by[k]): res[by[k].get('architecture')].append(math.log(v/base(by[k])))
fac={a:math.exp(sum(l)/len(l)*len(l)/(len(l)+1)) for a,l in res.items()}
fac.update({'Xe-LPG':fac.get('Xe-HPG',0.6),'Xe-LPG+':fac.get('Xe-HPG',0.6),'Xe2-LPG':0.8,'Xe2-HPG':fac.get('Xe2-HPG',0.8),'RDNA 3.5':fac.get('RDNA 3.0',1)})
def tope(s): return s if s<650 else 650*(s/650)**0.8
def puntaje(g):
    b=base(g)
    if not b: return None
    return tope(b*fac.get(g.get('architecture'),1.0))
print({k:round(v,2) for k,v in fac.items()},file=sys.stderr)
for k,v in A.items():
    if k in by: print(f'{k:28s} {v:5d} {puntaje(by[k]):7.0f}',file=sys.stderr)
import re
def norm(n):
    n=n.lower()
    n=re.sub(r'\(r\)|\(tm\)|®|™',' ',n)
    n=re.sub(r'\b(nvidia|amd|ati|intel|graphics|gpu|series)\b',' ',n)
    n=n.replace('laptop','mobile')
    return ' '.join(re.sub(r'[^a-z0-9 ]',' ',n).split())
FUERA=('Hopper','CDNA','Knights','Tesla','Curie','Fermi','TeraScale','VLIW','Blackwell Ultra')
out={}
for g in d:
    a=g.get('architecture') or ''
    if any(a.startswith(x) for x in FUERA) or (g.get('releaseDate') or '0')<'2010': continue
    n=g['name']
    if re.search(r'\b(Tesla|Instinct|FirePro|Quadro|Radeon Pro|Data Center|Grid|A100|H100|Embedded|Max-Q)\b',n): continue
    p=puntaje(g)
    if not p: continue
    p=A.get(n,p)
    k=norm(n)
    if k in out: continue
    out[k]=(round(p),round(g.get('memorySize') or 0,1),(g.get('releaseDate') or '0000')[:4])
# integradas y nombres genéricos de Windows (aprox., GTX 1050 Ti = 100)
for k,v in {'iris xe':(40,0,'2020'),'uhd 620':(14,0,'2017'),'uhd 630':(16,0,'2017'),'uhd':(14,0,'2019'),'hd 620':(13,0,'2016'),'hd 520':(11,0,'2015'),'arc':(85,0,'2023'),'radeon 890m':(140,0,'2024'),'radeon 760m':(85,0,'2023'),'radeon 660m':(70,0,'2022'),'radeon vega 8':(35,0,'2019'),'radeon vega 7':(40,0,'2020'),'radeon vega 6':(30,0,'2020'),'mx450':(60,2,'2020'),'mx550':(65,2,'2022'),'mx350':(35,2,'2020'),'mx250':(30,2,'2019'),'mx150':(28,2,'2017')}.items(): out[k]=v
with open('/tmp/work/gpus.tsv','w') as f:
    f.write('# Puntaje aproximado en juegos (GTX 1050 Ti = 100). Datos de especificaciones: Jr23xd23/gpu-database (Apache-2.0, Hugging Face). Modelo y anclajes: REX/CAZU.\n')
    for k,(p,m,y) in sorted(out.items()): f.write(f'{k}\t{p}\t{m}\t{y}\n')
print(len(out),file=sys.stderr)
