"""Megalo Spark (11). python -B pc/efeito-megalo.py [--verificar]

Lê os MMD do disco USA. Exporta os sete timbres adicionais de VBALL, em
PCM1 estéreo de 32 kHz. Mantém as marcas de missão em MNT1 e KOK1.
"""
from pathlib import Path
import argparse
import json
import re
import runpy

pc = Path(__file__).resolve().parent
raiz = next(p for p in pc.parents if (p / 'src/maps/referencias.py').is_file())
# Os dois efeitos usam a mesma seleção de vozes, afinação e interpolação.
audio = runpy.run_path(str(raiz / 'pc/efeito-estatua.py'))
DISC, Disc, unpack = audio['DISC'], audio['Disc'], audio['unpack']
canion, efeitos, converter = audio['canion'], audio['efeitos'], audio['converter']


def marcas(d, exe):
    for addr, palavra in [(0xc1f04,0x24010004), (0xc6408,0x0c031875),
                          (0xc6594,0x24020007), (0xc65a0,0x24427f40)]:
        assert unpack('I', exe, addr-0x90000)[0] == palavra
    dados = pc / 'recursos/dados'
    fichas = json.loads((dados / 'combate.json').read_bytes())['especies']
    tabela = json.loads((dados / 'clipes-megalo.json').read_bytes())
    assert len(tabela) == 26
    assert [a[0] for a in tabela] == [i for i, f in enumerate(fichas) if 11 in f['golpes']]
    eventos = {}
    for ator, clipe, n in tabela:
        assert clipe == 46 + fichas[ator]['golpes'].index(11)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        assert unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff == n
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert 1 <= idade <= n and som in (268,271,1077,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,0,60+som%16)
            eventos[ator].append((idade, chave))
    return eventos


def conferir_missoes(lidos):
    atores = (pc / 'src/atores.rs').read_text(encoding='utf8')
    for id in (130,131):
        linha = next(t for t in atores.splitlines() if t.strip().startswith(f'({id},11,GolpeRaro'))
        marcas = [(int(q)+1,int(slot)) for q,slot in re.findall(r'\((\d+),(\d+)\)',linha)]
        assert marcas == lidos[id]
    b = (pc / 'recursos/som/sons-kokatorimon.dat').read_bytes()
    assert [(b[i+2]+1,b[i+4]) for i in range(0,len(b),5) if b[i:i+2] == bytes([168,48])] == lidos[168]


def gerar(verificar):
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        eventos = marcas(d, exe)
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc / 'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO') + nomes('ESTATUA')
    novos = nomes('MEGALO')
    assert len(antigos) == 266 and len(novos) == 7
    pasta = pc / 'recursos/som'
    g = canion['gauss']()
    adicionais = {}
    existentes = {
        (1,0,72):26, (1,0,75):9, (4,6,55):193, (4,7,55):195,
        (4,33,54):50, (4,36,54):51, (4,37,55):141, (4,38,55):152,
        (4,44,54):143, (4,44,55):144, (4,48,55):191, (4,50,55):207, (4,53,53):147,
    }
    indices = dict(existentes)
    for k in sorted(set(ch for lista in eventos.values() for _,ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in existentes:
            nome = antigos[existentes[k]] + '.pcm'
            assert (pasta / nome).read_bytes() == pcm, nome
        else:
            nome = 'megalo-voz-' + '-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert list(adicionais) == novos and len(set(adicionais.values())) == 7
    lidos = {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()}
    assert lidos == {
        5:[], 6:[(17,193)], 7:[(14,195),(15,9)], 14:[],
        18:[(13,266)], 20:[(17,267)], 32:[(15,268)], 33:[(17,269)], 37:[(2,50)],
        40:[(5,51),(19,270)], 41:[(19,141)], 42:[(17,152),(21,26)], 48:[(17,271)],
        50:[(3,143),(17,144)], 56:[(17,207)], 59:[(3,147),(16,272)], 63:[(17,271)],
        65:[(17,152),(21,26)], 75:[(17,269)], 85:[(17,267)], 107:[(2,50)],
        115:[(17,191)], 130:[(17,193)], 131:[(10,195),(11,9)], 140:[(13,266)],
        168:[(3,143),(17,144)],
    }
    conferir_missoes(lidos)
    for nome, pcm in adicionais.items():
        arq = pasta / (nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('26 fichas, 32 marcas MMD, 5 tratadas nos encontros e 7 timbres novos')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
