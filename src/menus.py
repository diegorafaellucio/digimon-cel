"""Gerar a galeria de menus a partir de uma compilação local. Execute python src/menus.py."""
from pathlib import Path
from argparse import ArgumentParser
from tempfile import TemporaryDirectory
from shutil import copyfile
from subprocess import run

ROOT=Path(__file__).resolve().parents[1]
TEST=ROOT/'local/test'
OUT=ROOT/'previas/menus'
CLI=ROOT/'local/engine/target/release/dwrc-cli.exe'
CUE=ROOT/'local/disc/Digimon World (USA).cue'

def load(n):
    return [f"loadstate {n}", "wait 6"]

def tap(k="cross",wait=8):
    return [f"press {k} 5",f"wait {wait}"]

# Os estados de teste estão no primeiro dia, com a mochila vazia. Para
# reproduzir também a versão cheia, preparamos só o processo de captura.
# Nunca gravamos um estado, cartão de memória ou arquivo da partida.
# Layout de memória da versão USA, conferido no processo de teste:
# https://etherealgames.com/ps1/d/digimon-world/action-replay-codes-us/
items=load(109)
for i,num in enumerate([0,4,10,15,20,28,38,45,52,64]):
    items += [f"poke8 0x{0x8013d474+i:x} {num}",f"poke8 0x{0x8013d492+i:x} {i*9+1}"]
items+=tap(wait=115)
gym=load(120)+["press down 75","press left 460","wait 221","press down 50","press left 65","press up 103","wait 46","press right 45","press up 44"]+tap(wait=231)+tap(wait=148)

scenes=[
  ("comandos","Comandos",load(109)),
  ("mochila","Inventário",items),
  ("opcoes","Uso de itens",tap(wait=38)),
  ("parceiro","Parceiro",load(110)),
  ("tecnicas","Técnicas",tap('right',44)),
  ("jogador","Treinador",load(111)),
  ("evolucao","Evolução",tap('right',44)),
  ("medalhas","Medalhas",tap('right',44)),
  ("cartas","Cartas",tap('right',44)),
  ("dialogo","Diálogo",load(26)),
  ("treino","Treino",gym),
  ("bonus","Tipo de treino",["wait 8","press cross 6","wait 100"]),
  ("resultado","Resultado",["press cross 6","wait 3876"]),
  ("combate","Batalha",load(34)),
]
def capture(cli):
    with TemporaryDirectory(dir=TEST/'menus') as path:
        tmp=Path(path)
        copyfile(cli,tmp/'menu.exe')
        lines=[]
        for key,_,inputs in scenes:
            lines.extend(inputs+[f"shot {key}.png","cel",f"shot {key}-ps1.png","cel"])
        args=[tmp/'menu.exe',"run",CUE,"--states",TEST/'states',"--frames","0","--serve","--engine","recomp"]
        result=run(args,cwd=tmp,input="\n".join(lines+["quit"])+"\n",text=True,capture_output=True)
        if result.returncode or any(s.startswith("err") for s in result.stdout.splitlines()):
            raise RuntimeError(result.stdout[-1600:]+result.stderr[-1600:])
        files=[]
        for key,_,_ in scenes:
            for file,res in [(key,"1280x960"),(key+"-ps1","320x240")]:
                if f"ok {file}.png {res}" not in result.stdout: raise ValueError(file)
                files.append(file+".png")
        OUT.mkdir(parents=True,exist_ok=True)
        for name in files: copyfile(tmp/name,OUT/name)

def gallery():
    buttons="".join(f'<button type="button" data-key="{key}" aria-pressed="{str(i==0).lower()}"><img src="previas/menus/{key}.png" alt="">{title}</button>' for i,(key,title,_) in enumerate(scenes))
    html="""<!doctype html><html lang="pt-BR"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Menus · Digimon World Cel</title>
<style>
nav button{flex:none}button{min-height:44px}button:focus-visible{outline-offset:2px}
*{box-sizing:border-box}body{margin:0;background:radial-gradient(ellipse at 62% 15%,#163752,transparent 62%),#081325;color:#fff9ee;font:16px 'Segoe UI',sans-serif}main{width:min(96%,1540px);margin:auto;padding-block:22px}
header,.bar,aside{display:flex;align-items:center;justify-content:space-between;gap:15px;flex-wrap:wrap}a,small{color:#75ebd9;text-decoration:none;font-weight:700}a:hover{text-decoration:underline}
h1{font-size:clamp(25px,2.7vw,42px);margin:0;letter-spacing:-.03em}header{margin:0 0 20px 6px}h2{font-size:21px;margin:0}small{text-transform:uppercase;letter-spacing:.18em;font-size:11px}a+a{margin-left:22px}
section{display:grid;grid-template-columns:clamp(180px,18vw,246px) 1fr;gap:18px}.bar{margin-bottom:12px}
nav{display:flex;flex-direction:column;max-height:calc(100vh - 126px);overflow:auto;scrollbar-width:thin;gap:6px;padding:5px}button{font:inherit;color:inherit;background:#152e46;cursor:pointer;border:2px solid transparent;border-radius:13px;padding:8px 13px;font-weight:600}nav button{display:flex;align-items:center;gap:12px;text-align:left;padding:6px}
button:hover{background:#204d64}button[aria-pressed=true]{border-color:#ffcf65;background:#22475a;color:#ffe095}button:focus-visible,a:focus-visible{outline:3px solid #72f8df;outline-offset:2px}nav img{width:clamp(50px,5vw,80px);border-radius:7px}
figure{margin:0;position:relative;min-width:0}figure img{background:#071220;aspect-ratio:4/3;width:100%;max-height:calc(100vh - 208px);object-fit:contain;display:block;border-radius:14px}figure.ps1 img{image-rendering:pixelated}
article{min-width:0}.screen{display:grid;gap:9px}.screen.pair{grid-template-columns:1fr 1fr}.pair figure img{max-height:unset}
.controls{display:flex;gap:6px}aside{font-size:14px;color:#a9c7dc;padding:13px 4px}figure span{display:none}.pair span{display:block;text-align:center;color:#8de5d8;font-weight:700;margin-top:6px}
@media(max-width:800px){section{display:flex;flex-direction:column}nav{flex-direction:row}nav button{white-space:nowrap}nav img{width:48px}.screen.pair{grid-template-columns:1fr}button{font-size:14px}.bar{gap:9px}figure img{max-height:none}}
</style><main><header><div><small>Digimon World Cel</small><h1>Menus e comandos</h1></div><div><a href="Comparar.html">Cenários</a><a href="Modelos.html">Modelos 3D</a></div></header>
<section><nav aria-label="Menus">BUTTONS</nav><article><div class="bar"><h2 aria-live="polite">Comandos</h2><div class="controls" aria-label="Visualização"><button aria-pressed="false">PS1</button><button aria-pressed="true">Cel</button><button aria-pressed="false">Lado a lado</button></div></div>
<div class="screen"><figure class="ps1" hidden><img alt="Original"><span>PS1</span></figure><figure><img alt="Versão Cel"><span>Cel</span></figure></div>
<aside><div>← → Navegar entre menus</div><div id="hint"></div></aside></article></section></main>
<script>
const all=s=>[...document.querySelectorAll(s)],menus=all('nav button'),modes=all('.controls button'),imgs=all('figure img'),figs=all('figure');
let pos=0;
function view(n){modes.forEach((b,i)=>b.setAttribute('aria-pressed',i===n));figs.forEach((f,i)=>f.hidden=n!==2&&i!==n);document.querySelector('.screen').classList.toggle('pair',n===2)}
function pick(n){pos=(n+menus.length)%menus.length;const el=menus[pos], key=el.dataset.key;menus.forEach((b,i)=>b.setAttribute('aria-pressed',i===pos));document.querySelector('h2').textContent=el.textContent;imgs.forEach((img,i)=>{img.src='previas/menus/'+key+(i?'':'-ps1')+'.png';img.alt=el.textContent+(i?' em Cel':' no PS1')});document.querySelector('#hint').textContent=['mochila','opcoes'].includes(key)?'Itens de exemplo inseridos na sessão de teste.':''}
menus.forEach((b,i)=>b.onclick=()=>pick(i));modes.forEach((b,i)=>b.onclick=()=>view(i));
addEventListener('keydown',e=>{
 if(e.altKey||e.ctrlKey||e.metaKey)return;
 if(['ArrowLeft','ArrowRight'].includes(e.key)){
  e.preventDefault();pick(pos+(e.key==='ArrowLeft'?-1:1));
  menus[pos].focus({preventScroll:true});menus[pos].scrollIntoView({block:'nearest',inline:'nearest'})
 }
});
function openSection(){
 const idx=menus.findIndex(b=>b.dataset.key===location.hash.slice(1));pick(Math.max(0,idx));
 if(idx>0)menus[pos].scrollIntoView({block:'nearest',inline:'nearest'});
}
addEventListener('hashchange',openSection);openSection()
</script></html>"""
    (ROOT/"Menus.html").write_text(html.replace("BUTTONS",buttons),encoding="utf8")

if __name__=="__main__":
    parser=ArgumentParser()
    parser.add_argument("--cli",type=Path,default=CLI)
    parser.add_argument("--somente-html",action="store_true")
    args=parser.parse_args()
    if not args.somente_html:
        (TEST/'menus').mkdir(exist_ok=True,parents=True)
        capture(args.cli.resolve())
    gallery()
    print(ROOT/'Menus.html')

