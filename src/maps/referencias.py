"""Extrai as referências dos cenários da cópia local de Digimon World (USA).

Os arquivos TFS trazem o chão e o cenário fixo. Os elementos interativos do
MAP e os personagens são desenhados pelo jogo à parte. As texturas originais
não fazem parte das malhas. Use --capturas para conferir a projeção dos saves.
Referências: https://github.com/jype0/dw_decomp/blob/main/src/main/map.c
             https://github.com/jype0/dw_decomp/blob/main/config/us/symbols.txt
"""
import argparse
import json
import struct
import subprocess
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DISC = ROOT / "local/disc/Digimon World (USA).bin"
TEST = ROOT / "local/test"
OUTPUT = TEST / "maps"
SLOTS = {35: 218, 7: 204, 8: 204, 12: 204, 15: 180, 26: 109, 34: 109, 2: 238}


def unpack(fmt, data, offset=0):
    return struct.unpack_from("<" + fmt, data, offset)


class Disc:
    """ISO 9660 em setores MODE2/2352. Lê só os dados úteis de cada setor."""
    def __init__(self, stream):
        self.stream = stream
        self.files = {}
        header = self.read(16, 2048)
        if header[1:6] != b"CD001":
            raise ValueError("Volume ISO 9660 não encontrado")
        self.walk(header[156:], "")

    def read(self, lba, size):
        self.stream.seek(2352 * lba)
        sectors = (size + 2047) // 2048
        return b"".join(self.stream.read(2352)[24:2072] for _ in range(sectors))[:size]

    def walk(self, root, prefix):
        data = self.read(unpack("I", root, 2)[0], unpack("I", root, 10)[0])
        pos = 0
        while pos < len(data):
            if not data[pos]:
                pos = (pos // 2048 + 1) * 2048
                continue
            rec = data[pos:pos+data[pos]]
            pos += len(rec)
            name = rec[33:33+rec[32]].split(b";")[0]
            if name in (b"\x00", b"\x01"):
                continue
            path = prefix + name.decode("ascii")
            if rec[25] & 2:
                self.walk(rec, path + "/")
            else:
                self.files[path] = unpack("I", rec, 2)[0], unpack("I", rec, 10)[0]

    def __getitem__(self, path):
        return self.read(*self.files[path])


def png_chunk(name, data):
    return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))


def extract_map(disc, exe, map_id):
    pos = 0x992D4 + map_id * 16
    name = exe[pos:pos+10].split(b"\x00")[0].decode("ascii")
    path = next(p[:-4] for p in disc.files if p.endswith("/" + name + ".TFS"))
    params = disc[path + ".MAP"]
    setup = unpack("38i", params, unpack("I", params)[0])
    source = disc[path + ".TFS"]
    columns, rows, palettes = unpack("HHI", source)
    assert (columns, rows) == setup[36:38]
    width, height = columns * 128, rows * 128
    # Em TFS a posição X está em pares de pixels. Cada ladrilho armazena
    # 128 x 128 índices de 8 bits. O PNG mantém os índices sem interpolação.
    data = bytearray(height * (width + 1))
    for offset in range(8 + 512 * palettes, len(source), 16388):
        x, y = unpack("HH", source, offset)
        assert 2*x + 128 <= width and y + 128 <= height
        for j in range(128):
            a = offset + 4 + 128 * j
            b = (y + j) * (width + 1) + 1 + x * 2
            data[b:b+128] = source[a:a+128]
    header = struct.pack(">IIBBBBB", width, height, 8, 3, 0, 0, 0)
    pixels = png_chunk(b"IDAT", zlib.compress(data)) + png_chunk(b"IEND", b"")
    for index, suffix in enumerate(("", "-tarde", "-noite")[:palettes]):
        colors = unpack("256H", source, 8 + 512 * index)
        rgb = bytes((((v >> shift) & 31) * 255 + 15) // 31 for v in colors for shift in (0, 5, 10))
        png = b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", header) + png_chunk(b"PLTE", rgb) + pixels
        (OUTPUT / (name + suffix + ".png")).write_bytes(png)
    return dict(id=map_id, name=name, path=path, size=[width, height], focal=setup[27],
                eye=[n*2 for n in setup[:3]], target=[n*2 for n in setup[3:6]])


def capture(maps):
    commands = []
    for slot in SLOTS:
        commands.extend((f"loadstate {slot}", "wait 7", f"ram maps/slot{slot}.ram",
                         "cel", f"shot maps/slot{slot}.png", "cel"))
    proc = subprocess.run([TEST / "primeira/cli.exe", "run", DISC.with_suffix(".cue"),
                           "--states", "states", "--frames", "0", "--serve", "--engine", "recomp"],
                          input="\n".join(commands + ["quit", ""]), cwd=TEST,
                          text=True, check=True, capture_output=True)
    if any(line.startswith("err") for line in proc.stdout.splitlines()):
        raise ValueError(proc.stdout)
    for slot, expected in SLOTS.items():
        ram = (OUTPUT / f"slot{slot}.ram").read_bytes()
        assert ram[0x134DA8] == expected
        entry = maps[expected]
        x, y, cols, rows = unpack("hhBB", ram, 0x150C38)
        assert entry["size"] == [cols*128, rows*128]
        assert entry["focal"] == unpack("i", ram, 0x134ED4)[0]
        assert entry["eye"] + entry["target"] == list(unpack("6i", ram, 0x185BA8))
        # Camera = R * world / 4096 + T. full_pixel = map_center + f * (X,Y) / Z.
        # A RAM pode avançar um quadro antes de trocar o buffer de exibição.
        matrix = unpack("9hxx3i", ram, 0x136F84)
        entry.update(rotation4096=matrix[:9], translation=matrix[9:])
        entry.setdefault("scroll", {})[slot] = [x, y]
        print(f"slot {slot}: {entry['name']} {x},{y}")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--capturas", action="store_true")
    options = args.parse_args()
    OUTPUT.mkdir(exist_ok=True, parents=True)
    with DISC.open("rb") as stream:
        disc = Disc(stream)
        exe = disc["SLUS_010.32"]
        maps = {key: extract_map(disc, exe, key) for key in sorted(set(SLOTS.values()))}
    if options.capturas:
        capture(maps)
    (OUTPUT / "camera.json").write_text(json.dumps(maps, indent=2), encoding="utf8")
