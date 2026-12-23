"""Electric Cloud (10). python -B pc/efeito-nuvem.py [--verificar]

Em cópia parcial, DW_NUVEM_BASE indica a árvore PC da qual ler os recursos
já existentes. Os dois timbres novos ficam junto à cópia deste script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_NUVEM_BASE',pc)).resolve()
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
        if 10 not in golpes:
            continue
        assert golpes.count(10) == 1
        clipe = 46 + golpes.index(10)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (268,271,276,281,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_NUVEM\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 21 and sum(row[2] for row in trios) == 731
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-nuvem.json'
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
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA') + nomes('MAGMA') + nomes('PERFUME') + nomes('TOSS')
    novos = nomes('NUVEM')
    assert len(antigos) == 302 and len(novos) == 2
    g = canion['gauss']()
    adicionais = {}
    indices = {(1,0,72):26, (1,0,75):9, (1,1,64):38, (1,1,69):41, (4,4,54):275,
               (4,4,55):276, (4,6,55):193, (4,7,55):195, (4,16,55):266, (4,18,55):267,
               (4,28,55):56, (4,29,55):269, (4,37,55):141, (4,44,54):143,
               (4,44,55):144, (4,53,55):272}
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            assert (base/'recursos/som'/nome).read_bytes() == pcm, nome
        else:
            nome = 'nuvem-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert len(indices) == 18 and list(adicionais) == novos and len(set(adicionais.values())) == 2
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        4:[(7,275),(19,276),(22,26)], 6:[(21,193)], 7:[(18,195),(19,9)], 14:[],
        18:[(16,266)], 20:[(21,267)], 32:[(19,56)], 33:[(24,269),(26,38)], 37:[],
        41:[(19,141)], 45:[(7,302)], 50:[(5,143),(21,144)], 59:[(21,272)],
        67:[(7,41),(20,303)], 75:[(24,269),(26,38)], 83:[(7,275),(19,276),(22,26)],
        95:[(5,143),(21,144)], 107:[], 128:[(7,275),(19,276),(22,26)],
        140:[(16,266)], 152:[(19,56)],
    }
    assert sum(map(len,eventos.values())) == 30
    pasta = pc/'recursos/som'
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('21 fichas, 30 marcas MMD, 2 timbres novos e 16 efeitos reaproveitados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
