"""python -B pc/exportar-gand.py [--verificar]. TMD e TIM da engrenagem de OMOC03."""
from pathlib import Path
import math
import struct
import sys

a = Path(__file__).resolve().parent
instalado = (a/'exportar-som.py').is_file()
destino = (a/'recursos/dados' if instalado else a)/'gand.dat'
sys.path.insert(0, str((a.parent if instalado else a.parents[2])/'src/maps'))
from referencias import DISC, Disc, unpack


def extrair():
    with DISC.open('rb') as f:
        d = Disc(f)
        exe, m, t, s = (d[x] for x in ('SLUS_010.32','MAP/MAP10/OMOC03.MAP','ETCNA/GAND.TMD','SCN/DG.SCN'))
    assert unpack('H', s, 405532) == (0x2964,)
    assert unpack('2I', exe, 0x85610+41*4) == (0x80104498,0x801044a8)
    assert exe[0x9ab5c:0x9ab6b] == b'\\ETCNA\\GAND.TMD'
    x0,y0,z0 = unpack('3i',exe,0x9ab4c)
    assert (x0,y0,z0) == (-100,0,1700)
    cfg = unpack('38i',m,unpack('I',m)[0])
    assert cfg[:6] == (0,-1550,-2200,0,100,200)
    dy,dz = 3300/math.hypot(3300,4800),4800/math.hypot(3300,4800)
    def projetar(x,y,z):
        x,y,z = x+x0,y+y0+3100,z+z0+4400
        k = cfg[27]/(dy*y + dz*z)
        return (64*cfg[36]+k*x,64*cfg[37]+k*(dz*y-dy*z),(3100-y)*k)
    tim = unpack('I',m,16)[0]
    assert unpack('3I4H',m,tim) == (16,8,140,0,486,16,4)
    assert unpack('I4H',m,tim+148) == (10924,640,0,62,88)
    assert unpack('3I',t) == (65,0,1)
    v,n,normal,nn,prim,nq,_ = unpack('7I',t,12)
    assert (n,nn,nq) == (154,88,80)
    buf = bytearray(b'GND1'+m[tim+20:tim+148]+m[tim+160:tim+160+10912])
    pos = 12+prim
    for _ in range(nq):
        _,words,_,tipo=unpack('4B',t,pos)
        assert tipo in (44,62,36,40)
        k = 4 if tipo&8 else 3
        q = pos + 4
        a = q + (4*k if tipo&4 else 4)
        nos = [unpack('H',t,a+(4*j if tipo&16 else 0))[0] for j in range(k)]
        if tipo&4:
            clut,page = unpack('Hx'+'xH',t,q+2)
            assert 0x7980<=clut<=0x7983 and page&15==10
            pal = clut-0x7980
        else:
            assert unpack('3B',t,q)==(61,61,61)
            pal=4
        for tri in ((0,1,2),(1,3,2))[:k-2]:
            buf.extend(bytes((pal,tipo)))
            for j in tri:
                vi=unpack('H',t,a+2+(4 if tipo&16 else 2)*j)[0]
                x,y,z=projetar(*unpack('3h',t,12+v+vi*8))
                u,w=unpack('2B',t,q+4*j) if tipo&4 else (0,0)
                nx,ny,nz=unpack('3h',t,12+normal+8*nos[j])
                dot = -(nx*.43+ny*.83+nz*.35)/4096
                luz = 1.18 if dot>.61 else 1.04 if dot>.13 else .82 if dot>-.33 else .68
                buf.extend(struct.pack('<HHhBBB',round(64*x),round(64*y),round(64*z),u,w,round(128*luz)))
        pos+= 4+4*words
    assert pos==v+12 and len(buf)==11044+158*29
    return buf


if __name__ == '__main__':
    dados = extrair()
    if '--verificar' in sys.argv:
        assert destino.read_bytes()==dados
    else:
        destino.write_bytes(dados)
    print(len(dados),'bytes, 158 triângulos, 4 paletas TIM')
