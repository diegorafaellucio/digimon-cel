"""python -B local/pc/whamon-poses/efeito-whamon.py [--verificar]

Instalado em pc/, grava apenas whamon-*.pcm em pc/recursos/som.
Aproveita a interpolação do conversor do cânion, sem executar a sua exportação.
O 8/11 do grupo 11 coincide com o PCM já instalado do Angemon.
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
    (66,8,0,62,3,0x1cbbbc,6176,127,512),
    (67,8,0,63,4,0x1cd3dc,17120,127,1024),
    (68,8,0,64,5,0x1d16bc,18800,127,1024),
    (69,8,0,65,6,0x1d602c,22048,110,1722),
    (70,8,0,66,7,0x1db64c,26608,115,925),
    (71,4,0,54,2,0x4e6cc,2640,127,256),
    (72,4,0,55,3,0x4f11c,2384,127,256),
    (12,8,0,71,12,0x1fe1ac,21296,110,1024),
]


def conferir(d,exe):
    # Os quadros de MMD estão numerados a partir de um no disco.
    for id,codigo,lista in [
        (146,'EHOE',{0:[],28:[],31:[(11,1078),(27,1079)]}),
        (154,'EOGR',{0:[],2:[(3,272),(14,272)],4:[(3,272),(13,272)],40:[(9,259)]}),
        (139,'EGAB',{0:[],2:[(3,268),(11,268)],4:[(4,268),(10,268)]}),
        (112,'WRSE',{0:[],2:[(11,273)],4:[(8,273)]}),
        (0,'BOYS',{2:[(4,283),(14,283)],3:[(3,283),(9,283)],7:[],
                   16:[(33,283),(41,283)],20:[],25:[]}),
    ]:
        assert exe[0xa3b44+id*8:0xa3b44+id*8+8].rstrip(b'\0').decode()==codigo
        n, = unpack('I',exe,0x9ceb4+52*id+20)
        mmd=d[f'CHDAT/MMD{id//30}/{codigo}.MMD']
        for canal,sons in lista.items():
            assert efeitos(mmd,n,canal)==sons
    scn=d['SCN/DG.SCN']
    for som,locais in {
        2:[396452],3:[376294,376306,376362,376406,376536,376648,395468,
                     396598,396810,397022],4:[397234,397446],
        5:[395890],6:[396348],11:[398732],
    }.items():
        for p in locais:
            assert unpack('2H',scn,p)==(90,8+256*som), p
    # O prefixo 4 escolhe a voz do ator pelo bloco de sete setores.
    # O evento em EHOE existe. A audibilidade no console depende de o ator
    # estar visível e do banco de vozes carregado à época da emissão.
    for addr,instr in [
        (0xc1f04,0x24010004),(0xc1f08,0x10610004),(0xc1f0c,0x86640054),
        (0xc6408,0xc031875),(0xc640c,0x2821),
        (0xc65a0,0x24427f40),(0xc65b0,0x310c0),(0xc65b4,0x433822),
    ]:
        assert unpack('I',exe,addr-0x90000)[0]==instr
    for som in (1078,1079):
        assert canion['voz'](exe,146,som)==(4,22,som-1024)
    for area in (135,142,143):
        assert exe[0x992d4+16*area+12]&31==11
    assert unpack('HH',exe,0x127ff4-0x90000+4*11)==(1828,248)
    return {8:(d['SOUND/VHB/ESALL.VHB'],1828*1024),
            4:(d['SOUND/VHB/VBALL.VHB'],22*7*2048)}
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
            127,64,ganho,64,39 if slot==70 else 0,nota)
        tabela=unpack('256H',b,dados-512)
        assert dados+pos+8*sum(tabela[1:vag])==offset and 8*tabela[vag]==tam
        oitava,semitom=divmod(nota-v[4],12)
        # SLUS 800D0BB4 e 800D0BF0. A afinação de 8/6 é +39 em
        # oitavos de 1/16 de semitom. É o índice 4 da linha da tabela.
        assert unpack('I',exe,0xd0bf0-0x90000)[0]==0x528c2
        indice_fino=min(15,v[5]//8)
        assert unpack('H',exe,0x128864-0x90000+32*semitom+2*indice_fino)[0] >> -oitava==passo
        pcm,loop=amostra(bruto[offset:offset+tam])
        assert loop is None and len(pcm)-1==(tam//16-1)*28
        indice=16*programa+nota-60
        chave=f'8-{indice}' if banco==8 else f'voz-4-22-{nota}'
        nome='whamon-'+chave+'.pcm'
        print(slot,nome if slot!=12 else 'angemon-8-11.pcm',end=' ')
        audio=canion['converter'](gauss,pcm[:-1],passo,ganho/127)
        if slot==12:
            assert audio==(RAIZ/'pc/recursos/som/angemon-8-11.pcm').read_bytes()
        else:
            yield nome,audio

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar',action='store_true')
    opts=parser.parse_args()
    arquivos=dict(gerar())
    assert len(arquivos)==7
    for nome,pcm in arquivos.items():
        file=DESTINO/nome
        if opts.verificar:
            assert file.read_bytes()==pcm, nome
        else:
            file.write_bytes(pcm)
