"""Monte Infinito no disco USA. python -B pc/efeito-megadramon.py [--chefes] [--verificar]
ou python -B local/pc/megadramon-poses/efeito-megadramon.py [--chefes] [--verificar].
Valida a marcha, os gestos do treinador, vozes e ataques dos guardiões.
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
 chefes='--chefes' in sys.argv
 locs={}
 assert unpack('4H',scn,615340)==(0xb4e,0,0,1)
 assert unpack('4H',scn,615434)==(0xfd52,43,1754,1)
 assert unpack('4H',scn,615380)==(0xb4a,0xb48,30,101)
 assert unpack('I',exe,0xc1d9c-0x90000)[0]==0x2442ffff
 assert unpack('I',exe,0xc1dac-0x90000)[0]==0x14400006
 ids={0:[3],172:[0,2,4,46,47,48,49]}
 if chefes:
  ids.update({0:[3,7,17,19,20],138:[30],130:[0,2,4,28,46,47,48,49],131:[0,2,4,28,29,30,46,47,48,49],136:[0,2,4,46,47,49,53]})
 bancos={1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),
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
previa=raiz/'local/pc/skullgreymon-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:190]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==190
slots={}
prioridade=lambda k:(0 if k in [(1,1,71),(1,1,61)] or k[:2]==(4,48) else 1,k)
for k in sorted(set(e[4] for e in eventos),key=prioridade):
 if k in slots:
  continue
 pcm=converter(*k)
 if pcm is None:
  assert k==(3,15,49)
  continue
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  if k[0]>=8:
   nome=f'megadramon-{k[0]-8}-8-{k[2]-60}'
  else:
   nome=f'megadramon-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-190,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[190:])
print([(id,c,q,p,slots.get(k)) for id,c,q,p,k in eventos])


assert len(eventos)==(53 if chefes else 9)
assert tags[190:]==[f'megadramon-voz-4-{a}-{b}' for a in ([48,6,7,12] if chefes else [48])for b in (54,55)]
assert exe[0x127f40-0x90000+115]==exe[0x127f40-0x90000+172]==48
canais={
 (172,4):[(2,62)],(172,46):[(10,191)],(172,47):[(20,191)],(172,48):[(20,191)],(172,49):[(2,190),(32,191)]}
if chefes:
 canais.update({
 (0,17):[(8,7),(12,7)],(130,28):[],(130,46):[(10,193),(21,10)],(130,47):[(5,193)],(130,48):[(7,192)],(130,49):[(16,193)],
 (131,4):[(2,9)],(131,29):[(14,35)],(131,30):[],(131,46):[(9,195),(10,9)],(131,47):[(6,194)],
 (131,48):[(9,9),(26,9),(30,194),(35,9),(40,9),(44,9),(48,9),(56,9)],(131,49):[(4,194),(19,195),(20,9)],
 (136,2):[(2,16),(12,16)],(136,46):[(20,197)],(136,47):[(9,196),(40,197),(57,16)],
 (136,49):[(2,196),(24,197),(42,16)],(136,53):[(0,196),(26,197),(31,197),(36,197)]})
for (id,c),marcas in canais.items():
 assert [(q,slots[k])for a,b,q,f,k in eventos if (a,b)==(id,c)]==marcas
