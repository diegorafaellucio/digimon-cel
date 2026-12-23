'''Ice Statue, técnica 17. python -B pc/efeito-estatua.py [--verificar]
Lê os clipes do disco USA, confere as vozes já presentes no PC e exporta
somente os oito timbres adicionais em PCM1 estéreo de 32 kHz.
'''
from pathlib import Path
import argparse
import json
import re
import runpy
import sys

pc = Path(__file__).resolve().parent
raiz = next(p for p in pc.parents if (p / 'src/maps/referencias.py').is_file())
sys.path.insert(0, str(raiz / 'src/maps'))
from referencias import DISC, Disc, unpack

# Usar os mesmos passos de afinação, interpolação e ganho do restante do acervo.
canion = runpy.run_path(str(raiz / 'pc/efeito-canion.py'))
efeitos = runpy.run_path(str(raiz / 'pc/efeito-bakemon.py'))['efeitos']
amostra = runpy.run_path(str(raiz / 'pc/exportar-som.py'))['amostra']


def converter(exe, bancos, g, chave):
    banco, indice, nota = chave
    b = bancos[banco]
    prog = indice
    if banco == 4:
        # 0x800C6594. Sete setores por voz de VBALL, programa zero.
        tamanho = 7 * 2048
        b = b[indice*tamanho:(indice+1)*tamanho]
        prog = 0
    h, dados, fim = unpack('3I', b)
    assert b[h:h+4] == b'pBAV' and fim <= len(b)
    base = h + 0x820 + prog * 512
    tom, = [i for i in range(16) if b[base+32*i+7] == nota]
    v = b[base+32*tom:base+32*(tom+1)]
    assert (b[h+33+16*prog], b[h+36+16*prog], v[3], v[5], v[6]) == (127,64,64,0,nota)
    vag, = unpack('H', v, 22)
    tabela = unpack('256H', b, dados-512)
    inicio = dados + 8*sum(tabela[1:vag])
    tamanho = 8*tabela[vag]
    oitava, semitom = divmod(nota-v[4], 12)
    passo = unpack('H', exe, 0x128864-0x90000+32*semitom)[0] >> -oitava
    pcm, loop = amostra(b[inicio:inicio+tamanho])
    assert loop is None and len(pcm)-1 == (tamanho//16-1)*28
    print(chave, end=' ')
    return canion['converter'](g, pcm[:-1], passo, v[2]/127)


def marcas(d, exe):
    for addr, palavra in [(0xc1f04,0x24010004), (0xc6408,0x0c031875),
                          (0xc6594,0x24020007), (0xc65a0,0x24427f40)]:
        assert unpack('I', exe, addr-0x90000)[0] == palavra
    dados = pc / 'recursos/dados'
    fichas = json.loads((dados / 'combate.json').read_bytes())['especies']
    tabela = json.loads((dados / 'clipes-estatua.json').read_bytes())
    assert len(tabela) == 18
    assert [a[0] for a in tabela] == [i for i, f in enumerate(fichas) if 17 in f['golpes']]
    eventos = {}
    for ator, clipe, n in tabela:
        assert clipe == 46 + fichas[ator]['golpes'].index(17)
        cod = exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(b'\0').decode()
        ossos, = unpack('I', exe, 0x9ceb4 + 52*ator + 20)
        mmd = d[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p, = unpack('I', mmd, 4)
        assert unpack('H', mmd, p+unpack('I', mmd, p+4*clipe)[0])[0] & 0x7fff == n
        eventos[ator] = []
        for idade, som in efeitos(mmd, ossos, clipe):
            assert som in (272,1078,1079)
            chave = canion['voz'](exe, ator, som) if som >= 1024 else (1,1,60)
            eventos[ator].append((idade, chave))
    return eventos


def gerar(verificar):
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        eventos = marcas(d, exe)
        bancos = {1:d['SOUND/VHB/SL.VHB'], 4:d['SOUND/VHB/VBALL.VHB']}
    som = (pc / 'src/som.rs').read_text(encoding='utf8')
    def nomes(tabela):
        return re.findall(r'"([^"]+)"', som.split('const '+tabela+': ',1)[1].split('];',1)[0])
    antigos = nomes('EFEITOS') + nomes('GINASIO')
    novos = nomes('ESTATUA')
    assert len(antigos) == 258 and len(novos) == 8
    pasta = pc / 'recursos/som'
    g = canion['gauss']()
    adicionais = {}
    existentes = {(1,1,60):10, (4,6,55):193, (4,20,54):158, (4,20,55):159,
                  (4,22,55):72, (4,24,54):186, (4,24,55):187, (4,48,55):191}
    indices = dict(existentes)
    for k in sorted(set(ch for lista in eventos.values() for _, ch in lista)):
        pcm = converter(exe, bancos, g, k)
        if k in existentes:
            nome = antigos[existentes[k]]+'.pcm'
            arq = pasta / nome
            if not arq.exists():
                arq = raiz / 'pc/recursos/som' / nome
            assert arq.read_bytes() == pcm, nome
        else:
            nome = 'estatua-voz-'+'-'.join(map(str,k))
            assert nome not in antigos
            indices[k] = len(antigos) + novos.index(nome)
            adicionais[nome] = pcm
    assert list(adicionais) == novos and len(set(adicionais.values())) == 8
    lidos = {id:[(q,indices[k]) for q,k in lst] for id,lst in eventos.items()}
    assert lidos == {
        6:[(17,193)], 22:[(3,158),(17,159)], 23:[(16,261)], 24:[(17,72)],
        26:[(5,186),(17,187)], 35:[(2,262),(17,263),(21,10)], 49:[(16,264)],
        54:[(17,191)], 61:[(19,265)], 64:[(17,191)], 71:[(4,258),(21,259)],
        91:[(2,262),(17,263),(21,10)], 100:[(17,193)], 104:[(21,260)],
        105:[(3,158),(17,159)], 108:[(16,261)], 130:[(17,193)], 144:[(3,158),(17,159)],
    }
    if not verificar:
        pasta.mkdir(exist_ok=True, parents=True)
    for nome, pcm in adicionais.items():
        arq = pasta / (nome+'.pcm')
        if verificar:
            assert arq.read_bytes() == pcm, nome
        else:
            arq.write_bytes(pcm)
    print('18 fichas, 27 marcas MMD, 2 de EGAR em FRZL08, 8 timbres novos')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--verificar', action='store_true')
    gerar(parser.parse_args().verificar)
