// Reproduz a geometria do visor num framebuffer de teste OpenGL, sem navegador.
import {lerDisco,base} from './disco.mjs'
import {abrir,animacao,refinar} from './malha.mjs'
import {montar} from './cena.mjs'
import {esculpir} from './nise.mjs'
import {vertexShader,fragmentShader} from './cartoon.mjs'
import {writeFileSync,readFileSync} from 'node:fs'
import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {resolve} from 'node:path'
import {execFileSync} from 'node:child_process'
import {png} from './glb.mjs'
const local=resolve(base,'local/modelos')
const pelo=process.argv[7]==='pelo'
const shaderAntes=pelo?(await import('../../local/modelos/shader-antes.mjs')).fragmentShader:null
const anterior=pelo?(await import('../../local/modelos/antes-pelo.mjs')).esculpir:null
const lista=lerDisco()
function cena(id,ang,el,centro,span,width,height,ids,nome,comparar=false){
 const m=abrir(lista.find(q=>q.id==id)), data=[],poses=animacao(m,m.clipes[0])
 m.tex.atualizar(poses.copias.filter(v=>v[0]===0).map(v=>v.slice(1)))
 const {w,altura:h,rgba}=m.tex
 const quadros=[]
 for (let k=comparar?0:1;k<2;k++){
    const custom=[38,79,158].includes(id) && (k===1||pelo)
    const rig=montar(m.ossos,custom?(k?esculpir:anterior)(2,id===79):refinar(m.objetos,k*2),null)
    rig.posar(poses.quadros[0])
    const clip=animacao(m,m.clipes[Number(process.argv[5]||0)]), frame=Number(process.argv[6]||0)%clip.quadros.length
    const eventos=clip.copias.filter(v=>v[0]<=frame)
    m.tex.atualizar(eventos.map(v=>v.slice(1)))
    const olho=eventos.filter(v=>v[3]===0).at(-1)?.[1]
    rig.piscar(olho===8264?.055:olho===6216?.58:1)
    rig.posar(clip.quadros[frame])
    rig.grupo.updateMatrixWorld()
    const camera=new T.OrthographicCamera(-span*width/height,span*width/height,span,-span,.1,50000)
    const target=new T.Vector3(...centro)
    camera.position.setFromSphericalCoords(10000,Math.PI/2-el,ang).add(target)
    camera.lookAt(target)
    camera.updateMatrixWorld()
    const draw=[]
    let i=0
    rig.grupo.traverse(n=>{
       if(!n.isMesh || !n.geometry.index.count)return
       if(ids&&!ids.includes(i++))return
       const g=n.geometry, a=g.attributes
       const mv=camera.matrixWorldInverse.clone().multiply(n.matrixWorld)
       const as=m=>Buffer.from(new Float32Array(m.elements).buffer).toString('base64')
       const raw=b=>Buffer.from(b.buffer).toString('base64')
       draw.push({mv:as(mv),norm:as(new T.Matrix3().getNormalMatrix(mv)),
         pos:raw(a.position.data.array),color:a.pigment?raw(a.pigment.array):null,ind:raw(g.index.array)})
    })
    quadros.push({draw,custom,orig:!pelo&&k===0,projection:Buffer.from(new Float32Array(camera.projectionMatrix.elements).buffer).toString('base64')})
 }
 let pasta=resolve(local,nome)
 let meta={quadros,shaderAntes,vertexShader,fragmentShader,width,height,w,h,tex:Buffer.from(rgba).toString('base64'),pasta}
 writeFileSync(pasta+'.json',JSON.stringify(meta))
 execFileSync('python',[resolve(base,'src/modelos/gl.py'),pasta+'.json'],{env:{...process.env,PYTHONPATH:resolve(local,'gl')}})
 const pixels=readFileSync(pasta+'.rgba')
 writeFileSync(pasta+'.png',png({w:width*quadros.length,altura:height,rgba:pixels}))
}
cena(Number(process.argv[4]||79),+(process.argv[2]??-1.02),+(process.argv[8]??.14),...(pelo?[[0,141,76],Number(process.argv[9]||214),944,600]:[[0,179,83],345,752,720]),null,'nise',true)
if(!process.argv[3]){
cena(3,-.96,.18,[0,190,47],103,256,256,[1,2],'agumon')
cena(0,.28,.09,[0,278,2],63,256,256,[1],'player')
cena(3,-.83,.12,[0,129,47],157,610,610,null,'agumon-3d',true)
}
