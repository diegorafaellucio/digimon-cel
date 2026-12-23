import {notas} from './notas.mjs'
import {base} from '../modelos/disco.mjs'
import {readFileSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const ler=f=>JSON.parse(readFileSync(resolve(base,f),'utf8').replace(/^\uFEFF/,''))
const dados=ler('local/modelos/diagnostico4.json')
const anterior=ler('local/modelos/diagnostico.json')
const refs=ler('src/estudo/referencias.json')
const nt=n=>n.toLocaleString('pt-BR',{maximumFractionDigits:2})
const pt=n=>nt(n)+'%'
const esc=s=>s.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;')
const registros=dados.map((q,i)=>{
  const d=anterior.find(p=>p.id===q.id)
  const ref=refs[q.id]
  assert(ref&&d)
  const nome=q.id===149?'MetalMamemon':q.nome
  const t=ref.jogo.includes('Time Stranger')
  const especiais={
    3:'Mantida a anatomia escolhida para Agumon. A íris e os reflexos seguem os eventos de expressão.',
    5:'Chifres mais escuros e curvos, narinas, dentes ligados ao maxilar, garras e cauda mais longa com nova inclinação na raiz.',
    17:'Confira a continuidade do desenho ventral durante a rotação do tronco e a cor do focinho na troca de expressão.',
    31:'Verifique a continuidade do lado interno das orelhas em voo e a sombra na inserção da asa.',
    38:'Referência de acabamento aprovada. A pelagem acompanha o dorso e a mandíbula.',
    79:'Variante com bigodes em espiral, olhos vermelhos e broca violeta. Sem equivalência direta confirmada no índice da wiki.',
    108:'O desenho do jogo de PS1 corresponde a Golemon (PS). A referência separada evita confundir com a espécie mais recente.',
    149:'A entrada no disco se chama MetalGreymon. Foi associada a MetalMamemon pela correspondência da textura e da malha com o registro 027.'
  }
  const desc=notas.get(q.id)||especiais[q.id]||([129,178].includes(q.id)?especiais[5]:[12,136,179].includes(q.id)?'O disco usa a variante azul de MetalGreymon. Confira as transições entre a carapaça, o metal e a asa.':
    q.areaUvLinhaPct>1?'Revise as faixas estreitas de cor, sobretudo junto à articulação. Uma linha da textura pode se estender por uma face inteira.':
    q.areaInvertidaPct>3?'Confira a orientação das superfícies nas vistas superior e inferior. Faces de dupla camada podem explicar parte da inversão.':
    q.materiais.includes('Pelagem')?'Confira a raiz das mechas no contorno e no pescoço durante as mudanças de pose.':
    q.materiais.includes('Metal')?'Confira juntas e reflexos nas transições entre pele e metal, inclusive na vista de costas.':
    q.materiais.includes('Plumas')?'Inspecione o encontro das penas com a asa aberta, de cima e por baixo.':
    'Confira a linha do dorso, o apoio dos pés e a junção das peças nas vistas de frente e de perfil.')
  const lote=i-i%5
  if(i%5===0){
    const arquivo=readFileSync(resolve(base,'previas/estudo/'+lote+'.png'))
    assert.equal(arquivo.readUInt32BE(16),6*207)
    assert.equal(arquivo.readUInt32BE(20),5*207)
  }
  const angulos=['Frente','Perfil','Costas','Cima','Baixo','Três quartos']
  const imagens=angulos.map((v,j)=>`<figure><i role="img" aria-label="${nome} · ${v}" style="background-image:url(previas/estudo/${lote}.png);background-position:${j*20}% ${i%5*25}%"></i><figcaption>${v}</figcaption></figure>`).join('')
  return `<article id="m${q.id}" data-nome="${esc(nome.toLowerCase()+' '+q.codigo.toLowerCase()+' '+String(q.id).padStart(3,'0')+' '+ref.tipo.toLowerCase())}" data-cat="${notas.has(q.id)?'manual':'pendente'} ${t?'wiki':'extra'} ${d.normaisInvalidas?'normal':''} ${q.modo===1?'escultura':''} ${q.areaUvLinhaPct>1?'uv':''}">
<header><h2><small>${String(q.id).padStart(3,'0')}</small> ${nome}</h2><nav><a target="_blank" rel="noopener noreferrer" href="${esc(ref.url)}">${t?'Time Stranger':ref.jogo} ↗</a><a href="Modelos.html#${q.id}">Versão 3</a><a class="novo" href="Estudo.html#${q.id}">Abrir estudo 3D</a></nav></header>
<section>${imagens}</section>
<p>${notas.has(q.id)?'<strong style="color:var(--c)">Redesenhado · </strong>':''}${desc}</p><div class="numeros">${q.codigo} · ${nt(q.triangulos)} triângulos · ${q.ossos} ossos · ${q.clipes} animações · ${nt(q.poses)} poses testadas</div>
<details><summary>Geometria e materiais</summary>
<p>${esc(q.materiais.join(' · '))}</p>
<p>Triângulos no PS1, na versão 3 e no estudo em detalhe máximo &nbsp; ${nt(q.originais)} → ${nt(d.triangulos)} → ${nt(q.triangulos)}.</p>
<p>Normais com comprimento irregular &nbsp; ${nt(d.normaisInvalidas)} → ${nt(q.normaisInvalidas)}. Triângulos sem área &nbsp; ${nt(d.degenerados)} → ${nt(q.degenerados)}.</p>
<p>Superfície com UV reduzida a uma linha &nbsp; ${pt(q.areaUvLinhaPct)}. Cor de um só ponto &nbsp; ${pt(q.areaUvPontoPct)}. Área com normais opostas &nbsp; ${pt(q.areaInvertidaPct)}.</p>
<p>${q.clipeCritico>=0?'Maior aumento da distância entre as caixas das peças na animação '+q.clipeCritico+', quadro '+q.quadroCritico+' ('+pt(q.aberturaPct)+' da altura).':'Sem aumento de distância identificado entre as caixas das peças.'} O teste usa as caixas da pose e serve para orientar a inspeção.</p>
<p>${esc(ref.tipo)} · ${esc(ref.jogo)}</p></details></article>`
})
const cab=`<!doctype html><html lang="pt-BR"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Digimon World Cel • Revisão 3D</title>
<style>
:root{font:15px/1.5 system-ui,sans-serif;color-scheme:dark;background:#081222;color:#eef7ff;--l:#29415b;--c:#80f5dc}body{margin:0 auto;width:min(1320px,94%);padding:32px 0}
header,nav,.numeros,.busca{display:flex;align-items:center;gap:14px;flex-wrap:wrap}
header{justify-content:space-between}h1,h2{margin:0;letter-spacing:-.035em}h1{font-size:clamp(28px,4vw,44px)}
small{color:var(--c);letter-spacing:.08em;font-size:14px;margin-right:10px}a{color:var(--c);text-decoration:none}
a:hover{text-decoration:underline}button,select,input,.novo{background:#192e46;color:inherit;padding:10px 13px;border:1px solid #45607a;border-radius:9px;font:inherit}
.novo{font-weight:650;background:#124048;color:var(--c)}input{width:min(310px,80vw)}
p{max-width:102ch}figcaption,.numeros,p,output{color:#b5cde1}article{content-visibility:auto;contain-intrinsic-size:auto 420px;padding:20px 21px;margin:16px 0;background:#102038;border-radius:15px;border:1px solid var(--l);scroll-margin-top:95px}
details{border-top:1px solid var(--l);margin-top:15px;padding-top:13px}
summary{color:var(--c);cursor:pointer}
section{display:grid;grid-template-columns:repeat(6,1fr);gap:1px;background:var(--l);border-radius:11px;margin-top:18px;overflow:hidden}
figure{margin:0;text-align:center;background:#162635}i{display:block;aspect-ratio:1;background-size:600% 500%}figcaption{padding:6px 0 9px;font-size:13px}
.busca{position:sticky;top:0;z-index:1;background:#081222f8;padding:12px 0;border-bottom:1px solid var(--l)}
output{margin-left:auto}
@media(max-width:820px){section{grid-template-columns:repeat(3,1fr)}.busca{position:static}article{padding:14px}nav{font-size:14px}}
@media(max-width:480px){section{grid-template-columns:repeat(2,1fr)}}
</style>
<small>DIGIMON WORLD CEL / ARTE 3D</small>
<header><h1>Revisão dos modelos</h1><nav><a href="Catalogo.html">Catálogo</a><a href="Estudo.html#5">Greymon no visor</a></nav></header>
<p><strong>${notas.size} de ${dados.length} registros com redesenho individual na versão 4.</strong> Faltam ${dados.length-notas.size} (${nt(100-100*notas.size/dados.length)}%). O total inclui variantes. Cada ficha mostra seis ângulos. As imagens usam a pose inicial em detalhe médio. Os números de geometria consideram o detalhe máximo. A versão 3 permanece separada do estudo.</p>
<p>135 registros com correspondência no <a href="https://digimon-story.mtwildwood.net/digimon/stats/">índice de Time Stranger</a> e 40 com referência alternativa. As métricas indicam o que inspecionar. Uma textura plana ou uma face sem área pode ser intencional.</p>
<div class="busca"><input type="search" id="busca" placeholder="Nome, código ou número" aria-label="Buscar"><select id="filtro" aria-label="Filtro">
<option value="">Todos os registros</option><option value="manual">Redesenhados na versão 4</option><option value="pendente">Aguardando redesenho</option><option value="wiki">Time Stranger</option><option value="extra">Referência alternativa</option>
<option value="escultura">Escultura própria na v3</option><option value="normal">Normais corrigidas</option><option value="uv">UV em linha acima de 1%</option></select>
<output id="total"></output></div><main>`
const fim=`</main><script>
const q=document.querySelector('#busca'), f=document.querySelector('#filtro'), lista=document.querySelectorAll('article')
function filtrar(){
  let n=0
  for(const el of lista){
    el.hidden=!el.dataset.nome.includes(q.value.toLowerCase().trim())||!!f.value&&!el.dataset.cat.split(' ').includes(f.value)
    if(!el.hidden)n++
  }
  document.querySelector('#total').textContent=n+' de '+lista.length
}
if(typeof location!=='undefined'&&location.hash==='#novos')f.value='manual'
q.oninput=f.onchange=window.onpageshow=filtrar
filtrar()
</script></html>`
assert.equal(registros.length,175)
writeFileSync(resolve(base,'Revisao.html'),cab+registros.join('\n')+fim)
console.log('175 fichas · 1050 vistas · 35 folhas verificadas')

