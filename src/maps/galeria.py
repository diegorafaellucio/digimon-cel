"""Converte as capturas do atlas com FFmpeg e gera o catálogo local.
Rode python src/maps/galeria.py depois de renderizar local/atlas/amostras/.
"""
import argparse
from base64 import b64encode
from concurrent.futures import ThreadPoolExecutor
from html import escape
import json
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
ATLAS = ROOT / 'local' / 'atlas'
OUT = ROOT / 'previas' / 'mapas'
MALHAS = ROOT / 'previas' / 'malhas'
ASSETS = ROOT / 'local' / 'engine' / 'crates' / 'dwrc-psx' / 'assets'
RENDER = ATLAS / 'provar-malha.exe'
# Código do disco, nome do local, malha, captura específica em Comparar.html.
# O estado 2 é TOPN01 (ID 238). Abertura e entrada usam a mesma malha.
AREAS = {
    'TWNA01': ('Entrada da cidade', 'city', 'entrada'),
    'TWNB01': ('Praça de circuitos', 'hub', 'praca'),
    'ROOM08': ('Casa de Jijimon', 'casa', 'interior'),
    'TRAI00': ('Campo de treino', 'treino', ''),
    'MAYO00': ('Floresta Nativa', 'forest', 'floresta'),
    'MAYO01': ('Margem da floresta', 'margem', ''),
    'MAYO02': ('Costa da floresta', 'costa', ''),
    'MAYO03': ('Clareira da árvore seca', 'clareira', ''),
    'TOPN01': ('Entrada da cidade · abertura', 'city', 'cidade'),
}


def conversor():
    exe = shutil.which('ffmpeg')
    if not exe:
        raise RuntimeError('Instale FFmpeg com o codificador libwebp.')
    # Evita criar um processo intermediário para cada captura no Chocolatey.
    shim = Path(exe)
    direto = shim.parent.parent / 'lib/ffmpeg/tools/ffmpeg/bin/ffmpeg.exe'
    return str(direto) if shim.parent.name == 'bin' and direto.exists() else exe


def converter(entrada, ffmpeg, forcar):
    nome = entrada['nome']
    if not re.fullmatch('[A-Z0-9_]+', nome):
        raise ValueError(nome)
    arquivos = []
    for suf in ('', '-cel', '-mini'):
        origem = ATLAS / 'amostras' / (nome + ('-cel' if suf else '') + '.ppm')
        destino = OUT / (nome + suf + '.webp')
        arquivos.append(destino)
        if not forcar and destino.exists() and destino.stat().st_mtime >= origem.stat().st_mtime and destino.stat().st_size:
            continue
        temp = destino.with_suffix('.tmp.webp')
        cmd = [ffmpeg, '-hide_banner', '-nostdin', '-loglevel', 'error', '-y',
               '-filter_threads', '1', '-threads', '1', '-i', str(origem), '-frames:v', '1',
               '-c:v', 'libwebp', '-threads', '1']
        if not suf:
            cmd += ['-lossless', '1', '-pix_fmt', 'bgra', '-compression_level', '3']
        else:
            cmd += ['-quality', '82' if suf == '-cel' else '75', '-compression_level', '4', '-pix_fmt', 'yuv420p']
            if suf == '-mini':
                cmd += ['-vf', 'scale=400:320:force_original_aspect_ratio=decrease:flags=lanczos']
        subprocess.run(cmd + [str(temp)], check=True)
        temp.replace(destino)
    return sum(p.stat().st_size for p in arquivos)


def renderizar(item, ffmpeg, forcar):
    nome, tamanho = item
    malha = ASSETS / f'{nome}.mesh'
    ppm = ATLAS / f'{nome}.ppm'
    saida = MALHAS / f'{nome}.webp'
    versao = max(malha.stat().st_mtime_ns, RENDER.stat().st_mtime_ns)
    cmd = [ffmpeg, '-hide_banner', '-nostdin', '-loglevel', 'error', '-y',
           '-filter_threads', '1', '-threads', '1']
    opcoes = ['-frames:v', '1', '-c:v', 'libwebp', '-pix_fmt', 'yuv420p',
              '-compression_level', '4', '-threads', '1']
    if forcar or not saida.exists() or saida.stat().st_mtime_ns < versao:
        subprocess.run([str(RENDER), nome], cwd=ROOT, check=True)
        temp = saida.with_suffix('.tmp.webp')
        subprocess.run(cmd + ['-i', str(ppm)] + opcoes + ['-quality', '92', str(temp)], check=True)
        assert dimensoes(temp) == tamanho, nome
        if max(malha.stat().st_mtime_ns, RENDER.stat().st_mtime_ns) != versao:
            raise RuntimeError(f'{nome} mudou durante a conversão. Execute novamente.')
        temp.replace(saida)
    assert dimensoes(saida) == tamanho, nome
    # Miniaturas no próprio catálogo evitam decodificar todos os fundos 4×
    # ao abrir a grade, preservando as miniaturas de relevo do atlas.
    mini = subprocess.check_output(cmd + ['-i', str(saida)] + opcoes +
                                   ['-vf', 'scale=420:336:force_original_aspect_ratio=decrease:flags=lanczos',
                                    '-quality', '80', '-f', 'webp', 'pipe:1'])
    return nome, 'data:image/webp;base64,' + b64encode(mini).decode('ascii')


def malhas(mapas, ffmpeg, forcar):
    tamanhos = {}
    for m in mapas:
        if m['nome'] in AREAS:
            _, nome, _ = AREAS[m['nome']]
            tamanho = m['w']*4, m['h']*4
            assert tamanhos.setdefault(nome, tamanho) == tamanho
    assert len(tamanhos) == 8
    MALHAS.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        return dict(pool.map(lambda item: renderizar(item, ffmpeg, forcar), tamanhos.items()))


def processar():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--forcar', action='store_true')
    parser.add_argument('--forcar-malhas', action='store_true', help='Renderiza novamente só as oito malhas 3D')
    parser.add_argument('--jobs', type=int, default=10)
    args = parser.parse_args()
    mapas = json.loads((ATLAS / 'mapas.json').read_text(encoding='utf-8-sig'))
    assert len(set(m['nome'] for m in mapas)) == len(mapas) == 242
    assert len({i for m in mapas for i in m['ids']}) == 242
    OUT.mkdir(parents=True, exist_ok=True)
    ffmpeg = conversor()
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        tamanhos = list(pool.map(lambda m: converter(m, ffmpeg, args.forcar), mapas))
    print(f'{len(mapas)} mapas, {sum(tamanhos) / 1e6:.1f} MB')
    return mapas, malhas(mapas, ffmpeg, args.forcar or args.forcar_malhas)


def dimensoes(arquivo):
    with arquivo.open('rb') as fp:
        d = fp.read(32)
    assert d[:4] == b'RIFF' and d[8:12] == b'WEBP'
    assert int.from_bytes(d[4:8], 'little') + 8 == arquivo.stat().st_size
    if d[12:16] == b'VP8L':
        bits = int.from_bytes(d[21:25], 'little')
        return (bits & 16383) + 1, ((bits >> 14) & 16383) + 1
    assert d[12:16] == b'VP8 '
    return int.from_bytes(d[26:28], 'little'), int.from_bytes(d[28:30], 'little')


def card(m, minis):
    nome = m['nome']
    w, h = m['w'], m['h']
    alias, malha, jogo = AREAS.get(nome, ('', '', ''))
    ids = ' · '.join(f'{i:03}' for i in m['ids']) or 'Sem ID'
    n = ' '.join(str(i) for i in m['ids'])
    img = OUT / nome
    assert dimensoes(img.with_suffix('.webp')) == (w, h), nome
    assert dimensoes(OUT / f'{nome}-cel.webp') == (4*w, 4*h), nome
    mw, mh = dimensoes(OUT / f'{nome}-mini.webp')
    mini = minis[malha] if malha else f'previas/mapas/{nome}-mini.webp'
    return f'''<a class="mapa" href="#{nome}" data-name="{nome}" data-ids="{n}" data-scene="{jogo}" data-mesh="{malha}" data-w="{w}" data-h="{h}">
<img src="{mini}" loading="lazy" decoding="async" alt="" width="{mw}" height="{mh}">
{('<i>3D</i>' if malha else '')}<div><small>{ids}</small><b>{escape(alias) or nome}</b><span>{(nome+' · ') if alias else ''}{w} × {h} px</span></div></a>'''


PAGE = r'''<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Digimon World Cel • Cenários</title>
<style>
:root{color-scheme:dark;font:15px/1.4 "Segoe UI",system-ui,sans-serif;color:#f3f9ff;background:#0c1623;--teal:#69f4dc;--line:#29455e;--muted:#aac6da}
*{box-sizing:border-box}
body{margin:0 auto;width:min(1460px,94%);padding:32px 0}
body:has(dialog[open]){overflow:hidden}
h1{font-size:clamp(26px,3.3vw,44px);letter-spacing:-.04em;margin:0}
em{font:700 12px "Segoe UI",sans-serif;color:var(--teal);letter-spacing:.16em}
p,output,span,small{color:var(--muted)}
p{margin:6px 0 15px}
nav,header,section,footer,.grupo{display:flex;align-items:center;gap:12px;flex-wrap:wrap}
header,footer{justify-content:space-between}
nav{gap:22px}
a{color:var(--teal);text-decoration:none}
nav a:hover,p a:hover,footer a:hover{text-decoration:underline}
section{position:sticky;top:0;background:#0c1623fa;z-index:1;padding:12px 0;border-top:1px solid var(--line)}
button,input,select{padding:10px 14px;border-radius:9px;background:#162940;border:1px solid #385672;font:inherit;color:inherit;max-width:100%;cursor:pointer}
button:hover,select:hover{border-color:var(--teal)}
input[type=search]{width:clamp(200px,26vw,420px);cursor:text}
input::placeholder{color:#b3cadc}
output{margin-left:auto}
main{display:grid;gap:14px;grid-template-columns:repeat(auto-fill,minmax(min(232px,45%),1fr))}
.mapa{position:relative;overflow:hidden;background:#162635;border-radius:14px;border:1px solid var(--line);display:block}
[hidden]{display:none!important}
.mapa:hover,.mapa:focus-visible{border-color:var(--teal);background:#183548}
:focus-visible{outline:2px solid #ffda80;outline-offset:2px}
.mapa div{padding:11px 12px;border-top:1px solid var(--line)}
.mapa img{display:block;aspect-ratio:1.5;width:100%;height:auto;object-fit:cover;background:#101f2f}
.mapa i{position:absolute;top:9px;left:9px;color:#082539;background:var(--teal);font:800 12px "Segoe UI",sans-serif;letter-spacing:.08em;padding:4px 10px;border-radius:6px;box-shadow:0 2px 12px #10233355}
.mapa:not([data-mesh=""]){border-color:#387472}
.mapa:hover{border-color:var(--teal)}
.mapa img{transition:filter .18s ease}
.mapa:hover img{filter:brightness(1.12)}
.mapa b{letter-spacing:0}
#comparador{font-size:14px}
#comparador button{padding:8px 13px}
#variantes{border-radius:11px;background:#071522;padding:3px;gap:3px}
#variantes button{background:none;border-color:transparent;color:#bcd3e6}
#variantes [aria-pressed=true]{background:#25445d;color:#fff}
#variantes button:hover{border-color:#61849f}
#modal #par span{position:absolute;top:10px;background:#041127db;color:white;padding:4px 9px;border-radius:6px;font-size:12px;font-weight:600;pointer-events:none}
#rotuloEsq{left:10px}
#rotuloDir{right:10px;color:var(--teal)!important}
#modal #extra{max-width:none;flex:1 1 210px;text-align:center;margin:auto;font-size:13px}
#modal #jogo{font-size:14px}
@media(max-width:1000px){#modal #extra{display:none}}
@media(max-width:620px){#comparador{font-size:13px;gap:5px}#comparador button{padding:6px 10px}#modal #jogo{font-size:13px}}
@media(max-width:410px){#modal h2{font-size:14px}#modal #info{font-size:11px}.mapa small{float:none}}
b{color:white;display:block;overflow-wrap:anywhere;letter-spacing:.03em}
small{float:right;letter-spacing:.04em;font-variant-numeric:tabular-nums;margin:2px 0 0 5px}
span{font-size:13px}
dialog{width:min(1500px,96vw);height:95dvh;max-width:none;max-height:none;padding:0;border-radius:16px;border:1px solid #41627d;background:#0c1623;color:inherit;overflow:hidden}
dialog::backdrop{background:#040910dc}
dialog[open]{display:grid;grid-template-rows:auto minmax(0,1fr) auto}
dialog:fullscreen,dialog.cheio{width:100vw;height:100dvh;border-radius:0;border:0;margin:0}
dialog header,footer{padding:13px 16px}
dialog header{border-bottom:1px solid var(--line)}
dialog h2{font-size:20px;line-height:1.25;margin:0}
#campo{background:#07101b;display:grid;place-items:center;overflow:hidden;min-height:0}
#par{position:relative;isolation:isolate;overflow:hidden;user-select:none;--div:50%}
#par img{display:block;position:absolute;inset:0;width:100%;height:100%;pointer-events:none}
#orig{image-rendering:pixelated;clip-path:inset(0 calc(100% - var(--div)) 0 0)}
#controle{appearance:none;position:absolute;inset:0;margin:0;width:100%;height:100%;padding:0;background:none;border:none;cursor:ew-resize;touch-action:none}
#controle::-webkit-slider-thumb{appearance:none;width:1px;height:100%;background:transparent}
#controle::-moz-range-thumb{width:1px;opacity:0}
#controle:focus-visible{outline-offset:-3px}
#divisor{position:absolute;top:0;height:100%;left:var(--div);pointer-events:none;width:2px;background:#fff8e4;box-shadow:0 0 5px #000a}
#divisor:after{content:"‹  ›";position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);border-radius:50%;color:#051c29;background:var(--teal);display:grid;place-items:center;font-size:22px;font-weight:700;width:36px;height:36px;box-shadow:0 2px 10px #0005}
footer{border-top:1px solid var(--line)}
button[aria-pressed=true]{background:var(--teal);color:#0c1d29;font-weight:600;border-color:transparent}
.grupo{gap:6px}
#info{display:block}
#extra{margin:0;max-width:680px;font-size:14px}
@media(max-width:740px){
body{padding-top:18px}section{position:static;gap:8px}select,input[type=search]{width:100%}main{gap:8px}.mapa div{padding:8px}small{float:none;display:block;margin:0}
dialog header,footer{gap:6px;padding:9px}dialog button{padding:7px 9px;font-size:13px}dialog h2{font-size:16px}#extra{font-size:12px}.grupo{gap:4px}
}
@media(max-height:460px){#extra,#info{display:none}dialog header,footer{padding:5px 10px}dialog button{padding:5px 10px}}
</style></head>
<body>
<header><div><em>DIGIMON WORLD CEL</em><h1>Cenários</h1></div>
<nav><a href="Catalogo.html">Catálogo 3D</a><a href="Modelos.html">Visor de modelos</a><a href="Comparar.html">Cenas do jogo</a></nav></header>
<p>Compare 242 cenários do disco com a versão em relevo 4×. Em nove deles, você também pode ver os oito ambientes modelados em 3D. A abertura e a entrada da cidade compartilham o mesmo modelo.</p>
<section aria-label="Filtrar mapas">
<input id="busca" type="search" placeholder="Buscar por nome ou ID" aria-label="Buscar por nome ou ID">
<select id="filtro" aria-label="Grupo de mapas"><option value="">Todos os cenários</option><option value="3d">Cenários 3D</option><option value="sem">Sem ID</option>__GRUPOS__</select>
<button id="filtro3d" aria-pressed="false">Só 3D</button>
<output id="total" aria-live="polite"></output></section>
<main>__MAPAS__</main>
<p>Os cenários aparecem sem os personagens e os objetos que o jogo desenha à parte. MGEN17 não tem ID na tabela do disco.</p>
<p id="vazio" hidden>Nenhum cenário encontrado. <button id="limpar">Limpar filtros</button></p>
<dialog id="modal" aria-labelledby="titulo">
<header>
<div class="grupo">
<button id="ant" title="Anterior (←)" aria-label="Mapa anterior">←</button>
<button id="prox" title="Próximo (→)" aria-label="Próximo mapa">→</button>
<div><h2 id="titulo" aria-live="polite"></h2><span id="info"></span></div>
</div>
<div class="grupo"><button id="tela">Tela cheia</button><button id="sair" aria-label="Fechar comparação">Fechar ×</button></div>
</header>
<div id="campo">
<div id="par">
<img id="cel" alt="Fundo com relevo">
<img id="orig" alt="Fundo original do disco">
<span id="rotuloEsq">Original</span><span id="rotuloDir">Relevo 4×</span>
<div id="divisor"></div>
<input id="controle" type="range" min="0" max="100" value="50" step="0.1" aria-label="Divisor entre original à esquerda e relevo à direita">
</div></div>
<footer id="comparador">
<div class="grupo" role="group" aria-label="Exibição">
<button data-pos="100">Original</button><button data-pos="50">Comparar</button><button data-pos="0" id="melhorado">Relevo 4×</button>
</div>
<p id="extra">Arraste a linha ou use as setas para comparar.</p>
<div class="grupo" id="variantes" role="group" aria-label="Versão à direita" hidden>
<button id="tresD" aria-pressed="true">Modelo 3D</button><button id="relevo" aria-pressed="false">Relevo 4×</button>
</div>
<a id="jogo" hidden>Ver na partida ↗</a>
</footer>
</dialog>
<script>

const $=id=>document.getElementById(id)
const cards=Array.from(document.querySelectorAll('.mapa'))
const modos=document.querySelectorAll('[data-pos]')
const modal=$('modal'), campo=$('campo'), par=$('par'), controle=$('controle')
const normal=s=>s.trim().toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'')
const ids=a=>a.dataset.ids?a.dataset.ids.split(' ').map(Number):[]
let lista=cards,atual=null, pediuTela=false
function filtrar(){
  const q=normal($('busca').value).replace(/^#|^id\s*/,'')
  const grupo=$('filtro').value
  lista=cards.filter(a=>{
    const d=a.dataset
    const tem=/^\d+$/.test(q)?ids(a).includes(+q):normal(a.textContent+' '+d.name+' '+d.scene+' '+d.mesh).includes(q)
    const passa=!grupo||(grupo==='3d'?!!d.mesh:grupo==='sem'?!d.ids:d.name.startsWith(grupo))
    a.hidden=!(tem&&passa)
    return !a.hidden
  })
  $('filtro3d').setAttribute('aria-pressed',String(grupo==='3d'))
  $('total').textContent=lista.length+' de '+cards.length
  $('vazio').hidden=lista.length!==0
}
function limpar(){
  $('busca').value=$('filtro').value=''
  filtrar()
}
function ajustar(){
  if(!atual)return
  const {w,h}=atual.dataset
  const escala=Math.min(campo.clientWidth/w,campo.clientHeight/h)
  par.style.width=w*escala+'px'
  par.style.height=h*escala+'px'
}
function dividir(valor){
  controle.value=valor
  par.style.setProperty('--div',valor+'%')
  controle.setAttribute('aria-valuetext',Math.round(valor)+'% original')
  const modo=valor==0?0:valor==100?100:50
  $('divisor').hidden=modo!==50
  $('rotuloEsq').hidden=valor<26
  $('rotuloDir').hidden=valor>72
  modos.forEach(b=>b.setAttribute('aria-pressed',String(+b.dataset.pos===modo)))
}
function endereco(nome){
  if(location.hash.slice(1)===nome)return
  try{history.replaceState(null,'',location.pathname.startsWith('/')?location.href.split('#')[0]+(nome?'#'+nome:''):'#'+nome)}
  catch{location.hash=nome}
}
function variante(usandoMalha,acao=false){
  const {name,mesh}=atual.dataset
  const em3d=!!mesh&&usandoMalha
  const legenda=em3d?'3D':'Relevo 4×'
  $('cel').src=em3d?'previas/malhas/'+mesh+'.webp':'previas/mapas/'+name+'-cel.webp'
  $('cel').alt=name+(em3d?' renderizado em 3D':' com relevo')
  $('rotuloDir').textContent=legenda
  $('melhorado').textContent=mesh?(em3d?'Só 3D':'Só relevo'):legenda
  $('variantes').hidden=!mesh
  $('tresD').setAttribute('aria-pressed',String(em3d))
  $('relevo').setAttribute('aria-pressed',String(!em3d))
  controle.setAttribute('aria-label','Original à esquerda e '+legenda+' à direita')
  if(acao&&+controle.value===100)dividir(50)
}
$('tresD').onclick=()=>variante(true,true)
$('relevo').onclick=()=>variante(false,true)
function abrir(a){
  if(!a)return
  if(a.hidden)limpar()
  atual=a
  const {name,w,h,scene}=a.dataset
  const nome='previas/mapas/'+name
  $('orig').src=nome+'.webp'
  $('orig').alt=name+' no disco'
  variante(true)
  const cod=ids(a).map(i=>String(i).padStart(3,'0')).join(' / ')
  $('titulo').textContent=a.querySelector('b').textContent
  $('info').textContent=(a.dataset.mesh?name+' · ':'')+(cod?'ID '+cod:'Sem ID')+' · '+w+' × '+h+' → '+w*4+' × '+h*4+' px · '+(lista.indexOf(a)+1)+' de '+lista.length
  $('jogo').hidden=!scene
  if(scene)$('jogo').href='Comparar.html#'+scene
  else $('jogo').removeAttribute('href')
  $('ant').disabled=$('prox').disabled=lista.length===1
  if(!modal.open){dividir(50);modal.showModal();$('sair').focus({preventScroll:true})}
  ajustar()
  endereco(name)
}
function navegar(passo){
  if(atual&&lista.length)abrir(lista[(lista.indexOf(atual)+passo+lista.length)%lista.length])
}
function exibirTela(ativo){
  modal.classList.toggle('cheio',ativo)
  $('tela').textContent=ativo?'Sair da tela cheia':'Tela cheia'
  $('tela').setAttribute('aria-pressed',String(ativo))
  ajustar()
}
async function reduzir(){
  exibirTela(false)
  if(pediuTela&&document.fullscreenElement)await document.exitFullscreen().catch(()=>{})
  pediuTela=false
}
$('tela').onclick=async()=>{
  if(modal.classList.contains('cheio'))return reduzir()
  exibirTela(true)
  if(document.fullscreenEnabled&&!document.fullscreenElement){
    try{await document.documentElement.requestFullscreen();pediuTela=true}
    catch{pediuTela=false}
  }
}
document.addEventListener('fullscreenchange',()=>{
  if(!document.fullscreenElement){exibirTela(false);pediuTela=false}
})
function sincronizar(){
  const s=location.hash.slice(1).toUpperCase()
  if(!s){if(modal.open)modal.close();return}
  abrir(cards.find(a=>a.dataset.name===s||(/^\d+$/.test(s)&&ids(a).includes(+s))))
}
modal.onclose=()=>{
  reduzir()
  $('orig').removeAttribute('src')
  $('cel').removeAttribute('src')
  atual?.focus({preventScroll:true})
  atual=null
  endereco('')
}
$('sair').onclick=()=>modal.close()
$('ant').onclick=()=>navegar(-1)
$('prox').onclick=()=>navegar(1)
controle.oninput=()=>dividir(controle.value)
modos.forEach(b=>b.onclick=()=>dividir(+b.dataset.pos))
document.addEventListener('keydown',e=>{
  if(!modal.open||e.ctrlKey||e.metaKey||e.altKey||e.target===controle)return
  if(e.key==='ArrowLeft'||e.key==='ArrowRight'){
    e.preventDefault()
    navegar(e.key==='ArrowLeft'?-1:1)
  }
})
$('busca').oninput=$('filtro').onchange=filtrar
$('busca').onkeydown=e=>{if(e.key==='Enter'&&lista.length)abrir(lista[0])}
$('limpar').onclick=limpar
$('filtro3d').onclick=()=>{
  $('filtro').value=$('filtro').value==='3d'?'':'3d'
  filtrar()
}
cards.forEach(a=>a.onclick=e=>{
  if(e.ctrlKey||e.metaKey||e.shiftKey||e.altKey)return
  e.preventDefault()
  abrir(a)
})
window.addEventListener('hashchange',sincronizar)
new ResizeObserver(ajustar).observe(campo)
filtrar()
sincronizar()
</script></body></html>'''


def gerar(mapas, minis):
    grupos = sorted({m['nome'][:4] for m in mapas})
    opcoes = ''.join(f'<option value="{g}">{g}</option>' for g in grupos)
    programadas = {nome: i for i, nome in enumerate(AREAS)}
    ordem = sorted(mapas, key=lambda m: programadas.get(m['nome'], len(AREAS)))
    cards = '\n'.join(card(m, minis) for m in ordem)
    html = PAGE.replace('__MAPAS__', cards).replace('__GRUPOS__', opcoes)
    assert len(re.findall(r'data-mesh="[a-z]+"', cards)) == 9
    comparador = (ROOT / 'Comparar.html').read_text(encoding='utf-8')
    for _, _, cena in AREAS.values():
        assert not cena or f'data-id="{cena}"' in comparador, cena
    (ROOT / 'Cenarios.html').write_text(html, encoding='utf-8')


if __name__ == '__main__':
    gerar(*processar())
