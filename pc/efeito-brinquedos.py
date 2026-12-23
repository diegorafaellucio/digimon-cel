"""OMOC02–OMOC08 no disco USA. python -B pc/efeito-brinquedos.py [--verificar]
ou python -B local/pc/brinquedos-poses/efeito-brinquedos.py [--verificar].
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
 locs={9:[4,6,8,9,10,13,14,15]}
 assert all(exe[0x992d4+i*16+12]&31==9 for i in range(145,152))
 for p,n in [(405668,4),(405720,9),(405822,8),(405970,9),(406138,9),(406276,9),(406450,9),(406670,9),(406862,9),(407370,8),(407494,10),(411826,13),(418482,14),(418534,14),(418766,15),(420696,6),(420742,14),(420794,14),(421038,15),(421402,6)]:
  assert unpack('2H',scn,p)==(90,8+n*256)
 assert unpack('2H',scn,411782)==(90,11*256)
 ids={0:[0,1,2,7,12,15,16,17,19,20,25],11:[0,2],14:[0,2],70:[0,2,46,47,48,49],122:[0,2,29,30],123:[0,2,29],138:[28,31]}
 for id in range(1,66):
  if id not in (11,14,62):ids[id]=[2,25,13]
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
 if not tons:
  assert (banco,indice,nota) in {(1,3,64),(4,7,51)}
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
previa=raiz/'local/pc/renascimento-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:223]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==223
slots={}
for k in [(0,0,71)]+[(8+a,0,60+i)for a,sons in locs.items()for i in sons]+sorted(set(e[4] for e in eventos)):

 if k in slots:
  continue
 pcm=converter(*k)
 if pcm is None:
  print("ignorado",k)
  continue
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  if k[0]>=8:
   nome=f'brinquedos-{k[0]-8}-8-{k[2]-60}'
  else:
   nome=f'brinquedos-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-223,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[223:])
assert len(tags)==243
assert [slots[17,0,60+n]for n in locs[9]]==[223,224,225,226,12,227,228,229]
assert slots[0,0,71]==174
assert [(i,c,q)for i,c,q,p,k in eventos if k not in slots]==[(7,13,8),(45,13,5)]
assert len(eventos)==236
assert [(q,slots[k])for i,c,q,p,k in eventos if i==138 and c==28]==[(12,7),(19,34)]



dados=bytes(x for id,c,q,n,k in eventos if k in slots for x in (id,c,q,slots[k]))
salvar('sons-brinquedos.dat',dados)
