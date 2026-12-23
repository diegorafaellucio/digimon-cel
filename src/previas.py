"""Gera a galeria da versão 3 com capturas da mesma partida, sem avançar
a emulação entre cada par. Execute a partir da pasta digimon-cel com
python src/previas.py e valide com node src/verificar-galeria.mjs.
"""
from argparse import ArgumentParser
from html import escape
from pathlib import Path
from shutil import copy2
from subprocess import run
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
TEST = ROOT / "local/test"
ENGINE = ROOT / "local/engine"
CUE = ROOT / "local/disc/Digimon World (USA).cue"
SCENES = [
    # arquivo, legenda curta, descrição, estado, espera, comandos opcionais
    ("entrada", "Entrada", "Treinador e Agumon na entrada da casa", 120, 6, []),
    ("cidade", "Cidade", "Os Digimon recebem o treinador em File City", 2, 7, []),
    ("interior", "Interior", "Treinador e parceiro na casa de Jijimon", 35, 7, []),
    ("praca", "Praça", "Treinador sobre o centro da praça de circuitos", 15, 7, ["press down 168"]),
    ("floresta", "Floresta", "Encontro com um Agumon na floresta", 31, 14, []),
    ("batalha", "Batalha", "Ataque de fogo durante a batalha", 34, 7, []),
    ("dialogo", "Diálogo", "Conversa com um Digimon na floresta", 26, 7, []),
    ("menu", "Menu", "Menu de comandos com seis opções", 109, 6, []),
    ("agumon", "Agumon", "Perfil de Agumon e atributos do parceiro", 110, 6, []),
    ("treinador", "Treinador", "Retrato do treinador e dados do jogador", 111, 6, []),
]

# Um quadro visual a cada três ciclos de vídeo do console, total de 13 s.
CLIPS = [
    (120, 6, [(90, "down+right"), (30, "down+left")]),
    (35, 7, [(120, "")]),
    (15, 7, [(180, "down")]),
    (110, 6, [(120, "")]),
    (32, 172, [(240, "")]),
]


def gallery(out):
    """Atualiza a lista estática, mantendo controles e estilos no próprio HTML."""
    html = (ROOT / "Comparar.html").read_text(encoding="utf8")
    start = '<nav class="scenes" aria-label="Cenas">'
    head, tail = html.split(start, 1)
    buttons = []
    for i, (name, title, desc, *_) in enumerate(SCENES):
        current = ' aria-current="true"' if i == 0 else ""
        buttons.append(f'    <button type="button" data-id="{name}" data-alt="{escape(desc)}"{current}>'
                       f'<img src="./previas/{name}-depois.png" alt="">{escape(title)}</button>')
    html = head + start + "\n" + "\n".join(buttons) + "\n  </nav>" + tail.split("</nav>", 1)[1]
    (out / "Comparar.html").write_text(html, encoding="utf8")


def command_list(with_video):
    commands, expected, audio = [], [], []
    for name, _, _, slot, delay, extra in SCENES:
        commands += [f"loadstate {slot}", f"wait {delay}", *extra]
        commands += [f"shot {name}-depois.png", "cel", f"shot {name}-antes.png", "cel", f"pair {name}-comparacao.png"]
        expected.extend((f"{name}-depois.png 1280x960", f"{name}-antes.png 320x240", f"{name}-comparacao.png 2560x960"))
    if with_video:
        n = 0
        for slot, delay, runs in CLIPS:
            reset = [f"loadstate {slot}", f"wait {delay}"]
            commands += reset
            for ticks, buttons in runs:
                assert ticks % 3 == 0
                for _ in range(ticks // 3):
                    commands += [f"press {buttons} 3" if buttons else "wait 3", f"pair take{n:04}.png"]
                    expected.append(f"take{n:04}.png 2560x960")
                    n += 1
            # A mesma sequência de entradas gera o som dos quadros de cada cena.
            commands += reset
            for ticks, buttons in runs:
                wav = f"audio{len(audio)}.wav"
                commands.append(f"wav {wav} {ticks} {buttons}".strip())
                audio.append((wav, ticks))
        assert n == 260 and sum(t for _, t in audio) == 780
    return commands + ["quit"], expected, audio


def video(tmp, audio):
    font = ENGINE / "crates/dwrc-psx/src/gpu/NunitoSans-ExtraBold.ttf"
    copy2(font if font.is_file() else Path("C:/Windows/Fonts/segoeuib.ttf"), tmp / "label.ttf")
    overlay = (
        "scale=1920:720:flags=lanczos,pad=1920:800:0:80:color=0x0a101d,"
        "drawbox=x=958:y=80:w=4:h=720:c=0x101a27:t=fill,"
        "drawtext=fontfile=label.ttf:text='ORIGINAL    /    PS1':fontsize=30:fontcolor=0xe2eaf7:x=480-text_w/2:y=19,"
        "drawtext=fontfile=label.ttf:text='DIGIMON WORLD CEL    /    V3':fontsize=30:fontcolor=0x70f4ce:x=1440-text_w/2:y=19"
    )
    cmd = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-framerate", "20", "-i", "take%04d.png"]
    parts = []
    for i, (wav, ticks) in enumerate(audio):
        cmd += ["-i", wav]
        seconds = ticks / 60
        parts.append(f"[{i+1}:a]apad,atrim=duration={seconds},afade=t=in:d=0.025,"
                     f"afade=t=out:st={seconds-0.045}:d=0.04[s{i}]")
    parts.append("".join(f"[s{i}]" for i in range(len(audio))) + f"concat=n={len(audio)}:v=0:a=1[a]")
    cmd += ["-filter_complex", ";".join(parts), "-map", "0:v", "-map", "[a]", "-vf", overlay,
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-preset", "fast", "-crf", "16",
            "-c:a", "aac", "-b:a", "160k", "-t", "13", "-movflags", "+faststart", "Em-movimento.mp4"]
    run(cmd, cwd=tmp, check=True)


def capture(cli, out, with_video):
    commands, expected, audio = command_list(with_video)
    for slot in {s[3] for s in SCENES} | ({c[0] for c in CLIPS} if with_video else set()):
        path = TEST / f"states/slot{slot}.state"
        if not path.is_file():
            raise FileNotFoundError(path)
    with TemporaryDirectory(prefix="galeria-", dir=TEST) as directory:
        tmp = Path(directory)
        result = run([cli, "run", CUE, "--states", TEST / "states", "--frames", "0", "--serve", "--engine", "recomp"],
                     input="\n".join(commands) + "\n", cwd=tmp, text=True, capture_output=True)
        if result.returncode:
            raise RuntimeError(result.stderr[-2000:] or result.stdout[-2000:])
        responses = set(result.stdout.splitlines())
        for line in responses:
            if line.startswith("err"):
                raise RuntimeError(line)
        for item in expected:
            if "ok " + item not in responses:
                raise RuntimeError(f"Captura ausente ou com tamanho incorreto. Esperava {item}")
        if with_video:
            video(tmp, audio)
        # Publica só depois de todas as capturas solicitadas terem sucesso.
        dest = out / "previas"
        dest.mkdir(parents=True, exist_ok=True)
        for name, *_ in SCENES:
            for suffix in ("antes", "depois", "comparacao"):
                copy2(tmp / f"{name}-{suffix}.png", dest)
        if with_video:
            copy2(tmp / "Em-movimento.mp4", dest)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=ENGINE / "target/release/dwrc-cli.exe")
    parser.add_argument("--saida", type=Path, default=ROOT, help="Pasta que recebe Comparar.html e previas/")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sem-video", action="store_true", help="Atualizar apenas o HTML e as capturas estáticas")
    mode.add_argument("--somente-html", action="store_true", help="Atualizar apenas os botões da galeria")
    options = parser.parse_args()
    output = options.saida.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if not options.somente_html:
        capture(options.cli.resolve(), output, not options.sem_video)
    gallery(output)
    print(output / "Comparar.html")
