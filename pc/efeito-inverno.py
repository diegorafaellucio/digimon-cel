"""Winter Blast (18). python -B pc/efeito-inverno.py [--verificar]

Em cópia parcial, DW_INVERNO_BASE indica a árvore PC da qual ler os recursos
já existentes. Os dois timbres de voz e o som do contato ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_INVERNO_BASE',pc)).resolve()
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
        if 18 not in golpes:
            continue
        assert golpes.count(18) == 1
        clipe = 46 + golpes.index(18)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (259,267,272,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_INVERNO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 22 and sum(row[2] for row in trios) == 1077
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-inverno.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 274. A raiz pede 1 e o efeito usa 38 e 40 durante a atualização.
    assert ler(efe,0x30) == (274,)
    for pos, codigo in [(0x322,1), (0x3F2,38), (0x4CC,40)]:
        assert ler(efe,pos,'4H') == (0xCD0A,codigo,0,0x1C0E)
    # Tabela do interpretador. Nenhum dos índices 1, 38 e 40 passa pelo ramo de exceções.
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
            (1,2,8764,4160,97,42098), (38,35,139852,4896,102,49575),
            (40,37,149484,5488,97,37108)]:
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
        efe = d['ETCHI/EFEDAT.EFE'][18*20480:19*20480]
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc/'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS') + nomes('NUVEM') + nomes('GIGA') + nomes('GIGA_EFE')
    novos = nomes('INVERNO')
    assert len(antigos) == 312 and len(novos) == 3
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1,0,63):15, (1,0,71):8, (1,1,60):10, (4,3,54):258,
        (4,20,54):158, (4,20,55):159, (4,21,55):261, (4,22,54):71,
        (4,24,55):187, (4,33,54):50, (4,43,55):264, (4,48,54):190,
        (4,51,55):281, (4,55,55):265, (4,59,54):54, (4,59,55):308,
        (4,64,55):293, (4,67,55):285,
    }
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            arq = pc/'recursos/som'/nome
            if not arq.is_file():
                arq = base/'recursos/som'/nome
            assert arq.read_bytes() == pcm, nome
        else:
            nome = 'inverno-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert len(indices) == 20 and list(adicionais) == novos[:2] and len(set(adicionais.values())) == 2
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        4:[],
        10:[(16, 312), (28, 312), (43, 312)],
        22:[(1, 158), (8, 159), (52, 15)],
        23:[(17, 261), (25, 261), (33, 261)],
        24:[(11, 71), (36, 71)],
        26:[(7, 187)],
        35:[],
        37:[(2, 50)],
        49:[(15, 264)],
        52:[(10, 10), (17, 10), (22, 10), (29, 10), (34, 10), (41, 10), (46, 10)],
        54:[(3, 190)],
        57:[(18, 281), (30, 281), (41, 281)],
        61:[(16, 265), (28, 265), (43, 265)],
        64:[(3, 190)],
        71:[(6, 258)],
        80:[(16, 293)],
        101:[(2, 54), (15, 308)],
        103:[(16, 293)],
        105:[(1, 158), (8, 159), (52, 15)],
        108:[(17, 261), (25, 261), (33, 261)],
        110:[(3, 285), (13, 8), (19, 285), (27, 8), (33, 285), (41, 8)],
        112:[(16, 313), (28, 313), (43, 313)],
    }
    assert sum(map(len,eventos.values())) == 49
    pasta = pc/'recursos/som'
    for codigo, pcm in sons_do_efe(exe, bt, sb, efe, g):
        if codigo in (1,38):
            existente = f'giga-efe-{codigo}'
            assert antigos[310 + int(codigo==38)] == existente
            arq = pasta/(existente+'.pcm')
            if not arq.is_file():
                arq = base/'recursos/som'/(existente+'.pcm')
            assert arq.read_bytes() == pcm
        else:
            adicionais[f'inverno-efe-{codigo}'] = pcm
    assert list(adicionais) == novos
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('22 fichas, 49 marcas MMD, 2 timbres novos e 18 reutilizados. API 1C com 1 efeito novo e 2 reutilizados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
