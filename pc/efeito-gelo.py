"""TRN2_REL da edição USA. Verifica o bloco e a estalactite e extrai o único som ausente."""
from pathlib import Path
import runpy,sys
from struct import unpack_from as ler
sys.dont_write_bytecode=True
pasta=Path(__file__).resolve().parent
raiz=next(x for x in pasta.parents if (x/'src/maps/referencias.py').is_file())
pc=raiz/'pc'
destino=pasta/'recursos/som'
sys.path.insert(0,str(raiz/'src/maps'))
from referencias import DISC,Disc
canion=runpy.run_path(str(pc/'efeito-canion.py'))
decodificar=runpy.run_path(str(pc/'exportar-som.py'))['amostra']
g=canion['gauss']()
with DISC.open('rb') as f:
    d=Disc(f)
    exe=d['SLUS_010.32']
    reg=0x992d4+16*99
    assert exe[reg:reg+6]==b'ICSA03' and exe[reg+12]&31==14
    pos,n=ler('<HH',exe,0x127ff4-0x90000+4*14)
    assert (pos,n)==(2478,158)
    b=d['SOUND/VHB/ESALL.VHB'][pos*1024:(pos+n)*1024]
    ov=d['TRN2_REL.BIN']
    mp=d['MAP/MAP7/ICSA03.MAP']
# Não gerar som nem continuar se os pontos, grupos ou velocidades divergirem.
off=ler('<I',mp,16)[0]
assert ler('<H',mp,off)[0]==19
obj=off+4+19*18
assert ler('<H',mp,obj-2)[0]==34
assert set(mp[-10000:])=={0,51,81,84,128}
for i,x,y in [(0,320,0),(1,320,0),(14,470,100),(33,470,200)]:
    assert ler('<2h',mp,obj+38*i+32)==(x,y)
assert ler('<16h',mp,obj+38*33)==(14,-2,14,-2,14,-2,-1,-1,3,3,3,3,3,200,0,0)
for i in range(15,32):
    assert ler('<4h',mp,obj+38*i)==(15,16,17,18)
for p,w in [(0x938,99),(0x1810,99),(0x9b4,-150),(0x124,27),(0x130,1024),
            (0x184,120),(0x1ac,-1),(0x23c,10),(0x1968,1598),(0x197c,-959),
            (0x5c0,37),(0x610,200),(0x624,40),(0x6cc,30),(0x7d4,18)]:
    assert ler('<h',ov,p)[0]==w
assert ler('<3I',ov,0x684)==(0x24040008,0x0c0318dd,0x24050010)
h,dados,fim=ler('<3I',b)
assert b[h:h+4]==b'pBAV' and fim<=len(b)
t=ler('<256H',b,dados-512)
for i in [16]:
    base=h+0x820+512
    nota=60
    tom,=[j for j in range(16) if b[base+32*j+7]==nota]
    v=b[base+32*tom:base+32*(tom+1)]
    vag,=ler('<H',v,22)
    ini=dados+8*sum(t[1:vag])
    assert (b[h+49],b[h+52],v[3],v[5],v[6])==(127,64,64,0,nota)
    oitava,sem=divmod(nota-v[4],12)
    passo=ler('<H',exe,0x128864-0x90000+32*sem)[0]>>-oitava
    pcm,loop=decodificar(b[ini:ini+t[vag]*8])
    assert loop is None
    voz=canion['converter'](g,pcm[:-1],passo,v[2]/127)
    print(i, 'VAG',vag,'loop',loop,'quadros',len(voz)//4-3)
    arquivo=destino/f'ginasio-8-{i}.pcm'
    if '--verificar' in sys.argv:
        assert arquivo.read_bytes()==voz
    else:
        arquivo.write_bytes(voz)
