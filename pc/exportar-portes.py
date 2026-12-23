"""Relaciona as categorias de porte da wiki e os modelos da versão de PC.
Usa só fatos públicos da tabela HTML e campos da cópia local de Digimon World.
"""
import json, re, html, unicodedata, sys, urllib.request
from pathlib import Path
base = Path(__file__).resolve().parent
site = 'https://digimon-story.mtwildwood.net'
fonte = site + '/guide/traits/'
arquivo = base.parent/'local/pc/portes/traits.html'
if not arquivo.exists() or '--atualizar' in sys.argv:
    arquivo.parent.mkdir(parents=True, exist_ok=True)
    with urllib.request.urlopen(fonte,timeout=25) as resposta:
        arquivo.write_bytes(resposta.read())
doc = arquivo.read_text(encoding='utf8')
def chave(s):
    return re.sub('[^a-z0-9]', '', unicodedata.normalize('NFKD',s).lower())
nomes={}
for tag in re.findall(r'<a class="card" [^>]*>',doc):
    attrs=dict(re.findall(r'([\w-]+)="([^"]*)"',tag))
    porte=attrs.get('data-f-trait','')
    if porte not in ('Small','Medium','Large'): continue
    s=html.unescape(attrs['data-sort-name'])
    nomes[chave(s)]=(s,porte,attrs['href'])
assert len(nomes)>400
atores = [(int(c),nome) for c,nome in (linha.split('|') for linha in (base/'recursos/atores/lista.txt').read_text(encoding='utf-8-sig').splitlines())]
# Grafias de localização diferentes. Espécies sem correspondência não herdam
# o porte de outra só por compartilharem esqueleto ou cor.
equivalentes = {'H-Kabuterimon':'HerculesKabuterimon','Panjyamon':'IceLeomon',
 'Goburimon':'Goblimon','SnowGoburimon':'SnowGoblimon','Sharmamon':'Shamamon'}
banco = json.loads((base/'recursos/dados/compendio.json').read_text(encoding='utf-8-sig'))['especies']
out = base/'recursos/dados/portes.tsv'
linhas=[]
for i,n in atores:
    nome,porte,url = nomes.get(chave(equivalentes.get(n,n)),('','',''))
    e=banco[i]
    peso=(e.get('cuidados') or {}).get('peso',0)
    linhas.append(f"{i}\t{n}\t{nome}\t{porte}\t{peso}\t{e['raio']}\t{e['altura']}\t{site+url if url else ''}")
out.write_text('id\tmodelo\twiki\tporte\tpeso_base_disco\traio_disco\taltura_disco\tfonte_porte\n'+'\n'.join(linhas)+'\n',encoding='utf-8')
from collections import Counter
print(len(linhas)-1,'modelos de Digimon',Counter(l.split('\t')[3] or 'sem porte' for l in linhas[1:]))
print('pesos do disco:',sum(int(l.split('\t')[4])>0 for l in linhas[1:]))
