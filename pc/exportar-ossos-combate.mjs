// node pc/exportar-ossos-combate.mjs [--verificar]
// Translação do osso 1 no referencial dos pés, em unidades do disco USA.
// Y aumenta para baixo. O jogo aplica a orientação do ator ao vetor local
// e soma a posição atual dos pés, que já inclui o deslocamento da raiz.
import assert from 'node:assert/strict'
import {readFileSync, writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {base, lerDisco} from '../src/modelos/disco.mjs'
import {abrir} from '../src/modelos/malha.mjs'

const destino = resolve(base, 'pc/recursos/dados/ossos-combate.json')
const canais = [19, 33, 34, 35, 36, 37, 38, 39, 40]

// SLUS 800C24A4 e 800C2570. Cada eixo mantém o quociente inteiro e
// distribui o resto ao longo da duração. Arredondar as poses do visor
// em ponto flutuante deslocaria a projeção junto às bordas da tela.
function eixo(posicao) {
  let passo = 0, resto = 0, sinal = 0, periodo = 0, acumulador = 0
  return {
    configurar(delta, duracao) {
      assert(duracao > 0)
      passo = Math.trunc(delta / duracao)
      resto = Math.abs(delta % duracao)
      sinal = Math.sign(delta)
      periodo = acumulador = duracao
    },
    avancar() {
      posicao += passo
      acumulador -= resto
      if (resto && acumulador <= 0) {
        acumulador += periodo
        posicao += sinal
      }
      return posicao
    }
  }
}

function extrair({mmd, ossos}, {inicio}) {
  // Osso 1 sem peça visível, filho direto da raiz em todas as espécies.
  assert.deepEqual(ossos[1], [-1, 0])
  let p = inicio
  const ler = () => { const n = mmd.readInt16LE(p); p += 2; return n }
  const cab = ler(), fim = cab & 0x7fff
  const tamanho = cab < 0 ? 18 : 12
  const xyz = [0, 1, 2].map(i => eixo(mmd.readInt16LE(p + tamanho - 6 + 2*i)))
  p += tamanho * (ossos.length - 1)
  const poses = []
  // Faixa completa, sem resolver repetições nem adiantar o contador.
  // A primeira amostra precede o primeiro incremento de movimento.
  for (let q = 1; q <= fim; q++) {
    poses.push(xyz.map(a => a.avancar()))
    if (q === fim) break
    if ((mmd.readUInt16LE(p) >>> 12) === 1) p += 2
    while ((mmd.readUInt16LE(p) & 4095) === q) {
      const op = (ler() & 0xffff) >>> 12
      if (op === 0) {
        while (mmd.readInt16LE(p) < 0) {
          const mascara = ler(), osso = mascara & 63, duracao = ler()
          for (let i = 0; i < 9; i++) {
            if (!(mascara & (0x4000 >> i))) continue
            const delta = ler()
            if (osso === 0 && i < 6) assert.equal(delta, 0)
            if (osso === 1 && i >= 6) xyz[i-6].configurar(delta, duracao)
          }
        }
      } else if (op === 3) p += 6
      else if (op === 2 || op === 4) p += 2
      else assert.equal(op, 1)
    }
  }
  return poses
}

const dados = {}
const total = Object.fromEntries(canais.map(id => [id, 0]))
for (const r of lerDisco()) {
  if ([0, 116, 118].includes(r.id)) continue
  const modelo = abrir(r)
  for (const c of modelo.clipes) {
    if (!canais.includes(c.id)) continue
    dados[r.id] ??= {}
    dados[r.id][c.id] = extrair(modelo, c)
    total[c.id]++
  }
}

function conferirAlturas(arquivo, decisoes) {
  const linhas = readFileSync(resolve(base, 'pc/testes', arquivo), 'utf8').trim().split(/\r?\n/)
  const nomes = linhas.shift().split('\t')
  const sufixo = decisoes ? '_antes' : ''
  let n = 0
  for (const linha of linhas) {
    const valores = linha.split('\t')
    const ler = nome => Number(valores[nomes.indexOf(nome)])
    const id = ler('anim' + sufixo), q = ler('clip' + sufixo)
    const canal = dados[3][id]
    if (!decisoes && !canal) continue
    // O campo de animação PS1 já aponta ao próximo quadro. Só a
    // consulta de teste faz a conversão de contador para índice.
    const indice = Math.max(0, q - 2)
    assert.equal(canal[indice][1], ler('osso1_y') - ler('y'),
      'Agumon, ciclo ' + ler('ciclo') + ', clipe ' + id + ', contador ' + q)
    n++
  }
  if (decisoes) assert.equal(n, 13)
  console.log(arquivo, n, 'alturas conferidas')
}

conferirAlturas('projecao-escolhas.tsv', true)
conferirAlturas('projecao-mayo00.tsv', false)
const json = JSON.stringify(dados) + '\n'
if (process.argv.includes('--verificar')) assert(readFileSync(destino, 'utf8') === json)
else writeFileSync(destino, json)
console.log('ossos-combate.json', Object.keys(dados).length, 'atores. Clipes por canal', total)
