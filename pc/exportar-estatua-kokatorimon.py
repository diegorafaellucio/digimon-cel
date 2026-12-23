"""Reconstituição dos seis objetos estáticos da estátua da Vila em TWNA02..13.
python -B pc/exportar-estatua-kokatorimon.py [--verificar].
A paleta TFS fica em BGR555 incluindo STP. Índice 255 é transparente.
"""
from pathlib import Path
import sys,struct
pasta=Path(__file__).resolve().parent
pc=pasta if (pasta/'exportar-som.py').is_file() else pasta.parents[2]/'pc'
sys.path.insert(0,str(pc.parent/'src/maps'))
from referencias import Disc,DISC,unpack

def ler(d,n):
    caminho=next(k[:-4] for k in d.files if k.endswith(f'/TWNA{n:02}.MAP'))
    mapa=d[caminho+'.MAP']
    tfs=d[caminho+'.TFS']
    assert unpack('HHI',tfs)==(6,5,5 if n==2 else 3)
    tim=unpack('I',mapa,4)[0]
    assert unpack('3I4H',mapa,tim)==(16,9,524,0,480,256,1)
    assert unpack('I4H',mapa,tim+532)==(65548,384,0,128,256)
    assert mapa[tim+20:tim+532]==tfs[8:520]
    base=unpack('I',mapa,20)[0]
    nf=unpack('H',mapa,base)[0]
    ob=base+4+18*nf
    pixels=bytearray([255])*48*72
    for i in range(27,33):
        o=unpack('19h',mapa,ob+38*i)
        assert o[:8]==(i,)+(-1,)*7
        x,y=o[16:18]
        u,v,w,h,dx,dy,z,cor,modo=unpack('9h',mapa,base+2+18*i)
        assert (dx,dy,z,cor,modo)==(-400,0,-1600,-1,4)
        assert 144<=x<=192-w and 376<=y<=448-h
        for k in range(h):
            pos=tim+544+(v+k)*256+u
            j=(y+k-376)*48+x-144
            pixels[j:j+w]=mapa[pos:pos+w]
    assert sum(t!=255 for t in pixels)==1175
    return tfs[8:8+512*3]+pixels

def extrair():
    with DISC.open('rb')as f:
        d=Disc(f)
        b=ler(d,2)
        c=ler(d,10)
        assert b[1536:]==c[1536:]
        for n in range(3,14):assert (b if n<10 else c)==ler(d,n)
        return b'KST1'+b[:1536]+c

if __name__=='__main__':
    destino=(pasta if pasta!=pc else pc/'recursos/dados')/'estatua-kokatorimon.dat'
    b=extrair()
    if '--verificar' in sys.argv:
        assert destino.read_bytes()==b
    else:
        destino.write_bytes(b)
    print(destino,len(b),'bytes, 48 x 72, 6 paletas')
