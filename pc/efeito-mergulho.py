"""Buster Dive (47). python -B pc/efeito-mergulho.py [--verificar]

Em cópia parcial, DW_MERGULHO_BASE indica a árvore PC da qual ler os recursos
já existentes. Os seis novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_MERGULHO_BASE',pc)).resolve()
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
        if 47 not in golpes:
            continue
        assert golpes.count(47) == 1
        id = ator
        canal = clipe = 46 + golpes.index(47)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (258,259,260,261,268,269,282,1050,1077,1078,1079,2062)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco in (1,8)
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_MERGULHO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 33 and sum(row[2] for row in trios) == 1697
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-mergulho.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 303. A raiz pede 2, o início do ataque 29 e o acerto 6.
    assert ler(efe,0x30) == (303,)
    for pos, codigo in [(0xB82,2), (0xC72,29), (0xCA0,6)]:
        assert ler(efe,pos,'4H') == (0xCD0A,codigo,0,0x1C0E)
    # Tabela do interpretador. Nenhum dos índices 2, 29 e 6 passa pelo ramo de exceções.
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
            (6,7,27260,5664,102,57377)]:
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
        efe = d['ETCHI/EFEDAT.EFE'][47*20480:48*20480]
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc/'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS') + nomes('NUVEM') + nomes('GIGA') + nomes('GIGA_EFE') + nomes('INVERNO')
    antigos += nomes('VENTO')
    antigos += nomes('GIRO')
    antigos += nomes('AGULHA')
    novos = nomes('MERGULHO')
    assert len(antigos) == 321 and len(novos) == 6
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1, 0, 62): 7,
        (1, 0, 63): 15,
        (1, 0, 64): 34,
        (1, 0, 65): 35,
        (1, 0, 72): 26,
        (1, 0, 73): 16,
        (1, 1, 70): 65,
        (4, 8, 54): 321,
        (4, 8, 55): 220,
        (4, 12, 54): 196,
        (4, 12, 55): 197,
        (4, 13, 55): 166,
        (4, 20, 54): 158,
        (4, 20, 55): 159,
        (4, 24, 54): 186,
        (4, 24, 55): 187,
        (4, 25, 55): 169,
        (4, 27, 54): 49,
        (4, 27, 55): 221,
        (4, 30, 55): 61,
        (4, 34, 55): 322,
        (4, 36, 55): 270,
        (4, 37, 53): 140,
        (4, 37, 54): 188,
        (4, 37, 55): 141,
        (4, 38, 55): 152,
        (4, 42, 55): 271,
        (4, 54, 55): 323,
        (4, 61, 54): 55,
        (4, 61, 55): 325,
        (8, 0, 74): 324,
    }
    bancos[8] = sb
    # GOTU pede 0x080E. O despacho 800C1F04 só troca o banco 4 pela
    # voz do ator. Para o 8 vale a mesma aritmética de 800C639C.
    assert ler(exe,0xC1F08-0x90000,'2I') == (0x10610004,0x86640054)
    assert eventos[68] == [(19,(8,0,74))]
    assert sum(map(len,eventos.values())) == 79
    # Tankmon, marca 1050. A busca de nota literal não encontra 26.
    assert ler(exe, 0xC624C-0x90000, '5I') == (0x02771021,0x90420007,0,0x17C20016,0)
    assert ler(exe, 0xC62B4-0x90000, '4I') == (0x22100001,0x22730020,0x2A010010,0x1420FFE2)
    vb = bancos[4][61*14336:62*14336]
    h, = unpack('I',vb)
    assert vb[h:h+4] == b'pBAV' and vb[h+32] == 3
    assert [vb[h+0x820+32*i+7] for i in range(16)] == [53,54,55]+[0]*13
    eventos[76].remove((23,(4,61,26)))
    assert sum(map(len,eventos.values())) == 78
    assert {ch for lista in eventos.values() for _,ch in lista} == set(indices)
    for k in sorted(indices,key=indices.get):
        pcm = converter(exe,bancos,g,k)
        slot = indices[k]
        if slot >= len(antigos):
            nome = 'mergulho-efe-14' if k[0] == 8 else 'mergulho-voz-'+'-'.join(map(str,k))
            assert nome == novos[slot-len(antigos)]
            adicionais[nome] = pcm
        else:
            nome = antigos[slot]+'.pcm'
            arq = pc/'recursos/som'/nome
            if not arq.is_file():
                arq = base/'recursos/som'/nome
            assert arq.read_bytes() == pcm, nome
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        8:[(9, 321), (25, 220), (37, 15)],
        12:[(3, 196), (25, 197), (43, 16)],
        13:[(27, 166), (41, 26)],
        14:[],
        22:[(3, 158), (25, 159), (41, 16), (44, 26)],
        26:[(3, 186), (31, 187), (41, 35)],
        27:[(27, 169), (41, 26)],
        31:[(11, 49), (24, 221)],
        34:[(23, 61)],
        38:[(21, 322), (46, 16)],
        40:[(23, 270)],
        41:[(2, 188), (31, 141), (40, 7), (47, 7), (53, 140)],
        42:[(25, 152), (39, 34)],
        48:[(24, 271), (36, 7)],
        60:[(21, 323)],
        63:[(24, 271), (36, 7)],
        65:[(25, 152), (39, 34)],
        68:[(19, 324)],
        70:[],
        72:[(23, 61)],
        76:[(5, 55), (15, 55), (29, 325), (44, 65), (48, 65)],
        79:[(21, 322), (46, 16)],
        90:[(2, 188), (31, 141), (40, 7), (47, 7), (53, 140)],
        96:[(11, 49), (24, 221)],
        105:[(3, 158), (25, 159), (41, 16), (44, 26)],
        132:[(9, 321), (25, 220), (37, 15)],
        136:[(3, 196), (25, 197), (43, 16)],
        137:[(27, 166), (41, 26)],
        144:[(3, 158), (25, 159), (41, 16), (44, 26)],
        148:[(3, 186), (31, 187), (41, 35)],
        149:[(27, 169), (41, 26)],
        151:[(11, 49), (24, 221)],
        162:[(25, 152), (39, 34)],
    }
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        if codigo == 6:
            adicionais['mergulho-efe-6'] = pcm
        else:
            slot = {2:318, 29:319}[codigo]
            assert antigos[slot] == f'giro-efe-{codigo}'
            arq = Path('recursos/som') / (antigos[slot]+'.pcm')
            assert ((pc/arq) if (pc/arq).exists() else base/arq).read_bytes() == pcm
    assert len(set(adicionais.values()))==6
    assert list(adicionais) == novos
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('33 fichas, 79 marcas MMD, 78 com timbre, uma sem nota. API 1C com 1 efeito novo e 2 existentes')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
