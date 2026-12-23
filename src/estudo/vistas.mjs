import {readFileSync,mkdirSync,copyFileSync} from 'node:fs'
import {execFile} from 'node:child_process'
import {promisify} from 'node:util'
import {base} from '../modelos/disco.mjs'
import {resolve} from 'node:path'
const dados=JSON.parse(readFileSync(resolve(base,'local/modelos/diagnostico4.json')))
const dir=resolve(base,'previas/estudo')
mkdirSync(dir,{recursive:true})
await Promise.all([0,1,2,3].map(async k=>{
  for(let i=k*5;i<dados.length;i+=20){
    const key='lote4-'+i
    const ids=dados.slice(i,i+5).map(e=>e.id).join(',')
    await promisify(execFile)(process.execPath,[resolve(base,'src/estudo/provar.mjs'),key,ids,'207','6','novo','vistas','0','1'])
    copyFileSync(resolve(base,'local/modelos/'+key+'.png'),resolve(dir,i+'.png'))
    console.log(i,ids)
  }
}))

