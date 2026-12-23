"""python -B pc/exportar-transferencia.py [--verificar]. Figuras de MGEN99 em BGR555."""
from pathlib import Path
import sys, struct
pasta=Path(__file__).resolve().parent
instalado=(pasta/'exportar-som.py').exists()
raiz=pasta.parent if instalado else pasta.parents[2]
destino=(pasta/'recursos/dados' if instalado else pasta)/'transferencia.dat'
sys.path.insert(0,str(raiz/'src/maps'))
from referencias import DISC,Disc,unpack
with DISC.open('rb')as f:
 d=Disc(f);m=d[next(k for k in d.files if k.endswith('/MGEN99.MAP'))]
 scn=d['SCN/DG.SCN']
base=unpack('I',m,20)[0]
n=unpack('H',m,base)[0]
ob=base+4+18*n
figuras=[unpack('9h',m,base+2+18*i) for i in range(n)]
objetos=[unpack('19h',m,ob+38*i) for i in range(unpack('H',m,ob-2)[0])]
def cor(x,y,b):
 pos=unpack('I',m,4+(x//256-(2 if b==4 else 0))*4)[0]
 raw=pos+20+unpack('I',m,pos+8)[0]
 if b==4:
  k=m[raw+y*128+(x%256)//2] >> (x%2*4) & 15
 else:
  k=m[raw+y*256+x%256]
 c=unpack("H",m,pos+20+2*k)[0]
 return c

assert len(figuras)==16 and len(objetos)==13
assert objetos[2][:2]==(2,3) and objetos[2][8:10]==(5,5)
assert objetos[11][:2]==(12,13) and objetos[11][8:10]==(1,1)
assert objetos[12][:2]==(14,15) and objetos[12][8:10]==(2,2)
assert unpack('2H',scn,581190)==(90,0x808)
assert unpack('2H',scn,581226)==(0x800,87)
assert unpack('2H',scn,581658)==(0x076C,0xFCD8)
assert unpack('2H',scn,581766)==(0x14fe,0x2d64)
bloco=bytearray(b'TRF1'+bytes(16*12))
for i,(u,v,w,h,*_)in enumerate(figuras):
 o=next(o for o in objetos if i in o[:8])
 struct.pack_into("<I4H",bloco,4+12*i,len(bloco),*o[16:18],w,h)
 for y in range(h):
  for x in range(w):
   bloco.extend(struct.pack("<H",cor(u+x,v+y,4 if i>=12 else 8)))
if '--verificar' in sys.argv:
 assert destino.read_bytes()==bloco
else:
 destino.write_bytes(bloco)
print(len(figuras),'figuras',len(objetos),'objetos',len(bloco),'bytes')
