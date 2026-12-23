"""Vitrola de Giromon. Execute python -B pc/vitrola.py com o disco USA local.

Converte a seleção ordenada do SLUS em 63 arquivos PCM1 independentes.
A numeração começa em zero, inclusive no TSV. As faixas de execução única
têm loop -1 na tabela e 0 no cabeçalho compatível com o reprodutor do PC.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import monotonic
import runpy
import struct
import sys

import numpy as np
from scipy import signal

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / "src/maps"))
from referencias import DISC, Disc, unpack

som = runpy.run_path(str(PC / "exportar-som.py"))
HZ = som["HZ"]
SAIDA = PC / "recursos/som/vitrola"
INDICE = PC / "recursos/dados/vitrola.tsv"
PASSO = 79872
VINHETAS = {49, 51, 52, 53, 55, 56}


def tabela(exe):
    # Jukebox: seleção em +0x77784, ponteiros em +0x6ecf4, músicas em
    # +0x77864. A flag 50 libera a entrada 62 depois do último combate.
    assert unpack("H", exe, 0x77794)[0] == 50
    assert unpack("H", exe, 0x777e0)[0] == 62
    assert unpack("H", exe, 0x77828)[0] == 63
    for i in range(63):
        nome = unpack("I", exe, 0x9fec8 + i * 4)[0] - 0x80090000
        titulo = exe[nome:exe.index(0, nome)].decode("ascii")
        bloco, seq = unpack("BB", exe, 0xa03b8 + 2 * i)
        assert 1 <= bloco <= 33 and seq < 5 and titulo
        yield i, titulo, bloco - 1, seq


def instrumentos(bloco):
    # Overdell e o subsolo do santuário deixam índices de programa vazios.
    # Os timbres vêm contíguos na VAB. Compactar só o cabeçalho na memória
    # permite reutilizar o leitor e, em seguida, restaurar os números MIDI.
    h = unpack("I", bloco)[0]
    inicio = h + 32
    programas = [i for i in range(128) if bloco[inicio + 16*i]]
    assert len(programas) == bloco[h + 18]
    registros = [bloco[inicio + 16*i:inicio + 16*(i+1)] for i in programas]
    copia = bytearray(bloco)
    copia[inicio:inicio + 16*len(programas)] = b"".join(registros)
    vozes = som["instrumentos"](copia)
    return {p: vozes[i] for i, p in enumerate(programas)}


def tocar(bloco, seq, vozes, vinheta):
    pos = unpack("I", bloco, 8)[0]
    assert 4 * seq < unpack("I", bloco, pos)[0]
    pos += unpack("I", bloco, pos + seq * 4)[0]
    assert bloco[pos:pos + 4] == b"pQES"
    eventos = list(som["eventos"](bloco[pos:]))
    marcas = [t for t, op, ch, k, v in eventos if op == 11 and k == 99 and v in (20, 30)]
    if vinheta:
        assert not marcas
        inicio, fim = -1, round((eventos[-1][0] + .90) * HZ)
    else:
        assert len(marcas) == 2 and marcas[1] > marcas[0] + 2
        inicio, fim = [round(t * HZ) for t in marcas]
    mix = np.zeros((fim + 2*HZ, 2), dtype=np.float64)
    bends = [[(0, 0)] for _ in range(16)]
    for t, op, ch, k, v in eventos:
        if op == 14:
            bends[ch].append((t, (v * 128 + k - 8192) / 8192))
    canais = [[0, 127, 64] for _ in range(16)]
    ativas = {}
    for t, op, ch, k, v in eventos:
        if op == 12:
            canais[ch][0] = k
        elif op == 11 and k in (7, 10):
            canais[ch][1 if k == 7 else 2] = v
        elif op == 9:
            if (ch, k) in ativas:
                t0, vel, prog, vol, pan = ativas.pop((ch, k))
                for voz in vozes[prog]:
                    som["tocar"](mix, voz, k, vel, vol, pan, t0, t, bends[ch])
            if v:
                ativas[ch, k] = (t, v, *canais[ch])
    assert not ativas
    mix = signal.sosfilt(signal.butter(2, 34, 'high', fs=HZ, output='sos'), mix, axis=0)
    for dt, ganho in [(.037, .14), (.061, .105), (.099, .08), (.172, .062), (.24, .037)]:
        n = round(HZ*dt)
        mix[n:] += ganho * mix[:-n, ::-1]
    if vinheta:
        n = round(.22 * HZ)
        mix[fim-n:fim] *= np.linspace(1., 0., n)[:, None]
    else:
        # Nos 8 ms anteriores à repetição, misture também as duas partes
        # da cauda. Assim o salto para o começo do compasso mantém os dois
        # sinais contínuos tanto na primeira passagem quanto nas seguintes.
        n = min(inicio, round(.008 * HZ))
        if n:
            peso = np.sin(np.linspace(0., np.pi / 2, n))[:, None] ** 2
            entrada = mix[inicio-n:inicio]
            saida = mix[fim-n:fim]
            extra = peso * entrada
            entrada += peso * saida
            saida += extra
        mix[inicio:inicio + 2*HZ] += mix[fim:]
    return mix[:fim], inicio


def salvar(i, mix, inicio):
    rms = np.mean(mix**2)**.5
    assert np.isfinite(rms) and rms > .00001
    # Manter o caráter discreto das paisagens sonoras e os transientes dos
    # arranjos de batalha. A saturação suave deixa margem na soma com efeitos.
    alvo = .083 if i in {0, 1, 4, 5, 13, 25, 26, 27, 31, 32, 39} else .125
    ganho = min(alvo / rms, 1.48 / np.abs(mix).max())
    pcm = np.rint(np.tanh(ganho * mix) * 32767).astype("<i2")
    with (SAIDA / f"{i:02}.pcm").open("wb") as out:
        out.write(struct.pack("<4sII", b"PCM1", HZ, max(0, inicio)))
        out.write(pcm.tobytes())


def conferir(linha):
    i, nome, bloco, seq, inicio, amostras = linha
    buf = (SAIDA / f"{i:02}.pcm").read_bytes()
    assert unpack("4sII", buf) == (b"PCM1", HZ, max(0, inicio))
    assert len(buf) == 12 + amostras * 4 and inicio < amostras
    pcm = np.frombuffer(buf, dtype="<i2", offset=12).reshape(-1, 2) / 32768.
    rms = (pcm**2).mean(axis=0)**.5
    pico = np.abs(pcm).max()
    salto = np.abs(pcm[-1] - pcm[inicio]).max()
    assert rms.min() > .002 and pico < .95, (i, nome, rms, pico)
    return f"{i:02} {nome} · {amostras/HZ:.2f}s, RMS {rms.mean():.4f}, pico {pico:.4f}, salto {salto:.4f}"


def gerar():
    inicio = monotonic()
    with DISC.open("rb") as f:
        disco = Disc(f)
        faixas = list(tabela(disco["SLUS_010.32"]))
        banco = disco["SOUND/VHB/FAALL.VHB"]
    assert len(banco) == PASSO * 33
    SAIDA.mkdir(exist_ok=True, parents=True)
    blocos = [banco[i:i + PASSO] for i in range(0, len(banco), PASSO)]
    vozes = [instrumentos(b) for b in blocos]

    def renderizar(dados):
        i, nome, bloco, seq = dados
        mix, loop = tocar(blocos[bloco], seq, vozes[bloco], i in VINHETAS)
        salvar(i, mix, loop)
        linha = (*dados, loop, len(mix))
        del mix
        print(conferir(linha), flush=True)
        return linha

    with ThreadPoolExecutor(max_workers=4) as pool:
        linhas = list(pool.map(renderizar, faixas))
    with INDICE.open("w", encoding="utf-8", newline="\n") as out:
        out.write("id\tnome\tbloco\tseq\tloop\tamostras\n")
        for linha in linhas:
            out.write("\t".join(map(str, linha)) + "\n")
    segundos = sum(linha[-1] for linha in linhas) / HZ
    print(f"{len(linhas)} faixas, {segundos:.2f} s de música em {monotonic()-inicio:.1f} s")


if __name__ == "__main__":
    gerar()
