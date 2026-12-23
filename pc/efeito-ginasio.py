"""Extrai somente os comandos de TRAI00 e confere os grupos móveis da academia."""
from pathlib import Path
import runpy,sys
from struct import unpack_from as ler
sys.dont_write_bytecode=True
pasta=Path(__file__).resolve().parent
instalada=(pasta/'academia.py').is_file()
raiz=pasta.parent if instalada else pasta.parents[2]
pc=raiz/'pc'
destino=(pasta if instalada else pasta/'depois/pc')/'recursos/som'
sys.path.insert(0,str(raiz/'src/maps'))
from referencias import DISC,Disc
canion=runpy.run_path(str(pc/'efeito-canion.py'))
decodificar=runpy.run_path(str(pc/'exportar-som.py'))['amostra']
g=canion['gauss']()
with DISC.open('rb') as f:
    d=Disc(f)
    exe=d['SLUS_010.32']
    reg=0x992d4+16*112
    assert exe[reg:reg+6]==b'TRAI00' and exe[reg+12]&31==14
    pos,n=ler('<HH',exe,0x127ff4-0x90000+4*14)
    assert (pos,n)==(2478,158)
    b=d['SOUND/VHB/ESALL.VHB'][pos*1024:(pos+n)*1024]
    ov=d['TRN_REL.BIN']
h,dados,fim=ler('<3I',b)
assert b[h:h+4]==b'pBAV' and fim<=len(b)
t=ler('<256H',b,dados-512)
for i,p in [(0,0x24e8),(2,0x2bc0),(3,0x4a4c),(4,0x3bc8),(5,0x3274),(9,0x2454),(10,0x2ce0)]:
    assert ler('<3I',ov,p-4)==(0x24040008,0xc031926 if i in [2,4] else 0xc0318dd,0x24050000+i if i else 0x2821)
    base=h+0x820
    nota=60+i
    tom,=[j for j in range(16) if b[base+32*j+7]==nota]
    v=b[base+32*tom:base+32*(tom+1)]
    vag,=ler('<H',v,22)
    ini=dados+8*sum(t[1:vag])
    assert (b[h+33],b[h+36],v[3],v[5],v[6])==(127,64,64,0,nota)
    oitava,sem=divmod(nota-v[4],12)
    passo=ler('<H',exe,0x128864-0x90000+32*sem)[0]>>-oitava
    pcm,loop=decodificar(b[ini:ini+t[vag]*8])
    # A água é contínua na origem. O palco renova um período de cada vez.
    voz=canion['converter'](g,pcm[:-1],passo,v[2]/127)
    print(i, 'VAG',vag,'loop',loop,'quadros',len(voz)//4-3)
    arquivo=destino/f'ginasio-8-{i}.pcm'
    if '--verificar' in sys.argv:
        assert arquivo.read_bytes()==voz
    else:
        arquivo.write_bytes(voz)
a=runpy.run_path(str(pc/'academia.py'))
s=a['scene']
for func,tri,sombras in [('queda',132993,327),('makiwara',135890,329),('peso',145248,345)]:
    a[func]()
    assert (len(s._faces),len(s._shadows))==(40*tri,24*sombras)
assert (pc/'recursos/mapas/treino.mesh').read_bytes()[20:]==s._faces+s._shadows
print('TRAI00, grupos de malha conferidos')
