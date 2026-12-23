"""python -B local/pc/fatorial-poses/efeito-fatorial.py [--verificar]
Depois de instalar em pc/, python -B pc/efeito-fatorial.py [--verificar].
PCM1 e marcas em tempo de clipe. 8/10 repete o efeito 12. O banco 3 é
carregado pelo companheiro na cena e não remapeado por entidade.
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
 locs={2:[444778,444844],3:[448702,449258,449862],
 4:[448856,449442,450030,450166],5:[436704,440808],6:[436730],
 9:[430322,430384,431112,431664,431870,432092,432310],
 10:[436514,447184,567414],11:[446604,447046,566334],13:[566270,566342]}
 for som,marcas in locs.items():
  for o in marcas:assert unpack("2H",scn,o)==(90,8+256*som)
 for a in (155,157,158,159,160,220):
  assert exe[0x992d4+16*a+12]&31==8
 pos,n=unpack('HH',exe,0x127ff4-0x90000+4*8)
 assert (pos,n)==(1416,222)
 bancos={1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),8:(d['SOUND/VHB/ESALL.VHB'],pos*1024)}
 eventos=[]
 for id in [i for i in range(66) if i!=62]+[135,160,161,92]:
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  canais={0:[2,3,7,16,19,22,24,25],135:[0,2,4,28],160:[0],161:[0,2,4,28,43],92:[0]}.get(id,[2,22,23])
  for c in canais:
   nquadros=unpack("H",mmd,unpack("I",mmd,4)[0]+unpack("I",mmd,unpack("I",mmd,4)[0]+c*4)[0])[0]&32767
   for q,ef in efeitos(mmd,n,c):
    if id==135 and c==28:
     assert ef in (820,818)
     continue
    if ef>=768:
     chave=canion['voz'](exe,id,ef)
    else:
     assert 256<=ef<512
     chave=(1,(ef-256)//16,60+ef%16)
    eventos.append((id,c,q-1,nquadros-1,chave))
def converter(banco,indice,nota):
 raw,off=bancos[banco]
 prog=indice
 if banco==3:off=indice*15*2048;prog=0
 b=raw[off:]
 h,dados,fim=unpack('3I',b);assert b[h:h+4]==b'pBAV' and fim<=len(b)
 base=h+0x820+512*prog
 i,=[i for i in range(16) if b[base+32*i+7]==nota]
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

# Verifica o prefixo anterior e reaproveita efeitos com PCM idêntico.
som=(pc/'src/som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:73]
orig={hashlib.sha256((pc/'recursos/som'/(tag+'.pcm')).read_bytes()).hexdigest():i for i,tag in enumerate(tags)}
assert len(orig)==73
slots={}
vozes=exe[0x127efc-0x90000:0x127efc-0x90000+66]
viaveis=sorted(set(vozes[1:62]+vozes[63:])-{15})
for k in [(8,0,60+i) for i in locs]+sorted(set(e[4] for e in eventos))+[(3,i,n) for i in viaveis for n in (50,52)]:
 if k in slots:
  continue
 pcm=converter(*k)
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  if k[0]==8:
   nome=f'fatorial-8-{k[2]-60}'
  else:
   assert k[0]==3
   nome=f'fatorial-voz-3-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
assert len(tags)==111
assert [slots[(8,0,60+i)] for i in locs]==[73,74,75,76,77,78,12,79,80]
assert slots[(1,0,64)]==34 and slots[(1,0,62)]==7 and slots[(1,1,68)]==40
# Som do clipe 28 de ENUM. 800C1EE8 conserva banco 3, as notas 52 e 50.
# O fallback 15 é silencioso, inclusive para Monzaemon, id 14.
assert [converter(3,15,nota)for nota in (50,52)]==[None,None]
with DISC.open('rb') as f:
 d=Disc(f)
 assert efeitos(d['CHDAT/MMD4/ENUM.MMD'],unpack('I',exe,0x9ceb4+52*135+20)[0],28)==[
   (5,820),(28,818),(38,818),(46,818)]
# 66 pares de voz seguidos de [id, clipe, quadro, período de marcha/corrida ou 0, slot].
saida=bytearray(2*66)
for i in range(1,66):
 if i==62 or vozes[i]==15:continue
 for j,nota in enumerate((50,52)):
  saida[2*i+j]=slots[(3,vozes[i],nota)]
vistos=set()
for id,c,q,p,k in eventos:
 assert (id,c,q) not in vistos
 vistos.add((id,c,q))
 saida.extend([id,c,q,p if c in (2,3,4)else 0,slots[k]])
salvar('sons-fatorial.dat',saida)
print('Sons novos',len(tags)-73,'marcas MMD',len(vistos),'canais de voz ativos',sum(bool(x) for x in saida[:132])//2)
