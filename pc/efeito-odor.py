"""Odor Spray (49). python -B pc/efeito-odor.py [--verificar]

Em cópia parcial, DW_ODOR_BASE indica a árvore PC da qual ler os recursos
já existentes. Os dois timbres novos ficam junto à cópia deste script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_ODOR_BASE',pc)).resolve()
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
        if 49 not in golpes:
            continue
        assert golpes.count(49) == 1
        clipe = 46 + golpes.index(49)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (263,272,1078)
            chave = canion['voz'](exe, ator, som) if som == 1078 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    assert trios == [[11,47,46],[39,47,41],[53,50,49],[73,46,41],[87,47,46],[135,46,46]]
    arq = pc/'recursos/dados/clipes-odor.json'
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
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO')
    novos = nomes('ODOR')
    assert len(antigos) == 273 and len(novos) == 2
    g = canion['gauss']()
    adicionais = {}
    indices = {(1,1,60):10, (1,0,67):245}
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            assert (base/'recursos/som'/nome).read_bytes() == pcm, nome
        else:
            nome = 'odor-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert list(adicionais) == novos and len(set(adicionais.values())) == 2
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        11:[(28,273)], 39:[(14,274)], 73:[(14,274)], 87:[(28,273)], 135:[(28,273)],
        53:[(3,10),(6,10),(9,10),(18,245),(42,10),(45,10)],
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
    print('6 fichas, 11 marcas MMD, 2 timbres novos e 2 efeitos reaproveitados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
