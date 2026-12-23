"""Spinning Shot (9). python -B pc/efeito-giro.py [--verificar]

Em cópia parcial, DW_GIRO_BASE indica a árvore PC da qual ler os recursos
já existentes. Os dois novos efeitos do EFE 265 ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_GIRO_BASE',pc)).resolve()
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
        if 9 not in golpes:
            continue
        assert golpes.count(9) == 1
        canal = 46 + golpes.index(9)
        # EKUW é a variante cênica. Usa o mesmo gesto do registro principal.
        id = ator
        if ator == 169:
            assert unpack('h', exe, 0x9a84c+2*id) == (51,) and canal == 48
            ator = 51
        clipe = 46 + fichas[ator]['golpes'].index(9)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (267,271,272,276,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_GIRO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 25 and sum(row[2] for row in trios) == 1105
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-giro.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 265. A raiz pede 2, o lançamento 29 e o acerto 20.
    assert ler(efe,0x30) == (265,)
    for pos, codigo in [(0xE82,2), (0xEEE,29), (0x11A2,20)]:
        assert ler(efe,pos,'4H') == (0xCD0A,codigo,0,0x1C0E)
    # Tabela do interpretador. Nenhum dos índices 2, 29 e 20 passa pelo ramo de exceções.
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
            (2,3,12924,5728,98,58027), (29,26,105596,7296,103,52301),
            (20,19,68076,4592,80,14648)]:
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
        efe = d['ETCHI/EFEDAT.EFE'][9*20480:10*20480]
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc/'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS') + nomes('NUVEM') + nomes('GIGA') + nomes('GIGA_EFE') + nomes('INVERNO')
    antigos += nomes('VENTO')
    novos = nomes('GIRO')
    assert len(antigos) == 318 and len(novos) == 2
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1, 0, 71): 8,
        (1, 0, 75): 9,
        (1, 1, 60): 10,
        (1, 1, 64): 38,
        (4, 6, 54): 192,
        (4, 7, 55): 195,
        (4, 18, 55): 267,
        (4, 19, 55): 48,
        (4, 27, 55): 221,
        (4, 29, 55): 269,
        (4, 38, 55): 152,
        (4, 49, 55): 171,
        (4, 50, 54): 206,
        (4, 50, 55): 207,
        (4, 57, 55): 303,
    }
    # O despacho preserva a nota literal para VBALL. Só três tons ativos
    # em cada banco. Validar os intervalos fechados de cada tom.
    ausentes = []
    # SLUS 800C624C, compara a nota literal com o byte 7 dos 16 tons.
    assert ler(exe, 0xC624C-0x90000, '5I') == (0x02771021,0x90420007,0,0x17C20016,0)
    assert ler(exe, 0xC62B4-0x90000, '4I') == (0x22100001,0x22730020,0x2A010010,0x1420FFE2)
    for id, bloco in [(51,45),(169,45)]:
        assert eventos[id] == [(27,(4,bloco,55))]
        vb = bancos[4][bloco*14336:(bloco+1)*14336]
        h, = unpack('I',vb)
        assert vb[h:h+4] == b'pBAV' and vb[h+32] == 3
        assert [unpack('2B',vb,h+0x820+32*i+6) for i in range(3)] == [(53,53),(54,54),(56,56)]
        assert [vb[h+0x820+32*i+7] for i in range(16)] == [53,54,56]+[0]*13
        ausentes.append(eventos[id][0])
    assert sum(map(len,eventos.values())) == 58
    ativos = {id:[(q,k) for q,k in lst if (q,k) not in ausentes] for id,lst in eventos.items()}
    assert {ch for lista in ativos.values() for _,ch in lista} == set(indices)
    for k in sorted(indices):
        pcm = converter(exe, bancos, g, k)
        nome = antigos[indices[k]] + '.pcm'
        arq = pc/'recursos/som'/nome
        if not arq.is_file():
            arq = base/'recursos/som'/nome
        assert arq.read_bytes() == pcm, nome
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in ativos.items()} == {
        5:[],
        6:[(9, 192), (11, 9), (19, 9), (24, 9), (27, 9), (31, 9), (38, 9)],
        7:[(11, 9), (23, 195), (27, 9)],
        20:[(26, 267), (27, 9), (36, 10)],
        21:[(4, 48), (8, 9), (25, 9)],
        31:[(9, 9), (27, 221), (37, 8)],
        33:[(21, 38), (33, 38), (36, 269), (46, 38)],
        37:[],
        42:[(14, 9), (20, 9), (27, 152)],
        45:[(12, 8), (17, 8), (22, 8), (26, 8)],
        50:[],
        51:[],
        55:[(27, 171)],
        56:[(11, 206), (28, 207), (38, 10)],
        59:[(8, 9), (26, 9)],
        65:[(14, 9), (20, 9), (27, 152)],
        67:[(27, 303)],
        85:[(26, 267), (27, 9), (36, 10)],
        95:[],
        96:[(9, 9), (27, 221), (37, 8)],
        102:[(27, 303)],
        106:[(4, 48), (8, 9), (25, 9)],
        151:[(9, 9), (27, 221), (37, 8)],
        162:[(14, 9), (20, 9), (27, 152)],
        169:[],
    }
    assert sum(map(len,ativos.values())) == 56
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        if codigo == 20:
            assert antigos[317] == 'vento-efe-20'
            arq = Path('recursos/som/vento-efe-20.pcm')
            assert ((pc/arq) if (pc/arq).exists() else base/arq).read_bytes() == pcm
        else:
            adicionais[f'giro-efe-{codigo}'] = pcm
    assert list(adicionais) == novos
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('25 fichas, 58 marcas MMD, 56 com timbre e 2 sem nota. API 1C com 2 efeitos novos e 1 existente')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
