import {base} from '../modelos/disco.mjs'
import {notas} from './notas.mjs'
import {build} from '../../local/vale-do-vento/node_modules/esbuild/lib/main.js'
import {resolve} from 'node:path'
import {readFileSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const ler=f=>readFileSync(resolve(base,f),'utf8').replace(/^\uFEFF/,'')
const studio=resolve(base,'src/estudo')
const diretorio=JSON.parse(ler('Modelos.html').split('type="application/json">')[1].split('</script>')[0])
const referencias=JSON.parse(ler('src/estudo/referencias.json'))
const diag=JSON.parse(ler('local/modelos/diagnostico.json'))
const novo=JSON.parse(ler('local/modelos/diagnostico4.json'))
assert.equal(novo.length,175)
for(const d of diretorio){
    const a=diag.find(o=>o.id===d.id)
    const b=novo.find(o=>o.id===d.id)
    if(!a)continue
    d.referencia=referencias[d.id]
    d.nota=notas.get(d.id)
    d.analise={antes:a.triangulos,agora:b.triangulos,normais:a.normaisInvalidas,uv:a.areaUvLinhaPct,inclinacao:b.areaInvertidaPct,
      clipe:b.clipeCritico,quadro:b.quadroCritico,materiais:b.materiais.filter(x=>!x.includes('Pintura')).join(', ')}
    assert(b.indicesInvalidos===0&&b.naoFinitos===0&&b.normaisInvalidas===0)
}
const painel=`
<section class="insp">
  <button id="origem" aria-pressed="false">Comparar com a versão 3</button>
  <button id="avancar">Próximo redesenhado →</button>
  <label for="camada">Inspeção</label>
  <select id="camada">
    <option value="0">Cor e luz</option><option value="1">Cor sem luz</option>
    <option value="2">Normais</option><option value="3">Volumes</option>
    <option value="4">Grade UV</option>
  </select>
  <button id="pausa0">Pose inicial</button>
  <span id="relato"></span>
</section>
<details><summary>O que observar</summary><p id="parecer"></p>
<p>Use as cinco vistas e abra a referência para conferir a silhueta. Em Volumes, ligue Ver malha para inspecionar as faces. Em Grade UV, os quadrados mostram a distribuição do desenho e o roxo indica pintura aplicada diretamente na geometria.</p>
<p>À esquerda, escolha o original do PS1 ou a versão 3. À direita fica a proposta da versão 4. <a href="Revisao.html">Ver as 175 fichas</a></p></details>`
let html=ler('src/modelos/visor.html').replaceAll('Modelos 3D','Estudo das malhas').replace('Digimon World Cel</small>','Digimon World Cel · Estudo 4</small>')
.replace('</style>',`.insp{display:flex;gap:12px;align-items:center;flex-wrap:wrap;padding:14px 0;border-top:1px solid #284156}
.insp label,summary{font-weight:700;color:var(--teal)}summary{cursor:pointer}
.insp select{width:160px}
#relato{font-size:14px;color:#b5d2e4}details p{max-width:94ch;color:#d3e7f3}
#stage{height:clamp(342px,calc(100svh - 425px),890px)}</style>`)
.replace('<footer>',painel+'<footer>')
const extra=`
import {criar as criarV3} from '../modelos/catalogo.mjs'
import {tinta as tintaV3} from '../modelos/cartoon.mjs'
const anterior3=tintaV3(T)
let usarV3=false, olhosV3
function trocarBase(){
  esquerda?.liberar()
  const pacote=usarV3?criarV3(registro().id,modelo,Number($('density').value)):null
  const lista=pacote?.objetos??modelo.objetos
  olhosV3=lista.expressao
  anterior3.uniforms.skin.value=pigmento
  anterior3.uniforms.sizeTex.value.set(modelo.tex.w,modelo.tex.altura)
  anterior3.uniforms.sculpt.value=pacote?.modo??0
  esquerda=montar(modelo.ossos,lista,usarV3?anterior3:materia,tracos)
  cena.add(esquerda.grupo)
  esquerda.posar(animacao(modelo,modelo.clipes[0]).quadros[0])
  caixaOriginal=new T.Box3().setFromObject(esquerda.grupo,true)
  qtdCopias=-1
}
$('origem').onclick=()=>{
  if(escala)$('escala').onclick()
  if(solo)$('solo').onclick()
  usarV3=!usarV3
  $('origem').setAttribute('aria-pressed',String(usarV3))
  $('origem').textContent=usarV3?'Comparar com o PS1':'Comparar com a versão 3'
  trocarBase()
  enquadrar()
}
$('avancar').onclick=()=>{
  const sel=$('ator')
  for(let i=1;i<=diretorio.length;i++){
    const j=(sel.selectedIndex+i)%diretorio.length
    if(diretorio[j].nota){sel.selectedIndex=j;sel.onchange();break}
  }
}
function diagnostico(){
  const d=registro(),a=d.analise
  if(!a){$('relato').textContent='Personagem de apoio';$('parecer').textContent='';return}
  const fmt=n=>n.toLocaleString('pt-BR')
  $('relato').textContent='Detalhe 3/3 · Versão 3 com '+fmt(a.antes)+' triângulos · Estudo com '+fmt(a.agora)+' · '+fmt(a.normais)+' normais corrigidas'
  $('parecer').textContent=(d.nota?d.nota+' ':
   'Compare o perfil e a implantação dos olhos, a união das peças e as mudanças de material nas articulações. ')+
   'Na versão 3, '+a.uv.toFixed(2).replace(".",",")+'% da superfície usa textura reduzida a uma linha. Esse mapeamento pode ser intencional. '+(a.materiais?'Materiais identificados incluem '+a.materiais.toLowerCase()+'.':'A cor foi aplicada diretamente aos vértices.')+
   (a.clipe>=0?' Confira também a animação '+a.clipe+' perto do quadro '+a.quadro+'.':'')
}
$('camada').onchange=()=>{
  if($('pintura').getAttribute('aria-pressed')!=='true')$('pintura').onclick()
  cartoon.uniforms.inspecao.value=Number($('camada').value)
}
$('pausa0').onclick=()=>{
  if(rodando)alternar()
  $('clipe').selectedIndex=0
  trocarClipe()
}
`
const contents=ler('src/modelos/visor.mjs').replaceAll("from './","from '../modelos/").replace('../modelos/catalogo.mjs','./geometria.mjs').replace('../modelos/cartoon.mjs','./cor.mjs')
.replace('function iniciar() {',extra+'\nfunction iniciar() {')
.replace(/  esquerda\?\.liberar\(\)\s+esquerda = montar\(modelo\.ossos, modelo\.objetos, materia, tracos\)[\s\S]*?(?=  \$\('clipe'\)\.replaceChildren)/,'  trocarBase()\n')
.replace("escala?'Treinador':'Original'","escala?'Treinador':usarV3?'Versão 3':'Original'")
.replace("if(detalhes){",`if(usarV3 && olhosV3){
      olhosV3(eventos.map(e=>e.slice(1)))
      esquerda.grupo.traverse(n=>{if(n.isMesh){const a=n.geometry.attributes;a.position.data.needsUpdate=true;if(a.pigment)a.pigment.needsUpdate=true}})
    }
    if(detalhes){`)
.replace("direita.piscar(olho", "if(usarV3)esquerda.piscar(olho===8264?.055:olho===6216?.58:1);direita.piscar(olho")
.replace("$('density').oninput = atualizarNivel", "$('density').oninput = ()=>{if(usarV3)trocarBase();atualizarNivel()}")
.replace("const registroAtual = registro()","const registroAtual = registro(); diagnostico()")
.replace('inicial?.id??38',"inicial?.id??(typeof location==='undefined'?38:5)")
const result=await build({stdin:{contents,resolveDir:studio},bundle:true,write:false,minify:true,format:'iife'})
html=html.replace('__DADOS__',()=>JSON.stringify(diretorio).replaceAll('<','\\u003c')).replace('__SCRIPT__',()=> '/*'+ler('local/vale-do-vento/node_modules/three/LICENSE')+'*/\n'+result.outputFiles[0].text.replaceAll('</script>', '<\\/script>'))
writeFileSync(resolve(base,'Estudo.html'),html)
console.log('Estudo montado.',novo.length)

