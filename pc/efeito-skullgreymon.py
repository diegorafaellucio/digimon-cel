"""YAKA e SAIB no disco USA. python -B pc/efeito-skullgreymon.py [--verificar]
ou python -B local/pc/skullgreymon-poses/efeito-skullgreymon.py [--verificar].
Valida a marcha, os gestos do treinador, o alçapão, as portas e as vozes dos guardiões.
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
 locs={4:{1:[184552],2:[184396,184404],3:[172498,184512],4:[155886,155958],5:[155914,155962],8:[158392],9:[569902],13:[569730]}}
 assert unpack('4H',scn,193154)==(86,0x1505,86,0x1506)
 assert unpack('I',exe,0xc1a44-0x90000)[0]==0x1040007d
 for area,amb in [(51,4),(52,4),(56,4),(63,4),(67,4),(68,4),(221,4)]:
  assert exe[0x992d4+16*area+12]&31==amb
  for ef,pontos in locs[amb].items():
   for p in pontos:
    assert unpack('2H',scn,p)==(90,8+256*ef)
 bancos={1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),
         4:(d['SOUND/VHB/VBALL.VHB'],0),**{8+i:(d['SOUND/VHB/ESALL.VHB'],unpack('H',exe,0x127ff4-0x90000+4*i)[0]*1024)for i in locs}}
 eventos=[]
 for id in (0,148,90,177,157,6):
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  canais={0:[2,3,12,15,16,18,19,20,24,25,26],148:[0,28,29,46,48,49,51],90:[0,46,47,48,49],177:[0,28,29,30],157:[0,28],6:[0,28]}[id]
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
previa=raiz/'local/pc/frigimon-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:176]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==176
slots={}
vozes=exe[0x127efc-0x90000:0x127efc-0x90000+66]
for k in [(8+a,0,60+i) for a,sons in locs.items()for i in sons]+sorted(set(e[4] for e in eventos))+[(3,i,49) for i in sorted(set(vozes[1:])-{15})]:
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
   nome=f'skullgreymon-{k[0]-8}-8-{k[2]-60}'
  else:
   nome=f'skullgreymon-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-176,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[176:])
print([(id,c,q,p,slots.get(k)) for id,c,q,p,k in eventos])

assert len(eventos)==35
assert [slots[(12,0,60+n)] for n in locs[4]]==list(range(176,184))
assert [(i,slots.get((3,x,49))) for i,x in enumerate(vozes)if i and i!=62 and x==15]==[(14,None)]
print('indices de parceiro', [slots.get((3,x,49),0) for x in vozes])

# #29 no evento pede banco 3, nota 49. O banco depende do parceiro
# em 800A44E8. A nota do bloco 15 só representa silêncio em Monzaemon.
assert [slots.get((3,x,49),0) for x in vozes]==[
 42,42,42,118,118,119,120,84,119,127,121,122,126,42,0,42,42,118,118,124,127,84,123,
 120,121,189,119,42,126,42,42,118,118,125,120,122,125,42,123,122,126,126,128,42,
 42,118,118,123,120,121,84,124,120,120,119,42,118,118,42,84,124,121,123,120,119,128]
assert tags[176:]==['skullgreymon-4-8-1', 'skullgreymon-4-8-2', 'skullgreymon-4-8-3', 'skullgreymon-4-8-4', 'skullgreymon-4-8-5', 'skullgreymon-4-8-8', 'skullgreymon-4-8-9', 'skullgreymon-4-8-13', 'skullgreymon-voz-1-0-60', 'skullgreymon-voz-1-0-61', 'skullgreymon-voz-4-24-54', 'skullgreymon-voz-4-24-55', 'skullgreymon-voz-4-37-54', 'skullgreymon-voz-3-14-49']
for ator,c,alvo in [
 (148,29,[(28,None),(44,16),(57,16)]),(148,46,[(20,187)]),
 (148,48,[(2,186),(30,187),(40,35)]),(148,49,[(6,186)]),
 (148,51,[(2,186),(16,35),(26,187)]),(90,46,[(10,141)]),
 (90,47,[(1,188),(30,141),(39,7),(46,7),(52,140)]),
 (90,48,[(1,188),(34,140)]),(90,49,[(2,188)]),
 (177,30,[(18,184),(26,184),(31,184),(46,185),(60,26)])]:
 assert [(q,slots.get(k)) for a,b,q,p,k in eventos if a==ator and c==b]==alvo
