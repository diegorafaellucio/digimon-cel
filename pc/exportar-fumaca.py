"""python -B local/pc/ninjamon-poses/exportar-fumaca.py [--verificar]
Instalado em pc/, usar python -B pc/exportar-fumaca.py [--verificar].
Somente os TIMs e o MAP de MAYO08A. FUM1 mantém índices de paleta.
"""
from pathlib import Path
import sys, struct
pasta=Path(__file__).resolve().parent
pc=pasta if (pasta/'exportar-som.py').is_file() else pasta.parents[2]/'pc'
sys.path.insert(0,str(pc.parent/'src/maps'))
from referencias import Disc,DISC,unpack

def extrair():
    with DISC.open('rb') as arq:
        d=Disc(arq)
        mapa=d[next(k for k in d.files if k.endswith('/MAYO08A.MAP'))]
        scn=d['SCN/DG.SCN']
        slus=d['SLUS_010.32']
    # 2664 inicia os objetos 0..40. 1564 reinicia o relógio dos objetos 42..67.
    assert unpack('I',slus,0x115610+4*38-0x90000)[0]==0x8010435C
    assert unpack('I',slus,0x115610+4*21-0x90000)[0]==0x80104120
    assert unpack('H',scn,53664)[0]==0x2664
    for i,(x,y) in enumerate([(153,349),(184,381),(153,411),(184,443),(153,475)]):
        assert unpack('7H',scn,53682+14*i)==(0x171,0x129,7,x,y,103,12)
    for offset in [53860,55010]:
        assert unpack('5H',scn,offset)==(30,0x2AF7,30,0x1AF8,0x1564)
    tim,base,fim=unpack('3I',mapa,16)
    assert (tim,base,fim)==(165776,199088,202852)
    assert unpack('3I4H',mapa,tim)==(16,8,524,0,486,16,16)
    assert unpack('I4H',mapa,tim+532)==(32780,704,0,64,256)
    assert unpack('H',mapa,base)[0]==40
    assert unpack('H',mapa,base+722)[0]==80
    saida=bytearray(b'FUM1')
    # CLUTs 0,1,2 das folhas e 3 da nuvem em formato BGR555, STP preservado.
    saida+=mapa[tim+20:tim+148]
    def frame(n):
        return unpack('9h',mapa,base+2+18*n)
    def objeto(n):
        return unpack('19h',mapa,base+724+38*n)
    for i in range(17):
        u,v,w,h,dx,dy,z,cor,modo=frame(i)
        assert w==h==(24 if i<9 else 64)
        assert not (dx or dy)
        assert (cor,modo)==((i//3,4) if i<9 else (3,1))
        if i>=9:assert frame(i+8)==(*frame(i)[:-1],3)
        for y in range(v,v+h):
            p=tim+544+y*128+(u-1280)//2
            for par in mapa[p:p+w//2]:
                saida.extend([par&15,par>>4])
    assert len(saida)==38084
    for i in range(41):
        o=objeto(i)
        assert o[:4]==(o[0],o[0]+1,o[0]+2,o[0]+1) and o[0] in (0,3,6)
        assert o[8:12]==(2,2,2,2)
        saida+=struct.pack('<hhB',*o[16:18],o[0])
    assert objeto(41)==(*range(9,17),*(2,)*8,170,170,1)
    for i in range(42,68):
        o=objeto(i)
        assert o[16:]==(153,475,1)
        j=int(o[0]==-2)
        assert o[j:j+4]==tuple(range(o[j],o[j]+4)) and o[j] in (9,13,17,21)
        assert o[8+j:12+j]==(1,1,1,1)
        assert o[j+4]==-2 and sum(o[8:16])==204
        saida+=bytes([o[8] if j else 0,o[j]])
    assert len(saida)==38341
    return saida

if __name__=='__main__':
    alvo=(pasta if pasta!=pc else pc/'recursos/dados')/'fumaca-ninjamon.dat'
    dados=extrair()
    if '--verificar' in sys.argv:
        assert alvo.read_bytes()==dados
    else:
        alvo.write_bytes(dados)
    print(alvo.name,len(dados),'bytes, 17 sprites, 4 paletas, 68 objetos')
