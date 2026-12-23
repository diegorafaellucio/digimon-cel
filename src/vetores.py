"""Gera os SVGs editáveis da abertura e a folha RGBA embutida na prévia."""
import sys, io, math, json
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from PIL import Image
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/'local/font-tools'))
import resvg_py
engine=root/'local/engine/crates/dwrc-psx'
gpu=engine/'src/gpu'
dest=root/'src/abertura-svg'
dest.mkdir(exist_ok=True)
font=TTFont(gpu/'NunitoSans-ExtraBold.ttf')
glyphs=font.getGlyphSet()
cmap=font.getBestCmap()
def texto(label,cx,cy,maxw,altura,cor,esp=0,meio=True):
    linha=[cmap[ord(c)] for c in label]
    total=sum(glyphs[g].width+esp for g in linha)-esp
    sc=min(altura/1000,maxw/total)
    x=cx-(total*sc/2 if meio else 0)
    items=[]
    for g in linha:
        pen=SVGPathPen(glyphs)
        glyphs[g].draw(pen)
        if pen.getCommands():
            items.append(f'<path transform="translate({x:.3f} {cy+sc*342:.3f}) scale({sc:.6f} {-sc:.6f})" d="{pen.getCommands()}"/>')
        x+=sc*(glyphs[g].width+esp)
    return f'<g fill="{cor}">'+''.join(items)+'</g>'

def grad(nome,*cores):
    return f'<linearGradient id="{nome}" x1="0" x2="0" y1="0" y2="1">'+''.join(f'<stop offset="{i/(len(cores)-1):.3f}" stop-color="#{c}"/>' for i,c in enumerate(cores))+'</linearGradient>'
def svg(w,h,conteudo,titulo):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><title>{titulo}</title>{conteudo}</svg>'

# Uma marca inclinada com contorno contínuo, biséis e globo de meridianos.
letras={
 'D':(61,'M0 0H46L61 14V60L47 74H0ZM21 17V57H35L40 52V22L35 17Z'),
 'I':(22,'M0 0H22V74H0Z'),
 'G':(63,'M0 13L13 0H61V17H25L21 21V53L25 57H42V45H32V30H63V74H12L0 62Z'),
 'M':(76,'M0 0H24L38 29L52 0H76V74H56V32L43 56H33L20 32V74H0Z'),
 'O':(65,'M0 13L13 0H52L65 13V61L52 74H13L0 61ZM21 21V53L25 57H40L44 53V21L40 17H25Z'),
 'N':(64,'M0 0H21L43 36V0H64V74H43L21 39V74H0Z')}
def marca():
    defs=grad('gold','fffde2','ffef76','ffcf13','ff9709')+grad('blue','129ddd','0868b1','072e63')+grad('sphere','13e7e2','02acdc','1459b1')
    out=['<defs>'+defs+'</defs>']
    for r,c in [(139,'#071631'),(135,'#fffde9'),(131,'#084787'),(127,'#ffc12d'),(119,'#08355f'),(114,'url(#sphere)')]:
        out.append(f'<circle cx="280" cy="144" r="{r}" fill="{c}"/>')
    for w in (34,72,103):
        out.append(f'<ellipse cx="280" cy="144" rx="{w}" ry="114" fill="none" stroke="#c2ffff" stroke-width="1.7" opacity=".58"/>')
    for t in (-100,-77,82,104):
        out.append(f'<ellipse cx="280" cy="144" rx="114" ry="{abs(t)}" fill="none" stroke="#c2ffff" stroke-width="1.7" opacity=".45"/>')
    for a in range(0,360,10):
        out.append(f'<path d="M280 19v4" stroke="#fff9aa" stroke-width="2.5" transform="rotate({a} 280 144)"/>')
    out.append('<path d="M113 161H447L442 212L420 230H140L118 212Z" fill="#0b284c" stroke="#071631" stroke-width="11"/>')
    out.append('<path d="M113 161H447L442 212L420 230H140L118 212Z" fill="url(#blue)" stroke="#a7efff" stroke-width="3"/>')
    out.append('<path d="M126 181H434L431 206L416 222H144L130 206Z" fill="#062549"/>')
    for w,c in [(19,'#071631'),(11,'#f9fdec'),(6,'#1178ac'),(2,'#55e9fa')]:
        out.append(f'<path d="M44 71H532L545 84L525 167L511 179H23L16 168L34 83Z" fill="url(#blue)" stroke="{c}" stroke-width="{w}" stroke-linejoin="round"/>')
    word=[]
    x=0
    for c in 'DIGIMON':
        w,path=letras[c]
        word.append(f'<path transform="translate({x} 0)" d="{path}"/>')
        x+=w+6
    for dy,fill,stroke,sw in [(6,'#071a35','#061835',9),(2,'#a94607','#071a35',6),(0,'url(#gold)','#ffea70',1.25)]:
        out.append(f'<g transform="translate(69 {84+dy}) skewX(-11) scale(1.10 1.015)" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" fill-rule="evenodd" stroke-linejoin="round">'+''.join(word)+'</g>')
    out.append(texto('WORLD',280,203,216,38,'#fff6d9',275))
    for x in (157,403):
        out.append(f'<path d="M{x} 192l4 8 8 3-8 3-4 8-4-8-8-3 8-3Z" fill="#50f9de"/>')
    for x,y,r in [(76,70,13),(482,171,9),(371,50,7)]:
        out.append(f'<path transform="translate({x} {y}) scale({r/10})" d="M0-15 Q1-1 13 0Q1 1 0 15Q-1 1-13 0Q-1-1 0-15" fill="#fffcea"/>')
    return svg(560,288,''.join(out),'Digimon World')

icones=[
    'M0-16L4-5L15 0L4 5L0 16L-4 5L-15 0L-4-5Z',
    'M-10-12L10 0L-10 12Z',
    'M-12-9H12M-6-9V-13H6V-9M-9-6L-8 12H8L9-6M-3-4V8M3-4V8',
    'M-13-14L-7-13L10 4L5 9L-12-8ZM3 11L13 1M9 8L14 13M13-14L7-13L2-7M-4 6L-12 14M-13 1L-3 11',
    'M-12-14H7L12-9V14H-12ZM-6-14V-5H6V-14M-6 5H6M-6 10H2',
    'M-10-13L13 0L-10 13Z'
]
def botao(label,k,estado):
    sel=estado==1
    off=estado==2
    c='#0c2643' if sel else '#81a2b7' if off else '#64f5db'
    fg=c if sel or off else '#fffbf1'
    aro='#fffae4' if sel else '#7691a8' if off else '#86cddc'
    base=grad('cor',*(['fff1a7','ffd354','ffb92f'] if sel else ['213d59','102844','0c1e36']))
    out=['<defs>'+base+'</defs>']
    shape='M41 6H416Q441 6 441 30V52Q441 76 416 76H41A35 35 0 0 1 41 6Z'
    out.append(f'<path d="{shape}" fill="#05152d" stroke="#041630" stroke-width="8" opacity=".60" transform="translate(0 5)"/>')
    out.append(f'<path d="{shape}" stroke="#061a32" stroke-width="9" fill="none"/>')
    out.append(f'<path d="{shape}" stroke="{aro}" stroke-width="3" fill="url(#cor)"/>')
    out.append(f'<circle cx="42" cy="41" r="25" fill="#102440" fill-opacity=".1" stroke="{c}" stroke-opacity=".42" stroke-width="2"/>')
    out.append(f'<path transform="translate(42 41)" d="{icones[k]}" fill="{c if k in [0,1,5] else "none"}" stroke="{c}" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>')
    out.append(texto(label,84,40,301,40,fg,-7,False))
    if sel:
        out.append('<path d="M402 32l9 9-9 9m11-18 9 9-9 9" stroke="#734615" stroke-width="4.4" fill="none" stroke-linejoin="round" stroke-linecap="round"/>')
    else:
        out.append(f'<path d="M407 35l6 6-6 6-6-6Z" fill="{c}" opacity=".66"/>')
    return svg(448,88,''.join(out),label)
botoes={'New Game':0, 'Continue Game':1, 'Delete Game':2, 'Battle Mode':3,
        'Start Slot 1':4,'Start Slot 2':4,'No Memory Card':1,
        'Continue Slot 1':4,'Continue Slot 2':4,'Erase Slot 1':2,'Erase Slot 2':2,'Press Start':5}
buf=bytearray()
def render(nome,art):
    (dest/f'{nome}.svg').write_text(art,encoding='utf8')
    data=resvg_py.svg_to_bytes(svg_string=art,skip_system_fonts=True)
    img=Image.open(io.BytesIO(data)).convert('RGBA')
    if nome in ('titulo','new-game-1','continue-game-0'):
        (root/'local/cel4'/f'{nome}.png').write_bytes(data)
    buf.extend(img.tobytes())
render('titulo',marca())
for label,k in botoes.items():
    for estado in range(3):
        render(label.lower().replace(' ','-')+'-'+str(estado),botao(label,k,estado))
assert len(buf)==4*(560*288+448*88*3*len(botoes))
(engine/'assets/menu.vet').write_bytes(buf)
print(len(buf),'bytes')

