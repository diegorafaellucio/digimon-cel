"""Prominence Beam (1). python -B pc/efeito-feixe.py [--verificar]

Em cópia parcial, DW_FEIXE_BASE indica a árvore PC da qual ler os recursos
já existentes. Os novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_FEIXE_BASE',pc)).resolve()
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
        if 1 not in golpes:
            continue
        assert golpes.count(1) == 1
        id = ator
        canal = clipe = 46 + golpes.index(1)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([id, canal, n])
        eventos[id] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (271,1078,1079)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco == 1
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_FEIXE\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 17 and sum(row[2] for row in trios) == 747
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-feixe.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 257. Na emissão há duas chamadas 1C, mas o BTL_REL encerra
    # a segunda imediatamente porque o argumento é negativo.
    assert ler(efe,0x30) == (257,)
    for pos, codigo in [(0xFB2,1), (0x1042,3), (0x104A,-55), (0x10AA,6)]:
        assert ler(efe,pos,'HiH') == (0xCD0A,codigo,0x1C0E)
    assert ler(bt,0x19400) == (0x04A00024,)  # bltz a1, 19494
    assert ler(bt,0x19494,'3I') == (0x8FBF0014,0x8FB00010,0x03E00008)
    # Os outros três índices usam o banco 8 sem a exceção dos sons longos.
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
            (1,2,8764,4160,97,42098), (3,4,18652,2544,99,25682),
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
        efe = d['ETCHI/EFEDAT.EFE'][1*20480:2*20480]
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc/'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS') + nomes('NUVEM') + nomes('GIGA') + nomes('GIGA_EFE') + nomes('INVERNO')
    antigos += nomes('VENTO')
    antigos += nomes('GIRO')
    antigos += nomes('AGULHA')
    antigos += nomes('MERGULHO')
    novos = nomes('FEIXE')
    assert len(antigos) == 327 and len(novos) == 4
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1, 0, 75): 9,
        (4, 5, 54): 286,
        (4, 5, 55): 219,
        (4, 7, 54): 194,
        (4, 7, 55): 195,
        (4, 8, 55): 220,
        (4, 9, 54): 327,
        (4, 9, 55): 260,
        (4, 17, 54): 294,
        (4, 19, 54): 288,
        (4, 32, 54): 328,
        (4, 36, 54): 51,
        (4, 36, 55): 270,
        (4, 41, 55): 329,
        (4, 50, 54): 206,
        (4, 50, 55): 207,
        (4, 53, 55): 272,
        (4, 54, 54): 298,
    }
    assert sum(map(len,eventos.values())) == 25
    assert {ch for lista in eventos.values() for _,ch in lista} == set(indices)
    for k in sorted(indices,key=indices.get):
        pcm = converter(exe,bancos,g,k)
        slot = indices[k]
        if slot >= len(antigos):
            nome = 'feixe-voz-'+'-'.join(map(str,k))
            assert nome == novos[slot-len(antigos)]
            adicionais[nome] = pcm
        else:
            nome = antigos[slot]+'.pcm'
            arq = pc/'recursos/som'/nome
            if not arq.is_file():
                arq = base/'recursos/som'/nome
            assert arq.read_bytes() == pcm, nome
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        5: [(11, 286), (27, 219)],
        7: [(6, 194), (21, 9), (27, 195)],
        8: [(27, 220)],
        9: [(11, 327), (27, 260)],
        19: [(27, 294)],
        21: [(27, 288)],
        36: [(28, 328)],
        47: [(28, 329)],
        56: [(8, 206), (28, 207)],
        59: [(8, 9), (25, 272)],
        60: [(27, 298)],
        88: [(28, 329)],
        92: [(18, 51), (27, 270)],
        104: [(11, 327), (27, 260)],
        106: [(27, 288)],
        141: [(27, 294)],
        143: [(27, 288)],
    }
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        if codigo == 3:
            adicionais['feixe-efe-3'] = pcm
        else:
            slot = {1:310, 6:326}[codigo]
            assert antigos[slot] == {1:'giga-efe-1', 6:'mergulho-efe-6'}[codigo]
            arq = Path('recursos/som') / (antigos[slot]+'.pcm')
            assert ((pc/arq) if (pc/arq).exists() else base/arq).read_bytes() == pcm
    assert len(set(adicionais.values())) == 4
    assert list(adicionais) == novos
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('17 fichas, 25 marcas MMD, três vozes novas. API 1C com um efeito novo e dois reutilizados.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
