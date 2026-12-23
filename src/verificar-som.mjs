// node src/verificar-som.mjs [pasta de Som.html]. Apenas Node, sem rede ou saída de áudio.
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { runInNewContext } from 'node:vm'

const root=process.argv[2] || fileURLToPath(new URL('../',import.meta.url))
const read=name=>readFileSync(resolve(root,name))
const html=read('Som.html').toString('utf8')
const json=html.split('<script id="clips" type="application/json">')[1].split('</script>')[0]
const script=html.split('<script>')[1].split('</script>')[0]
const clips=JSON.parse(json)
const scenes=[...html.matchAll(/<option value="(\w+)"/g)].map(m=>m[1])
assert.deepEqual(scenes,['cidade','mata','batalha'])
assert.deepEqual(Object.keys(clips),scenes)
assert.doesNotMatch(html,/<script[^>]+src=|\bfetch\s*\(/)

// O contêiner do CLI usa cabeçalho PCM fixo, sem blocos de metadados.
const samples={}
for(const key of scenes){
  assert.equal(clips[key].length,2)
  samples[key]=clips[key].map((encoded,k)=>{
    const name=key+(k?'-cel':'')+'.wav'
    const wav=read('previas/som/'+name)
    if(existsSync(resolve(root,'local/cel4/audio/'+name))){
      assert.ok(wav.equals(read('local/cel4/audio/'+name)),name+' diverge da captura')
    }
    assert.equal(wav.toString('ascii',0,4),'RIFF')
    assert.equal(wav.readUInt32LE(4),wav.length-8)
    assert.equal(wav.toString('ascii',8,16),'WAVEfmt ')
    assert.equal(wav.toString('hex',16,40),'100000000100020044ac000010b102000400100064617461')
    assert.equal(wav.readUInt32LE(40),wav.length-44)
    const pcm=wav.subarray(44)
    assert.equal(pcm.length%4,0)
    assert.ok(pcm.equals(Buffer.from(encoded,'base64')),name+' diverge do HTML')
    let peak=0
    for(let i=0;i<pcm.length;i+=2) peak=Math.max(peak,Math.abs(pcm.readInt16LE(i)))
    assert.ok(peak>0 && (!k || peak<=Math.ceil(.89*32768)),name+' pico '+peak)
    return pcm
  })
  const [a,b]=samples[key]
  assert.equal(a.length,b.length)
  assert.ok(!a.equals(b))
  console.log(key,a.length/4,'quadros estéreo por versão, PCM conferido')
}

// Carrega os elementos presentes no HTML e dispara os manipuladores reais do comparador.
const nodes={}
for(const [,tag,id] of html.matchAll(/(<\w+[^>]*\bid="(\w+)"[^>]*>)/g)){
  nodes[id]={
    hidden:tag.includes('hidden'),
    setAttribute(name,value){this[name]=String(value)}
  }
  for(const [,name,value] of tag.matchAll(/([\w-]+)="([^"]*)"/g)) nodes[id][name]=value
}
const {scene,clips:data,graph,play,seek,timer,a,b,hint,err}=nodes
scene.value=scenes[0]
data.textContent=json
const pen={fillRect(...coords){assert.ok(coords.every(Number.isFinite));this.color=this.fillStyle}}
Object.assign(graph,{clientWidth:600,clientHeight:135,getContext(type){assert.equal(type,'2d');return pen}})
const document={getElementById:id=>nodes[id]}
let frame=0,ctx
const pending=new Map()
class AudioNode {
  connect(output){this.output=output;return output}
  disconnect(){this.output=null}
}
class AudioContext {
  currentTime=1
  sources=[]
  destination={}
  constructor(){assert.equal(ctx,undefined);ctx=this}
  resume(){return Promise.resolve()}
  createGain(){
    const node=new AudioNode()
    node.gain={setTargetAtTime(value,time,tau){
      assert.equal(time,ctx.currentTime)
      assert.ok(tau>0 && tau<.05)
      this.value=value
    }}
    return node
  }
  createBuffer(n,length,rate){
    assert.equal(n,2)
    assert.equal(rate,44100)
    const channels=[new Float32Array(length),new Float32Array(length)]
    return {getChannelData:i=>channels[i]}
  }
  createBufferSource(){
    const source=Object.assign(new AudioNode(),{
      start(when,offset){
        assert.equal(this.when,undefined)
        assert.ok(when>=ctx.currentTime)
        this.when=when
        this.offset=offset
      },
      stop(){this.stopped=true}
    })
    this.sources.push(source)
    return source
  }
}
const page={document,AudioContext,atob,
  requestAnimationFrame(fn){pending.set(++frame,fn);return frame},
  cancelAnimationFrame(id){pending.delete(id)}
}
page.window=page
runInNewContext(script,page,{timeout:12000,filename:'Som.html'})
const active=()=>ctx.sources.filter(s=>!s.stopped)
const key=(key,opts={})=>document.onkeydown({key,target:play,...opts})
const near=(x,y)=>assert.ok(Math.abs(x-y)<.00001,x+' ≠ '+y)
function tick(t){
  ctx.currentTime=t
  assert.equal(pending.size,1)
  const [[id,fn]]=pending
  pending.delete(id)
  fn()
}
function mode(wet){
  assert.equal(a['aria-pressed'],String(!wet))
  assert.equal(b['aria-pressed'],String(wet))
  const pair=ctx && active()
  if(pair?.length) assert.deepEqual(pair.map(s=>s.output.gain.value),wet?[0,1]:[1,0])
}
function playing(pos){
  assert.equal(err.hidden,true)
  assert.equal(play.textContent,'Pausar')
  assert.equal(pending.size,1)
  const pair=active()
  assert.equal(pair.length,2)
  assert.equal(pair[0].when,pair[1].when)
  for(const s of pair){
    assert.equal(s.output.output,ctx.destination)
    near(s.offset,pos)
  }
  return pair
}
function paused(){
  assert.equal(play.textContent,'Ouvir')
  assert.equal(pending.size,0)
  assert.ok(ctx.sources.every(s=>s.stopped && !s.output))
}
function drag(pos){
  seek.value=String(pos)
  seek.oninput()
  paused()
  near(+seek.value,pos)
}
mode(true)
assert.equal(ctx,undefined)
for(const [i,name] of scenes.entries()){
  if(i){
    scene.value=name
    scene.onchange()
    if(i===2) seek.onchange() // Fim tardio do arrasto da cena anterior.
    paused()
  }
  const duration=samples[name][0].length/176400
  near(+seek.max,duration)
  near(+seek.value,0)
  assert.ok(hint.innerHTML.includes('href="previas/som/'+name+'.wav"'))
  assert.ok(hint.innerHTML.includes('href="previas/som/'+name+'-cel.wav"'))
  play.onclick()
  const pair=playing(0)
  mode(true)
  // Confere também o que foi entregue a cada canal do Web Audio, após conversão para float.
  for(const [k,s] of pair.entries()){
    const pcm=samples[name][k]
    for(const ch of [0,1]){
      const channel=s.buffer.getChannelData(ch)
      assert.equal(channel.length,pcm.length/4)
      for(let j=0;j<channel.length;j++){
        if(channel[j]!==pcm.readInt16LE(4*j+2*ch)/32768){
          assert.fail([name,k,ch,j].join(' ')+' amostra incorreta')
        }
      }
    }
  }
  tick(pair[0].when+1.27)
  near(+seek.value,1.27)
  assert.match(timer.textContent,/^1,3 \/ /)
  a.onclick();mode(false)
  b.onclick();mode(true)
  key('A');mode(false)
  key('b',{ctrlKey:true});mode(false)
  key('B');mode(true)
  assert.ok(active().every((s,k)=>s===pair[k]),'A/B reiniciou a faixa')
  play.onclick();paused()
  key('a');mode(false)
  play.onclick();playing(1.27);mode(false)
  near(+seek.value,1.27)
  play.onclick();paused()
  play.onclick();playing(1.27)
  play.onclick();paused()
  drag(2.5);seek.onchange();paused()
  play.onclick();playing(2.5)
  drag(3.25);drag(4.5);seek.onchange()
  const [head]=playing(4.5)
  tick(head.when+.5);near(+seek.value,5)
  key('b');mode(true)
  if(i===1) drag(8.1)
  if(i===scenes.length-1){
    tick(head.when+duration)
    paused();near(+seek.value,0)
    play.onclick();playing(0)
    play.onclick();paused()
  }
}
// O bloqueio de áudio pode chegar pelo retorno assíncrono de resume().
ctx.resume=()=>Promise.reject(new Error('Áudio bloqueado'))
play.onclick()
await new Promise(resolve=>setImmediate(resolve))
paused()
assert.equal(err.hidden,false)
assert.match(err.textContent,/WAV/)
delete ctx.resume
play.onclick();playing(0)
play.onclick();paused()
console.log('OK. Primeiro play, seis faixas, sincronia A/B, teclas, pausa, retomada, troca de cena, busca, fim e bloqueio de áudio.')

