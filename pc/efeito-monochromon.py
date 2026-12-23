"""GCAN11 no disco USA. python -B pc/efeito-monochromon.py [--verificar]
ou python -B local/pc/monochromon-poses/efeito-monochromon.py [--verificar].
Verifica as marcas MMD existentes antes de gerar os sons de DG.SCN.
"""
from pathlib import Path
import runpy,sys,re,hashlib
pasta = Path(__file__).resolve().parent
instalado = (pasta/'exportar-som.py').is_file()
raiz = pasta.parent if instalado else pasta.parents[2]
destino = pasta/'recursos/som' if instalado else pasta
sys.path.insert(0,str(raiz/'src/maps'))
from referencias import DISC,Disc,unpack
pc=raiz/'pc'
canion=runpy.run_path(str(pc/'efeito-canion.py'))
efeitos=runpy.run_path(str(pc/'efeito-bakemon.py'))['efeitos']
amostra=runpy.run_path(str(pc/'exportar-som.py'))['amostra']
gauss=canion['gauss']()
with DISC.open('rb')as f:
 d=Disc(f);exe=d['SLUS_010.32']
 scn=d['SCN/DG.SCN']
 assert unpack("2H",scn,151580)==(86,0x1c05)
 assert unpack("2H",scn,155196)==(90,0x0a08)
 for script in range(199,203):
  inicio,fim=unpack("II",scn,script*4)
  assert [unpack('3H',scn,p)[1:]for p in range(inicio,fim,2)if unpack('H',scn,p)[0]==90]==[(0x608,103),(0x1700,103),(0x708,103),(0x608,103),(0x608,103)]
  assert unpack("6H",scn,inicio+24)==(103,20,((script-193)<<8)|0x4e,65035,65028,0)
 assert exe[0x992d4+16*49+12]&31==6
 pos,n=unpack('HH',exe,0x127ff4-0x90000+24)
 assert (pos,n)==(1108,238)
 bancos={0:(d['SOUND/VHB/SS.VHB'],0),1:(d['SOUND/VHB/SL.VHB'],0),8:(d['SOUND/VHB/ESALL.VHB'],pos*1024)}
 for id,esperado in [(0,[(4,283),(14,283)]),(165,[(4,269),(16,269)]),(80,[(4,272),(14,272)]),
                   (68,[(4,272),(12,272)]),(99,[(11,260)]),(93,[(3,267),(13,267)])]:
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n,=unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  assert efeitos(mmd,n,2)==esperado
  assert not efeitos(mmd,n,0)
  if id==165:assert not efeitos(mmd,n,28)
def converter(banco,indice,nota):
 raw,off=bancos[banco]
 prog=indice
 b=raw[off:]
 h,dados,fim=unpack('3I',b);assert b[h:h+4]==b'pBAV' and fim<=len(b)
 base=h+0x820+512*prog
 tons=[i for i in range(16) if b[base+32*i+7]==nota]
 # 800C624C..800C62C4 percorre os 16 tons e aloca uma voz a
 # cada correspondência. A venda usa dois tons no programa 1.
 camadas=[]
 if (banco,indice,nota)==(0,1,67):
  assert tons==[10,11]
  assert unpack("I",exe,0xc6250-0x90000)==(0x90420007,)
  assert unpack("I",exe,0xc62a0-0x90000)==(0x0c033a81,)
  assert unpack("4I",exe,0xc62b4-0x90000)==(0x22100001,0x22730020,0x2a010010,0x1420ffe2)
 else:assert len(tons)==1
 for i in tons:
  v=b[base+i*32:base+i*32+32]
  vag,=unpack('H',v,22);tab=unpack('256H',b,dados-512)
  start=off+dados+8*sum(tab[1:vag]);tam=tab[vag]*8
  oitava,sem=divmod(nota-v[4],12)
  passo=unpack('H',exe,0x128864-0x90000+32*sem+2*(v[5]//8))[0]>>-oitava
  assert (b[h+36+16*prog],v[6],b[h+33+16*prog])==(64,nota,127)
  assert (v[3],v[5])==(64,0)
  pcm,loop=amostra(raw[start:start+tam])
  assert loop is None and len(pcm)-1 == (tam//16-1)*28
  print((banco,indice,nota,vag,start,tam,v[2],passo),end=' ')
  som=canion['converter'](gauss,pcm[:-1],passo,v[2]/127)
  camadas.append(som)
 if len(camadas)==1:return camadas[0]
 import numpy as np
 mix=np.zeros((max(map(len,camadas))-12)//2,dtype=np.int32)
 for pcm in camadas:
  x=np.frombuffer(pcm,dtype='<i2',offset=12)
  mix[:len(x)]+=x
 pico=int(np.max(np.abs(mix)))
 print('Mixagem',len(mix)//2,'quadros, pico',pico)
 return camadas[0][:12]+np.rint(mix*min(1.,31000/pico)).astype('<i2').tobytes()

verificar='--verificar' in sys.argv
def salvar(nome,b):
 if verificar:
  assert (destino/nome).read_bytes()==b,nome
 else:
  (destino/nome).write_bytes(b)

previa=raiz/'local/pc/vademon-poses'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:155]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=next(p/a.name for p in (previa,previa.parent/"etemon-poses") if (p/a.name).exists())
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==155
slots={}
for k in [(8,0,66),(8,0,67),(8,0,70),(0,1,67),(1,0,73),(1,1,60),(1,0,64),(1,0,71),(1,1,71)]:
 pcm=converter(*k)
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  nome=f'monochromon-{k[0]}-{k[1]*16+k[2]-60}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
 print(tags[slots[k]],slots[k],(len(pcm)-12)//4)
print(slots)
assert list(slots.values())==[155,156,12,157,16,10,34,8,18]
assert tags[155:]==['monochromon-8-6','monochromon-8-7','monochromon-0-23']
