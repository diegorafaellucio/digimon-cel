// Formatos de origem https://indie-modding-games.github.io/dw-engine/formats/models
// Leitura de inteiros alinhados e não alinhados, inclusive em fatias de Buffer.
function leitor(buf) {
  const d = new DataView(buf.buffer, buf.byteOffset, buf.byteLength)
  return {
    u16: i => d.getUint16(i, true), i16: i => d.getInt16(i, true), u32: i => d.getUint32(i, true)
  }
}

const normalizar = (x, y, z) => {
  const n = Math.hypot(x, y, z) || 1
  return [x / n, y / n, z / n]
}

export function textura(tim) {
  const { u16, u32 } = leitor(tim)
  const base = 8 + u32(8), w = 4 * u16(base + 8), h = u16(base + 10)
  const n = u16(18), pixels = new Uint8Array(w * h)
  const origem = u16(12) / 16 + 64 * u16(14)
  const paletas = Array.from({ length: n * 16 }, (_, j) => {
    const word = u16(20 + j * 2)
    const rgb = [0, 5, 10].map(s => Math.round(((word >> s) & 31) * 255 / 31))
    return [...rgb, word === 0 ? 0 : 255]
  })
  for (let i = 0; i < pixels.length; i++) {
    pixels[i] = (tim[base + 12 + (i >> 1)] >> (4 * (i & 1))) & 15
  }
  const rgba = new Uint8Array(4 * w * (n * h + 1))
  rgba.fill(255, 4 * w * n * h)
  function atualizar(eventos = []) {
    const imagem = pixels.slice()
    for (const [src, tam, dst] of eventos) {
      for (let y = 0; y < (tam & 255); y++) {
        const de = ((src & 255) + y) * w + (src >> 8) * 4
        const para = ((dst & 255) + y) * w + (dst >> 8) * 4
        imagem.copyWithin(para, de, de + 4 * (tam >> 8))
      }
    }
    for (let k = 0; k < n; k++) {
      let out = 4 * w * h * k
      for (let i = 0; i < pixels.length; i++) {
        rgba.set(paletas[k * 16 + imagem[i]], out)
        out += 4
      }
    }
  }
  atualizar()
  return { w, h, n, altura: n * h + 1, origem, rgba, atualizar }
}

export function abrir({ mmd, tim, ossos }) {
  const { u16, i16, u32 } = leitor(mmd)
  const tex = textura(tim)
  const tabela = u32(0) + 12, anim = u32(4)
  if (u32(tabela - 12) !== 65 || u32(tabela - 8) !== 0) throw Error('TMD incompatível')
  const vec = off => [i16(off), i16(off + 2), i16(off + 4)]
  const objetos = []
  let poligonos = 0
  for (let i = 0; i < u32(tabela - 4); i++) {
    const desc = tabela + i * 28
    const vBase = tabela + u32(desc), nBase = tabela + u32(desc + 8)
    const faces = []
    let off = tabela + u32(desc + 16)
    for (let j = 0; j < u32(desc + 20); j++) {
      const flag = mmd[off + 2], modo = mmd[off + 3]
      const lados = (modo & 8) ? 4 : 3
      const mapa = modo & 4, luz = !(flag & 1), gouraud = modo & 16
      const base = off + 4
      const indices = base + (mapa ? lados * 4 : 0) + ((!mapa || !luz) ? 4 : 0)
      const paleta = mapa ? (u16(base + 2) - tex.origem) / 64 : 0
      if (paleta < 0 || paleta >= tex.n || !Number.isInteger(paleta)) throw Error('Paleta inválida')
      const cantos = []
      for (let k = 0; k < lados; k++) {
        const v = u16(indices + (luz ? 2 : 0) + (luz && gouraud ? 4 : 2) * k)
        if (v >= u32(desc + 4)) throw Error('Vértice inválido')
        const pos = vec(vBase + 8 * v)
        const normal = luz ? normalizar(...vec(nBase + 8 * u16(indices + (gouraud ? k * 4 : 0)))) : [0, 0, 0]
        const u = mapa ? Math.min(tex.w - 1, mmd[base + k * 4]) : 0
        const y = mapa ? paleta * tex.h + Math.min(tex.h - 1, mmd[base + k * 4 + 1]) : tex.altura - 1
        cantos.push([...pos, ...normal, (u + .5) / tex.w, (y + .5) / tex.altura])
      }
      // A ordem dos triângulos no console é horária.
      faces.push([cantos[0], cantos[2], cantos[1]])
      if (lados === 4) faces.push([cantos[1], cantos[2], cantos[3]])
      off += 4 + 4 * mmd[off + 1]
      poligonos++
    }
    objetos.push(faces)
  }
  const clipes = []
  for (let off = 0, limite = mmd.length - anim; off < limite; off += 4) {
    const inicio = u32(anim + off)
    if (inicio) {
      limite = Math.min(limite, inicio)
      clipes.push({ id: off / 4, inicio: anim + inicio })
    }
  }
  return { objetos, poligonos, tex, ossos, clipes, mmd }
}

// Os movimentos por canal são incrementos com duração implícita. No visor,
// a raiz fica no lugar. Eventos de som e repetições não se aplicam à prévia.
export function animacao(modelo, clipe) {
  const { u16, i16 } = leitor(modelo.mmd)
  let off = clipe.inicio
  const ler = () => { const val = i16(off); off += 2; return val }
  const cab = ler(), fim = cab & 0x7fff
  const pose = new Float64Array(9 * modelo.ossos.length)
  const velocidade = new Float64Array(pose.length)
  for (let i = 0; i < modelo.ossos.length; i++) {
    for (let k = 0; k < 9; k++) {
      pose[9 * i + k] = (i && (k >= 3 || cab < 0)) ? ler() : (k < 3 ? 4096 : 0)
    }
  }
  const quadros = [], copias = []
  for (let passo = 1; passo <= fim; passo++) {
    for (let k = 0; k < pose.length; k++) pose[k] += velocidade[k]
    if (passo !== fim) {
      if ((u16(off) >>> 12) === 1) off += 2
      while ((u16(off) & 0xfff) === passo) {
        const tipo = ler() >>> 12 & 15
        if (tipo === 0) {
          while (i16(off) < 0) {
            const instr = ler(), osso = instr & 63, div = ler()
            if (osso >= modelo.ossos.length || div === 0) throw Error('Canal inválido')
            for (let k = 0; k < 9; k++) {
              if (instr & (0x4000 >> k)) velocidade[osso * 9 + k] = ler() / div
            }
          }
        } else if (tipo === 3) copias.push([passo - 1, ler() & 65535, ler() & 65535, ler() & 65535])
        else if (tipo === 2 || tipo === 4) off += 2
        else if (tipo !== 1) throw Error('Instrução inválida')
      }
    }
    quadros.push(Float32Array.from(pose))
  }
  return { quadros, copias }
}

// O ponto de cada aresta é compartilhado inclusive quando a costura de UV
// separa os vértices. Bordas abertas e vincos retêm o ponto médio plano.
function subdividir(faces) {
  const arestas = new Map()
  function registrar(a, b) {
    const ka = a[0] + ':' + a[1] + ':' + a[2]
    const kb = b[0] + ':' + b[1] + ':' + b[2]
    if (ka > kb) [a, b] = [b, a]
    const chave = ka > kb ? kb + '/' + ka : ka + '/' + kb
    let aresta = arestas.get(chave)
    if (!aresta) {
      aresta = { a, b, usos: 0, lisa: true }
      arestas.set(chave, aresta)
    }
    aresta.usos++
    const dot = (v, u) => v[3] * u[3] + v[4] * u[4] + v[5] * u[5]
    if (dot(a, aresta.a) < .95 || dot(b, aresta.b) < .95 || dot(a, b) < .12) aresta.lisa = false
    return aresta
  }
  const links = faces.map(([a, b, c]) => [registrar(a, b), registrar(b, c), registrar(c, a)])
  for (const e of arestas.values()) {
    const { a, b } = e
    e.p = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2]
    if (!e.lisa || e.usos !== 2) continue
    const dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2]
    const ua = dx * a[3] + dy * a[4] + dz * a[5], ub = dx * b[3] + dy * b[4] + dz * b[5]
    const desloc = [0, 1, 2].map(i => ub * b[i + 3] - ua * a[i + 3])
    // Interpolação cúbica com tangentes nas extremidades e limite de curvatura.
    const peso = Math.min(1 / 8, .111 * Math.hypot(dx, dy, dz) / (Math.hypot(...desloc) || 1))
    for (let j = 0; j < 3; j++) e.p[j] += desloc[j] * peso
  }
  function meio(a, b, e) {
    const n = normalizar(a[3] + b[3], a[4] + b[4], a[5] + b[5])
    return [...e.p, ...n, (a[6] + b[6]) / 2, (a[7] + b[7]) / 2]
  }
  const novas = []
  faces.forEach(([a, b, c], i) => {
    const [x, y, z] = links[i]
    const ab = meio(a, b, x), bc = meio(b, c, y), ca = meio(c, a, z)
    novas.push([a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca])
  })
  return novas
}

export function refinar(objetos, nivel) {
  for (let i = 0; i < nivel; i++) objetos = objetos.map(subdividir)
  return objetos
}

export function empacotar(faces) {
  const vertices = new Map(), pontos = [], indices = []
  for (const face of faces) for (const v of face) {
    const chave = v.join('/')
    if (!vertices.has(chave)) {
      vertices.set(chave, vertices.size)
      pontos.push(...v)
    }
    indices.push(vertices.get(chave))
  }
  return { dados: new Float32Array(pontos), indices: new Uint16Array(indices) }
}
