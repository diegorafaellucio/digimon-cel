// Testes da página empacotada, sem janela. Somente o dispositivo WebGL é simulado.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { inflateSync } from 'node:zlib'
import { runInNewContext } from 'node:vm'
import { resolve } from 'node:path'
import { base } from '../modelos/disco.mjs'
import { abrir, animacao, refinar } from '../modelos/malha.mjs'

const html = readFileSync(resolve(base, 'Estudo.html'), 'utf8')
const nos = Object.fromEntries(Array.from(html.matchAll(/id="(\w+)"/g), ([, id]) => [id, {
  id, textContent:'', clientWidth:1300, clientHeight:620, selectedIndex:0,
  replaceChildren(...items){ this.items=items; this.selectedIndex=0 },
  set value(v){
    this.text=String(v)
    if (this.items) this.selectedIndex=this.items.findIndex(x=>String(x.value)===this.text)
  },
  get value(){ return this.text },
  getAttribute(k){return this[k]},setAttribute(k,v){this[k]=v},removeAttribute(k){delete this[k]},
  classList:{toggle(k,v){this[k]=v}}, appendChild(){}, setPointerCapture(){}
}]))
const botoes=Array.from(html.matchAll(/data-vista="(\w+)"/g),([,vista])=>({
  dataset:{vista},setAttribute(k,v){this[k]=v}
}))
assert.deepEqual(botoes.map(b=>b.dataset.vista).sort(),['baixo','cima','costas','frente','lado','livre'])
nos.density.value=2
nos.dados.textContent=html.split('type="application/json">')[1].split('</script>')[0]
let proximo, vistas=[]
class Captura {
  setPixelRatio(){} setSize(){} setScissorTest(){} setViewport(){} setScissor(){}
  render(cena,camera){
    const objetos=[]
    cena.updateMatrixWorld()
    camera.updateMatrixWorld()
    cena.traverseVisible(no=>{
      if(no.isMesh && no.material.visible){
        assert(no.matrixWorld.elements.every(Number.isFinite))
        objetos.push(no)
      }
    })
    assert(objetos.length>0)
    const solidos=objetos.filter(o=>!o.material.wireframe)
    let minY=Infinity,maxY=-Infinity
    if(nos.stage.classList.scale) for(const o of solidos) {
      const e=o.matrixWorld.elements,p=o.geometry.getAttribute('position')
      for(let j=0;j<p.count;j++) {
        const y=e[1]*p.getX(j)+e[5]*p.getY(j)+e[9]*p.getZ(j)+e[13]
        minY=Math.min(minY,y)
        maxY=Math.max(maxY,y)
      }
    }
    vistas.push({tri:solidos.reduce((s,o)=>s+o.geometry.index.count/3,0), grades:objetos.length-solidos.length,
                 camera:camera.matrixWorld.elements.join('/'), zoom:camera.top, minY,maxY,
                 pose:solidos.map(o=>o.matrixWorld.elements.join('/')).join(' ')})
  }
}
const code=html.split('<script>')[1].split('</script>')[0]
  .replace(/new [\w$]+\(\{antialias:!0,alpha:!0\}\)/, 'new Captura()')
assert(code.includes('new Captura()'))
runInNewContext(code, {
  Captura, atob, console, AbortController, devicePixelRatio:1, requestAnimationFrame(f){proximo=f},
  document:{getElementById:id=>nos[id],querySelectorAll:()=>botoes}, window:{addEventListener(){}},
  ResizeObserver:class{observe(){}}, Option:class{constructor(text,value){this.text=text;this.value=value}}
}, {timeout:5000})
assert.equal(nos.erro.textContent,'')
assert.equal(nos.ator.items.length,178)
assert.equal(nos.ator.value,'38')
assert.equal(nos.clipe.items.length,48)
const catalogo=JSON.parse(nos.dados.textContent)
function verificarEscala(id){
  for(const [lado,ator] of [0,id].entries()) {
    const {minY,maxY}=vistas[lado]
    assert(Math.abs(minY)<.01,'A pose inicial deve tocar o chão')
    const {medida}=catalogo.find(e=>e.id===ator)
    assert(Math.abs(maxY-minY-medida.altura)<.01,'A altura deve corresponder ao MMD')
  }
}
for (const id of [38,79,158]) {
  nos.ator.value=id
  nos.ator.onchange()
  const entrada=catalogo.find(e=>e.id===id)
  assert.equal(nos.referencia.href,entrada.referencia.url)
  assert(nos.referencia.textContent.includes(entrada.referencia.tipo))
  assert(nos.medida.textContent.includes('111,6%'))
  vistas=[]
  proximo(0)
  assert.equal(vistas[0].tri,630)
  assert(vistas[1].tri>10080)
  assert.equal(nos.nivel.textContent,'Cartoon 3D')
  nos.escala.onclick()
  vistas=[]
  proximo(0)
  verificarEscala(id)
  nos.escala.onclick()
}
nos.pintura.onclick()
vistas=[]
proximo(0)
assert.equal(vistas[1].tri,10080)
nos.pintura.onclick()
nos.ator.value='3'
nos.ator.onchange()
assert.equal(nos.clipe.items.length,44)
let tempo=0
// Clipes, câmera e escala com a escultura nova e a malha antiga desligada.
vistas=[]
proximo(0)
assert.equal(nos.nivel.textContent,'Cartoon 3D')
assert(vistas[1].tri>690*64)
const tri4=vistas[1].tri
nos.origem.onclick()
vistas=[]
proximo(0)
assert.equal(nos.esquerdo.textContent,'Versão 3')
assert.equal(vistas[0].tri,690*64)
assert.equal(vistas[1].tri,tri4)
assert.equal(vistas[0].camera,vistas[1].camera)
nos.origem.onclick()
nos.escala.onclick()
vistas=[]
proximo(0)
verificarEscala(3)
nos.escala.onclick()
// Confere também o fluxo legado do botão, sem depender da escultura.
nos.pintura.onclick()
function quadro(n,mult) {
  vistas=[]
  proximo(tempo+=50)
  assert.equal(vistas.length,2)
  assert.equal(vistas[0].tri,n)
  assert.equal(vistas[1].tri,n*mult)
  assert.equal(vistas[0].camera,vistas[1].camera)
  assert.equal(vistas[0].pose,vistas[1].pose)
  return vistas[0]
}
const a=quadro(690,16)
const angulos=new Set()
for(const btn of botoes) {
  btn.onclick()
  assert.deepEqual(botoes.filter(b=>b['aria-pressed']==='true'),[btn])
  angulos.add(quadro(690,16).camera)
}
assert.equal(angulos.size,6)
nos.reset.onclick()
nos.escala.onclick()
assert.equal(nos.stage.classList.scale,true)
assert.equal(nos.esquerdo.textContent,'Treinador')
assert(nos.medida.textContent.includes('75,8%'))
vistas=[]
proximo(tempo)
assert.equal(vistas[0].tri,494)
assert.equal(vistas[1].tri,690*16)
assert.equal(vistas[0].camera,vistas[1].camera)
assert.equal(vistas[0].zoom,vistas[1].zoom)
nos.clipe.onchange()
vistas=[]
proximo(tempo)
verificarEscala(3)
nos.escala.onclick()
assert.equal(nos.esquerdo.textContent,'Original')
quadro(690,16)
assert.notEqual(a.pose,quadro(690,16).pose)
nos.play.onclick()
const b=quadro(690,16)
assert.equal(b.pose,quadro(690,16).pose)
nos.density.value=1
nos.density.oninput()
nos.wire.onclick()
assert(quadro(690,4).grades>0)
nos.stage.onpointerdown({clientX:10,clientY:10,pointerId:1})
nos.stage.onpointermove({clientX:170,clientY:120})
nos.stage.onlostpointercapture()
assert.notEqual(quadro(690,4).camera,b.camera)
nos.stage.onwheel({preventDefault(){},deltaY:-256})
assert(quadro(690,4).zoom<b.zoom)
nos.reset.onclick()
assert.equal(quadro(690,4).camera,b.camera)
nos.density.value=0
nos.density.oninput()
nos.ator.value='0'
nos.ator.onchange()
assert.equal(nos.referencia.hidden,true)
assert.equal(nos.referencia.href,undefined)
assert.equal(nos.clipe.items.length,39)
quadro(494,1)
nos.clipe.selectedIndex=1
nos.clipe.onchange()
nos.play.onclick()
quadro(494,1)
nos.pintura.onclick()
nos.solo.onclick()
assert.equal(nos.stage.classList.solo,true)
vistas=[]
proximo(tempo+=50)
assert.equal(vistas.length,1)
nos.escala.onclick()
assert.equal(nos.stage.classList.solo,false)
assert.equal(nos.stage.classList.scale,true)
nos.escala.onclick()
nos.density.value=2
nos.density.oninput()
assert.equal(typeof nos.camada.onchange,'function')
for(const n of [1,2,3,4,0]){
  nos.camada.value=n
  nos.camada.onchange()
  vistas=[]
  proximo(tempo+=50)
  assert.equal(vistas.length,2)
}
nos.pausa0.onclick()
let especiais=0
for(const e of catalogo) {
  nos.ator.value=e.id
  nos.ator.onchange()
  vistas=[]
  proximo(tempo+=50)
  const [orig,novo]=vistas
  assert(orig.tri>0 && novo.tri>0)
  assert.equal(orig.camera,novo.camera)
  if([0,116,118].includes(e.id))continue
  assert.equal(nos.nivel.textContent,'Cartoon 3D',e.nome)
  assert(novo.tri>orig.tri, e.nome)
  assert(nos.material.textContent)
  especiais++
}
assert.equal(especiais,175)
nos.ator.value='3'
nos.ator.onchange()
nos.origem.onclick()
const visitados=new Set()
for(const e of catalogo.filter(d=>d.nota)){
  nos.avancar.onclick()
  vistas=[]
  proximo(tempo+=50)
  const selecionado=catalogo[nos.ator.selectedIndex]
  assert(selecionado.nota)
  assert.equal(vistas[0].tri,selecionado.analise.antes)
  assert.equal(vistas[1].tri,selecionado.analise.agora)
  visitados.add(selecionado.id)
}
assert.equal(visitados.size,catalogo.filter(d=>d.nota).length)
console.log(visitados.size+' pares do estudo comparados com a versão 3')
console.log('Cartoon 3D ativo em '+especiais+' registros.')
const resumo=JSON.parse(readFileSync(resolve(base,'local/modelos/resumo.json')))
assert.equal(catalogo.length,resumo.length)
for(const id of [0,3,5,12,17,20,22,31]) {
  const f=catalogo.find(e=>e.id===id)
  const modelo=abrir({...f,tim:Buffer.from(f.tim,'base64'),mmd:Buffer.from(f.mmd,'base64')})
  const arquivo=JSON.parse(inflateSync(readFileSync(resolve(base,'local/modelos',f.codigo+'.json.deflate'))))
  assert.deepEqual(arquivo.esqueleto,modelo.ossos)
  assert.equal(arquivo.animacao.quadros.length,animacao(modelo,modelo.clipes[0]).quadros.length)
  const malha=refinar(modelo.objetos,2)
  let curvos=0
  for (const [j,obj] of modelo.objetos.entries()) {
    assert.equal(Buffer.from(arquivo.objetos[j].indices_u16,'base64').length,obj.length*16*6)
    const arestas=new Map()
    for (const [i,face] of obj.entries()) for(const [x,y,k,l] of [[0,1,1,1],[1,2,6,2],[2,0,2,2]]) {
      const p=face[x],q=face[y]
      const ponto=malha[j][i*16+k][l]
      const chave=[p.slice(0,3).join(','),q.slice(0,3).join(',')].sort().join('|')
      const novo=ponto.slice(0,3).join(',')
      if(arestas.has(chave))assert.equal(arestas.get(chave),novo)
      arestas.set(chave,novo)
      if(ponto.slice(0,3).some((v,d)=>Math.abs(v-(p[d]+q[d])/2)>1e-4))curvos++
      for(const d of [6,7]) assert(Math.abs(ponto[d]-(p[d]+q[d])/2)<1e-6)
    }
  }
  assert(curvos>0)
}
console.log('Visor OK. 178 modelos, oito malhas de amostra, arestas, texturas, poses e controles verificados.')
