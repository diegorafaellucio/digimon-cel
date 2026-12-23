"""TROP01, MIHA01 e FACT02 no disco USA. python -B pc/efeito-raros.py [--verificar]
ou python -B local/pc/raros-poses/efeito-raros.py [--verificar].
Valida a marcha, os gestos do treinador, as vozes e os anúncios de três encontros.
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
 locs={1:{6:[61668],3:[62186]},2:{11:[84064,84372,84588],8:[84688]},8:{10:[426860]}}
 for area,amb in [(12,1),(19,2),(153,8)]:
  assert exe[0x992d4+16*area+12]&31==amb
  for ef,pontos in locs[amb].items():
   for p in pontos:
    assert unpack('2H',scn,p)==(90,8+256*ef)
 bancos={1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),
         4:(d['SOUND/VHB/VBALL.VHB'],0),**{8+i:(d['SOUND/VHB/ESALL.VHB'],unpack('H',exe,0x127ff4-0x90000+4*i)[0]*1024)for i in locs}}
 eventos=[]
 for id in (0,173,137,149):
  cod=exe[0xa3b44+id*8:0xa3b44+id*8+8].split(b'\0')[0].decode()
  n, = unpack('I',exe,0x9ceb4+52*id+20)
  mmd=d[f'CHDAT/MMD{id//30}/{cod}.MMD']
  canais={0:[16,19,20],173:[0,4,46,47,48,49],137:[0,4,28,29,46,47,49,50],149:[0,4,47,48,49,50]}[id]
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
previa=raiz/'local/pc/vegiemon-integracao/pc/src'
som=((pc/'src' if instalado else previa)/'som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:162]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')
 if not instalado and not a.exists():a=previa.parent/("recursos/som")/a.name
 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==162
slots={}
for k in [(8+a,0,60+i) for a,sons in locs.items()for i in sons]+sorted(set(e[4] for e in eventos)):
 if k in slots:
  continue
 pcm=converter(*k)
 if pcm is None:
  assert k==(1,1,75)
  continue
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  if k[0]>=8:
   nome=f'raros-{k[0]-8}-8-{k[2]-60}'
  else:
   nome=f'raros-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-162,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[162:])
print([(id,c,q,p,slots[k]) for id,c,q,p,k in eventos])
assert list(slots.values())==[162,12,163,12,12,8,26,9,41,18,164,165,166,167,168,169,170,171]
assert len(eventos)==39
assert tags[162:]==['raros-1-8-6','raros-2-8-11','raros-voz-4-13-53','raros-voz-4-13-54',
 'raros-voz-4-13-55','raros-voz-4-25-53','raros-voz-4-25-54','raros-voz-4-25-55','raros-voz-4-49-53','raros-voz-4-49-55']
golpes={(173,46):[(10,171)],(173,47):[(20,171),(24,9)],
 (173,48):[(16,41),(16,170),(30,41),(44,41),(55,171)],
 (173,49):[(6,9),(18,9),(30,9),(30,171),(42,8),(45,9)],
 (137,46):[(10,164)],(137,47):[(26,166),(40,26)],(137,49):[(8,165)],(137,50):[(2,165),(20,166)],
 (149,47):[(6,169),(34,26)],(149,48):[(4,168),(18,169),(32,26)],
 (149,49):[(2,168),(32,169),(40,169)],(149,50):[(2,167),(12,26),(26,169)]}
for (id,c),esperado in golpes.items():
 assert [(q,slots[k])for a,b,q,fim,k in eventos if (a,b)==(id,c)]==esperado
