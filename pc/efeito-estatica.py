"""Static Elect (12). python -B pc/efeito-estatica.py [--verificar]

Em cópia parcial, DW_ESTATICA_BASE indica a árvore PC da qual ler os recursos
já existentes. Os novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_ESTATICA_BASE',pc)).resolve()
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
        if 12 not in golpes:
            continue
        assert golpes.count(12) == 1
        id = ator
        canal = clipe = 46 + golpes.index(12)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (260,267,271,276,279,1079)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco == 1
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_ESTATICA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 21 and sum(row[2] for row in trios) == 581
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-estatica.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 268. Uma chamada na janela, somente em q12.
    assert ler(efe,0x30) == (268,)
    assert ler(efe,0x744,'8H') == (0xCD00,12,0,0x1407,0,0,0x728,0xDAAD)
    assert ler(efe,0x754,'HiH') == (0xCD0A,24,0x1C0E)
    assert ler(bt,0x19400) == (0x04A00024,)
    assert ler(bt,0x19494,'3I') == (0x8FBF0014,0x8FB00010,0x03E00008)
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
            (24,23,86572,1008,104,10078)]:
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
        efe = d['ETCHI/EFEDAT.EFE'][12*20480:13*20480]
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
    antigos += nomes('FURACAO')
    antigos += nomes('LASER')
    novos = nomes('ESTATICA')
    assert len(antigos) == 336 and len(novos) == 1
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1, 0, 64): 34,
        (1, 0, 71): 8,
        (1, 0, 75): 9,
        (1, 1, 64): 38,
        (1, 1, 67): 6,
        (4, 7, 55): 195,
        (4, 16, 55): 266,
        (4, 18, 55): 267,
        (4, 28, 55): 56,
        (4, 29, 55): 269,
        (4, 30, 55): 61,
        (4, 36, 55): 270,
        (4, 44, 55): 144,
    }
    assert sum(map(len,eventos.values())) == 23
    assert {ch for lista in eventos.values() for _,ch in lista} == set(indices)
    # As 23 marcas do MMD já têm PCM no jogo. Comparar amostra por amostra.
    for k,slot in indices.items():
        pcm = converter(exe,bancos,g,k)
        nome = antigos[slot]+'.pcm'
        arq = pc/'recursos/som'/nome
        if not arq.is_file():
            arq = base/'recursos/som'/nome
        assert arq.read_bytes() == pcm, nome
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        4: [(17, 34)],
        7: [(11, 195)],
        14: [(12, 8)],
        18: [(3, 266)],
        20: [(11, 267)],
        32: [(11, 56)],
        33: [(12, 269), (23, 38), (31, 38)],
        37: [(1, 6)],
        40: [(11, 270)],
        48: [],
        50: [(11, 144)],
        59: [(10, 9)],
        63: [],
        75: [(12, 269), (23, 38), (31, 38)],
        83: [(17, 34)],
        89: [(7, 61)],
        95: [(11, 144)],
        107: [(1, 6)],
        128: [(17, 34)],
        140: [(3, 266)],
        152: [(11, 56)],
    }
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        adicionais['estatica-efe-'+str(codigo)] = pcm
    assert list(adicionais) == novos
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('21 fichas, 23 marcas MMD sem nova voz. API 1C com SB 24 em q12.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
