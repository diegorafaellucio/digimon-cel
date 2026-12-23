"""Hurricane (15). python -B pc/efeito-furacao.py [--verificar]

Em cópia parcial, DW_FURACAO_BASE indica a árvore PC da qual ler os recursos
já existentes. Os novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_FURACAO_BASE',pc)).resolve()
audio = runpy.run_path(str(base / 'efeito-estatua.py'))
DISC, Disc, unpack = audio['DISC'], audio['Disc'], audio['unpack']
canion, efeitos, converter = audio['canion'], audio['efeitos'], audio['converter']


def marcas(d, exe):
    # Banco de voz 4 do ator. Cada índice de VBALL ocupa sete setores.
    for addr, valor in [(0xc1f04,0x24010004), (0xc6408,0x0c031875),
                        (0xc6594,0x24020007), (0xc65a0,0x24427f40)]:
        assert unpack('I', exe, addr-0x90000)[0] == valor
    fichas = json.loads((base/'recursos/dados/combate.json').read_bytes())['especies']
    eventos, trios = {}, []
    for ator, ficha in enumerate(fichas):
        golpes = ficha['golpes']
        if 15 not in golpes:
            continue
        assert golpes.count(15) == 1
        id = ator
        canal = clipe = 46 + golpes.index(15)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (258,259,267,268,271,272,275,276,281,1077,1078,1079)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco == 1
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_FURACAO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 19 and sum(row[2] for row in trios) == 1497
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-furacao.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 271. Abertura, idade 4 do filho e retorno positivo de 5A.
    assert ler(efe,0x30) == (271,)
    for pos, codigo in [(0x5C2,2), (0x690,41), (0x72A,29)]:
        assert ler(efe,pos,'HiH') == (0xCD0A,codigo,0x1C0E)
    assert ler(efe,0x718,'9H') == (0x5A0E,0xCD00,0,0,0x407,72,0xDAAD,0x6FE,0xDAAD)
    assert ler(bt, 0x2081c + 8*0x1c, 'II') == (0x1c, 0x8006bec0)
    assert 0x8006bec0 - 0x80052ae0 == 0x193e0
    assert [ler(bt, p)[0] for p in (0x19408, 0x19414, 0x19420, 0x1942c)] == [0x24010012, 0x24010020, 0x24010021, 0x24010022]
    assert ler(bt, 0x19438, 'II') == (0x0c0318dd, 0x24040008)
    # Despacho 800C6374 e carregador 800C65E4, da versão SLUS_010.32.
    for p, v in ((0xc6390, 0x24010008), (0xc639c, 0x04a10003),
                 (0xc63c8, 0x2042003c), (0xc63d8, 0x0c031875),
                 (0xc65f8, 0x24040008), (0xc65fc, 0x24a57ea0), (0xc6600, 0x0c0316b6)):
        assert ler(exe, p - 0x90000) == (v,)
    assert exe[0x97ea0:0x97ea9] == b'SOUND\\SB\0'
    h, dados, fim = ler(sb, 0, '3I')
    assert sb[h:h+4] == b'pBAV' and fim == len(sb)
    tabela = ler(sb,dados-512,'256H')
    for codigo, vag, inicio, comprimento, centro, n in [
            (2,3,12924,5728,98,58027), (41,38,154972,7824,105,79320),
            (29,26,105596,7296,103,52301)]:
        prog,tom = divmod(codigo,16)
        nota = tom+60
        voz = h+0x820+512*prog+32*tom
        assert sb[voz+4:voz+8] == bytes((centro,0,nota,nota))
        assert ler(sb,voz+22,'H') == (vag,)
        assert dados+8*sum(tabela[1:vag]) == inicio and tabela[vag]*8 == comprimento
        pcm = converter(exe,{8:sb},g,(8,prog,nota))
        assert ler(pcm,0,'4s2I') == (b'PCM1',32000,0) and len(pcm) == 12+n*4
        yield codigo,pcm


def gerar(verificar):
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        eventos = marcas(d, exe)
        bt = d['BTL_REL.BIN']
        sb = d['SOUND/VHB/SB.VHB']
        efe = d['ETCHI/EFEDAT.EFE'][15*20480:16*20480]
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc/'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS') + nomes('NUVEM') + nomes('GIGA') + nomes('GIGA_EFE') + nomes('INVERNO')
    antigos += nomes('VENTO')
    antigos += nomes('GIRO')
    antigos += nomes('AGULHA')
    antigos += nomes('MERGULHO')
    antigos += nomes('FEIXE')
    novos = nomes('FURACAO')
    assert len(antigos) == 331 and len(novos) == 3
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1, 0, 62): 7,
        (1, 0, 63): 15,
        (1, 0, 71): 8,
        (1, 0, 72): 26,
        (1, 0, 75): 9,
        (1, 1, 60): 10,
        (1, 1, 63): 64,
        (1, 1, 64): 38,
        (1, 1, 69): 41,
        (4, 7, 54): 194,
        (4, 17, 54): 294,
        (4, 18, 55): 267,
        (4, 30, 55): 61,
        (4, 55, 53): 331,
        (4, 56, 53): 332,
    }
    assert sum(map(len,eventos.values())) == 96
    assert {ch for lista in eventos.values() for _,ch in lista} == set(indices)
    for k in sorted(indices,key=indices.get):
        pcm = converter(exe,bancos,g,k)
        slot = indices[k]
        if slot >= len(antigos):
            nome = 'furacao-voz-'+'-'.join(map(str,k))
            assert nome == novos[slot-len(antigos)]
            adicionais[nome] = pcm
        else:
            nome = antigos[slot]+'.pcm'
            arq = pc/'recursos/som'/nome
            if not arq.is_file():
                arq = base/'recursos/som'/nome
            assert arq.read_bytes() == pcm, nome
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        7: [(10, 9), (27, 9), (31, 194), (36, 9), (41, 9), (45, 9), (49, 9), (57, 9)],
        19: [(32, 294), (43, 294), (54, 294)],
        20: [(13, 9), (32, 267), (33, 9), (48, 267), (49, 9), (64, 267), (65, 9), (76, 10)],
        21: [(16, 9), (28, 9), (36, 9), (42, 9), (48, 9), (56, 9)],
        33: [(70, 38)],
        37: [],
        45: [(15, 64), (20, 64), (25, 64), (30, 64), (35, 64), (40, 64), (45, 64), (50, 64), (55, 64), (60, 64), (65, 64), (67, 7), (76, 8)],
        50: [(17, 9), (25, 9), (29, 9), (33, 9), (41, 9), (49, 9), (53, 9), (57, 9), (61, 9), (65, 9), (72, 9), (79, 15), (96, 10)],
        55: [(1, 41), (15, 41), (29, 41), (44, 41), (57, 41)],
        56: [],
        59: [(16, 9), (29, 9), (37, 9), (45, 9), (55, 9), (67, 9)],
        61: [(38, 331)],
        66: [(40, 332), (65, 9), (87, 26)],
        85: [(13, 9), (32, 267), (33, 9), (48, 267), (49, 9), (64, 267), (65, 9), (76, 10)],
        89: [(21, 61)],
        102: [],
        106: [(16, 9), (28, 9), (36, 9), (42, 9), (48, 9), (56, 9)],
        131: [(10, 9), (27, 9), (31, 194), (36, 9), (41, 9), (45, 9), (49, 9), (57, 9)],
        143: [(16, 9), (28, 9), (36, 9), (42, 9), (48, 9), (56, 9)],
    }
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        if codigo == 41:
            adicionais['furacao-efe-41'] = pcm
        else:
            slot = {2:318, 29:319}[codigo]
            assert antigos[slot] == 'giro-efe-'+str(codigo)
            arq = Path('recursos/som') / (antigos[slot]+'.pcm')
            assert ((pc/arq) if (pc/arq).exists() else base/arq).read_bytes() == pcm
    assert len(set(adicionais.values())) == 3
    assert list(adicionais) == novos
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('19 fichas, 96 marcas MMD, duas vozes novas. API 1C com um efeito novo e dois reutilizados.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
