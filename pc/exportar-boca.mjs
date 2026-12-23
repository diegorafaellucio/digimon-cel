// node pc/exportar-boca.mjs [--verificar]
// Spit Fire de Agumon, instante de criação da chama (11). Para cada
// yaw de 0 a 4095: três i16 little-endian X, Y, Z relativos aos pés em
// eixos do mapa. Somar à posição do autor, sem girar outra vez.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {base,lerDisco} from '../src/modelos/disco.mjs'
import {abrir,animacao} from '../src/modelos/malha.mjs'

const dados = resolve(base,'pc/recursos/dados')
const destino = resolve(dados,'boca-agumon.bin')
const json = nome => JSON.parse(readFileSync(resolve(dados,nome),'utf8'))
const angulos = readFileSync(resolve(dados,'angulos-reacao.bin'))
assert.equal(angulos.length,17408)
const reg = lerDisco().find(ator => ator.id===3)
assert.equal(reg.codigo,'AGUM')
const modelo = abrir(reg)
const tecnica = json('impactos.json').tecnicas.find(t => t.id===2)
const entrada = tecnica.origens.find(([id]) => id===reg.id)
assert.deepEqual(entrada,[3,4,4,34,0])
assert.deepEqual(tecnica.janela,[11,11])
const [,osso,...ponto] = entrada
const canal = 46 + json('combate.json').especies[reg.id].golpes.indexOf(tecnica.id)
assert.equal(canal,46)
const faixa = animacao(modelo,modelo.clipes.find(c => c.id===canal))
const pose = faixa.quadros[tecnica.janela[0]-1]
const caminho = []
for (let i=osso; i>0; i=modelo.ossos[i][1]) caminho.unshift(i)
assert.deepEqual(caminho,[1,2,3,4])
assert.deepEqual(Array.from(pose.slice(0,9)),[4096,4096,4096,0,0,0,0,0,0])

function senoCosseno(a) {
  const p = 1024 + (a&4095)*4
  return [angulos.readInt16LE(p),angulos.readInt16LE(p+2)]
}

// No instante de emissão os quatro ossos têm escala unitária e uma
// rotação de eixo único. As chaves coincidem com coordenadas inteiras.
function rotacao(x,y,z) {
  assert([x,y,z].filter(Boolean).length<=1)
  const [s,c] = senoCosseno(x||y||z)
  if (x) return [[4096,0,0],[0,c,-s],[0,s,c]]
  if (y) return [[c,0,s],[0,4096,0],[-s,0,c]]
  return [[c,-s,0],[s,c,0],[0,0,4096]]
}

const juntas = caminho.map(i => {
  const p = Array.from(pose.slice(i*9,i*9+9))
  assert(p.every(Number.isInteger))
  assert.deepEqual(p.slice(0,3),[4096,4096,4096])
  return {r:rotacao(...p.slice(3,6)), t:p.slice(6)}
})

// SLUS 800D9A88 e 800E4ADC. A rotação mundial está na raiz ANTES
// da composição. O GTE descarta as frações depois de cada produto
// escalar. Aplicar o rumo a uma âncora já local perde esses resíduos.
function produto(linha,v) {
  return (linha[0]*v[0] + linha[1]*v[1] + linha[2]*v[2]) >> 12
}
function aplicar(r,t,v) {
  return r.map((linha,i) => t[i]+produto(linha,v))
}
function compor(a,b) {
  return a.map(linha => [0,1,2].map(j => produto(linha,[b[0][j],b[1][j],b[2][j]])))
}
function boca(yaw) {
  let r = rotacao(0,yaw,0), t = [0,0,0]
  for (const junta of juntas) {
    t = aplicar(r,t,junta.t)
    r = compor(r,junta.r)
  }
  return aplicar(r,t,ponto)
}

const saida = Buffer.alloc(4096*6)
for (let yaw=0; yaw<4096; yaw++)
  boca(yaw).forEach((n,i) => saida.writeInt16LE(n,yaw*6+i*2))

// Mesma tabela de _atan do SLUS usada em pc/src/reacao.rs.
function rumo(dx,dz) {
  const x = Math.abs(dx), z = Math.abs(dz)
  const i = Math.min(511,Math.trunc(Math.min(x,z)*512/Math.max(1,x,z)))
  let a = angulos.readInt16LE(2*i)
  if (x>z) a = 1023-a
  if (dz<0) a = 2048-a
  if (dx<0) a = -a
  return (a+2048)&4095
}
function tabela(nome) {
  const linhas = readFileSync(resolve(base,'pc/testes',nome),'utf8').trim().split(/\r?\n/)
  const campos = linhas.shift().split('\t')
  return linhas.map(l => Object.fromEntries(l.split('\t').map((v,i) => [campos[i],v])))
}

// Os dois primeiros contatos são imediatos, no ciclo de nascimento.
// A pose 46 não move os pés. O rumo usa a posição do alvo antes da
// caminhada desse ciclo. Na segunda emissão o alvo já mudou de rumo.
const posicoes = tabela('projecao-mayo00.tsv')
const tiros = tabela('duelo-ps1-mayo00.tsv').filter(
  t => t.autor==='parceiro' && +t.tecnica===2 && +t.ate_contato===10
)
assert.deepEqual(tiros.slice(0,2).map(t => +t.tick_contato),[11,84])
for (const [i,t] of tiros.slice(0,2).entries()) {
  const alvo = posicoes[+t.tick_contato-1]
  assert.equal(+alvo.ciclo,+t.tick_inicio+9)
  const yaw = rumo(alvo.x-t.x,alvo.z-t.z)
  assert.equal(yaw,[976,3747][i])
  const origem = [+t.x,0,+t.z].map((p,k) => p+saida.readInt16LE(6*yaw+2*k))
  assert.deepEqual(origem,[+t.x_contato,+t.y_contato,+t.z_contato])
  console.log('Ciclo',t.tick_contato,'· ângulo',yaw,'· origem',origem)
}
assert.deepEqual(boca(979),[-140,-180,-13])
if (process.argv.includes('--verificar')) assert(readFileSync(destino).equals(saida))
else writeFileSync(destino,saida)
console.log('boca-agumon.bin',saida.length,'bytes · 4096 rumos Q12')
