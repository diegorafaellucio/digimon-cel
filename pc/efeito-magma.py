"""Magma Bomb (4). python -B pc/efeito-magma.py [--verificar]

Em cópia parcial, DW_MAGMA_BASE indica a árvore PC da qual ler os recursos
já existentes. Os oito timbres novos ficam junto à cópia deste script.
"""
from pathlib import Path
import argparse
import json
import os
import re
import runpy

pc = Path(__file__).resolve().parent
base = Path(os.environ.get('DW_MAGMA_BASE',pc)).resolve()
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
        if 4 not in golpes:
            continue
        assert golpes.count(4) == 1
        clipe = 46 + golpes.index(4)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        n = unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff
        trios.append([ator, clipe, n])
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (268,272,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,(som-256)//16,60+som%16)
            eventos[ator].append((idade, chave))
    texto = (pc/'src/atores.rs').read_text(encoding='utf8')
    dados = re.search(r'const\s+CLIPES_MAGMA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;',texto)
    assert len(trios) == 23 and sum(row[2] for row in trios) == 973
    assert trios == json.loads('['+dados[1].strip().rstrip(',')+']')
    arq = pc/'recursos/dados/clipes-magma.json'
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
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA') + nomes('MEGALO') + nomes('ODOR') + nomes('AGUA')
    novos = nomes('MAGMA')
    assert len(antigos) == 286 and len(novos) == 8
    g = canion['gauss']()
    adicionais = {}
    indices = {(1,1,60):10, (1,0,72):26, (4,3,54):258, (4,3,55):259,
               (4,5,55):219, (4,9,55):260, (4,20,54):158, (4,20,55):159,
               (4,30,55):61, (4,50,55):207, (4,52,55):113, (4,53,55):272, (4,59,54):54}
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in indices:
            nome = antigos[indices[k]] + '.pcm'
            assert (base/'recursos/som'/nome).read_bytes() == pcm, nome
        else:
            nome = 'magma-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert list(adicionais) == novos and len(set(adicionais.values())) == 8
    assert {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()} == {
        3:[(6,258),(27,259)], 5:[(3,286),(27,219)], 9:[(27,260),(38,10)],
        10:[(20,287)], 21:[(28,288)], 22:[(6,158),(27,159)], 34:[(27,61)], 36:[(26,289)],
        56:[(26,207),(38,10)], 58:[(27,113),(38,26)], 59:[(2,290),(25,272)],
        69:[(11,54),(27,26)], 80:[(5,292),(27,293)], 84:[(6,258),(27,259)],
        89:[(27,61)], 97:[(5,292),(27,293)], 98:[(6,258),(27,259)], 101:[(11,54),(27,26)],
        113:[(27,291)], 129:[(3,286),(27,219)], 133:[(27,260),(38,10)],
        154:[(27,61)], 175:[(27,113),(38,26)],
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
    print('23 fichas, 39 marcas MMD, 8 timbres novos e 13 efeitos reaproveitados')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
