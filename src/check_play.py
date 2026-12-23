"""Reproduz uma partida curta de Digimon World (USA) com o dwrc-cli, sem janela.

Use python src/check_play.py --pasta reference com a versão original. Depois
de compilar a versão modificada, rode com --pasta replay --comparar reference.
As pastas estão em local/test. O teste usa cartões virtuais temporários.
"""

import argparse
import shutil
import subprocess
import zlib
from pathlib import Path


LOCAL = Path(__file__).resolve().parents[1] / "local"


def route():
    commands, shots = [], {}

    def tap(button="x", count=1, gap=18):
        commands.extend([f"press {button} 6", f"wait {gap}"] * count)

    def capture(slot, name):
        shots[slot] = name
        commands.extend([f"savestate {slot}", f"shot {name}.png", f"gpulog 6 {name}.log"])

    # Abertura, novo jogo e primeiro espaço no cartão. Os toques repetidos
    # escolhem as primeiras respostas e completam ambos os nomes com A.
    commands.extend(["wait 400", "press start 8", "wait 550", "press start 8", "wait 250",
                     "press start 8", "wait 47", "press x 8", "wait 340", "press x 8", "wait 280"])
    tap(count=10)
    commands.append("wait 180")
    tap(count=52)
    commands.extend(["wait 320", "press start 8", "wait 360", "press x 6", "wait 340",
                     "press start 8", "wait 1500"])
    capture(2, "intro-city")
    commands.append("loadstate 2")
    tap(count=56, gap=12)
    tap(count=96, gap=9)
    capture(35, "interior")
    commands.append("loadstate 35")
    tap(count=110, gap=9)
    commands.append("wait 630")
    capture(7, "field")

    # File City, movimento livre e os dois perfis no menu.
    commands.extend(["loadstate 7", "press down+right 65"])
    capture(12, "city-run")
    commands.append("wait 15")
    capture(13, "city-stop")
    commands.extend(["loadstate 7", "press down 45", "wait 39"])
    capture(8, "city")
    tap("t", gap=40)
    capture(9, "menu-field")
    for presses, slot, name in [(1, 10, "agumon"), (2, 11, "tamer")]:
        commands.append("loadstate 9")
        tap("right", count=presses, gap=10)
        tap(gap=80)
        capture(slot, name)

    # Siga ao sul e depois a oeste até a primeira batalha na Native Forest.
    # Cada gpulog avança seis quadros, incluídos nos intervalos a seguir.
    commands.extend(["loadstate 8", "press down 380", "wait 125", "press down 70"])
    capture(15, "city-hub")
    commands.extend(["press down 170", "press left 285", "wait 510"])
    capture(26, "forest")
    commands.append("loadstate 26")
    tap(count=16, gap=12)
    commands.append("wait 380")
    capture(29, "battle-open")
    commands.append("wait 90")
    capture(30, "battle")
    commands.append("wait 60")
    capture(31, "battle-spell")
    commands.append("wait 60")
    capture(32, "battle-idle")
    commands.extend(["loadstate 32", "wait 340"])
    capture(34, "attack")
    commands.append("quit")
    return commands, shots


def test_dir(name):
    if not name or Path(name).name != name or name in {".", ".."}:
        raise argparse.ArgumentTypeError("Escolha somente um nome para a subpasta.")
    return LOCAL / "test" / name


def console_state(path):
    # O cabeçalho inclui a hora real da gravação. O resto é o estado do console.
    signature = b"DWRCSTATE1\n"
    data = path.read_bytes()
    offset = len(signature) + 4
    size = int.from_bytes(data[len(signature):offset], "little")
    if not data.startswith(signature) or offset + size >= len(data):
        raise SystemExit(f"Estado inválido em {path}.")
    return zlib.decompress(data[offset + size:])


def verify(out, shots, reference):
    for slot, name in shots.items():
        state = Path("states") / f"slot{slot}.state"
        log = (out / f"{name}.log").read_bytes()
        if not (out / f"{name}.png").is_file() or not (out / state).is_file():
            raise SystemExit(f"Captura incompleta em {name}.")
        # O comando GP0 informa o tipo de polígono. O último campo numérico
        # contém a página de textura do treinador, parceiro ou NPC.
        actors = sum(
            len(row) >= 12 and row[2] in {b"34", b"36", b"3c", b"3e"}
            and 21 <= (int(row[11], 16) & 0x19F) <= 24
            for row in (line.split() for line in log.splitlines())
        )
        if not actors:
            raise SystemExit(f"Nenhum modelo 3D detectado em {name}. Confira a sequência de comandos.")
        if reference:
            if log != (reference / f"{name}.log").read_bytes():
                raise SystemExit(f"Os comandos da GPU mudaram em {name}.")
            if console_state(out / state) != console_state(reference / state):
                raise SystemExit(f"O estado do console mudou em {name}.")
        print(f"{slot:2d}  {name:<14} {actors:4d} polígonos de personagens")
    if reference:
        print(f"{len(shots)} estados e registros de GPU iguais aos da referência.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pasta", type=test_dir, default=LOCAL / "test", help="subpasta para esta execução")
    parser.add_argument("--comparar", type=test_dir, help="subpasta com resultados do programa original")
    args = parser.parse_args()
    out = args.pasta
    if args.comparar and (args.comparar == out or not args.comparar.is_dir()):
        parser.error("Escolha outra pasta existente como referência.")
    out.mkdir(parents=True, exist_ok=True)
    discs = list((LOCAL / "disc").glob("*.cue"))
    if len(discs) != 1:
        parser.error("Deve haver um arquivo CUE de Digimon World (USA) em local/disc.")
    cli = out / "check-cli.exe"
    shutil.copy2(LOCAL / "engine/target/release/dwrc-cli.exe", cli)
    commands, shots = route()
    result = subprocess.run(
        [cli, "run", discs[0], "--states", "states", "--engine", "interp", "--serve"],
        input="\n".join(commands) + "\n", text=True, stdout=subprocess.PIPE, cwd=out, check=True,
    )
    errors = [line for line in result.stdout.splitlines() if line.startswith("err")]
    if errors or "SLUS-01032" not in result.stdout:
        raise SystemExit("\n".join(errors) or "O teste requer a edição americana SLUS-01032.")
    verify(out, shots, args.comparar)
    print(out)


if __name__ == "__main__":
    main()
