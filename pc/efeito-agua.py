"""Water Blit (20). python -B pc/efeito-agua.py [--verificar]

Em cópia parcial, DW_AGUA_BASE indica a árvore PC da qual ler os recursos
já existentes. Os onze timbres novos ficam junto à cópia deste script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_AGUA_BASE',pc)).resolve()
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
        if 20 not in golpes:
            continue
        assert golpes.count(20) == 1
        clipe = 46 + golpes.index(20)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (271,1077,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_AGUA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 20 and sum(row[2] for row in trios) == 650
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-agua.json'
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
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR')
    novos = nomes('AGUA')
    assert len(antigos) == 275 and len(novos) == 11
    g = canion['gauss']()
    adicionais = {}
    indices = {(1,0,75):9,(4,21,55):261,(4,22,55):72,(4,31,54):262,(4,31,55):263,
               (4,43,54):53,(4,43,55):264,(4,55,55):265,(4,66,55):151}
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            assert (base/'recursos/som'/nome).read_bytes() == pcm, nome
        else:
            nome = 'agua-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert list(adicionais) == novos and len(set(adicionais.values())) == 11
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        4:[(7,275),(21,276)], 10:[(21,277)], 23:[(21,261)], 24:[(21,72)],
        25:[(15,9),(21,278)], 35:[(4,262),(21,263)], 46:[(21,279)],
        49:[(2,53),(20,264)], 52:[(21,280)], 57:[(21,281)], 61:[(21,265)],
        78:[(21,282)], 81:[(21,283)], 83:[(7,275),(21,276)], 86:[(21,279)],
        91:[(4,262),(21,263)], 109:[(21,151)], 110:[(2,284),(21,285)],
        128:[(7,275),(21,276)], 164:[(21,279)],
    }
    pasta = pc/'recursos/som'
    if not verificar:
        pasta.mkdir(parents=True,exist_ok=True)
    for nome, pcm in adicionais.items():
        arq = pasta/(nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('20 fichas, 28 marcas MMD, 11 timbres novos e 9 efeitos reaproveitados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
