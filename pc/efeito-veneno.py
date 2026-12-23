"""Poison Powder (32). python -B pc/efeito-veneno.py [--verificar]

Em cópia parcial, DW_VENENO_BASE indica a árvore PC da qual ler os recursos
já existentes. Os novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_VENENO_BASE',pc)).resolve()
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
        if 32 not in golpes:
            continue
        assert golpes.count(32) == 1
        canal = 46 + golpes.index(32)
        # EKUW é a variante cênica. Usa o mesmo gesto do registro principal.
        id = ator
        if ator == 169:
            assert unpack('h', exe, 0x9a84c+2*id) == (51,) and canal == 50
            ator = 51
        clipe = 46 + fichas[ator]['golpes'].index(32)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (268,281,1078,1079)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco == 1
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_VENENO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 18 and sum(row[2] for row in trios) == 774
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-veneno.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 288. Abertura, três emissões e contato por alvo elegível.
    assert ler(efe,0x30) == (288,)
    for pos, codigo in [(0x91C,19),(0x980,31),(0xA2C,7)]:
        assert ler(efe,pos,'HiH') == (0xCD0A,codigo,0x1C0E)
    assert ler(efe,0xA1A,'9H') == (0x600E,0xCD00,0,0,0x407,0,0xDAAD,0x9C8,0xDAAD)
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
            (19,19,68076,4592,71,9226), (31,28,123004,4288,115,54729),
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
        efe = d['ETCHI/EFEDAT.EFE'][32*20480:33*20480]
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
    novos = nomes('VENENO')
    assert len(antigos) == 337 and len(novos) == 3
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1, 0, 72): 26,
        (1, 1, 69): 41,
        (4, 10, 55): 312,
        (4, 22, 54): 71,
        (4, 23, 55): 278,
        (4, 28, 55): 56,
        (4, 31, 55): 263,
        (4, 40, 55): 279,
        (4, 49, 55): 171,
        (4, 52, 55): 113,
        (4, 54, 55): 323,
        (4, 62, 55): 278,
    }
    # O despacho preserva a nota literal para VBALL. Só três tons ativos
    # em cada banco. Validar os intervalos fechados de cada tom.
    # SLUS 800C624C, compara a nota literal com o byte 7 dos 16 tons.
    assert ler(exe, 0xC624C-0x90000, '5I') == (0x02771021,0x90420007,0,0x17C20016,0)
    assert ler(exe, 0xC62B4-0x90000, '4I') == (0x22100001,0x22730020,0x2A010010,0x1420FFE2)
    assert sum(map(len,eventos.values())) == 56
    for id, bloco in [(19,17),(51,45),(169,45)]:
        assert eventos[id] == [(q,(4,bloco,55)) for q in (11,21,31)]
        vb = bancos[4][bloco*14336:(bloco+1)*14336]
        h, = unpack('I',vb)
        assert vb[h:h+4] == b'pBAV' and vb[h+32] == 3
        assert [unpack('2B',vb,h+0x820+32*i+6) for i in range(3)] == [(53,53),(54,54),(56,56)]
        assert [vb[h+0x820+32*i+7] for i in range(16)] == [53,54,56]+[0]*13
        eventos[id] = []
    assert sum(map(len,eventos.values())) == 47
    assert {ch for lista in eventos.values() for _,ch in lista} == set(indices)
    # As 47 marcas de MMD disponíveis já têm PCM. Comparar amostra por amostra.
    for k,slot in indices.items():
        pcm = converter(exe,bancos,g,k)
        nome = antigos[slot]+'.pcm'
        arq = pc/'recursos/som'/nome
        if not arq.is_file():
            arq = base/'recursos/som'/nome
        assert arq.read_bytes() == pcm, nome
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        10: [(10, 312), (20, 312), (30, 312)],
        19: [],
        24: [(11, 71), (21, 71), (31, 71)],
        25: [(10, 278), (20, 278), (30, 278)],
        32: [(10, 56), (20, 56), (30, 56)],
        35: [(11, 263), (21, 263), (31, 263)],
        46: [(11, 279), (21, 279), (31, 279)],
        51: [],
        55: [(10, 41), (11, 171), (21, 171), (31, 171)],
        58: [(11, 113), (21, 113), (31, 113), (42, 26)],
        60: [(11, 323), (21, 323), (31, 323)],
        74: [(10, 56), (20, 56), (30, 56)],
        77: [(10, 278), (20, 278), (30, 278)],
        86: [(11, 279), (21, 279), (31, 279)],
        91: [(11, 263), (21, 263), (31, 263)],
        99: [(10, 278), (20, 278), (30, 278)],
        164: [(11, 279), (21, 279), (31, 279)],
        169: [],
    }
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        adicionais['veneno-efe-'+str(codigo)] = pcm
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
    print('18 fichas, 47 marcas MMD com PCM e 9 sem nota no banco. API 1C com SB 19, 31 e 7.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
