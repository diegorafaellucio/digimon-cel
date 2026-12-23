import {base} from './disco.mjs'
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {runInNewContext} from 'node:vm'
import assert from 'node:assert/strict'
const ler=nome=>readFileSync(resolve(base,nome),'utf8')
const html=ler('Catalogo.html'),visor=ler('Modelos.html')
assert(visor.includes('href="./Catalogo.html"'))
const lista=JSON.parse(visor.split('type="application/json">')[1].split('</script>')[0])
const cards=Array.from(html.matchAll(/class="modelo" href="Modelos.html#(\d+)" data-chave="([^"]+)" data-modo="(\d+)"/g),
 ([_,id,chave,modo])=>({id:+id,dataset:{chave,modo}}))
assert.deepEqual(cards.map(c=>c.id),lista.map(e=>e.id).filter(n=>![0,116,118].includes(n)))
const campos={'#busca':{value:''},'#tipo':{value:''},'#contagem':{},'#vazio':{}}
runInNewContext(html.split('<script>')[1].split('</script>')[0],{
  window:{},document:{querySelector:id=>campos[id],querySelectorAll:()=>cards}
})
function busca(nome,tipo=''){
 campos['#busca'].value=nome
 campos['#tipo'].value=tipo
 campos['#busca'].oninput()
 return cards.filter(c=>!c.hidden).map(c=>c.id)
}
assert.equal(busca('','1').length,14)
assert.equal(busca('','2').length,161)
assert.deepEqual(busca('003'),[3])
assert(busca(' AgUMon ').includes(3))
assert.deepEqual(busca('Drimogemon'),[38,79,158])
assert.equal(busca('zzzz').length,0)
assert.equal(campos['#vazio'].hidden,false)
console.log('Links, busca e filtros OK',cards.length)
