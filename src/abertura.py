"""Reproduz o início de Digimon World USA em duas versões do CLI, sem janela.

Rode python src/abertura.py com o disco em local/disc e o CLI da versão
anterior em local/test/abertura/before.exe. Os cartões de teste são temporários.
"""
from pathlib import Path
import sys
sys.dont_write_bytecode = True
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor
from check_play import console_state, route

BASE = Path(__file__).resolve().parents[1]
WORK = BASE / "local/test/abertura"
OUTPUT = BASE / "previas/abertura"
SCENES = {
    7: ("Título", "O aviso de início acompanha o pulso do título original."),
    10: ("Menu principal", "A seleção acompanha o jogo nas quatro opções do menu."),
    12: ("Novo jogo", "Os dois cartões e a opção de jogar sem cartão aparecem na mesma ordem."),
    13: ("Leitura do cartão", "O aviso acompanha a verificação do cartão de memória virtual."),
    19: ("Arquivos", "A lista mostra cinco espaços por vez e destaca o arquivo selecionado."),
    30: ("Nova aventura", "A escolha de gravar ou voltar continua no próprio jogo."),
    34: ("Gravação", "A mensagem vem da operação de gravação em andamento."),
    48: ("Jijimon", "A fala mantém o ritmo da conversa e o personagem continua em movimento."),
    53: ("Dia ou noite", "A resposta destacada corresponde à escolha ativa."),
    108: ("Escolha do nome", "O teclado acompanha a digitação, inclusive em nomes com letras diferentes."),
    63: ("Confirmação", "O jogo passa para OK no limite de seis caracteres."),
    67: ("Nome do parceiro", "A segunda pergunta usa o mesmo teclado do treinador."),
    94: ("Continuar", "O primeiro arquivo mostra o nome que o jogo gravou no cartão de teste."),
    103: ("Carregar", "O jogo pede confirmação antes de retomar a aventura."),
}
def commands():
    result = []
    def photo(k):
        result.extend([f"savestate {k}", f"shot {k}.png"])
    i = 0
    for command in route()[0]:
        if command == 'savestate 2':
            break
        if not command.startswith('wait '):
            result.append(command)
            continue
        n = int(command.split()[1])
        for v in ([n//3, n//3, n-2*(n//3)] if n > 330 else [n]):
            result.append(f"wait {v}")
            i += 1
            k = i if i <= 13 else 19 if i == 23 else i + 6 if i >= 24 else -1
            if k in SCENES or k == 60:
                photo(k)
        if i == 75:
            break
    result += ['loadstate 60', 'press right 6', 'wait 20', 'press x 6', 'wait 18', 'press down 6', 'wait 18']
    photo(108)
    result += ['loadstate 10', 'press down 6', 'wait 18', 'press x 6', 'wait 32', 'press x 6', 'wait 275']
    photo(94)
    result += ['press x 6', 'wait 30']
    photo(103)
    for k in SCENES:
        result += [f"loadstate {k}", f"gpulog 6 {k}.log"]
    return result + ['quit']

def play(name):
    dest = WORK / name
    dest.mkdir(exist_ok=True)
    cli = WORK / 'before.exe' if name == 'original' else BASE / 'local/engine/target/release/dwrc-cli.exe'
    copy = dest / 'abertura-cli.exe'
    shutil.copy2(cli, copy)
    (cue,) = (BASE / 'local/disc').glob('*.cue')
    run = subprocess.run([copy,'run',cue,'--states','states','--engine','interp','--serve'],
                         input='\n'.join(commands())+'\n',text=True,stdout=subprocess.PIPE,cwd=dest,check=True)
    if 'SLUS-01032' not in run.stdout or 'err ' in run.stdout:
        raise RuntimeError(run.stdout)
    return dest

def capture():
    with ThreadPoolExecutor(2) as pool:
        old, new = pool.map(play,['original','atual'])
    OUTPUT.mkdir(exist_ok=True)
    for k in SCENES:
        state = Path('states') / f'slot{k}.state'
        if console_state(old/state) != console_state(new/state):
            raise ValueError(f'Estado diferente no ponto {k}')
        if (old/f'{k}.log').read_bytes() != (new/f'{k}.log').read_bytes():
            raise ValueError(f'Comandos da GPU diferentes no ponto {k}')
    for k in SCENES:
        for tag, folder in [('antes',old),('depois',new)]:
            shutil.copyfile(folder/f'{k}.png', OUTPUT/f'{tag}{k}.png')
    print(f'{len(SCENES)} estados e registros da GPU conferidos.')
if __name__=='__main__':
    capture()

