"""Converte somente os dois filmes finais da cópia USA local.

python -B pc/exportar-filmes.py [--disco caminho.bin] [--saida diretorio]
python -B pc/exportar-filmes.py --verificar
Usa FFmpeg somente ao exportar. A reprodução nativa lê um quadro por vez.
"""
from pathlib import Path
import argparse
import hashlib
import os
import struct
import subprocess
import tempfile
import zlib

PC = Path(__file__).resolve().parent
# Os índices 3 e 2 do MOV_REL são EDR e ED2, respectivamente.
# O STR guarda 5 setores por quadro em média, 150 setores por segundo.
# psxstr informa 15 Hz mesmo neste material de 30 quadros/s. Usar passthrough.
FILMES = {
    "EDR": (90388, 17264, 3452, "89df2a4f8c0a3a93a17fcb7b062dc6b0110c72891ad0140cc3a185af455a42f3"),
    "ED2": (77124, 13264, 2652, "cbb2f7b16b7c66c61e7d58c9d5c8bcce21bccbf73f4223df57df8c2ba3f11599"),
}
QUADRO = 320 * 176 * 3 // 2  # Y, Cb e Cr a 4:2:0, faixa completa do MDEC
TAXA = 37800  # XA estéreo sem reamostragem durante a exportação


def conferir(pasta, nome, total):
    with (pasta / (nome + ".dvc")).open("rb") as f:
        assert f.read(8) == struct.pack("<4sI", b"DVC1", total)
        idx = struct.unpack(f"<{2*total}I", f.read(total * 8))
        fim = f.tell()
        anterior = None
        for par in zip(idx[::2], idx[1::2]):
            if par != anterior:
                assert par[0] == fim and 0 < par[1] <= QUADRO + 512
                assert len(zlib.decompress(f.read(par[1]))) == QUADRO
                fim = f.tell()
                anterior = par
        assert not f.read(1)
    pcm = pasta / (nome + ".pcm")
    with pcm.open("rb") as f:
        assert f.read(12) == struct.pack("<4sII", b"PCM1", TAXA, 0)
    quadros_xa = (pcm.stat().st_size - 12) // 4
    assert quadros_xa == total * (TAXA // 30)
    print(f"{nome} validado com {total} quadros, {quadros_xa} amostras estéreo, {total/30:.3f} s a 30 Hz")


def converter(disco, pasta, nome):
    lba, setores, total, sha = FILMES[nome]
    pasta.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix=nome, dir=pasta) as tmp:
        tmp = Path(tmp)
        filme = tmp / (nome + ".str")
        with disco.open("rb") as f:
            f.seek(2352 * lba)
            bruto = f.read(2352 * setores)
        if hashlib.sha256(bruto).hexdigest() != sha:
            raise ValueError(f"{nome} não corresponde aos setores da edição USA em MODE2/2352")
        indices = [struct.unpack_from("<I", bruto, p + 32)[0] for p in range(0, len(bruto), 2352)
                   if bruto[p+24:p+30] == bytes.fromhex("600101800000")]
        assert indices == list(range(1, total + 1))
        filme.write_bytes(bruto)
        del bruto
        ff = ["ffmpeg", "-nostdin", "-v", "error", "-i", str(filme)]
        audio = subprocess.check_output(ff + ["-vn", "-ac", "2", "-ar", str(TAXA), "-f", "s16le", "-"])
        esperado = 4 * total * (TAXA // 30)
        # Sincronismo a partir dos setores e da contagem de amostras, sem
        # acelerar o áudio. O último pacote do XA pode ir além do último frame.
        assert esperado <= len(audio) <= esperado + 4 * 1260
        pcm = tmp / (nome + ".pcm")
        pcm.write_bytes(struct.pack("<4sII", b"PCM1", TAXA, 0) + audio[:esperado])
        del audio
        video = tmp / (nome + ".dvc")
        cmd = ff + ["-an", "-fps_mode", "passthrough", "-pix_fmt", "yuvj420p", "-f", "rawvideo", "-"]
        with video.open("wb") as f, subprocess.Popen(cmd, stdout=subprocess.PIPE) as frames:
            f.write(struct.pack("<4sI", b"DVC1", total))
            f.seek(8 + total * 8)
            idx = []
            ultimo = None
            for _ in range(total):
                q = frames.stdout.read(QUADRO)
                assert len(q) == QUADRO
                if q != ultimo:
                    comprimido = zlib.compress(q, 4)
                    entrada = (f.tell(), len(comprimido))
                    f.write(comprimido)
                    ultimo = q
                idx.extend(entrada)
            assert not frames.stdout.read(1)
            assert frames.wait() == 0
            f.seek(8)
            f.write(struct.pack(f"<{len(idx)}I", *idx))
        conferir(tmp, nome, total)
        for a in (video, pcm):
            os.replace(a, pasta / a.name)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--disco", type=Path, default=PC.parent / "local/disc/Digimon World (USA).bin")
    p.add_argument("--saida", type=Path, default=PC / "recursos/desfecho")
    p.add_argument("--verificar", action="store_true")
    args = p.parse_args()
    for nome in FILMES:
        if args.verificar:
            conferir(args.saida, nome, FILMES[nome][2])
        else:
            converter(args.disco, args.saida, nome)
