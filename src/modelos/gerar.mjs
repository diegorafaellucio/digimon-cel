import { lerDisco, base } from './disco.mjs'
import { abrir, animacao, refinar, empacotar } from './malha.mjs'
import { exportar } from './glb.mjs'
import { criar } from './catalogo.mjs'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { deflateSync } from 'node:zlib'
import { resolve } from 'node:path'
import { strict as assert } from 'node:assert'
import { build } from '../../local/vale-do-vento/node_modules/esbuild/lib/main.js'

const dir = resolve(base, 'src/modelos')
const saida = resolve(base, 'local/modelos')
mkdirSync(saida, {recursive:true})
const dados = lerDisco()
const bundle = await build({ entryPoints:[resolve(dir, 'visor.mjs')], bundle:true, minify:true, write:false, format:'iife' })
const licenca = readFileSync(resolve(base, 'local/vale-do-vento/node_modules/three/LICENSE'), 'utf8')
const html = readFileSync(resolve(dir, 'visor.html'), 'utf8')
const tabela=JSON.parse(readFileSync(resolve(saida,'escala.json'),'utf8'))
const refs=JSON.parse(readFileSync(resolve(dir,'referencias.json'),'utf8'))
const catalogo = dados.map(({ mmd, tim, ...meta }) => ({
  ...meta, medida:tabela.find(m=>m.id===meta.id), referencia:refs[meta.id], mmd:mmd.toString('base64'), tim:tim.toString('base64')
}))
const htmlFinal = html.replace('__SCRIPT__', () => '/*' + licenca + '*/\n' + bundle.outputFiles[0].text.replaceAll('</script>', '<\\/script>'))
  .replace('__DADOS__', () => JSON.stringify(catalogo).replaceAll('<', '\\u003c'))
writeFileSync(resolve(base, 'Modelos.html'), htmlFinal)

let total = 0, clipes = 0
const resumo = []
for (const bruto of dados) {
  const modelo = abrir(bruto)
  const contar = lista => lista.reduce((s, f) => s + f.length, 0)
  const fonte = contar(modelo.objetos)
  const resultado = refinar(modelo.objetos, 2)
  assert.equal(contar(resultado), 16 * fonte)
  let curso = 0
  for (const clipe of modelo.clipes) {
    const { quadros } = animacao(modelo, clipe)
    assert(quadros.length > 0)
    curso += quadros.length
  }
  for (const faces of resultado) {
    const { dados:pos, indices } = empacotar(faces)
    assert(pos.length / 8 < 65536)
    assert(indices.every(k => 8 * k < pos.length))
    assert(pos.every(Number.isFinite))
  }
  total += fonte
  clipes += modelo.clipes.length
  const info = { id:bruto.id, codigo:bruto.codigo, ossos:bruto.ossos.length, clipes:modelo.clipes.length, quadros:curso, fonte, refinado:fonte * 16 }
  resumo.push(info)
  if ([0,3,5,12,17,20,22,31].includes(bruto.id)) {
    // Malha refinada em arranjos intercalados, um bloco por objeto. Mantém os
    // índices de articulação do MMD e a textura TIM, com a animação inicial.
    const bloco = resultado.map(faces => {
      const { dados:v, indices:i } = empacotar(faces)
      return { xyz_normal_uv_f32:Buffer.from(v.buffer).toString('base64'), indices_u16:Buffer.from(i.buffer).toString('base64') }
    })
    const { quadros, copias } = animacao(modelo, modelo.clipes[0])
    writeFileSync(resolve(saida, bruto.codigo + '.glb'), exportar(bruto.codigo, modelo, resultado, {quadros, copias}))
    const {objetos,modo}=criar(bruto.id,modelo,1)
    objetos.expressao?.(copias.filter(v=>v[0]===0).map(v=>v.slice(1)))
    const glb=exportar(bruto.codigo, modelo, objetos, {quadros,copias}, modo)
    writeFileSync(resolve(saida, bruto.codigo + '.cartoon.glb'), glb)
    const arquivo = { ...info, esqueleto:bruto.ossos, objetos:bloco, tim:bruto.tim.toString('base64'), animacao:{fps:20, quadros:quadros.map(p => Array.from(p)), copias} }
    writeFileSync(resolve(saida, bruto.codigo + '.json.deflate'), deflateSync(JSON.stringify(arquivo)))
  }
}
console.log({modelos:resumo.length, clipes, triangulos:total, refinados:total * 16})
writeFileSync(resolve(saida, 'resumo.json'), JSON.stringify(resumo, null, 2))
