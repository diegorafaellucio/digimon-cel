"""Charm Perfume (36). python -B pc/efeito-perfume.py [--verificar]

Em cópia parcial, DW_PERFUME_BASE indica a árvore PC da qual ler os recursos
já existentes. Os cinco timbres novos ficam junto à cópia deste script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_PERFUME_BASE',pc)).resolve()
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
        if 36 not in golpes:
            continue
        assert golpes.count(36) == 1
        clipe = 46 + golpes.index(36)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (268,281,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_PERFUME\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 20 and sum(row[2] for row in trios) == 591
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-perfume.json'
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
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA')
    novos = nomes('PERFUME')
    assert len(antigos) == 294 and len(novos) == 5
    g = canion['gauss']()
    adicionais = {}
    indices = {(1,0,72):26, (1,1,69):41, (4,10,54):287, (4,22,55):72, (4,31,55):263,
               (4,40,55):279, (4,49,55):171, (4,51,55):281, (4,52,55):113, (4,68,54):268}
    # Há dois pares de timbres de programas diferentes que resultam no
    # mesmo PCM. Só compartilhar após comparar amostra por amostra.
    iguais = {(4,45,54):(4,17,54), (4,62,54):(4,23,54)}
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            assert (base/'recursos/som'/nome).read_bytes() == pcm, nome
        elif k in iguais:
            indices[k] = indices[iguais[k]]
            assert pcm == adicionais[novos[indices[k]-len(antigos)]], k
        else:
            nome = 'perfume-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert len(indices) == 17 and list(adicionais) == novos and len(set(adicionais.values())) == 5
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        10:[(8,287)], 19:[(7,294)], 24:[(9,72)], 25:[(6,295)], 28:[(7,296)],
        35:[(6,263)], 38:[(3,297)], 46:[(6,279)], 51:[(7,294)], 55:[(5,41),(6,171)],
        57:[(6,281)], 58:[(6,113),(22,26)], 60:[(7,298)], 77:[(6,295)], 86:[(6,279)],
        91:[(6,263)], 99:[(6,295)], 111:[(6,268)], 141:[(11,294)], 175:[(6,113),(22,26)],
    }
    assert sum(map(len,eventos.values())) == 23
    pasta = pc/'recursos/som'
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('20 fichas, 23 marcas MMD, 5 timbres novos e 10 efeitos reaproveitados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
