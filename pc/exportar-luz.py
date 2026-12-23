"""Obtém relações RGB entre as paletas da cópia local. Só a primeira tríade
é usada em mapas com paletas adicionais de eventos. Os interiores com uma
paleta mantêm iluminação constante. A mistura ao longo do dia é feita no PC.
"""
from pathlib import Path
import sys
pc = Path(__file__).resolve().parent
root = next(p for p in pc.parents if (p/'src/maps/referencias.py').is_file())
sys.path.insert(0,str(root/'src/maps'))
from referencias import DISC, Disc, unpack

def medias(tfs, k):
    pal=unpack("256H", tfs, 8+512*k)
    return [sum((v>>s)&31 for v in pal) for s in (0,5,10)]

def exportar(disc):
    linhas=[]
    exe=disc['SLUS_010.32']
    nomes={n.split('/')[-1]:n for n in disc.files if n.endswith('.TFS')}
    for i in range(256):
        raw=exe[0x992D4+16*i:0x992D4+16*i+10]
        nome=raw.split(b'\0')[0].decode('ascii','replace')
        fs=nomes.get(nome+'.TFS')
        if not fs:
            continue
        tfs=disc[fs]
        n=unpack('HHI',tfs)[2]
        assert n in (1,3,4,5), (nome,n)
        if n==1:
            continue
        dia=medias(tfs,0)
        ganhos=[round(1000*x/max(1,y)) for k in [1,2] for x,y in zip(medias(tfs,k),dia)]
        linhas.append(f'    v[{i}] = {ganhos}; // {nome}')
    assert len(linhas)==133
    dados='// Gerado por exportar-luz.py. RGB vespertino e noturno em milésimos.\n{\n    let mut v = [[0u16; 6]; 256];\n'+'\n'.join(linhas)+'\n    v\n}\n'
    (pc/'src/cores_horario.in').write_text(dados,encoding='utf8',newline='\n')

if __name__=='__main__':
    with DISC.open('rb') as stream:
        exportar(Disc(stream))
