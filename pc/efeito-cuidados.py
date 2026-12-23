"""Extrai efeitos dos cuidados em campo. python -B pc/efeito-cuidados.py [--verificar]"""
from pathlib import Path
import runpy,sys,re,hashlib
pasta = Path(__file__).resolve().parent
raiz=next(x for x in pasta.parents if (x/"src/maps/referencias.py").is_file())
destino=pasta/'recursos/som'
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

 for a,clipe in [(0x0de0d4,8),(0x0de0f0,13),(0x0de484,10),(0x0de5ec,10),(0x0de65c,12),(0x0ddae8,8),(0x0ddb70,9)]:
  assert unpack('I',exe,a-0x90000)[0]==0x24050000+clipe
 assert unpack('I',exe,0xde05c-0x90000)[0]==0x24040005
 ids={0:[5],**{i:[8,10,11,12,13,15,16] for i in range(1,66) if i!=62}}
 bancos={0:(d['SOUND/VHB/SS.VHB'],0),1:(d['SOUND/VHB/SL.VHB'],0),3:(d['SOUND/VHB/VLALL.VHB'],0),
         4:(d['SOUND/VHB/VBALL.VHB'],0)}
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


som=(pc/'src/som.rs').read_text(encoding='utf8')
tags=re.findall(r'"([^"]+)"',som.split('const EFEITOS: ',1)[1].split('];',1)[0])[:243]
orig={}
for i,tag in enumerate(tags):
 a=pc/'recursos/som'/(tag+'.pcm')

 orig[hashlib.sha256(a.read_bytes()).hexdigest()]=i
assert len(orig)==243
slots={}
for k in [(0,0,72)]+sorted(set(e[4] for e in eventos)):

 if k in slots:
  continue
 pcm=converter(*k)
 if pcm is None:
  print("ignorado",k)
  continue
 h=hashlib.sha256(pcm).hexdigest()
 if h not in orig:
  orig[h]=len(orig)
  nome=f'cuidados-voz-{k[0]}-{k[1]}-{k[2]}'
  tags.append(nome)
  salvar(nome+'.pcm',pcm)
 slots[k]=orig[h]
print('Sons novos',len(tags)-243,'marcas MMD',len(eventos))
print('slots',slots)
print('nomes',tags[243:])

print("omitidos",[(i,c,q,k)for i,c,q,p,k in eventos if k not in slots])

# A ausência destes tons em SL.VHB ou no VBALL do parceiro é normal.
assert [(i,c,q)for i,c,q,n,k in eventos if k not in slots]==[(5,10,31),(7,13,8),(20,11,15),(45,13,5)]
assert len(eventos)==689 and len(tags)==250
assert slots[0,0,72]==243 and (slots[1,0,66],slots[1,0,67])==(244,245)
assert unpack("2I",exe,0xde064-0x90000)==(0x0c0318dd,0x2405000c)
saida=bytearray([0,5,0,slots[0,0,72]])
for id,c,q,n,k in eventos:
 if k in slots:
  assert 0<=q<=n<=255
  saida.extend([id,c,q,slots[k]])
assert len(saida)==2744
salvar('sons-cuidados.dat',saida)
alcance=exe[0x92d24:0x92d24+65]
assert sorted(set(alcance))==[10,15,25] and alcance[2]==10 and alcance[4]==15
salvar('oferta-cuidados.dat',alcance)
