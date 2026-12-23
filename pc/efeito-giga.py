"""Giga Freeze (16). python -B pc/efeito-giga.py [--verificar]

Em cópia parcial, DW_GIGA_BASE indica a árvore PC da qual ler os recursos
já existentes. Os seis timbres novos ficam junto à cópia deste script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_GIGA_BASE',pc)).resolve()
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
        if 16 not in golpes:
            continue
        assert golpes.count(16) == 1
        clipe = 46 + golpes.index(16)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (268,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_GIGA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 31 and sum(row[2] for row in trios) == 1313
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-giga.json'
    if arq.exists():
        assert json.loads(arq.read_bytes()) == trios
    return eventos


def gerar(verificar):
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        eventos = marcas(d, exe)
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc/'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS') + nomes('NUVEM')
    novos = nomes('GIGA')
    assert len(antigos) == 304 and len(novos) == 6
    g = canion['gauss']()
    adicionais = {}
    indices = {
        (1,0,72):26, (4,4,54):275, (4,4,55):276, (4,6,54):192, (4,6,55):193,
        (4,9,55):260, (4,10,54):287, (4,20,54):158, (4,20,55):159, (4,22,55):72,
        (4,24,54):186, (4,24,55):187, (4,30,55):61, (4,31,55):263, (4,33,54):50,
        (4,43,54):53, (4,43,55):264, (4,48,55):191, (4,58,55):291, (4,59,54):54,
        (4,64,54):292, (4,67,55):285,
    }
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            assert (base/'recursos/som'/nome).read_bytes() == pcm, nome
        else:
            nome = 'giga-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert len(indices) == 28 and list(adicionais) == novos and len(set(adicionais.values())) == 6
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        4:[(7,275),(27,276)], 6:[(10,192),(27,193)], 10:[(21,287)], 22:[(3,158),(21,159)],
        23:[(21,304)], 24:[(21,72)], 26:[(3,186),(21,187)], 35:[(21,263)], 37:[(2,50)],
        49:[(2,53),(20,264)], 52:[(1,305)], 54:[(21,191)], 57:[(3,306)], 61:[(21,307)],
        64:[(21,191)], 66:[(37,26)], 72:[(21,61)], 80:[(7,292)], 93:[(3,306)],
        94:[(21,291)], 100:[(10,192),(27,193)], 101:[(2,54),(21,308),(35,26)],
        103:[(7,292)], 104:[(21,260)], 105:[(3,158),(21,159)], 107:[(2,50)],
        110:[(21,285)], 112:[(21,309)], 130:[(10,192),(27,193)],
        144:[(3,158),(21,159)], 172:[(21,191)],
    }
    assert sum(map(len,eventos.values())) == 42
    pasta = pc/'recursos/som'
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('31 fichas, 42 marcas MMD, 6 timbres novos e 22 efeitos reaproveitados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
