"""FRZL e abrigo de Frigimon, disco USA. python -B pc/efeito-frigimon.py [--verificar]
ou python -B local/pc/frigimon-poses/efeito-frigimon.py [--verificar].
Confere os sons de EYUK e do treinador, o resgate na neve e o anúncio.
"""
from pathlib import Path
import runpy,sys,re,hashlib,json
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
 # A cena comum dos 13 mapas frios remete ao script 203, evento 51.
 assert unpack('I',scn,4*203)==(673792,)
 assert unpack('2H',scn,673842)==(86,0x17FC)
 assert unpack('2H',scn,673866)==(86,0x2BFC)
 assert unpack('4H',scn,673890)==(86,0x11FC,0x894B,0x3301)
 assert unpack('2H',scn,383242)==(86,0x0B05)
 assert unpack('Hhhh',scn,383568)==(0x054E,-540,-336,1)
 assert unpack('Hhhh',scn,383582)==(0x054E,93,-1700,1)
 frio=json.loads((pc/'recursos/dados/campanha.json').read_text(encoding='utf8'))['inverno']['frio']
 assert len(frio)==13
 areas={f['area'] for f in frio}|{137}
 assert [exe[0x992d4+16*a+12]&31 for a in areas]==[11]*len(areas)
 locs={11:{1:[673850],2:[673858],11:[383630]}}
 for ef,pontos in locs[11].items():
  for p in pontos:
   assert unpack('2H',scn,p)==(90,8+256*ef)
 bancos={0:(d['SOUND/VHB/SS.VHB'],0),1:(d['SOUND/VHB/SL.VHB'],0),**{8+i:(d['SOUND/VHB/ESALL.VHB'],unpack('H',exe,0x127ff4-0x90000+4*i)[0]*1024)for i in locs}}
 eventos=[]
 for id in (0,145):
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  assert cod==('BOYS' if id==0 else 'EYUK')
  canais=[0,3,7,15,19,24,25] if id==0 else [0,4,11]
  for c in canais:
   nquadros=unpack("H",mmd,unpack("I",mmd,4)[0]+unpack("I",mmd,unpack("I",mmd,4)[0]+c*4)[0])[0]&32767
   for q,ef in efeitos(mmd,n,c):
    assert ef==(283 if not id else 269)
    eventos.append((id,c,q-1,nquadros-1,(1,(ef-256)//16,60+ef%16)))
def converter(banco,indice,nota):
 raw,off=bancos[banco]
 prog=indice
 b=raw[off:]
 h,dados,fim=unpack('3I',b);assert b[h:h+4]==b'pBAV' and fim<=len(b)
 base=h+0x820+512*prog
 tons=[i for i in range(16) if b[base+32*i+7]==nota]
 i,=tons
 v=b[base+i*32:base+i*32+32]
 vag,=unpack('H',v,22);tab=unpack('256H',b,dados-512)
 start=off+dados+8*sum(tab[1:vag]);tam=tab[vag]*8
 oitava,sem=divmod(nota-v[4],12)
 passo=unpack('H',exe,0x128864-0x90000+32*sem+2*(v[5]//8))[0]>>-oitava
 assert (b[h+36+16*prog],v[3],v[5],v[6])==(64,64,0,nota)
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
previa=raiz/'local/pc/mojyamon-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:175]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==175
slots={}
for k in [(8+a,0,60+i) for a,sons in locs.items()for i in sons]+sorted(set(e[4] for e in eventos)):
 if k in slots:
  continue
 pcm=converter(*k)
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  assert k[0]==19
  nome=f'frigimon-8-{k[2]-60}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-175,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[175:])

assert slots=={(19,0,61):175,(19,0,62):66,(19,0,71):12,(1,0,73):16,(1,1,71):18}
assert len(eventos)==7
assert [(id,c,q,slots[s]) for id,c,q,n,s in eventos]==[
 (0,3,2,18),(0,3,8,18),(0,15,9,18),(0,15,14,18),(0,15,19,18),
 (145,4,3,16),(145,4,13,16)]
