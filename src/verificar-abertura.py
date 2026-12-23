"""Confere os quadros da passagem entre o título e as opções de cartão."""
from pathlib import Path
import subprocess,shutil,sys
from PIL import Image
from itertools import groupby
root=Path(__file__).resolve().parents[1]
d=root/'local/test/cel-4-vetor'
d.mkdir(exist_ok=True)
shutil.copy2(root/'local/engine/target/release/dwrc-cli.exe',d/'dwrc-cli.exe')
for source in (root/'local/test/abertura-4-lote3/atual/states').glob('slot*.state'):
    shutil.copy2(source,d)
cmd=[]
files=[]
def serie(slot,n,button):
    cmd.append('loadstate '+str(slot))
    for i in range(n):
        cmd.append(f'press {button} 1' if i<7 and button else 'wait 1')
        nome=f'passo-{slot}-{i:03}.png'
        cmd.append('shot '+nome)
        files.append(nome)
serie(7,390,'start')
serie(10,52,'x')
serie(12,48,'x')
for slot in [13,19,30,94,103]:
    serie(slot,12,None)
p=subprocess.run([d/'dwrc-cli.exe','run',next((root/'local/disc').glob('*.cue')),'--states','.','--engine','interp','--serve'],cwd=d,input='\n'.join(cmd+['quit'])+'\n',text=True,capture_output=True,check=True)
assert 'err ' not in p.stdout and p.stdout.count('1280x960')==len(files)
def classificar(name):
    with Image.open(d/name) as f:
        f=f.resize((60,45))
        pixels=list(f.getdata())
        if max(max(p) for p in pixels)<6: return 'escuro'
        if sum(g>r*1.6+9 and g>b*1.4+9 for r,g,b in pixels)>120: return 'grade'
        return 'cena'
for modo,g in groupby(files,key=classificar):
    linha=list(g)
    print(modo,linha[0],linha[-1],len(linha))

