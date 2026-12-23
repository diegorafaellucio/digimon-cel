"""Confused Storm (14). python -B pc/efeito-tempestade.py [--verificar]

Em cópia parcial, DW_TEMPESTADE_BASE indica a árvore PC da qual ler os recursos
já existentes. Os novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_TEMPESTADE_BASE',pc)).resolve()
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
        if 14 not in golpes:
            continue
        assert golpes.count(14) == 1
        canal = 46 + golpes.index(14)
        id, clipe = ator, canal
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n
            assert som in (1078,1079,1077,267,275,258,272,281,271)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco == 1
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_TEMPESTADE\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 18 and sum(row[2] for row in trios) == 1228
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-tempestade.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 270. O terceiro timbre sai antes da enumeração dos alvos.
    assert ler(efe,0x30) == (270,)
    for pos, codigo in [(0xCD6,1),(0xE14,30),(0xE2E,7)]:
        assert ler(efe,pos,'HiH') == (0xCD0A,codigo,0x1C0E)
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
            (1,2,8764,4160,97,42098), (30,27,112892,10112,110,102563),
            (7,8,32924,1664,103,16742)]:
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
        efe = d['ETCHI/EFEDAT.EFE'][14*20480:15*20480]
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
    antigos += nomes('ESTATICA')
    antigos += nomes("VENENO")

    novos = nomes('TEMPESTADE')
    assert len(antigos)==340 and len(novos)==3
    g = canion['gauss']()
    adicionais = {}
    def comparar(slot, pcm):
        if slot < len(antigos):
            assert pcm == (base/'recursos/som'/(antigos[slot]+'.pcm')).read_bytes(), slot
        else:
            adicionais[novos[slot-len(antigos)]] = pcm

    indices = {(1, 0, 62): 7,
               (1, 0, 71): 8,
               (1, 0, 75): 9,
               (1, 1, 60): 10,
               (1, 1, 63): 64,
               (1, 1, 69): 41,
               (4, 7, 54): 194,
               (4, 18, 55): 267,
               (4, 29, 54): 340,
               (4, 29, 55): 269,
               (4, 39, 55): 302,
               (4, 44, 54): 143,
               (4, 44, 55): 144,
               (4, 49, 53): 170,
               (4, 49, 55): 171,
               (4, 50, 55): 207,
               (4, 53, 53): 147,
               (4, 55, 55): 265,
               (4, 69, 53): 341}
    assert {k for seq in eventos.values() for _, k in seq} == set(indices)
    for k, slot in indices.items():
        comparar(slot, converter(exe,bancos,g,k))
    for codigo, pcm in sons_do_efe(exe,bt,sb,efe,g):
        comparar({1:310,30:342,7:339}[codigo],pcm)
    assert {i:[(q,indices[k]) for q,k in seq] for i,seq in eventos.items()} == {7: [(7, 194)],
         14: [],
         20: [(61, 267)],
         31: [(17, 8), (31, 8), (42, 8), (53, 8), (69, 8)],
         33: [(6, 340), (35, 269)],
         45: [(12, 302),
              (14, 64),
              (18, 64),
              (22, 64),
              (26, 64),
              (30, 64),
              (34, 64),
              (38, 64),
              (42, 64),
              (46, 64),
              (50, 64),
              (52, 7),
              (65, 8)],
         50: [(25, 143), (28, 10), (32, 10), (41, 10), (46, 10), (53, 10), (61, 144)],
         55: [(17, 41), (17, 170), (31, 41), (45, 41), (56, 171)],
         56: [(61, 207), (72, 10)],
         59: [(16, 147), (54, 9)],
         61: [(27, 265)],
         85: [(61, 267)],
         95: [(25, 143), (28, 10), (32, 10), (41, 10), (46, 10), (53, 10), (61, 144)],
         112: [(38, 341)],
         131: [(7, 194)],
         168: [(25, 143), (28, 10), (32, 10), (41, 10), (46, 10), (53, 10), (61, 144)],
         173: [(17, 41), (17, 170), (31, 41), (45, 41), (56, 171)],
         174: [(61, 207), (72, 10)]}
    assert len(adicionais)==3 and sum(map(len,eventos.values()))==63
    for nome, pcm in adicionais.items():
        arquivo = pc/'recursos/som'/(nome+'.pcm')
        if verificar:
            assert arquivo.read_bytes() == pcm
        else:
            arquivo.parent.mkdir(parents=True,exist_ok=True)
            arquivo.write_bytes(pcm)
    print("Confused Storm: 18 fichas, 63 eventos MMD, 3 SB de EFE, 3 PCM adicionais.")


if __name__ == '__main__':
    arg = argparse.ArgumentParser()
    arg.add_argument('--verificar',action='store_true')
    gerar(arg.parse_args().verificar)
