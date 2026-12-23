"""python -B local/pc/canion-sons/efeito-canion.py [--verificar]

Encontros GCAN01, GCAN03, GCAN08_1/2 e GCAN10 do disco americano. PCM1 estéreo a 32 kHz, sem loop.
Ao instalar o script em pc/, os arquivos saem em pc/recursos/som/.
Usa a tabela de interpolação local da SPU apenas durante a exportação.
"""
import argparse
from pathlib import Path
import re
import runpy
import struct
import sys

import numpy as np
from scipy.signal import resample_poly

AQUI = Path(__file__).resolve().parent
INSTALADO = (AQUI / 'exportar-som.py').is_file()
RAIZ = AQUI.parent if INSTALADO else AQUI.parents[2]
DESTINO = AQUI / 'recursos/som' if INSTALADO else AQUI
sys.path.insert(0, str(RAIZ / 'src/maps'))
from referencias import Disc, DISC, unpack


def gauss():
    tabela = (RAIZ / 'local/engine/crates/dwrc-psx/src/spu_gauss.rs').read_text(encoding='utf-8')
    trecho = tabela.split('pub const GAUSS:', 1)[1].split('= [', 1)[1].split('];', 1)[0]
    g = np.array([int(x, 16) for x in re.findall(r'-?0x[0-9a-fA-F]+', trecho)], dtype=np.int64)
    assert len(g) == 512 and list(g[[255,511,256,0]]) == [4807,22963,4871,-1]
    return g


def converter(g, pcm, passo, ganho):
    # Passo Q12 real, com a afinação do disco.
    fase = np.arange(0, len(pcm) * 4096, passo, dtype=np.int64)
    i, j = fase >> 12, (fase >> 4) & 255
    sinal = np.pad((pcm*32768).astype(np.int64), (3, 0))
    voz = sum((sinal[i+k]*g[t]) >> 15 for k,t in enumerate((255-j,511-j,256+j,j)))
    mono = np.rint(resample_poly(voz.astype(float)*ganho, 320, 441))
    pico, rms = np.max(np.abs(mono)), np.sqrt(np.mean(mono**2))
    assert 0 < rms < pico < 32768
    print(f'passo {passo}, {len(mono)} quadros, {len(mono)/32000:.4f} s, '
          f'pico {pico/32768:.4f}, RMS {rms/32768:.4f}')
    return struct.pack('<4sII',b'PCM1',32000,0) + mono.astype('<i2').repeat(2).tobytes()


def verificar_fontes(exe, d):
    efeitos = runpy.run_path(str(RAIZ / 'pc/efeito-bakemon.py'))['efeitos']
    for id, nome, eventos in [
        (3,'AGUM',{0:[],4:[(4,268),(10,268)]}),
        (154,'EOGR',{0:[],4:[(3,272),(13,272)],31:[(23,259)]}),
        (143,'EBIR',{0:[],2:[],4:[],28:[],29:[(8,271)]}),
        (0,'BOYS',{0:[],2:[(4,283),(14,283)],3:[(3,283),(9,283)],
                   15:[(10,283),(15,283),(20,283)],16:[(33,283),(41,283)],
                   19:[],20:[],24:[],26:[]})]:
        mmd = d[f'CHDAT/MMD{id//30}/{nome}.MMD']
        assert exe[0xa3b44+id*8:0xa3b44+(id+1)*8].rstrip(b'\0').decode() == nome
        ossos, = unpack('I', exe, 0x9ceb4+52*id+20)
        for clipe, gatilhos in eventos.items():
            assert efeitos(mmd, ossos, clipe) == gatilhos
    scn=d['SCN/DG.SCN']
    assert all(unpack('H',scn,p)[0]!=90 for p in range(125454,125774,2))
    for som, posicoes in {
        0: [140090], 1: [140490,359174],
        4: [129606,129776], 5: [129690,129860,129874],
        8: [139970,140042], 10: [361774],
        11: [140438,140552,359116,359236], 13: [360740],
    }.items():
        for p in posicoes:
            assert unpack('2H',scn,p) == (90,8+som*256)
    # MMD e comando 90 usam playSound. Índice / 16 e nota 60 + resto.
    # O mapa escolhe o banco 8 de ambiente no lugar do banco de combate.
    for endereco, palavra in (
        (0xc1f20, 0x0c0318dd), (0x103db8, 0x0c0318dd),
        (0xc6390, 0x24010008), (0xc63a0, 0x0005c903), (0xc63b8, 0x30a2000f),
        (0xc63c8, 0x2042003c), (0xc63d8, 0x0c031875),
        (0xc6224, 0x24570820), (0xc6228, 0x00051240), (0xc6250, 0x90420007),
        (0xd5da8, 0x0c0358bb), (0xd5db0, 0x0c03198b), (0xd62f4, 0x244292e0),
        (0xd6304, 0x3042001f), (0xc6650, 0x24427ff4), (0xc669c, 0x24040008),
        (0xc66a8, 0x0c03171b), (0xd0c40, 0x94638864), (0xd0c70, 0x00431807),
    ):
        assert unpack('I', exe, endereco-0x90000)[0] == palavra
    for area, nome in [(36,b"GCAN01"),(38,b"GCAN03"),(43,b"GCAN08_1"),(128,b"GCAN08_2"),(129,b"GCAN10")]:
        entrada = 0x992d4 + 16*area
        assert exe[entrada:entrada+len(nome)] == nome
        ambiente = exe[entrada+12] & 31
        assert ambiente == 6
    pos, n = unpack('2H', exe, 0x127ff4-0x90000+4*ambiente)
    assert (pos, n) == (1108,238)
    return pos*1024, n*1024


def obter():
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        pos, n = verificar_fontes(exe, d)
        bancos = {1:d['SOUND/VHB/SL.VHB'], 8:d['SOUND/VHB/ESALL.VHB'][pos:pos+n]}
    decodificar = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']
    g = gauss()
    # Programa, nota, VAG, posição no VHB original, tamanho, ganho e passo.
    esperados = {
        (1,2): (0,62,3,0x16ac,784,127,512),
        (1,4): (0,64,5,0x1e7c,1360,127,512),
        (1,5): (0,65,6,0x23cc,2560,127,512),
        (1,10): (0,70,9,0x47cc,544,90,512),
        (1,11): (0,71,10,0x49ec,288,127,512),
        (1,13): (0,73,12,0x4cfc,2176,127,512),
        (1,14): (0,74,13,0x557c,3184,127,512),
        (1,20): (1,64,19,0x823c,1136,127,512),
        (1,21): (1,65,20,0x86ac,2688,127,861),
        (1,23): (1,67,22,0x9afc,4128,80,512),
        (1,24): (1,68,7,0x2dcc,1712,60,203),
        (1,25): (1,69,24,0xb0dc,2672,100,512),
        (1,3): (0,63,4,0x19bc,1216,127,512),
        (1,12): (0,72,5,0x1e7c,1360,100,1448),
        (1,15): (0,75,14,0x61ec,1424,127,512),
        (1,16): (1,60,15,0x677c,704,127,406),
        (1,27): (1,71,11,0x4b0c,496,110,1290),
        (8,0): (0,60,1,0x115c2c,58560,110,2048),
        (8,1): (0,61,2,0x1240ec,7312,115,2048),
        (8,4): (0,64,5,0x131e3c,17008,105,2048),
        (8,5): (0,65,6,0x1360ac,14000,100,2048),
        (8,8): (0,68,9,0x143c0c,13264,127,645),
        (8,10): (0,70,11,0x1475ec,21296,110,1024),
        (8,11): (0,71,12,0x14c91c,3248,105,512),
        (8,13): (0,73,14,0x14e54c,5872,123,512),
    }
    for (banco, indice), esperado in esperados.items():
        b = bancos[banco]
        h, dados, fim = unpack('3I', b)
        assert b[h:h+4] == b'pBAV' and fim <= len(b)
        programa, resto = divmod(indice, 16)
        nota = 60 + resto
        base = h + 0x820 + 512*programa
        # Buscar pela nota, sem assumir um tom por índice em ESALL.
        tom, = [i for i in range(16) if b[base+32*i+7] == nota]
        v = b[base+32*tom:base+32*(tom+1)]
        vag, = unpack('H', v, 22)
        tabela = unpack('256H', b, dados-512)
        inicio = dados + 8*sum(tabela[1:vag])
        tamanho = 8*tabela[vag]
        assert (b[h+33+16*programa],b[h+36+16*programa],v[3],v[5],v[6]) == (127,64,64,0,nota)
        oitava, semitom = divmod(nota-v[4], 12)
        passo = unpack('H', exe, 0x128864-0x90000+32*semitom)[0] >> -oitava
        endereco = inicio + (pos if banco == 8 else 0)
        assert (programa,nota,vag,endereco,tamanho,v[2],passo) == esperado
        pcm, loop = decodificar(b[inicio:inicio+tamanho])
        assert loop is None and len(pcm)-1 == (tamanho//16-1)*28
        nome = str(256+indice) if banco == 1 else f'8-{indice}'
        print(f'GCAN {nome}, VAG {vag}, ',end='')
        yield nome, converter(g,pcm[:-1],passo,v[2]/127)


VOZES = (
    (3,0,49), (3,0,52), (4,1,53), (4,1,54), (4,16,53), (4,19,53),
    (4,19,55), (4,27,54), (4,33,54), (4,36,54), (4,38,54), (4,43,54),
    (4,59,54), (4,61,54), (4,68,55),
)


def voz(exe, id, som):
    banco, nota = divmod(som, 256)
    if banco == 3:
        indice = exe[0x127efc-0x90000+id] if 1 <= id <= 65 else 15
    else:
        assert banco == 4
        indice = exe[0x127f40-0x90000+id]
    return banco, indice, nota


def vozes():
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        bancos = {3:d['SOUND/VHB/VLALL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    # Inicialização do parceiro em 800A44D8. O ator usa o banco de voz 4.
    # As tabelas 80127EFC e 80127F40 fornecem índices de 15 ou 7 setores.
    # 800C6408 toca programa zero com a nota do MMD, sem adicionar 60.
    for addr, palavra in [
        (0xa44d8,0x24020004), (0xa44e4,0xa42257fc), (0xa44e8,0x0c031938),
        (0xc1f04,0x24010004), (0xc1f08,0x10610004), (0xc1f0c,0x86640054),
        (0xc6408,0x0c031875), (0xc640c,0x2821), (0xc6508,0x24427efc),
        (0xc6510,0x90430000), (0xc6528,0x31100), (0xc652c,0x433822),
        (0xc6530,0x24040003), (0xc6534,0x27858840), (0xc6538,0x0c03171b),
        (0xc6548,0x24040004), (0xc6554,0x0c03195b), (0xc6594,0x24020007),
        (0xc65a0,0x24427f40), (0xc65ac,0x27858848), (0xc65b0,0x310c0),
        (0xc65b4,0x433822), (0xc65b8,0x0c03171b),
    ]:
        assert unpack('I',exe,addr-0x90000)[0] == palavra, hex(addr)
    decodificar = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']
    g = gauss()
    for banco, indice, nota in VOZES:
        n = 2048 * (15 if banco == 3 else 7)
        b = bancos[banco][indice*n:(indice+1)*n]
        h, dados, fim = unpack('3I',b)
        assert b[h:h+4] == b'pBAV' and fim <= n
        base = h + 0x820
        tom, = [i for i in range(16) if b[base+32*i+7] == nota]
        v = b[base+32*tom:base+32*(tom+1)]
        assert (b[h+33],b[h+36],v[3],v[5],v[6]) == (127,64,64,0,nota)
        vag, = unpack('H',v,22)
        tabela = unpack('256H',b,dados-512)
        inicio = dados + 8*sum(tabela[1:vag])
        tamanho = 8*tabela[vag]
        oitava, semitom = divmod(nota-v[4],12)
        passo = unpack('H',exe,0x128864-0x90000+32*semitom)[0] >> -oitava
        pcm, loop = decodificar(b[inicio:inicio+tamanho])
        assert loop is None and len(pcm)-1 == (tamanho//16-1)*28
        nome = f'voz-{banco}-{indice}-{nota}'
        print(f'GCAN {nome}, VAG {vag}, ',end='')
        yield nome, converter(g, pcm[:-1], passo, v[2]/127)


def gatilhos():
    # O contador MMD começa em 1 e a API do ator em 0.
    efeitos = runpy.run_path(str(RAIZ / 'pc/efeito-bakemon.py'))['efeitos']
    slots = {258:7,259:15,260:34,261:35,266:36,267:8,268:26,269:16,270:37,
             271:9,272:10,276:38,277:39,279:6,280:40,281:41}
    dados = bytearray(b'SQU1')
    atores, vozes_usadas = 0, set()
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        for id in range(1,180):
            nome = exe[0xa3b44+8*id:0xa3b44+8*(id+1)].rstrip(b'\0').decode()
            codigo = f'CHDAT/MMD{id//30}/{nome}.MMD'
            if codigo not in d.files:
                continue
            mmd = d[codigo]
            ossos, = unpack('I',exe,0x9ceb4+52*id+20)
            tabela, = unpack('I',mmd,4)
            if unpack('I',mmd,tabela)[0]//4 <= 44:
                continue
            if not any(unpack('2I',mmd,tabela+4*43)):
                continue
            atores += 1
            for clipe in [43,44]:
                off, = unpack('I',mmd,tabela+4*clipe)
                assert off
                n = unpack('H',mmd,tabela+off)[0]&32767
                for q, som in efeitos(mmd,ossos,clipe):
                    assert 1 <= q <= n
                    if som in slots:
                        dados.extend([id,clipe,q-1,slots[som]])
                    else:
                        chave = voz(exe,id,som)
                        vozes_usadas.add(chave)
                        dados.extend([id,clipe,q-1,42+VOZES.index(chave)])
    assert atores == 140
    assert bytes([3,43,15,34]) in dados
    assert vozes_usadas == set(VOZES)
    assert (len(dados)-4)//4 == 247
    print(atores,'atores com 43 e 44,', (len(dados)-4)//4,'marcações')
    return dados


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar', action='store_true')
    args = parser.parse_args()
    arquivos = dict(obter())
    arquivos.update(vozes())
    for nome, dados in arquivos.items():
        reaproveitado = {'258':'patamon-258','267':'patamon-267','269':'drimogemon-269','279':'bakemon','259':'drimogemon-259','271':'angemon-271','272':'angemon-272',
                         '283':'greymon-283','8-10':'angemon-8-11'}.get(nome)
        if reaproveitado:
            original = RAIZ / 'pc/recursos/som' / (reaproveitado + '.pcm')
            if dados != original.read_bytes():
                raise SystemExit(f'O som {nome} diverge de {original}.')
            print('OK', nome, 'idêntico a', original.name)
            continue
        destino = DESTINO / f'canion-{nome}.pcm'
        if args.verificar:
            if destino.read_bytes() != dados:
                raise SystemExit(f'O PCM de {nome} diverge da extração.')
        else:
            destino.write_bytes(dados)
        print('OK', destino, len(dados), 'bytes')

    caminho = DESTINO / 'sons-queda.dat'
    eventos = gatilhos()
    if args.verificar:
        assert caminho.read_bytes() == eventos
    else:
        caminho.write_bytes(eventos)
