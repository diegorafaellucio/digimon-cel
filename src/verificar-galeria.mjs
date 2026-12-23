// Verifica os arquivos e os controles em um DOM simulado, sem abrir navegador.
// node src/verificar-galeria.mjs [pasta com Comparar.html]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync, statSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runInNewContext } from 'node:vm';
import { inflateSync } from 'node:zlib';

const root = process.argv[2] || fileURLToPath(new URL('../', import.meta.url));
const html = readFileSync(resolve(root, 'Comparar.html'), 'utf8');
const ids = ['entrada','cidade','interior','praca','floresta','batalha','dialogo','menu','agumon','treinador'];

// As capturas da CLI são sempre PNG RGB de 8 bits sem entrelaçamento.
// Revertemos os filtros das linhas para comparar as duas metades pixel a pixel.
function rgb(file, width, height) {
  const data = readFileSync(resolve(root, file));
  assert.equal(data.toString('hex', 0, 8), '89504e470d0a1a0a', file);
  assert.equal(data.readUInt32BE(16), width, file);
  assert.equal(data.readUInt32BE(20), height, file);
  assert.equal(data.toString('hex', 24, 29), '0802000000', file);
  const parts = [];
  for (let off=8; off<data.length;) {
    const size = data.readUInt32BE(off);
    if (data.toString('ascii',off+4,off+8)==='IDAT') parts.push(data.subarray(off+8,off+8+size));
    off += size+12;
  }
  const decoded = inflateSync(Buffer.concat(parts));
  const stride = width*3;
  assert.equal(decoded.length, (stride+1)*height);
  const pixels = Buffer.alloc(stride*height);
  for (let y=0; y<height; y++) {
    const start = y*(stride+1);
    const filter = decoded[start];
    assert.ok(filter<=4);
    for (let x=0; x<stride; x++) {
      const i = y*stride+x;
      const a = x>=3 ? pixels[i-3] : 0;
      const b = y ? pixels[i-stride] : 0;
      const c = x>=3 && y ? pixels[i-stride-3] : 0;
      let prediction = 0;
      if (filter===1) prediction = a;
      if (filter===2) prediction = b;
      if (filter===3) prediction = (a+b)>>1;
      if (filter===4) {
        const da = Math.abs(b-c), db = Math.abs(a-c), dc = Math.abs(a+b-2*c);
        prediction = da<=db && da<=dc ? a : db<=dc ? b : c;
      }
      pixels[i] = decoded[start+1+x]+prediction;
    }
  }
  return pixels;
}

function checkPair(id) {
  const before = rgb('previas/'+id+'-antes.png',320,240);
  const after = rgb('previas/'+id+'-depois.png',1280,960);
  const pair = rgb('previas/'+id+'-comparacao.png',2560,960);
  const row = Buffer.alloc(1280*3);
  let changed = false;
  for (let y=0; y<960; y++) {
    if (y%4===0) {
      for (let x=0; x<1280; x++) {
        const index = ((y>>2)*320+(x>>2))*3;
        for (let c=0; c<3; c++) row[x*3+c] = before[index+c];
      }
    }
    const off = row.length*y;
    const enhanced = after.subarray(off,off+row.length);
    assert.ok(row.equals(pair.subarray(off*2,off*2+row.length)), id+' original');
    assert.ok(enhanced.equals(pair.subarray(off*2+row.length,off*2+2*row.length)), id+' v3');
    changed ||= !row.equals(enhanced);
  }
  assert.ok(changed, 'O efeito não alterou a cena '+id);
}

const nodes = {};
function node(id) {
  return nodes[id] ??= {
    id, style: {setProperty(key, value) {this[key]=value;}},
    classList: {toggle(key, value) {this[key]=value;}},
    addEventListener(name, fn) {this[name]=fn;},
    setAttribute(name, value) {this[name]=value;},
    focus() {document.activeElement=this;},
    setPointerCapture() {}, hasPointerCapture() {return true;},
    getBoundingClientRect() {return {left:20,width:640};},
  };
}
const scenes = [...html.matchAll(/data-id="([a-z]+)" data-alt="([^"]+)"[^>]*><img[^>]+>([^<]+)<\/button>/g)]
  .map(([,id,alt,text]) => Object.assign(node(id), {textContent:text,dataset:{id,alt}}));
assert.deepEqual(scenes.map(b=>b.id),ids);
const document = Object.assign(node('document'), {getElementById:node,querySelector:node,querySelectorAll:()=>scenes});
const window = Object.assign(node('window'), {matchMedia:()=>({matches:false}),location:{hash:''}});
const slider = node('divider');
slider.value=50;
runInNewContext(html.split('<script>')[1].split('</script>')[0], {document,window}, {timeout:1000});
const key = (key,target) => document.keydown({key,target,preventDefault(){}});
for (const [i, id] of ids.entries()) {
  key(String((i+1)%10));
  assert.equal(node('scene').textContent,scenes[i].textContent);
  assert.equal(node('index').textContent, String(i+1).padStart(2,'0')+' / 10');
  assert.deepEqual(scenes.filter(b=>b['aria-current']==='true'),[scenes[i]]);
  for (const [image, link, side] of [['before','rawLink','antes'],['after','celLink','depois']]) {
    const src='./previas/'+id+'-'+side+'.png';
    assert.equal(node(image).src,src);
    assert.equal(node(link).href,src);
    assert.ok(node(image).alt.startsWith(scenes[i].dataset.alt));
  }
  checkPair(id);
}
node('next').onclick(); assert.equal(node('scene').textContent,'Entrada');
node('prev').onclick(); assert.equal(node('scene').textContent,'Treinador');
node('slide').onclick(); assert.ok(node('.stage').classList.split);
assert.equal(document.activeElement,slider);
key('ArrowRight',slider); assert.equal(node('scene').textContent,'Treinador');
slider.pointerdown({isPrimary:true,button:0,pointerId:1,clientX:180,preventDefault(){}});
assert.equal(node('.stage').style['--cut'],'25%');
slider.pointermove({pointerId:1,clientX:500}); assert.equal(node('.stage').style['--cut'],'75%');
key('l'); assert.ok(!node('.stage').classList.split);
key('Home'); key('ArrowRight'); assert.equal(node('scene').textContent,'Cidade');
key('End'); key('ArrowLeft'); assert.equal(node('scene').textContent,'Agumon');
window.location.hash='#praca'; window.hashchange(); assert.equal(node('scene').textContent,'Praça');
assert.ok(html.includes('href="./Modelos.html"') && html.includes('href="./previas/Em-movimento.mp4"'));
for (const [,src] of html.matchAll(/(?:src|href)="(\.\/.+?)"/g)) assert.ok(statSync(resolve(root,src)).size>0);

const {streams} = JSON.parse(execFileSync('ffprobe', ['-v','error','-show_entries',
  'stream=codec_type,nb_frames,width,height,duration,avg_frame_rate','-of','json',
  resolve(root,'previas/Em-movimento.mp4')],{encoding:'utf8'}));
const video = streams.find(s=>s.codec_type==='video');
const audio = streams.find(s=>s.codec_type==='audio');
assert.deepEqual([video.width,video.height,+video.nb_frames,video.avg_frame_rate],[1920,800,260,'20/1']);
assert.equal(+video.duration,13);
assert.ok(audio && Math.abs(+audio.duration-13)<.05);
console.log('Galeria v3 OK. Dez cenas, 30 PNGs verificados pixel a pixel, controles, modelos e vídeo de 13 s com áudio.');
