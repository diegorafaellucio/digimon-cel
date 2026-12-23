"""Monte Infinito no disco USA. python -B pc/efeito-desfecho.py [--verificar]
ou python -B local/pc/desfecho-poses/efeito-desfecho.py [--verificar].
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
 locs={17:[0,1,3,6,7,8,12,13,14]}
 assert exe[0x992d4+225*16+12]&31==17
 for p,n in [(577824,3),(577880,0),(579074,6),(579168,1),(579800,6),(580074,7),(581190,8),(581770,12),(581778,13),(581786,14),(581794,12)]:
  assert unpack('2H',scn,p)==(90,8+n*256)
 ids={0:[2,3,5,11,19,22,23],115:[0,28,43,46,48,50,52],116:[0,2,28,29],117:[0,32],129:[0],131:[0],174:[0,4,28,46,47,48,49]}
 assert unpack('2H',scn,471558)==(90,7*256)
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
previa=raiz/'local/pc/megadramon-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:198]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==198
slots={}
prioridade=lambda k:(0 if k in [(1,1,71),(1,1,61)] or k[:2]==(4,48) else 1,k)
for k in [(0,0,67)]+[(8+a,0,60+i)for a,sons in locs.items()for i in sons]+sorted(set(e[4] for e in eventos),key=prioridade):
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
   nome=f'desfecho-{k[0]-8}-8-{k[2]-60}'
  else:
   nome=f'desfecho-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-198,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[198:])
print([(id,c,q,p,slots.get(k)) for id,c,q,p,k in eventos])


assert len(eventos)==35
assert tags[198:]==[f'desfecho-17-8-{i}'for i in locs[17][1:]]+[f'desfecho-voz-4-50-{i}'for i in (54,55)]
assert [slots[(25,0,60+i)]for i in locs[17]]==[12,198,199,200,201,202,203,204,205]
assert slots[(0,0,67)]==116
assert exe[0x127f40-0x90000+115]==exe[0x127f40-0x90000+172]==48
for id,c,marcas in [
 (0,2,[(3,18),(13,18)]),(0,3,[(2,18),(8,18)]),(0,11,[(20,18)]),
 (115,28,[(6,37),(16,37)]),(115,43,[(18,37),(24,37),(42,35)]),
 (115,46,[(10,191)]),(115,48,[(7,37),(34,191)]),(115,50,[(35,190)]),
 (115,52,[(5,37),(13,37),(40,190),(132,37)]),(116,2,[(2,18),(14,18)]),
 (117,32,[(22,26),(33,26),(47,26)]),(174,4,[(5,10),(15,10)]),
 (174,46,[(12,206),(41,26),(44,26),(46,26),(77,10)]),(174,47,[(34,207)]),
 (174,48,[(60,207),(71,10)]),(174,49,[(17,206),(31,207)])]:
 assert [(q,slots[k])for a,b,q,f,k in eventos if (a,b)==(id,c)]==marcas
