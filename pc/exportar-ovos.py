"""Quatro Digiovos da edição USA. python -B pc/exportar-ovos.py [--verificar]"""
from pathlib import Path
import struct,sys
p=Path(__file__).resolve().parent
instalado=(p/'exportar-som.py').exists()
base=p.parent if instalado else p.parents[2]
destino=(p/'recursos/dados' if instalado else p)/'ovos.dat'
sys.path.insert(0,str(base/'src/maps'))
from referencias import DISC,Disc,unpack
with DISC.open('rb') as f:
 d=Disc(f)
 tim,tmd,ov,sl=[d[k]for k in ['ETCDAT/TAMA.TIM','ETCDAT/TAMA.TMD','DOOA_REL.BIN','SLUS_010.32']]
assert unpack('3I',tmd)==(65,0,24)
assert unpack('3I4H',tim)==(16,8,524,128,488,16,16)
assert unpack('I4H',tim,532)==(10252,576,256,64,80)
assert unpack('4H',sl,0x13bb2c-0x6f80-0x90000)==(1,15,29,43)
assert ov[0x4948:0x4948+16]==b'\\ETCDAT\\TAMA.TIM'
assert ov[0x495c:0x495c+16]==b'\\ETCDAT\\TAMA.TMD'
# Índices relativos ao começo do estado 208. O primeiro ciclo é 203.
peças=unpack('47b',ov,0x4980)
marcas=[203+peças.index(i) for i in range(6)]
assert marcas==[207,217,227,237,247,248]
assert unpack('I',ov,0x2758)[0]==0x2841002f
assert unpack('I',ov,0x2828)[0]==0x28410106
saida=bytearray(b'OVO1'+bytes(marcas)+tim[20:148]+tim[544:])
for i in range(24):
 v,n,h,nh,pr,nt,sc=unpack('7I',tmd,12+i*28)
 pts=[unpack('3h',tmd,v+12+8*j)for j in range(n)]
 norms=[unpack('3h',tmd,h+12+8*j)for j in range(nh)]
 for k in range(nt):
  lo=pr+12;_,sz,_,mode=unpack('4B',tmd,lo)
  assert mode in (0x34,0x3c)
  assert unpack("H",tmd,lo+6)[0]==31240+64*(i//6) and unpack("H",tmd,lo+10)[0]==25
  quant=4 if mode==0x3c else 3
  vertices=[]
  for j in range(quant):
   u,w=unpack('BB',tmd,lo+4+j*4)
   normal,pos=unpack('HH',tmd,lo+4+4*quant+4*j)
   assert w<80
   vertices.append(struct.pack('<6hBB',*pts[pos],*norms[normal],u,w))
  for inds in ([(0,1,2),(2,1,3)] if quant==4 else [(0,1,2)]):
   saida.extend(bytes([i%6])+b''.join(vertices[j]for j in inds))
  pr+=4+sz*4
assert len(saida)==10378+4*286*43
if '--verificar'in sys.argv:
 assert destino.read_bytes()==saida
else:destino.write_bytes(saida)
print(len(saida),'bytes · 24 peças originais ·',marcas)
