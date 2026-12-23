// Alturas em unidades internas da edição USA, sem conversão para metros.
// altura é a extensão vertical da malha na pose inicial. alturaJogo é o
// parâmetro da espécie em DIGIMON_DATA. Ambos têm o treinador como referência.
import { strict as assert } from 'node:assert'
import { openSync, readSync, closeSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { Box3 } from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import { lerDisco, base } from './disco.mjs'
import { abrir, animacao } from './malha.mjs'
import { montar } from './cena.mjs'

// https://indie-modding-games.github.io/dw-engine/reference/evolution
// Localiza o executável no diretório ISO da cópia local, sem extrair arquivos.
function lerTabela() {
  const fd = openSync(resolve(base, 'local/disc/Digimon World (USA).bin'), 'r')
  function bloco(lba, tamanho, offset = 0) {
    const buf = Buffer.alloc(tamanho)
    for (let i = 0; i < tamanho;) {
      const setor = lba + Math.floor((offset + i) / 2048)
      const inicio = (offset + i) % 2048
      const n = Math.min(2048 - inicio, tamanho - i)
      assert.equal(readSync(fd, buf, i, n, setor * 2352 + 24 + inicio), n)
      i += n
    }
    return buf
  }
  try {
    const iso = bloco(16, 2048)
    const raiz = bloco(iso.readUInt32LE(158), iso.readUInt32LE(166))
    for (let i = 0; i < raiz.length;) {
      if (!raiz[i]) { i += 2048 - i % 2048; continue }
      const nome = raiz.toString('ascii', i + 33, i + 33 + raiz[i + 32]).split(';')[0]
      if (nome === 'SLUS_010.32') return bloco(raiz.readUInt32LE(i + 2), 180 * 52, 0x9ceb4)
      i += raiz[i]
    }
    throw Error('Executável da edição USA não encontrado')
  } finally {
    closeSync(fd)
  }
}

const tabela = lerTabela()
const catalogo = lerDisco()
assert.equal(catalogo.length, 178)
const medidas = catalogo.map(bruto => {
  const { id, nome, codigo } = bruto
  const pos = id * 52
  assert.equal(tabela.readUInt32LE(pos + 20), bruto.ossos.length)
  const raioJogo = tabela.readUInt16LE(pos + 24)
  const alturaJogo = tabela.readUInt16LE(pos + 26)
  const m = abrir(bruto)
  const rig = montar(m.ossos, m.objetos, null)
  // Mesmos ossos, escala fixa de 4096, ordem das rotações e raiz do visor.
  // O modo preciso percorre os vértices reais, até nas peças inclinadas.
  rig.posar(animacao(m, m.clipes[0]).quadros[0])
  const caixa = new Box3().setFromObject(rig.grupo, true)
  rig.liberar()
  const minY = caixa.min.y, maxY = caixa.max.y, altura = maxY - minY
  assert(Number.isFinite(altura) && altura > 0, nome)
  return { id, nome, codigo, altura, minY, maxY, alturaJogo, raioJogo }
})
const treinador = medidas.find(m => m.id === 0)
assert.equal(treinador.alturaJogo, 300)
const arred = n => Number(n.toFixed(6))
const escalas = medidas.map(({ id, nome, codigo, altura, minY, maxY, alturaJogo, raioJogo }) => ({
  id, nome, codigo, altura: arred(altura), relativa: arred(altura / treinador.altura),
  alturaJogo, relativaJogo: arred(alturaJogo / treinador.alturaJogo), raioJogo,
  minY: arred(minY), maxY: arred(maxY)
}))
writeFileSync(resolve(base, 'local/modelos/escala.json'), JSON.stringify(escalas, null, 2) + '\n')
const ordem = [...escalas].sort((a, b) => a.altura - b.altura)
console.table([...ordem.slice(0, 4), ...escalas.filter(m => [0, 3, 5, 79].includes(m.id)), ...ordem.slice(-4)])
