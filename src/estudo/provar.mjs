// Gera folhas de contato e comparações usando a mesma câmera para cada par.
// node src/modelos/provar.mjs nome '3,4,5' tamanho colunas (dupla|novo|antes|disco) angulo
import {lerDisco,base} from '../modelos/disco.mjs'
import {abrir,animacao,refinar} from '../modelos/malha.mjs'
import {criar} from './geometria.mjs'
import {criar as versao3} from '../modelos/catalogo.mjs'
import {montar} from '../modelos/cena.mjs'
import {vertexShader,fragmentShader} from './cor.mjs'
import {fragmentShader as shaderAntes} from '../modelos/cartoon.mjs'
import {writeFileSync,readFileSync} from 'node:fs'
import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {resolve} from 'node:path'
import {execFileSync} from 'node:child_process'
import {png} from '../modelos/glb.mjs'
const local=resolve(base,'local/modelos')
const lista=lerDisco()
const [nome,listaIds,largura='412',colunas='4',tipo='novo',giro='-.61',passo='0',nivel='2']=process.argv.slice(2)
const filtro=listaIds.split(',').flatMap(q=>q.includes('-')?lista.filter(p=>p.id>=+q.split('-')[0]&&p.id<=+q.split('-')[1]).map(p=>p.id):[+q])
if(giro==='vistas')filtro.splice(0,filtro.length,...filtro.flatMap(id=>Array(6).fill(id)))
const cols=+colunas,duplo=['dupla','versao'].includes(tipo)
const w=+largura,h=w
const rows=Math.ceil(filtro.length/cols),width=w*cols*(duplo?2:1),height=h*rows
const rgba=Buffer.alloc(width*height*4)
const b64=b=>Buffer.from(b.buffer,b.byteOffset,b.byteLength).toString('base64')
const mat=m=>b64(new Float32Array(m.elements))
const seq=[]
for(const id of filtro){
 const r=lista.find(p=>p.id===id), m=abrir(r), inicial=animacao(m,m.clipes[0])
 const i=Math.min(inicial.quadros.length-1,+passo)
 const eventos=inicial.copias.filter(v=>v[0]<=i).map(v=>v.slice(1))
 m.tex.atualizar(eventos)
 const opcoes=duplo?[tipo==='dupla'?'disco':'v3','novo']:[tipo]
 let proj
 for (let k of opcoes) {
    const {objetos,modo}=k==='novo'?criar(id,m,+nivel):k==='v3'?versao3(id,m,+nivel):{objetos:refinar(m.objetos,k==='disco'?0:1),modo:k==='disco'?-1:0}
    const rig=montar(m.ossos,objetos,null)
    rig.posar(inicial.quadros[0])
    objetos.expressao?.(eventos)
    if(objetos.pivos){const olho=eventos.filter(v=>v[2]===0).at(-1)?.[0];rig.piscar(olho===8264?.055:olho===6216?.58:1)}
    rig.posar(inicial.quadros[i])
    rig.grupo.updateMatrixWorld()
    if(!proj){
      const cam=new T.OrthographicCamera(-1,1,1,-1,.1,50000)
      const angle=giro==='vistas'?[0,1.571,Math.PI,0,0,-.65][seq.length%6]:+giro
      const col=seq.length%6
      const incl=giro==='vistas'?(col===3?.00001:col===4?Math.PI-.00001:Math.PI/2):Math.PI/2-.118
      cam.position.setFromSphericalCoords(10000,incl,angle)
      cam.lookAt(0,0,0);cam.updateMatrixWorld()
      const box=new T.Box3(),v=new T.Vector3()
      rig.grupo.traverse(n=>{if(n.isMesh){
        const p=n.geometry.attributes.position,mv=cam.matrixWorldInverse.clone().multiply(n.matrixWorld)
        for(let j=0;j<p.count;j++)box.expandByPoint(v.fromBufferAttribute(p,j).applyMatrix4(mv))
      }})
      const c=box.getCenter(v),s=box.getSize(new T.Vector3()),t=Math.max(s.x,s.y)*(duplo?.60:.565)
      cam.left=c.x-t;cam.right=c.x+t;cam.top=c.y+t;cam.bottom=c.y-t;cam.updateProjectionMatrix()
      proj=cam
    }
    const draw=[]
    rig.grupo.traverse(n=>{
       if(!n.isMesh || !n.geometry.index.count)return
       const g=n.geometry,a=g.attributes
       const mv=proj.matrixWorldInverse.clone().multiply(n.matrixWorld)
       draw.push({mv:mat(mv),norm:mat(new T.Matrix3().getNormalMatrix(mv)),
         pos:b64(a.position.data.array),color:a.pigment?b64(a.pigment.array):null,ind:b64(g.index.array)})
    })
    seq.push({draw,modo,versao3:k==='v3',projection:mat(proj.projectionMatrix),w:m.tex.w,h:m.tex.altura,tex:b64(m.tex.rgba)})
    rig.liberar()
 }
}
const pasta=resolve(local,nome)
const meta={quadros:seq,cols:cols*(duplo?2:1),rows,vertexShader,fragmentShader,width:w,height:h,pasta}
if(seq.some(q=>q.versao3))meta.shaderAntes=shaderAntes
execFileSync('python',[resolve(base,'src/modelos/provar.py')],{input:JSON.stringify(meta),env:{...process.env,PYTHONPATH:resolve(local,'gl')}})
writeFileSync(pasta+'.png',png({w:width,altura:height,rgba:readFileSync(pasta+'.rgba')}))
