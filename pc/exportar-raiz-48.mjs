// node exportar-raiz-48.mjs [--verificar]
// Não altera poses, âncoras, save nem controle. Um par [x,z] por idade.
// O passo da idade 1 é zero. Descartar um passo barrado não pausa o clipe.
// Z positivo recua. Todo deslocamento está em coordenadas locais do ator.
import assert from 'node:assert/strict'
import {pathToFileURL} from 'node:url'
import {existsSync, readFileSync, writeFileSync} from 'node:fs'
import {inflateSync} from 'node:zlib'
const aqui = new URL('.', import.meta.url)
const raiz = ['../','../../../../'].map(p => new URL(p,aqui))
    .find(p => existsSync(new URL('src/modelos/disco.mjs', p)))
const {lerDisco} = await import(new URL('src/modelos/disco.mjs', raiz))
const {abrir} = await import(new URL('src/modelos/malha.mjs', raiz))
const recurso = nome => new URL('recursos/dados/'+nome, aqui)
const ler = nome => JSON.parse(readFileSync(recurso(nome),'utf8'))
const destino = recurso('passos-chute-48.json')

// Mesmo decodificador inteiro de exportar-reacao.mjs.

// SLUS 800C24A4 e 800C25C0. A divisão com sinal trunca para zero.
// O resto acumula nos ciclos seguintes, inclusive nos passos barrados.
function canal() {
  let passo = 0, resto = 0, periodo = 0, saldo = 0, sinal = 0
  return {
    definir(delta, duracao) {
      assert(duracao > 0)
      passo = Math.trunc(delta / duracao)
      resto = Math.abs(delta % duracao)
      sinal = Math.sign(delta)
      periodo = saldo = duracao
    },
    mover() {
      saldo -= resto
      if (!resto || saldo > 0) return passo || 0
      saldo += periodo
      return passo + sinal
    }
  }
}

export function movimento({mmd, ossos}, {inicio}) {
  const raiz = [canal(), canal(), canal()]
  let p = inicio
  const ler = () => { const a = mmd.readInt16LE(p); p += 2; return a }
  const cab = ler(), n = cab & 0x7fff
  p += (ossos.length - 1) * (cab < 0 ? 18 : 12)
  const deltas = []
  for (let q = 1; q <= n; q++) {
    // tickAnimation aplica a raiz antes de ler os comandos do quadro.
    const [x, y, z] = raiz.map(c => c.mover())
    assert.equal(y, 0)
    deltas.push([x, z])
    if (q === n) break
    while ((mmd.readUInt16LE(p) & 4095) === q) {
      const op = (ler() & 65535) >>> 12
      if (op === 0) {
        while (mmd.readInt16LE(p) < 0) {
          const mask = ler(), osso = mask & 63, duracao = ler()
          for (let k = 0; k < 9; k++) {
            if (!(mask & (0x4000 >> k))) continue
            const delta = ler()
            if (!osso && k >= 6) raiz[k-6].definir(delta, duracao)
          }
        }
      } else if (op === 3) p += 6
      else if (op === 4) p += 2
      else throw Error('Comando inesperado na reação: ' + op)
    }
  }
  return deltas
}

if (import.meta.main ?? (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url)) {
  const {especies} = ler('combate.json')
  const clipes = ler('clipes-chute.json')
  const dados = {}
  const origens = {
    26:[-120,-550], 33:[-180,-430], 36:[-140,-380], 75:[-180,-430], 148:[-120,-550]
  }
  for (const r of lerDisco()) {
    const id = r.id
    const slot = especies[id]?.golpes.indexOf(48)
    if (slot == null || slot < 0) continue
    const c = abrir(r).clipes.find(c => c.id === 46+slot)
    const passos = movimento(r, c)
    assert.deepEqual(clipes.find(a => a[0]===id),[id,c.id,passos.length])
    dados[id] = passos
    let x=0,z=0
    const janela=[]
    for (const [k,[dx,dz]] of passos.entries()) {
      x+=dx; z+=dz
      if (k>=22 && k<=25) janela.push(z)
    }
    assert.equal(x,0)
    assert.equal(z,({26:-570,33:0,36:50,75:0,148:-570})[id])
    console.log(id,'MMD',c.id,passos.length,'Z livre 23–26',janela,'Z incluindo origem',janela.map(n=>n+origens[id][1]))
  }
  assert.deepEqual(Object.keys(dados),['26','33','36','75','148'])
  assert.deepEqual(dados[26],dados[148])
  assert.deepEqual(dados[33],dados[75])
  assert.deepEqual(dados[33].slice(0,5),[[0,0],[0,-8],[0,-9],[0,-9],[0,-9]])
  assert.deepEqual(dados[33].slice(22,26),[[0,-56],[0,-57],[0,14],[0,14]])
  assert.deepEqual(dados[36].slice(22,26),[[0,0],[0,12],[0,13],[0,12]])

  // Controles já gravados em MAYO00. Nunca chama o emulador.
  // A orientação da luta varia alguns passos Q12 entre ciclos. Comparar
  // deslocamentos em Q15 com os limites dessa pequena variação angular.
  // A marca de colisão vem do controle, e não é prevista por este programa.
  const amostras = {
    parado1:[2,3,4,5,24], livre1:[2], q24:[2,3,4,5], q25:[2,3,4,5],
    q26:[2,3,4,5], q27:[2,3,4,5,38,39], r23a645:[2],r23a646:[2],r24a581:[2],
    x23a672:[2,3,4,5],x23a673:[2,3,4,5],x24a615:[2,3,4,5],x24a616:[2,3,4,5]
  }
  let total = 0, bloqueios=0, casos=0
  for (const [nome, esperados] of Object.entries(amostras)) {
    const arq = new URL('local/pc/duelo-48-v29/'+nome+'.zlib',raiz)
    if (!existsSync(arq)) continue
    const raw=inflateSync(readFileSync(arq))
    assert.equal((raw.length-131)%770,0)
    const barrados=[]
    let antes
    for (let q=1; q<=60; q++) {
      const off=131+(100+3*(q-1))*770
      const e=off+10
      assert.equal(raw.readUInt16LE(off),q)
      if (nome==='livre1' && q===24) {
        assert.equal(raw[e+46],40)
        break
      }
      assert.equal(raw[e+46],46)
      const bloqueado=Boolean(raw[e+48]&2)
      const x=raw.readInt32LE(e+16), z=raw.readInt32LE(e+24)
      assert.equal(raw.readInt32LE(off+178),x>>15)
      assert.equal(raw.readInt32LE(off+186),z>>15)
      if (bloqueado) barrados.push(q)
      const [dx,dz]=dados[33][q-1] ?? [0,0]
      if (antes) {
        const mx=(x-antes[0])/32768, mz=(z-antes[1])/32768
        if (bloqueado || q===60) {
          assert.equal(mx,0)
          assert.equal(mz,0)
        } else {
          // Rotação Q12, atacante aproximadamente a 90 graus.
          assert(Math.abs(mx-dz)<0.15, nome+' X q'+q)
          assert(Math.abs(mz+dx)<1.0, nome+' Z q'+q)
          assert(Math.abs(Math.hypot(mx,mz)-Math.hypot(dx,dz))<0.02, nome+' norma q'+q)
        }
      }
      antes=[x,z]
      total++
    }
    assert.deepEqual(barrados,esperados,nome)
    bloqueios+=barrados.length
    casos++
  }
  console.log('Controles da luta',casos,'idades',total,'bloqueios',bloqueios)
  const bytes=Buffer.from(JSON.stringify(dados)+'\n')
  if (process.argv.includes('--verificar')) assert(readFileSync(destino).equals(bytes))
  else writeFileSync(destino,bytes)

}
