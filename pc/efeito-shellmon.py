"""python -B local/pc/shellmon-poses/efeito-shellmon.py [--verificar]

Instalado em pc/, grava apenas shellmon-*.pcm em pc/recursos/som.
Aproveita a interpolação do conversor do cânion, sem executar a sua exportação.
Os eventos de corrida no RUN1 ficam em passos-shellmon.dat.
"""
import argparse
from pathlib import Path
import runpy
import sys

AQUI = Path(__file__).resolve().parent
INSTALADO = (AQUI / 'exportar-som.py').is_file()
RAIZ = AQUI.parent if INSTALADO else AQUI.parents[2]
DESTINO = AQUI / 'recursos/som' if INSTALADO else AQUI
sys.path.insert(0, str(RAIZ / 'src/maps'))
from referencias import Disc, DISC, unpack

canion = runpy.run_path(str(RAIZ / 'pc/efeito-canion.py'))
efeitos = runpy.run_path(str(RAIZ / 'pc/efeito-bakemon.py'))['efeitos']
amostra = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']

# Slot, banco, programa, nota, VAG, offset VHB, tamanho, volume e passo Q12.
ORIGENS = [
    (57,8,0,62,3,0x125d7c,47632,127,2048),
    (58,8,0,63,4,0x13178c,1712,127,2048),
    (59,8,0,69,10,0x146fdc,1552,127,383),
    (60,8,0,72,13,0x14d5cc,3968,127,512),
    (61,4,0,55,3,440268,992,110,542),
    (62,1,1,61,16,0x6a3c,3408,70,241),
    (63,1,1,62,17,0x778c,1792,80,512),
    (64,1,1,63,18,0x7e8c,944,127,574),
    (65,1,1,70,25,0xbb4c,4112,127,1024),
]


def conferir(d,exe):
    # Os quadros de MMD estão numerados a partir de um no disco.
    for id,codigo,lista in [
        (154,'EOGR',{46:[(27,1079)]}),
        (155,'ESHE',{0:[],2:[(1,269),(13,269)],4:[(7,269),(18,269)]}),
        (0,'BOYS',{3:[(3,283),(9,283)],7:[],16:[(33,283),(41,283)],
                   19:[],20:[],23:[],24:[]}),
    ]:
        assert exe[0xa3b44+id*8:0xa3b44+id*8+8].rstrip(b'\0').decode()==codigo
        n, = unpack('I',exe,0x9ceb4+52*id+20)
        mmd=d[f'CHDAT/MMD{id//30}/{codigo}.MMD']
        for canal,sons in lista.items():
            assert efeitos(mmd,n,canal)==sons
    scn=d['SCN/DG.SCN']
    for som,locais in {
        2:[133790],3:[133802],4:[127646],5:[127714,127826,149838,150664,150920],
        9:[150320],10:[357194],11:[131612,132156,150010,150618],12:[131210],
    }.items():
        for p in locais:
            assert unpack('2H',scn,p)==(90,8+256*som)
    # A ocorrência 7 de OGRE03 é o primeiro inimigo carregado, banco 5 em
    # combate. O prefixo de evento 4 escolhe a voz do ator, não o bloco 4.
    # Verificar o código de associação do banco e o cálculo do bloco de sete setores.
    for addr,instr in [
        (0xc1f04,0x24010004),(0xc1f08,0x10610004),(0xc1f0c,0x86640054),
        (0xc6408,0xc031875),(0xc640c,0x2821),
        (0xe7798,0xa6510054),(0xe77a0,0xc03a3ed),(0xe8ffc,0x24427f40),
        (0xe9004,0x90430000),(0xe900c,0x310c0),(0xe9010,0x433822),(0xe9018,0xc03a306),
    ]:
        assert unpack('I',exe,addr-0x90000)[0]==instr
    assert unpack('7H',scn,150188)==(30,0x07fb,30,0x08fc,30,0x09fd,39)
    assert canion['voz'](exe,154,1079)==(4,30,55)
    for area in (37,39,40,48,127):
        assert exe[0x992d4+16*area+12]&31==6
    assert unpack('HH',exe,0x127ff4-0x90000+4*6)==(1108,238)
    return {1:(d['SOUND/VHB/SL.VHB'],0),
            8:(d['SOUND/VHB/ESALL.VHB'],1108*1024),
            4:(d['SOUND/VHB/VBALL.VHB'],30*7*2048)}


def gerar():
    with DISC.open('rb') as fp:
        d=Disc(fp)
        exe=d['SLUS_010.32']
        bancos=conferir(d,exe)
    gauss=canion['gauss']()
    for slot,banco,programa,nota,vag,offset,tam,ganho,passo in ORIGENS:
        bruto,pos=bancos[banco]
        b=bruto[pos:]
        h,dados,fim=unpack('3I',b)
        assert b[h:h+4]==b'pBAV' and fim<=len(b)
        base=h+0x820+512*programa
        k,=[i for i in range(16) if b[base+32*i+7]==nota]
        v=b[base+32*k:base+32*(k+1)]
        assert unpack('H',v,22)[0]==vag
        assert (b[h+33+16*programa],b[h+36+16*programa],v[2],v[3],v[5],v[6])==(
            127,64,ganho,64,0,nota)
        tabela=unpack('256H',b,dados-512)
        assert dados+pos+8*sum(tabela[1:vag])==offset and 8*tabela[vag]==tam
        oitava,semitom=divmod(nota-v[4],12)
        assert unpack('H',exe,0x128864-0x90000+32*semitom)[0] >> -oitava==passo
        pcm,loop=amostra(bruto[offset:offset+tam])
        assert loop is None and len(pcm)-1==(tam//16-1)*28
        indice=16*programa+nota-60
        chave={8:f'8-{indice}',4:'voz-4-30-55',1:str(256+indice)}[banco]
        nome='shellmon-'+chave+'.pcm'
        print(slot,nome,end=' ')
        yield nome,canion['converter'](gauss,pcm[:-1],passo,ganho/127)


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar',action='store_true')
    opts=parser.parse_args()
    arquivos=dict(gerar())
    assert len(arquivos)==9
    for nome,pcm in arquivos.items():
        file=DESTINO/nome
        if opts.verificar:
            assert file.read_bytes()==pcm, nome
        else:
            file.write_bytes(pcm)
