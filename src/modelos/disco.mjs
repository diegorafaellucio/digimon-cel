// Leitor somente de leitura da edição americana em setores Mode 2 de 2352 bytes.
import { openSync, readSync, closeSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { resolve, dirname } from 'node:path'
import { strict as assert } from 'node:assert'

export const base = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
export function lerDisco() {
  const fd = openSync(resolve(base, 'local/disc/Digimon World (USA).bin'), 'r')
  function ler(lba, tam) {
    const buf = Buffer.alloc(tam)
    for (let i = 0; i < tam; i += 2048) {
      const n = Math.min(tam - i, 2048)
      assert.equal(readSync(fd, buf, i, n, (lba + i / 2048) * 2352 + 24), n)
    }
    return buf
  }
  function registro(b, i) {
    return { setor: b.readUInt32LE(i + 2), tamanho: b.readUInt32LE(i + 10) }
  }
  function pasta({ setor, tamanho }) {
    const buf = ler(setor, tamanho), filhos = {}
    for (let i = 0; i < tamanho;) {
      if (!buf[i]) { i += 2048 - i % 2048; continue }
      const nome = buf.toString('ascii', i + 33, i + 33 + buf[i + 32]).split(';')[0]
      filhos[nome] = registro(buf, i)
      i += buf[i]
    }
    return filhos
  }
  try {
    const root = pasta(registro(ler(16, 2048), 156))
    const dir = pasta(root.CHDAT)
    const exe = root['SLUS_010.32']
    const dados = ler(exe.setor, exe.tamanho)
    const nomes = [], catalogo = []
    for (let id = 0; id < 180; id++) {
      const grupo = Math.floor(id / 30)
      if (!nomes[grupo]) nomes[grupo] = pasta(dir['MMD' + grupo])
      const offset = 0xa3b44 + id * 8
      const codigo = dados.toString('ascii', offset, offset + 8).split('\0')[0]
      const arquivo = nomes[grupo][codigo + '.MMD']
      if (!arquivo) continue
      const n = dados.readUInt32LE(0x9ceb4 + id * 52 + 20)
      const nome = id ? dados.toString('ascii', 0x9ceb4 + id * 52, 0x9ceb4 + id * 52 + 20).split('\0')[0] : 'Protagonista'
      const inicio = dados.readUInt32LE(0x8ce60 + id * 4) - 0x80090000
      const ossos = Array.from({ length: n }, (_, i) => [
        dados.readInt8(inicio + 2 * i), dados.readInt8(inicio + 2 * i + 1)
      ])
      const tim = ler(dir['ALLTIM.TIM'].setor + 9 * id, 0x4800)
      const mmd = ler(arquivo.setor, arquivo.tamanho)
      catalogo.push({ id, nome, codigo, ossos, mmd, tim })
    }
    return catalogo
  } finally {
    closeSync(fd)
  }
}
