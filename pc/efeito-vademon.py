"""MIHA06 no disco USA. python -B pc/efeito-vademon.py [--verificar]
ou python -B local/pc/vademon-poses/efeito-vademon.py [--verificar].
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
 for addr,w in [(0xc1f04,0x24010004),(0xc1f08,0x10610004),(0xc1f0c,0x86640054),
                (0xa44e8,0x0c031938),(0xa44ec,0x02002021),(0xc6510,0x90430000),
                (0xc6530,0x24040003),(0xc6408,0x0c031875)]:
  assert unpack('I',exe,addr-0x90000)[0]==w
 assert [p+0x90000 for p in range(0,len(exe)-4,4) if unpack('I',exe,p)[0]==0xc031938]==[0xa44e8]
 locs={5:[594788,594844,594858,594872,595378],6:[595032],8:[595406]}
 for som,marcas in locs.items():
  for o in marcas:assert unpack("2H",scn,o)==(90,8+256*som)
 for offset,palavras in [(594468,(0xfd52,350,65486,0)),(594624,(0xfd52,350,50,1)),
        (594818,(0xfc4e,64786,65486,1)),(594836,(0x054e,225,1066,1)),
        (594850,(0x054e,65261,1066,0)),(594864,(0x054e,65473,453,0)),
        (594878,(0x054e,65410,409,0)),(595040,(86,0x1c05)),(595048,(86,0xffd)),
        (595314,(86,0x1605,103,15,86,0x1605,103,15)),(595354,(0x054e,155,64359,1))]:
  assert unpack(f'{len(palavras)}H',scn,offset)==palavras,(offset,palavras)
 assert exe[0x992d4+16*234+12]&31==2
 pos,n=unpack('HH',exe,0x127ff4-0x90000+8)
 assert (pos,n)==(332,222)
 bancos={1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),
         4:(d['SOUND/VHB/VBALL.VHB'],0),8:(d['SOUND/VHB/ESALL.VHB'],pos*1024)}
 eventos=[]
 for id in (0,28,150):
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  canais={0:[2,3,15,16,19,24],28:[22],150:[0,2,4,28]}[id]
  for c in canais:
   nquadros=unpack("H",mmd,unpack("I",mmd,4)[0]+unpack("I",mmd,unpack("I",mmd,4)[0]+c*4)[0])[0]&32767
   for q,ef in efeitos(mmd,n,c):
    if ef>=768:
     chave=canion['voz'](exe,id,ef)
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
previa=raiz/'local/pc/etemon-poses'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:153]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==153
slots={}
for k in [(8,0,60+i) for i in locs]+sorted(set(e[4] for e in eventos)):
 if k in slots:
  continue
 pcm=converter(*k)
 if pcm is None:
  assert k==(1,1,75)
  continue
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  if k[0]==8:
   nome=f'vademon-8-{k[2]-60}'
  else:
   nome=f'vademon-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-153,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[153:])
print([(id,c,q,p,slots[k]) for id,c,q,p,k in eventos])
assert [slots[(8,0,i)] for i in (65,66,68)]==[153,154,12]
assert tags[153:]==['vademon-8-5','vademon-8-6']
assert [(id,c,q,p,slots[k]) for id,c,q,p,k in eventos]==[
 (0,2,3,20,18),(0,2,13,20,18),(0,3,2,12,18),(0,3,8,12,18),
 (0,15,9,26,18),(0,15,14,26,18),(0,15,19,26,18),(0,16,32,50,18),(0,16,40,50,18),
 (150,2,5,22,63),(150,2,16,22,63),(150,4,4,18,63),(150,4,13,18,63)]
