"""Confere a abertura do disco dos EUA quadro a quadro com o CLI local.

python -B src/testar-piscada.py --antes local/test/cel-4-flash/antes.exe
Sem --antes, testa só o CLI atual. Requer Pillow e FFmpeg. Cada execução
usa os seus próprios cartões e gera os próprios estados em pasta temporária.
"""
from argparse import ArgumentParser
from pathlib import Path
from tempfile import TemporaryDirectory
import hashlib
import shutil
import subprocess
import sys
from PIL import Image

sys.dont_write_bytecode = True
from check_play import console_state

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / 'local/test/cel-4-flash'
CLI = ROOT / 'local/engine/target/release/dwrc-cli.exe'
SELECAO = ('entra15', 'entra28', 'sai04', 'sai15', 'menu12', 'novo02')
AMOSTRAS = [(x, y) for y in range(70, 810, 91) for x in range(710, 1261, 73)]


def roteiro():
    # Mesmos toques e intervalos de abertura.py e check_play.py. A pausa de
    # leitura de disco entre título e menu não é uma imagem do menu antigo.
    acoes = ['wait 400', 'press start 8', 'wait 550', 'press start 8', 'wait 59']
    capturas = []

    def ler(grupo, frames, pressionar=None):
        for n in range(frames):
            if pressionar and n < 8:
                acoes.append('press ' + pressionar + ' 1')
            else:
                acoes.append('wait 1')
            nome = f'{grupo}{n:02}'
            # Mesmo quadro, primeiro renderizado e depois o scanout original.
            acoes.extend([f'shot {nome}.png', 'cel', f'shot {nome}-ps1.png', 'cel'])
            capturas.append(nome)

    ler('entra', 36)
    acoes += ['wait 155', 'savestate 7']
    ler('sai', 31, 'start')
    acoes += ['wait 24', 'press x 8', 'wait 175']
    ler('menu', 50)
    acoes += ['wait 115', 'savestate 10', 'press x 8', 'wait 280', 'savestate 12']
    for slot, nome in [(7, 'titulo'), (10, 'volta'), (12, 'novo')]:
        acoes.append(f'loadstate {slot}')
        ler(nome, 10)
    acoes += ['quit']
    return acoes, capturas


def testar(cli, nome):
    cmd, capturas = roteiro()
    (cue,) = (ROOT / 'local/disc').glob('*.cue')
    destino = WORK / nome
    destino.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=WORK) as pasta:
        cwd = Path(pasta)
        copia = cwd / 'teste.exe'
        shutil.copyfile(cli, copia)
        p = subprocess.run([copia, 'run', cue, '--engine', 'interp', '--states', 'states', '--serve'],
                           cwd=cwd, input='\n'.join(cmd)+'\n', text=True, check=True, stdout=subprocess.PIPE)
        erros = [v for v in p.stdout.splitlines() if v.startswith('err ')]
        if erros or 'SLUS-01032' not in p.stdout:
            raise RuntimeError(erros or p.stdout[:400])
        estados = [hashlib.sha256(console_state(cwd / f'states/slot{k}.state')).digest() for k in (7,10,12)]
        falhas, vistos, originais = [], {}, []
        niveis = {'entra': [], 'sai': []}
        dados = ['quadro,pico,acerto']
        with Image.open(cwd/'entra35.png') as ref:
            cores = [ref.getpixel(q) for q in AMOSTRAS]
        assert max(max(c) for c in cores) > 130
        for quadro in capturas:
            src = cwd / f'{quadro}-ps1.png'
            out = cwd / f'{quadro}.png'
            with Image.open(src) as raw, Image.open(out) as cel:
                assert raw.size == (320,240) and cel.size == (1280,960)
                origem = hashlib.sha256(raw.tobytes()).digest()
                originais.append(origem)
                grupo = quadro[:-2]
                nivel = raw.getpixel((263,82))[1] >> 3
                if grupo in niveis:
                    niveis[grupo].append(nivel)
                if grupo in ('entra','sai','titulo'):
                    # Brilho na região da ilha, longe dos botões, título e créditos.
                    # O PS1 usa picos 1..22 e 31. A interface aplica smoothstep.
                    step = min(23, nivel)
                    alfa = step * step * (69-2*step) * 256 // 23**3
                    ok = all(cel.getpixel(q) == tuple(v*alfa//256 for v in c)
                             for q, c in zip(AMOSTRAS, cores))
                else:
                    # Não pode trocar a interface se o scanout não se alterou.
                    h = hashlib.sha256(cel.tobytes()).digest()
                    ok = vistos.setdefault(origem, h) == h and max(cel.getpixel((0,0))) > 10
                if not ok:
                    falhas.append(quadro)
                dados.append(f'{quadro},{nivel},{int(ok)}')
            if quadro in SELECAO:
                shutil.copyfile(out, destino/out.name)
        assert niveis['entra'] == sorted(niveis['entra']) and set(range(1,23)) <= set(niveis['entra'])
        assert niveis['sai'] == sorted(niveis['sai'], reverse=True) and set(range(1,22)) <= set(niveis['sai'])
        (destino/'quadros.csv').write_text('\n'.join(dados)+'\n', encoding='utf8')
        print(f'{nome} — {len(capturas)} quadros, {len(falhas)} divergências', falhas[:6])
        return estados, originais, falhas


def painel():
    for pasta in ('antes', 'depois'):
        for j, sequencia in enumerate([SELECAO[:3], SELECAO[3:]]):
            cmd = ['ffmpeg', '-y', '-loglevel', 'error']
            for q in sequencia:
                cmd += ['-i', str(WORK/pasta/f'{q}.png')]
            cmd += ['-filter_complex', 'hstack=inputs=3,scale=1152:288:flags=lanczos', '-frames:v', '1',
                    str(WORK/pasta/f'painel{j}.png')]
            subprocess.run(cmd, check=True)
    cmd = ['ffmpeg', '-y', '-loglevel', 'error']
    for j in range(2):
        for pasta in ('antes', 'depois'):
            cmd += ['-i', str(WORK/pasta/f'painel{j}.png')]
    subprocess.run(cmd + ['-filter_complex', 'vstack=inputs=4', '-frames:v', '1',
                          str(WORK/'antes-depois.png')], check=True)


if __name__ == '__main__':
    p = ArgumentParser(description=__doc__)
    p.add_argument('--antes', type=Path)
    p.add_argument('--atual', type=Path, default=CLI)
    args = p.parse_args()
    WORK.mkdir(exist_ok=True, parents=True)
    antigo = testar(args.antes, 'antes') if args.antes else None
    novo = testar(args.atual, 'depois')
    if antigo:
        assert antigo[:2] == novo[:2], 'Mudou o estado emulado ou algum quadro original'
        painel()
    if novo[2]:
        raise SystemExit(f'Conferir {novo[2]}')
