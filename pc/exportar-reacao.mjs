// node pc/exportar-reacao.mjs [--verificar]
// MMD USA, reações a um golpe de frente (40) e por trás (41).
// T é o instante da reação, contador 1. Aplicar dados[id][canal][i]
// no ciclo T+1+i até o fim da faixa, inclusive os ciclos sem movimento.
// Os pares [x,z] são incrementos locais assinados. +Z recua, -Z avança.
// Uma colisão descarta o passo inteiro sem pausar a animação.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import {base, lerDisco} from '../src/modelos/disco.mjs'
import {abrir} from '../src/modelos/malha.mjs'

const destino = resolve(base, 'pc/recursos/dados/reacao-combate.json')
const arquivoAngulos = resolve(base, 'pc/recursos/dados/angulos-reacao.bin')

// SLUS_010.32, LBA 148338 na edição USA. Cada setor Mode 2 contém
// 2048 bytes úteis a partir do byte 24. O cabeçalho ocupa o primeiro.
function tabelas() {
  const fd = openSync(resolve(base,'local/disc/Digimon World (USA).bin'),'r')
  try {
    function ler(endereco, tamanho) {
      const b = Buffer.alloc(tamanho)
      for (let i = 0; i < tamanho;) {
        const p = endereco - 0x90000 + i
        const n = Math.min(tamanho-i, 2048-(p%2048))
        assert.equal(readSync(fd,b,i,n,(148338+(p>>11))*2352+24+p%2048), n)
        i += n
      }
      return b
    }
    assert.equal(ler(0x90000,8).toString('ascii'),'PS-X EXE')
    const atan = ler(0x11fa1c, 512*2)
    const rot = ler(0x117960, 4096*4)
    for (let i=0; i<4096; i++) {
      const rad = i*Math.PI/2048
      assert.equal(rot.readInt16LE(4*i), Math.round(4096*Math.sin(rad)) || 0)
      assert.equal(rot.readInt16LE(4*i+2), Math.round(4096*Math.cos(rad)) || 0)
    }
    return Buffer.concat([atan,rot])
  } finally {
    closeSync(fd)
  }
}
const tabelasQ12 = tabelas()

// _atan(dz,dx) do SLUS, 800A37FC. O complemento usa 1023 e o índice
// da diagonal satura em 511. Ambos afetam inclusive algumas direções axiais.
function rumo(dx, dz) {
  const x = Math.abs(dx), z = Math.abs(dz)
  const i = Math.min(511, Math.trunc(Math.min(x,z)*512 / Math.max(1,x,z)))
  let a = tabelasQ12.readInt16LE(2*i)
  if (x > z) a = 1023-a
  if (dz < 0) a = 2048-a
  if (dx < 0) a = -a
  return (a+2048)&4095
}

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

function movimento({mmd, ossos}, {inicio}) {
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

const dados = {}
for (const r of lerDisco()) {
  if ([0, 116, 118].includes(r.id)) continue
  for (const c of abrir(r).clipes) {
    if (c.id !== 40 && c.id !== 41) continue
    dados[r.id] ??= {}
    dados[r.id][c.id] = movimento(r, c)
  }
}
for (const id of [40, 41]) {
  const faixas = Object.values(dados).map(d => d[id]).filter(Boolean)
  const laterais = faixas.filter(q => q.some(([x]) => x !== 0))
  const a = dados[3][id]
  assert.equal(a.length, 41)
  assert(a.every(([x]) => !x))
  const total = a.reduce((s, [,z]) => s+z, 0)
  assert.equal(total, id === 40 ? 380 : -300)
  console.log(id, faixas.length, 'espécies,', laterais.length, 'laterais. Agumon em Z', total)
}

// Controle gravado da batalha de MAYO00. O TSV contém a posição visível
// ao fim de cada ciclo. O registro bruto conserva também as frações em
// Q15 e o bit 2 de bloqueio do movimento, ausentes das planilhas.
function tsv(nome) {
  const linhas = readFileSync(resolve(base,'pc/testes',nome),'utf8').trim().split(/\r?\n/)
  const chaves = linhas.shift().split('\t')
  return linhas.map(l => Object.fromEntries(l.split('\t').map((v,i) => [chaves[i], v])))
}
function validarAgumon() {
  const q = dados[3][40]
  const t = tsv('projecao-mayo00.tsv')
  const ataques = tsv('duelo-ps1-mayo00.tsv').filter(
    a => a.autor === 'parceiro' && a.resultado === 'dano')
  assert.deepEqual(ataques.map(a => +a.tick_reacao), [12,85,617,827,1189])
  // _atan(ataque.z - vitima.z, ataque.x - vitima.x), SLUS 800A37FC.
  // Os rumos vêm da tabela de 512 valores de 16 bits em 8011FA1C.
  const rumos = [3098,1849,3839,3852,3860]
  const arquivo = resolve(base, 'local/pc/referencia-luta/projecao.zlib')
  const ram = existsSync(arquivo) ? inflateSync(readFileSync(arquivo)) : null
  const pos = ciclo => (14 + 3*ciclo)*240 + 64
  let livres = 0, barrados = 0
  for (const [k,a] of ataques.entries()) {
    const inicio = +a.tick_reacao
    assert.equal(+t[inicio].clip, 1)
    const ang = rumo(a.x_contato-t[inicio].x, a.z_contato-t[inicio].z)
    assert.equal(ang,rumos[k])
    const sn = tabelasQ12.readInt16LE(1024+ang*4)
    const cs = tabelasQ12.readInt16LE(1026+ang*4)
    const restos = [0,0]
    for (const [i,[x,z]] of q.entries()) {
      const ciclo = inicio + i + 1
      const ant = t[ciclo-1], atual = t[ciclo]
      assert.equal(+atual.anim, 40)
      assert.equal(+atual.clip, Math.min(i+2, q.length))
      const delta = [(x*cs+z*sn)*8, (z*cs-x*sn)*8]
      const tela = [atual.x-ant.x, atual.z-ant.z]
      if (ram) {
        const bloqueio = ram[pos(ciclo)+48] & 2
        for (const [j,off] of [16,24].entries()) {
          const antes = ram.readInt32LE(pos(ciclo-1)+off)
          const depois = ram.readInt32LE(pos(ciclo)+off)
          assert.equal(depois-antes, bloqueio ? 0 : delta[j] || 0, 'Q15 ciclo ' + ciclo)
          assert.equal((depois>>15)-(antes>>15), tela[j])
          const passo = restos[j] + (bloqueio ? 0 : delta[j])
          assert.equal(passo >> 15, tela[j])
          restos[j] = passo & 32767
          assert.equal(restos[j], depois & 32767)
        }
        if (bloqueio) barrados++
        else livres++
      } else if (tela.some(Boolean)) {
        assert(tela.every((v,j) => Math.abs(v - delta[j]/32768) < 1))
      }
    }
  }
  // Antes de encontrar o limite do mapa a terceira reação avança livre.
  assert.deepEqual(q.slice(0,9).map(p => p[1]), [0,-2,-3,35,35,35,26,27,27])
  assert.deepEqual([t[626].x-t[617].x, t[626].z-t[617].z], [-70,166])
  console.log('MAYO00', ataques.length*q.length, 'ciclos conferidos.',
    ram ? 'Q15: '+livres+' livres e '+barrados+' barrados.' : 'Somente posições inteiras.')
}

validarAgumon()
const json = Buffer.from(JSON.stringify(dados) + '\n')
for (const [arquivo,conteudo] of [[destino,json],[arquivoAngulos,tabelasQ12]]) {
  const confere = existsSync(arquivo) && readFileSync(arquivo).equals(conteudo)
  if (process.argv.includes('--verificar')) assert(confere, 'Regerar ' + arquivo)
  else if (!confere) writeFileSync(arquivo,conteudo)
}
