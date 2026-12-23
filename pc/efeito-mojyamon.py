"""FRZL14 e FRZL15, disco USA. python -B pc/efeito-mojyamon.py [--verificar]
ou python -B local/pc/mojyamon-poses/efeito-mojyamon.py [--verificar].
Confere os sons de EMOJ, as três partidas e o anúncio de recrutamento.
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
 # As três linhas de cada irmão são endereçadas separadamente em SLUS.
 trocas=json.loads((pc/'recursos/dados/campanha.json').read_text(encoding='utf8'))['inverno']['trocas']
 assert len(trocas)==3
 postos=[
   ('FRZL15',133744,7,(733,-1881),373206,373614,(-1300,-1351),20),
   ('FRZL14',199198,5,(2012,-3381),369206,369614,(1931,-1543),10),
   ('FRZL14',199288,6,(392,-2355),370020,370428,(-1605,-856),10)]
 for posto,(mapa,ptr,npc,inicio,gesto,correr,alvo,tempo) in enumerate(postos):
  t=trocas[posto]
  assert t['id']==170 and t['evento']==npc and t['primeira']==5+3*posto and t['partida']==107+posto
  for nome,base in [('ofertas',0xa0438),('premios',0xa0444)]:
   assert t[nome]==list(unpack('3B',exe,base+3*posto))
  m=d[next(k for k in d.files if k.endswith('/'+mapa+'.MAP'))]
  b=unpack('11h',m,ptr)
  assert (b[0],b[2],b[3],b[4],b[10])==(170,inicio[0],0,inicio[1],npc)
  for pos,clip in zip((0,20,40,60,84),(29,30,30,30,31)):
   # FRZL15 escreve 05 nos gestos, embora o comerciante seja 07 no mapa.
   assert unpack('2H',scn,gesto+pos)==(86,clip*256+(5 if posto==0 else npc))
  assert unpack('Hhhh',scn,correr)==(npc*256+0x4e,*alvo,1)
  assert unpack('H',scn,correr+12)[0]==(60//tempo)*256+101
  assert unpack('2H',scn,correr+24)==(103,tempo)
  assert unpack('4H',scn,correr+40)==(npc*256+0x4a,npc*256+0x48,30,101)
 locs={11:{11:[369662,370476,373662]}}
 for area,amb in [(133,11),(134,11)]:
  assert exe[0x992d4+16*area+12]&31==amb
  for ef,pontos in locs[amb].items():
   for p in pontos:
    assert unpack('2H',scn,p)==(90,8+256*ef)
 bancos={0:(d['SOUND/VHB/SS.VHB'],0),1:(d['SOUND/VHB/SL.VHB'],0),**{8+i:(d['SOUND/VHB/ESALL.VHB'],unpack('H',exe,0x127ff4-0x90000+4*i)[0]*1024)for i in locs}}
 eventos=[]
 for id in (170,):
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  assert cod=='EMOJ'
  canais=[0,2,4,29,30,31]
  for c in canais:
   nquadros=unpack("H",mmd,unpack("I",mmd,4)[0]+unpack("I",mmd,unpack("I",mmd,4)[0]+c*4)[0])[0]&32767
   for q,ef in efeitos(mmd,n,c):
    assert ef==272
    eventos.append((id,c,q-1,nquadros-1,(1,1,60)))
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
previa=raiz/'local/pc/raros-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:172]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==172
slots={}
for k in [(0,0,63),(0,0,64),(0,0,71)]+[(8+a,0,60+i) for a,sons in locs.items()for i in sons]+sorted(set(e[4] for e in eventos)):
 if k in slots:
  continue
 pcm=converter(*k)
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  assert k[0]==0
  nome=f'mojyamon-0-{k[2]-60}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-172,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[172:])
assert slots=={(0,0,63):172,(0,0,64):173,(0,0,71):174,(19,0,71):12,(1,1,60):10}
assert len(eventos)==17
for c,notas in [(0,[]),(2,[2,10]),(4,[3,10]),(29,[]),(30,[13,19,24,30,36,39]),(31,[13,19,24,30,36,40,54])]:
 assert [q for id,clip,q,_,_ in eventos if clip==c]==notas
print('Três atores, nove trocas, gestos e saídas conferidos.')
