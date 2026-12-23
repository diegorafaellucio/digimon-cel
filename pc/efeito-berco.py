"""DOOA_REL no disco USA. python -B pc/efeito-berco.py [--verificar]
ou python -B local/pc/renascimento-poses/efeito-berco.py [--verificar].
Valida a despedida e o nascimento dos parceiros.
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
 for addr,w in [(0xc1f04,0x24010004),(0xc1f08,0x10610004),(0xc1f0c,0x86640054),
                (0xa44e8,0x0c031938),(0xa44ec,0x02002021),(0xc6510,0x90430000),
                (0xc6530,0x24040003),(0xc6408,0x0c031875)]:
  assert unpack('I',exe,addr-0x90000)[0]==w
 assert [p+0x90000 for p in range(0,len(exe)-4,4) if unpack('I',exe,p)[0]==0xc031938]==[0xa44e8]
 locs={19:[0,1,2,3,5,6,7]}
 ov=d['DOOA_REL.BIN']
 for x in (0x19e0,0x1a2c): assert unpack('3I',d['DOO2_REL.BIN'],x)==(0x2821-0x800,0xc0318dd,0x24050002)
 assert unpack('I',ov,0x210)[0]==0x24040013
 assert unpack('I',ov,0x20c)[0]==0xc03a40d
 assert unpack('HH',exe,0x127ff4-0x90000+4*19)==(3072,188)
 for p,n in [(0x714,0),(0x858,1),(0xb2c,2),(0xce8,3),(0x21a8,5),(0x22c0,6),(0x2804,7)]:
  assert unpack('I',ov,p)[0]==(0x0c031926 if n in (0,3) else 0x0c0318dd)
  assert unpack('I',ov,p+4)[0]==(0x24050000+n if n else 0x00002821)
 ids={a:[1,12,33]+([28]if a in [1,15,29,43]else [])for a in range(1,66)if a!=62}
 bancos={0:(d['SOUND/VHB/SS.VHB'],0),1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),
         4:(d['SOUND/VHB/VBALL.VHB'],0),**{8+i:(d['SOUND/VHB/ESALL.VHB'],unpack('H',exe,0x127ff4-0x90000+4*i)[0]*1024)for i in locs}}
 eventos=[]
 for id,canais in ids.items():
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  for c in canais:
   nquadros=unpack("H",mmd,unpack("I",mmd,4)[0]+unpack("I",mmd,unpack("I",mmd,4)[0]+c*4)[0])[0]&32767
   for q,ef in efeitos(mmd,n,c):
    if ef>=768:
     chave=canion['voz'](exe,id,ef) # banco 3 depende do parceiro, ver abaixo
    else:
     assert 256<=ef<512
     chave=(1,(ef-256)//16,60+ef%16)
    eventos.append((id,c,q-1,nquadros-1,chave))
def converter(banco,indice,nota):
 raw,off=bancos[banco]
 prog=indice
 if banco in (3,4):off=indice*(15 if banco==3 else 7)*2048;prog=0
 b=raw[off:]
 h,dados,fim=unpack('3I',b);assert b[h:h+4]==b'pBAV' and fim<=len(b)
 base=h+0x820+512*prog
 tons=[i for i in range(16) if b[base+32*i+7]==nota]
 if (banco,indice,nota)==(1,1,75):
  # ANGE pede 287 uma vez em #11, mas SL.VHB não tem o tom 75
  # no programa 1. SLUS 800C624C confere a nota em todos os tons.
  assert not tons and unpack('I',exe,0xc6250-0x90000)[0]==0x90420007
  return None
 i,=tons
 v=b[base+i*32:base+i*32+32]
 vag,=unpack('H',v,22);tab=unpack('256H',b,dados-512)
 start=off+dados+8*sum(tab[1:vag]);tam=tab[vag]*8
 oitava,sem=divmod(nota-v[4],12)
 passo=unpack('H',exe,0x128864-0x90000+32*sem+2*(v[5]//8))[0]>>-oitava
 assert (b[h+36+16*prog],v[3],v[5],v[6])==(64,64,0,nota)
 if banco==3 and indice==15:
  assert b[h+33+16*prog]==v[2]==0
  return None
 assert b[h+33+16*prog]==127
 pcm,loop=amostra(raw[start:start+tam])
 assert loop is None and len(pcm)-1 == (tam//16-1)*28
 print((banco,indice,nota,vag,start,tam,v[2],passo),end=' ')
 return canion['converter'](gauss,pcm[:-1],passo,v[2]/127)

verificar='--verificar' in sys.argv
def salvar(nome,b):
 if verificar:
  assert (destino/nome).read_bytes()==b,nome
 else:
  (destino/nome).write_bytes(b)

# O diretório de preparação serve só quando a atualização anterior ainda
# aguarda instalação. No PC basta o vetor EFEITOS e o acervo normal.
previa=raiz/'local/pc/desfecho-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:208]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==208
slots={}

import numpy as np, struct
def notas(nota):
 # 800C61D4 percorre 16 tons, podendo disparar várias vozes na mesma nota.
 # ESALL 19, programa 0. Preserva a tabela de passos e recompõe os loops
 # até o corte em C6420, pois o mixer de efeitos recebe uma amostra única.
 raw,off=bancos[27];b=raw[off:];h,dados,fim=unpack('3I',b)
 t=unpack('256H',b,dados-512)
 vozes=[]
 duracao={60:35,61:18,62:100,63:130,65:122,66:70,67:50}[nota]*1600
 for i in range(16):
  v=b[h+0x820+i*32:h+0x840+i*32]
  if v[7]!=nota: continue
  vag,=unpack('H',v,22)
  ini=dados+8*sum(t[1:vag])
  oitava,sem=divmod(nota-v[4],12)
  base=unpack('H',exe,0x128864-0x90000+32*sem+2*(v[5]//8))[0]
  passo=(base>>-oitava if oitava<0 else base<<oitava)
  assert b[h+33]==115 and v[3]==64
  pcm,loop=amostra(b[ini:ini+t[vag]*8])
  pcm=pcm[:-1]
  if loop is not None:
   pcm=np.concatenate((pcm[:loop],np.tile(pcm[loop:],1+int(duracao*1.4*passo/4096/len(pcm[loop:])))))
  print('ESALL 19',nota,i,vag,v[2],passo,loop)
  voz=canion['converter'](gauss,pcm,passo,v[2]/127*b[h+33]/127)
  vozes.append(np.frombuffer(voz,'<i2',offset=12)[::2].astype(float))
 saida=np.zeros(min(duracao,max(map(len,vozes))))
 for v in vozes:
  n=min(len(v),len(saida))
  saida[:n]+=v[:n]
 saida*=min(1.,31100/max(abs(saida)))
 if len(saida)==duracao:saida[-100:]*=np.linspace(1.,0.,100)
 return struct.pack('<4sII',b'PCM1',32000,0)+np.rint(saida).astype('<i2').repeat(2).tobytes()

for k in [(27,0,60+i) for i in locs[19]]+sorted(set(e[4]for e in eventos))+[(0,0,62)]:
 if k in slots:continue
 pcm=notas(k[2])if k[0]==27 else converter(*k)
 if pcm is None:
  assert k==(3,15,49)
  continue
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  if k[0]>=8:
   nome=f'berco-{k[0]-8}-8-{k[2]-60}'
  else:
   nome=f'berco-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-208,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[208:])
assert len(tags)==223 and slots[0,0,62]==222 and len(eventos)==160


dados=bytes(x for id,c,q,n,k in eventos if k in slots for x in (id,c,q,slots[k]))
salvar("sons-berco.dat",dados)
print(len(dados))
