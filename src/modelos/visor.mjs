import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import { abrir, refinar, animacao } from './malha.mjs'
import { montar } from './cena.mjs'
import { criar } from './catalogo.mjs'
import { tinta } from './cartoon.mjs'

const $ = id => document.getElementById(id)
const diretorio = JSON.parse($('dados').textContent)
const palco = $('stage')
const cena = new T.Scene(), camera = new T.OrthographicCamera(-1, 1, 1, -1, .1, 50000)
const luz = new T.DirectionalLight(0xfff3e1, 2.18)
luz.position.set(-4, 7, 5)
cena.add(new T.HemisphereLight(0xfffaff, 0xc3c8ff, 1.9), luz)
const grad = new T.DataTexture(new Uint8Array([0, 0, 18, 120, 166, 255]), 6, 1, T.RedFormat)
grad.needsUpdate = true
const materia = new T.MeshToonMaterial({ alphaTest:.45, gradientMap:grad, polygonOffset:true, polygonOffsetFactor:1, polygonOffsetUnits:1 })
const cartoon=tinta(T)
const tracos = new T.MeshBasicMaterial({ color:0x0d1a28, transparent:true, opacity:.6, wireframe:true })
tracos.visible = false
let render, modelo, clipe, esquerda, direita, rodando = true, tempo = 0, giro, elevacao, zoom
let detalhes, textura, pigmento, qtdCopias, raio, centro, anterior = 0, arraste
const contagem = n => n.toLocaleString('pt-BR') + ' triângulos'
const expandir = s => Uint8Array.from(atob(s), c => c.charCodeAt(0))
const registro = () => diretorio[$('ator').selectedIndex]
const botoes = [...document.querySelectorAll('[data-vista]')]
const asas = () => [31,96,151].includes(registro().id)
const especial = () => [38,79,158].includes(registro().id)
let solo=false, escala=false, treinador, caixaOriginal, caixaDireita, alturaComum

function lerModelo(r) {
  return abrir({...r,mmd:expandir(r.mmd),tim:expandir(r.tim)})
}
function criarTreinador() {
  const m=lerModelo(diretorio.find(r=>r.id===0))
  const inicial=animacao(m,m.clipes[0])
  m.tex.atualizar(inicial.copias.filter(c=>c[0]===0).map(c=>c.slice(1)))
  const material=materia.clone()
  material.map=new T.DataTexture(m.tex.rgba,m.tex.w,m.tex.altura)
  material.map.colorSpace=T.SRGBColorSpace
  material.map.needsUpdate=true
  const rig=montar(m.ossos,m.objetos,material,tracos)
  rig.posar(inicial.quadros[0])
  const caixa=new T.Box3().setFromObject(rig.grupo,true)
  const c=caixa.getCenter(new T.Vector3())
  rig.grupo.position.set(-c.x,-caixa.min.y,-c.z)
  cena.add(rig.grupo)
  return {...rig,dim:caixa.getSize(new T.Vector3())}
}
function enquadrar() {
  const {medida}=registro()
  let dim=caixaOriginal.getSize(new T.Vector3())
  centro=caixaOriginal.getCenter(new T.Vector3())
  direita.grupo.position.set(0,0,0)
  direita.grupo.scale.setScalar(1)
  $('esquerdo').textContent=escala?'Treinador':'Original'
  $('antes').textContent=contagem(escala?treinador.triangulos:esquerda.triangulos)
  if (escala) {
    // A altura física vem da pose inicial do MMD. Um único fator uniforme
    // compensa a nova silhueta sem redimensionar o personagem a cada quadro.
    dim=caixaDireita.getSize(dim)
    const fator=medida.altura/dim.y
    const c=caixaDireita.getCenter(new T.Vector3())
    direita.grupo.scale.setScalar(fator)
    direita.grupo.position.set(-c.x,-caixaDireita.min.y,-c.z).multiplyScalar(fator)
    dim.multiplyScalar(fator).max(treinador.dim)
    alturaComum=dim.y
    centro.set(0,alturaComum/2,0)
  }
  raio=Math.max(dim.x,dim.y,dim.z)*.62 || 1
}

function atualizarNivel() {
  const nivel = Number($('density').value)
  direita?.liberar()
  const hd=$('pintura').getAttribute('aria-pressed')==='true'
  const pacote=hd?criar(registro().id,modelo,nivel):null
  const feito=Boolean(pacote?.modo)
  const objetos=pacote?.objetos??refinar(modelo.objetos,nivel)
  detalhes=objetos.expressao
  cartoon.uniforms.sculpt.value=pacote?.modo??0
  $('material').textContent=feito?pacote.nome:''
  direita = montar(modelo.ossos, objetos, hd?cartoon:materia, tracos)
  direita.posar(animacao(modelo,modelo.clipes[0]).quadros[0])
  caixaDireita=new T.Box3().setFromObject(direita.grupo,true)
  enquadrar()
  qtdCopias=-1
  cena.add(direita.grupo)
  $('valor').textContent = feito?['1','2','3'][nivel]+'/3':(4 ** nivel) + '×'
  $('density').setAttribute('aria-valuetext', $('valor').textContent)
  $('nivel').textContent = feito?'Cartoon 3D':hd?'Cel shading':nivel?'Malha refinada':'Original'
  $('depois').textContent = contagem(direita.triangulos)
}
function marcarVista(nome) {
  for(const b of botoes) b.setAttribute('aria-pressed',String(b.dataset.vista===nome))
}
function orientar(nome) {
  const vistas={frente:[0,0],costas:[Math.PI,0],lado:[-Math.PI/2,0],
    cima:[0,Math.PI/2-1e-5],baixo:[0,-Math.PI/2+1e-5],
    livre:[asas()?-.58:especial()?-1.04:registro().id===0?-.27:-.80,.12]}
  ;[giro,elevacao]=vistas[nome]
  marcarVista(nome)
}
function centralizar() {
  orientar('livre')
  zoom=asas()?.86:especial()?1.055:1.04
}
function trocarClipe() {
  tempo = 0
  qtdCopias = -1
  const c = modelo.clipes[$('clipe').selectedIndex]
  clipe = animacao(modelo, c)
  $('info').textContent = [registro().codigo + '.MMD', modelo.ossos.length + ' ossos',
    modelo.clipes.length + ' animações', clipe.quadros.length + ' quadros'].join('  ·  ')
}
function trocarModelo() {
  const registroAtual = registro()
  modelo = lerModelo(registroAtual)
  const {referencia,medida}=registroAtual
  const link=$('referencia')
  link.hidden=!referencia
  if(referencia) {
    link.href=referencia.url
    link.textContent=referencia.tipo+' · '+referencia.jogo
  } else {
    link.removeAttribute('href')
    link.textContent=''
  }
  const percentual=medida.relativa.toLocaleString('pt-BR',{style:'percent',maximumFractionDigits:1})
  $('medida').textContent='Altura 3D original · '+percentual+' da altura do treinador'
  textura?.dispose()
  const { tex } = modelo
  textura = new T.DataTexture(tex.rgba, tex.w, tex.altura)
  textura.colorSpace = T.SRGBColorSpace
  textura.needsUpdate = true
  materia.map = textura
  pigmento?.dispose()
  pigmento = new T.DataTexture(tex.rgba, tex.w, tex.altura)
  pigmento.magFilter=T.LinearFilter
  pigmento.minFilter=T.LinearMipmapLinearFilter
  pigmento.generateMipmaps=true
  pigmento.anisotropy=4
  pigmento.needsUpdate=true
  cartoon.uniforms.skin.value=pigmento
  cartoon.uniforms.sizeTex.value.set(tex.w,tex.altura)
  esquerda?.liberar()
  esquerda = montar(modelo.ossos, modelo.objetos, materia, tracos)
  cena.add(esquerda.grupo)
  esquerda.posar(animacao(modelo,modelo.clipes[0]).quadros[0])
  caixaOriginal=new T.Box3().setFromObject(esquerda.grupo,true)
  $('clipe').replaceChildren(...modelo.clipes.map(c => new Option('Animação ' + String(c.id).padStart(2, '0'), c.id)))
  atualizarNivel()
  trocarClipe()
  centralizar()
}

function desenhar(ts) {
  const dt = Math.max(0, Math.min(.08, (ts - anterior) / 1000))
  anterior = ts
  if (rodando) tempo += dt * 20
  const { quadros, copias } = clipe
  const frame = tempo % quadros.length, i = Math.floor(frame)
  const eventos = copias.filter(c => c[0] <= i)
  if (qtdCopias !== eventos.length) {
    modelo.tex.atualizar(eventos.map(c => c.slice(1)))
    textura.needsUpdate = true
    pigmento.needsUpdate=true
    if(detalhes){
      detalhes(eventos.map(e=>e.slice(1)))
      direita.grupo.traverse(n=>{if(n.isMesh){const a=n.geometry.attributes;a.position.data.needsUpdate=true;if(a.pigment)a.pigment.needsUpdate=true}})
    }
    if(especial()) {
      const olho=eventos.filter(v=>v[3]===0).at(-1)?.[1]
      direita.piscar(olho===8264?.055:olho===6216?.58:1)
    }
    qtdCopias = eventos.length
  }
  const w = Math.floor(palco.clientWidth / (solo?1:2)), h = palco.clientHeight
  const aspecto = w / h, alto = raio * Math.max(1, 1 / aspecto) / zoom
  camera.left = -alto * aspecto
  camera.right = alto * aspecto
  camera.top = 1.086 * alto
  camera.bottom = -.914 * alto
  if(escala) {
    // Alinha o plano de apoio à linha do palco a 12% da base.
    const vertical=Math.cos(elevacao)
    camera.bottom=-(.914-.674*vertical)*alto-alturaComum*.5*vertical
    camera.top=camera.bottom+2*alto
  }
  camera.position.setFromSphericalCoords(10000, Math.PI / 2 - elevacao, giro).add(centro)
  camera.lookAt(centro)
  camera.updateProjectionMatrix()
  render.setScissorTest(true)
  for (const [lado, alvo] of [escala?treinador:esquerda, direita].entries()) {
    if(solo&&lado===0)continue
    esquerda.grupo.visible = !escala && lado === 0
    if(treinador) treinador.grupo.visible=escala && lado===0
    direita.grupo.visible = lado === 1
    if(alvo!==treinador) alvo.posar(quadros[i], quadros[(i + 1) % quadros.length], frame - i)
    render.setViewport(solo?0:w * lado, 0, w, h)
    render.setScissor(solo?0:w * lado, 0, w, h)
    render.render(cena, camera)
  }
  requestAnimationFrame(desenhar)
}
function redimensionar() {
  render.setSize(palco.clientWidth, palco.clientHeight, false)
}
function alternar() {
  rodando = !rodando
  $('play').textContent = rodando ? 'Pausar' : 'Reproduzir'
}
function iniciar() {
  render = new T.WebGLRenderer({ antialias:true, alpha:true })
  render.setPixelRatio(Math.min(devicePixelRatio, 2))
  palco.appendChild(render.domElement)
  redimensionar()
  new ResizeObserver(redimensionar).observe(palco)
  const opcoes = diretorio.map(a => new Option((a.id===149?'MetalMamemon':a.nome) + ' · ' + String(a.id).padStart(3, '0'), a.id))
  $('ator').replaceChildren(...opcoes)
  const hash=typeof location==='undefined'?'':location.hash.toLowerCase()
  const inicial=diretorio.find(d=>String(d.id)===hash.slice(1)||d.nome.toLowerCase()===hash.slice(1))
  $('ator').value = String(inicial?.id??38)
  for(const b of botoes) b.onclick=()=>orientar(b.dataset.vista)
  $('solo').onclick=()=>{
    if(escala)$('escala').onclick()
    solo=!solo
    $('solo').textContent=solo?'Comparar':'Só o novo'
    $('solo').setAttribute('aria-pressed',String(solo))
    palco.classList.toggle('solo',solo)
  }
  $('escala').onclick=()=>{
    if(solo)$('solo').onclick()
    escala=!escala
    treinador??=criarTreinador()
    $('escala').setAttribute('aria-pressed',String(escala))
    palco.classList.toggle('scale',escala)
    enquadrar()
  }
  $('pintura').setAttribute('aria-pressed','true')
  $('pintura').onclick=()=>{
    const ativo=$('pintura').getAttribute('aria-pressed')!=='true'
    $('pintura').setAttribute('aria-pressed',String(ativo))
    $('pintura').textContent=ativo?'Cartoon 3D ligado':'Cartoon 3D desligado'
    atualizarNivel()
  }
  trocarModelo()
  $('ator').onchange = ()=>{
    trocarModelo()
    if(typeof history!=='undefined')history.replaceState(null,'','#'+registro().id)
  }
  $('clipe').onchange = trocarClipe
  $('play').onclick = alternar
  $('density').oninput = atualizarNivel
  $('reset').onclick = centralizar
  $('wire').onclick = () => {
    tracos.visible = !tracos.visible
    $('wire').setAttribute('aria-pressed', String(tracos.visible))
    $('wire').textContent = tracos.visible ? 'Ocultar malha' : 'Ver malha'
  }
  palco.onpointerdown = e => {
    arraste = [e.clientX, e.clientY, giro, elevacao]
    palco.setPointerCapture(e.pointerId)
  }
  palco.onpointermove = e => {
    if (!arraste) return
    marcarVista('livre')
    giro = arraste[2] - .009 * (e.clientX - arraste[0])
    elevacao = T.MathUtils.clamp(arraste[3] + .008 * (e.clientY - arraste[1]), -1.36, 1.36)
  }
  palco.onlostpointercapture = () => { arraste = null }
  palco.onwheel = e => {
    e.preventDefault()
    zoom = T.MathUtils.clamp(zoom * Math.exp(-e.deltaY * .0012), .4, 3)
  }
  window.addEventListener('keydown', e => {
    if(['ArrowLeft','ArrowRight'].includes(e.code)&&!['INPUT','SELECT'].includes(e.target.tagName)){
      e.preventDefault()
      const sel=$('ator')
      sel.selectedIndex=(sel.selectedIndex+diretorio.length+(e.code==='ArrowRight'?1:-1))%diretorio.length
      sel.onchange()
    }
    if (e.code === 'Space' && e.target === document.body) {
      e.preventDefault()
      alternar()
    }
  })
  requestAnimationFrame(desenhar)
}
try { iniciar() } catch (err) {
  $('erro').textContent = 'O visor não iniciou. Verifique se o navegador tem WebGL 2 ativo. ' + err.message
  console.error(err)
}
