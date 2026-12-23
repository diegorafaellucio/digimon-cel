"""python -B pc/exportar-surpresa.py [--verificar]. Oficina, OMOC08."""
import sys,struct
from pathlib import Path
p=Path(__file__).resolve().parent
raiz=next(x for x in p.parents if (x/'src/maps/referencias.py').is_file())
sys.path.insert(0,str(raiz/'src/maps'))
from referencias import Disc,DISC,unpack


def extrair():
    with DISC.open('rb') as f:
        d=Disc(f)
        m=d[next(k for k in d.files if k.endswith('/OMOC08.MAP'))]
        big=d['ETCNA/BIGBOX.TMD']
        sma=d['ETCNA/SMABOX.TMD']
        sl=d['SLUS_010.32']
        scn=d['SCN/DG.SCN']
    assert unpack('8i',sl,0x9ab04)==(500,-600,600,0,-400,-400,600,0)
    assert unpack('3H',scn,418430)==(0x1e,0x01fe,0x2c64)
    assert unpack('4H',scn,420410)==(0x54e,0xfffb,41,0)
    # As duas tampas giram no próprio eixo traseiro de cada TMD.
    for t,h in ((big,300),(sma,200)):
        v,n,_,_,prim,q,_=unpack("7I",t,40)
        assert n==4 and q==2
        assert [unpack('3h',t,12+v+8*j) for j in range(n)]==[(-h,0,0),(-h,0,-2*h),(h,0,0),(h,0,-2*h)]
    box,efeito=unpack('2I',m,8)
    assert unpack('3I4H',m,box)==(16,8,524,0,486,16,16)
    assert unpack('I4H',m,box+532)==(32780,640,0,64,256)
    assert unpack('I4H',m,efeito+532)==(32780,704,0,64,256)
    base=unpack('I',m,16)[0]
    n=unpack('H',m,base)[0]
    ob=base+4+18*n
    assert (n,unpack('H',m,ob-2)[0])==(53,55)
    b=bytearray(b'WRU1')
    for i in (0,1,*range(13,51)):
        o=unpack('19h',m,ob+38*i)
        assert o[-1]==1
        b.extend(struct.pack('<hh8b8B',*o[16:18],*o[:16]))
    for i in range(49):
        u,v,w,h,_,_,_,pal,modo=unpack('9h',m,base+2+18*i)
        assert 1280<=u<=1536-w and v+h<=112 and pal in (0,1)
        b.extend(bytes((u-1280,v,w,h,pal,modo)))
    b+=m[efeito+20:efeito+84]
    b+=m[efeito+544:efeito+544+128*112]
    b+=m[box+84:box+148]
    b+=m[box+544:box+544+128*256]
    return b


if __name__=='__main__':
    b=extrair()
    dest=p/'recursos/dados/surpresa.dat'
    if '--verificar' in sys.argv:
        assert dest.read_bytes()==b
    else:
        dest.parent.mkdir(exist_ok=True,parents=True)
        dest.write_bytes(b)
    print('OMOC08',len(b),'bytes, 2 tampas, 40 objetos e 49 quadros')
