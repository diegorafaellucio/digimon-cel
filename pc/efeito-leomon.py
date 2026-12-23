"""python -B local/pc/leomon-poses/efeito-leomon.py [--verificar]
Depois da instalação usar python -B pc/efeito-leomon.py [--verificar].
PCM1 de GIAS07, GIAS09 e LEOM01 e comprovação dos slots compartilhados, MMD e DG.SCN.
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
 for id,cod,esp in [
    (0,'BOYS',{0:[],2:[(4,283),(14,283)],3:[(3,283),(9,283)],7:[],16:[(33,283),(41,283)],19:[],25:[]}),
    (151,'EPAT',{0:[],4:[(13,267)]}),
    (125,'EGOB',{0:[],4:[(4,272),(12,272)],40:[(10,261)]}),
    (166,'ELEO',{0:[],4:[(3,272),(11,272)],22:[],24:[],25:[],28:[(8,272),(32,258)]})]:
  assert exe[0xa3b44+id*8:0xa3b44+id*8+8].rstrip(b'\0').decode()==cod
  n,=unpack("I",exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  for clipe,lista in esp.items():assert efeitos(mmd,n,clipe)==lista
 for addr,som in [(213556,0x0108),(218752,0x1108),(323844,0x0708),(324188,0x0700)]:
  assert unpack('2H',scn,addr)==(90,som)
 # PStat 245 = 3 em GIAS07 fixa o bloco 11, sequência 2, já convertido.
 assert unpack('3H',scn,213444)==(0x1e,0x03f5,0x0b5d)
 assert unpack('I',exe,0x1155b8-0x90000+3*4)[0]==0x801055f8
 assert unpack('5I',exe,0x1055f8-0x90000)==(0x2402000b,0xa2220000,0x24020002,0x10000020,0xa2020000)
 assert unpack('BB',exe,0xa03b8+2*18)==(11,2)
 assert (pc/'recursos/dados/vitrola.tsv').read_text('utf8').splitlines()[19].split('\t')[:4]==['18','Leomon Theme','10','2']
 tema=(pc/'recursos/som/vitrola/18.pcm').read_bytes()
 assert tema[:4]==b'PCM1' and unpack('2I',tema,4)==(32000,3871) and len(tema)==12+251548*4
 bancos={1:(d['SOUND/VHB/SL.VHB'],0),0:(d['SOUND/VHB/SS.VHB'],0)}
 for area,mapa,indice,pos,kb in [(76,b'GIAS07',3,554,76),(78,b'GIAS09',14,2478,158),(113,b'LEOM01',2,332,222)]:
  p=0x992d4+16*area
  assert exe[p:p+6]==mapa and exe[p+12]&31==indice
  assert unpack('HH',exe,0x127ff4-0x90000+indice*4)==(pos,kb)
  bancos[area]=(d['SOUND/VHB/ESALL.VHB'],pos*1024)
 # No campo 0 usa SS e 1 usa SL. O vetor em 80127eac está na captura
 # de RAM de referência do próprio disco. Não exigir a captura no PC.
 captura=raiz/'local/pc/referencia-luta/g.ram'
 if captura.exists():
  ram=captura.read_bytes()
  for i in [0,1]:
   vh=bancos[i][0];a=unpack('I',ram,0x127eac+4*i)[0]-0x80000000
   h=unpack('I',vh)[0]
   assert ram[a:a+32]==vh[h:h+32]
   assert ram[a+0x820:a+0xc20]==vh[h+0x820:h+0xc20]
def converter(banco,indice,nota):
 raw,off=bancos[banco]
 prog=indice
 b=raw[off:]
 h,dados,fim=unpack('3I',b);assert b[h:h+4]==b'pBAV' and fim<=len(b)
 base=h+0x820+512*prog
 tons=[i for i in range(16) if b[base+32*i+7]==nota]
 assert len(tons)==1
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
  return som

verificar='--verificar' in sys.argv
def salvar(nome,b):
 if verificar:
  assert (destino/nome).read_bytes()==b,nome
 else:
  (destino/nome).write_bytes(b)

# Verifica o prefixo anterior e reaproveita efeitos com PCM idêntico.
som=(pc/'src/som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:114]
orig={hashlib.sha256((pc/'recursos/som'/(tag+'.pcm')).read_bytes()).hexdigest():i for i,tag in enumerate(tags)}
assert len(orig)==114
slots={}
for k in [(1,0,62),(1,0,65),(1,0,71),(1,1,60),(1,1,71),(76,0,61),(78,1,61),(113,0,67),(0,0,67)]:
 pcm=converter(*k)
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  nome=f'leomon-8-{k[1]*16+k[2]-60}' if k[0]>1 else f'leomon-{k[0]}-{k[1]*16+k[2]-60}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
 print(tags[slots[k]],slots[k],(len(pcm)-12)//4)
assert list(slots.values())==[7,35,8,10,18,114,19,115,116]
print(slots)
