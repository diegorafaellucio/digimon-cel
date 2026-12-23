"""Tear Drop (23). python -B pc/efeito-lagrima.py [--verificar]

Em cópia parcial, DW_LAGRIMA_BASE indica a árvore PC da qual ler os recursos
já existentes. Os novos timbres ficam junto ao script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_LAGRIMA_BASE',pc)).resolve()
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
        if 23 not in golpes:
            continue
        assert golpes.count(23) == 1
        canal = 46 + golpes.index(23)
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
            assert som in (1078,1079,268)
            banco, nota = divmod(som,256)
            if banco == 4:
                chave = canion['voz'](exe, ator, som)
            else:
                assert banco == 1
                chave = banco,nota//16,60+nota%16
            eventos[id].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_LAGRIMA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 13 and sum(row[2] for row in trios) == 312
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-lagrima.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def ler(b, p, fmt='I'):
    return unpack(fmt,b,p)


def sons_do_efe(exe, bt, sb, efe, g):
    # EFE 279. Abertura, liberação e choque da gota com um corpo ou solo.
    assert ler(efe,0x30) == (279,)
    for pos, codigo in [(0x8BC,59),(0xCF8,36),(0xD98,37)]:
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
            (59,53,227932,3168,107,32021),
            (36,33,138060,656,94,4599),
            (37,34,138716,1136,101,11378)]:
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
        efe = d['ETCHI/EFEDAT.EFE'][23*20480:24*20480]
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

    antigos += nomes("TEMPESTADE")
    antigos += nomes("TREMAR")
    novos = nomes('LAGRIMA')
    assert len(antigos)==344 and len(novos)==4
    g = canion['gauss']()
    adicionais = {}
    def comparar(slot, pcm):
        if slot < len(antigos):
            assert pcm == (base/'recursos/som'/(antigos[slot]+'.pcm')).read_bytes(), slot
        else:
            adicionais[novos[slot-len(antigos)]] = pcm

    indices = {(1, 0, 72): 26,
               (4, 10, 55): 312,
               (4, 21, 54): 304,
               (4, 22, 54): 71,
               (4, 31, 55): 263,
               (4, 40, 55): 279,
               (4, 43, 55): 264,
               (4, 50, 55): 207,
               (4, 55, 55): 265,
               (4, 65, 54): 344,
               (4, 66, 55): 151,
               (4, 67, 55): 285}
    assert {k for seq in eventos.values() for _, k in seq} == set(indices)
    for k, slot in indices.items():
        comparar(slot, converter(exe,bancos,g,k))
    for codigo, pcm in sons_do_efe(exe,bt,sb,efe,g):
        comparar({59:345,36:346,37:347}[codigo],pcm)
    assert {i:[(q,indices[k]) for q,k in seq] for i,seq in eventos.items()} == {10: [(10, 312)],
         23: [(12, 304)],
         24: [(11, 71)],
         35: [(14, 263)],
         46: [(11, 279)],
         49: [(3, 264)],
         56: [(12, 207)],
         61: [(10, 265)],
         81: [(12, 344)],
         86: [(11, 279)],
         91: [(14, 263)],
         109: [(9, 151), (14, 151)],
         110: [(11, 285), (25, 26)]}
    assert len(adicionais)==4 and sum(map(len,eventos.values()))==15
    for nome, pcm in adicionais.items():
        arquivo = pc/'recursos/som'/(nome+'.pcm')
        if verificar:
            assert arquivo.read_bytes() == pcm
        else:
            arquivo.parent.mkdir(parents=True,exist_ok=True)
            arquivo.write_bytes(pcm)
    print("Tear Drop, 13 fichas, 15 eventos MMD, 3 SB de EFE, 4 PCM adicionais.")


if __name__ == '__main__':
    arg = argparse.ArgumentParser()
    arg.add_argument('--verificar',action='store_true')
    gerar(arg.parse_args().verificar)
