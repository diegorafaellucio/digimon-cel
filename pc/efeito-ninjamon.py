"""python -B local/pc/ninjamon-poses/efeito-ninjamon.py [--verificar]
Depois da instalação usar python -B pc/efeito-ninjamon.py [--verificar].
PCM1 de MAYO08A e comprovação dos slots compartilhados, MMD e DG.SCN.
"""
from pathlib import Path
import numpy as np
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
 for id,cod,esp in [(0,'BOYS',{3:[(3,283),(9,283)],15:[(10,283),(15,283),(20,283)],
    16:[(33,283),(41,283)],19:[]}),
    (175,'EIGA',{0:[],2:[(4,268),(11,268)],4:[(4,268),(11,268)],
     28:[(27,268),(31,268)],46:[(27,1079),(38,268)],47:[(11,1079),(25,268)],
     48:[(6,1079),(22,268)],49:[(28,1079),(40,268)]})]:
  assert exe[0xa3b44+id*8:0xa3b44+id*8+8].rstrip(b'\0').decode()==cod
  n,=unpack("I",exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  for clipe,lista in esp.items():assert efeitos(mmd,n,clipe)==lista
 for som,marcas in {0:[53666,53874,55020],1:[53990],11:[55142]}.items():
  for o in marcas:assert unpack("2H",scn,o)==(90,8+256*som)
 assert exe[0x992d4+16*9:0x992d4+16*9+7]==b'MAYO08A'
 assert exe[0x992d4+16*9+12]&31==0
 assert unpack('HH',exe,0x127ff4-0x90000)==(0,232)
 assert canion['voz'](exe,175,1079)==(4,52,55)
 # 800C624C..800C62C0 percorre todos os tons da mesma nota e aloca uma voz por tom.
 assert unpack('I',exe,0xc62a0-0x90000)[0]==0x0c033a81
 bancos={4:(d['SOUND/VHB/VBALL.VHB'],52*7*2048),1:(d['SOUND/VHB/SL.VHB'],0),8:(d['SOUND/VHB/ESALL.VHB'],0)}
def converter(banco,indice,nota):
 raw,off=bancos[banco]
 prog=0 if banco==4 else indice
 b=raw[off:]
 h,dados,fim=unpack('3I',b);assert b[h:h+4]==b'pBAV' and fim<=len(b)
 base=h+0x820+512*prog
 tons=[i for i in range(16) if b[base+32*i+7]==nota]
 duplo=(banco,indice,nota)==(8,0,60)
 assert len(tons)==1+duplo
 canais=[]
 for i in tons:
  v=b[base+i*32:base+i*32+32]
  vag,=unpack('H',v,22);tab=unpack('256H',b,dados-512)
  start=off+dados+8*sum(tab[1:vag]);tam=tab[vag]*8
  oitava,sem=divmod(nota-v[4],12)
  passo=unpack('H',exe,0x128864-0x90000+32*sem+2*(v[5]//8))[0]>>-oitava
  assert (b[h+36+16*prog],v[6],b[h+33+16*prog])==(64,nota,127)
  if duplo:
   assert (i,vag,v[3],v[5]) in [(0,1,1,0),(1,1,126,50)]
  else:
   assert (v[3],v[5])==(64,0)
  pcm,loop=amostra(raw[start:start+tam])
  assert loop is None and len(pcm)-1 == (tam//16-1)*28
  print((banco,indice,nota,vag,start,tam,v[2],passo),end=' ')
  som=canion['converter'](gauss,pcm[:-1],passo,v[2]/127)
  if not duplo:return som
  canais.append((v[3],np.frombuffer(som,dtype='<i2',offset=12)[::2]))
 # A nota 60 usa o mesmo VAG com duas afinações e panoramas opostos.
 saida=np.zeros((max(len(s) for _,s in canais),2),dtype='f8')
 for pan,s in canais:
  saida[:len(s),0]+=s.astype(float)*min(1,(127-pan)/63)
  saida[:len(s),1]+=s.astype(float)*min(1,pan/64)
 assert np.max(np.abs(saida))<32767
 return som[:12]+np.rint(saida).astype('<i2').tobytes()

verificar='--verificar' in sys.argv
def salvar(nome,b):
 if verificar:
  assert (destino/nome).read_bytes()==b,nome
 else:
  (destino/nome).write_bytes(b)

# Verifica o prefixo anterior e reaproveita efeitos com PCM idêntico.
som=(pc/'src/som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:111]
orig={hashlib.sha256((pc/'recursos/som'/(tag+'.pcm')).read_bytes()).hexdigest():i for i,tag in enumerate(tags)}
assert len(orig)==111
slots={}
for k in [(1,0,72),(1,1,71),(8,0,60),(8,0,61),(8,0,71),(4,52,55)]:
 pcm=converter(*k)
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  assert k[0] in (4,8)
  nome=f'ninjamon-8-{k[2]-60}' if k[0]==8 else 'ninjamon-voz-4-52-55'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
 print(tags[slots[k]],slots[k])
assert list(slots.values())==[26,18,111,112,12,113]
print(slots)
