// node pc/exportar-ancoras.mjs         após exportar impactos.json
// node pc/exportar-ancoras.mjs --passos     só deslocamentos de marcha
// node pc/exportar-ancoras.mjs --ancoras    só origens das técnicas
// node pc/exportar-ancoras.mjs --conferir   validar recursos sem gravar
//
// Posições relativas ao combatente, em unidades do MMD, antes de aplicar
// direção, câmera e porte visual. X à direita, Y para baixo, Z para trás.
import assert from 'node:assert/strict'
import {inflateSync} from 'node:zlib'
import {existsSync, openSync, closeSync, readSync, readFileSync, writeFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import {resolve} from 'node:path'
const aqui = fileURLToPath(new URL('.', import.meta.url))
const raiz = ['../', '../../../../', '../../../../../'].map(s => new URL(s, import.meta.url))
  .find(p => existsSync(new URL('src/modelos/disco.mjs',p)))
const {base, lerDisco} = await import(new URL('src/modelos/disco.mjs', raiz))
const {abrir, animacao} = await import(new URL('src/modelos/malha.mjs', raiz))
const completo = existsSync(resolve(aqui, 'src/movimento.rs'))
const dir = existsSync(resolve(aqui,'recursos/dados')) ? resolve(aqui, 'recursos/dados') : aqui
const ler = nome => JSON.parse(readFileSync(
  resolve(completo || ['impactos.json','ancoras.json'].includes(nome) ? dir :
    resolve(process.env.DW_GUINDASTE_BASE || process.env.DW_MELTDOWN_BASE || process.env.DW_AURORA_BASE || process.env.DW_ARREMESSO_BASE || process.env.DW_LAGRIMA_BASE || process.env.DW_TREMAR_BASE || process.env.DW_TEMPESTADE_BASE || process.env.DW_VENENO_BASE || process.env.DW_ESTATICA_BASE || process.env.DW_LASER_BASE || process.env.DW_FURACAO_BASE || process.env.DW_FEIXE_BASE || process.env.DW_MERGULHO_BASE || process.env.DW_AGULHA_BASE || process.env.DW_GIRO_BASE || process.env.DW_VENTO_BASE || process.env.DW_INVERNO_BASE || process.env.DW_GIGA_BASE || process.env.DW_NUVEM_BASE || resolve(base,'pc'),'recursos/dados'), nome),
  'utf8'))
const conferir = process.argv.includes('--conferir')
function emitir(nome, dados) {
  // Na cópia avulsa, conferir os recursos anteriores sem os regravar.
  const checar = conferir || (!completo && nome !== 'ancoras.json')
  if (checar) assert.deepEqual(ler(nome), dados)
  else writeFileSync(resolve(dir, nome), JSON.stringify(dados) + '\n')
  console.log(nome, dados.length, 'registros', checar ? 'conferidos' : 'gravados')
}

const modelos = new Map(lerDisco().map(r => [r.id, r]))
const banco = new Map()
function modelo(r) {
  if (!banco.has(r.id)) banco.set(r.id, abrir(r))
  return banco.get(r.id)
}
function faixa(r, canal) {
  const m = modelo(r)
  const clipe = m.clipes.find(c => c.id === canal)
  return clipe && animacao(m, clipe).quadros
}
function equivalente(r) {
  // Os figurantes de eventos às vezes têm só as ações necessárias à cena.
  // Exigir tanto a mesma espécie quanto o mesmo encadeamento e objetos.
  return [...modelos.values()].find(o => o.id < r.id && o.nome === r.nome &&
    JSON.stringify(o.ossos) === JSON.stringify(r.ossos))
}

// BTL_startWalkingAnimation seleciona 0x24 ou 0x23. Preservar os intervalos
// de tempo, pois a primeira pose ainda não avançou. No PC o ciclo de marcha
// e a frequência de atualização da simulação são decididos pelo jogo.
function marcha(r) {
  const q = faixa(r, 36), d = faixa(r, 35)
  if (!q || !d) return
  function passo(poses) {
    const media = (poses[0][8] - poses.at(-1)[8]) / (poses.length - 1)
    assert(Number.isFinite(media) && media > 0, 'Marcha inválida em ' + r.nome)
    return poses.slice(1).map((pose, i) => poses[i][8] - pose[8])
  }
  return [passo(q), passo(d)]
}
function deslocamentos() {
  const resultado = [], herdados = [], semMarcha = []
  for (const r of modelos.values()) {
    if ([0, 116, 118].includes(r.id)) continue
    let par = marcha(r)
    if (!par) {
      const fonte = equivalente(r)
      if (fonte && (par = marcha(fonte))) herdados.push(r.id)
    }
    if (par) resultado.push([r.id, ...par])
    else semMarcha.push(r.id)
  }
  console.log('Marchas próprias', resultado.length - herdados.length,
    'equivalentes', herdados.length, 'sem clipes', semMarcha.join(','))
  assert.deepEqual(resultado.find(([id]) => id === 3)[1].slice(0, 6), [30, 20, 25, 40, 80, 75])
  assert.deepEqual(resultado.find(([id]) => id === 19)[1].slice(0, 6), [30, 30, 30, 67.5, 67.5, 60])
  return resultado
}

// Transformar da junta até a raiz sem a inversão dos eixos para o visor.
// BTL_REL.BIN +0x192B8 usa o índice do esqueleto, não o da peça TMD.
// Ordem local idêntica à de cena.mjs: translação × Rx × Ry × Rz × escala.
function ancorar(ossos, pose, osso, [x, y, z]) {
  const rad = Math.PI / 2048
  for (let j = osso >= 0 && osso < ossos.length ? osso : 0; j >= 0; j = ossos[j][1]) {
    const k = 9 * j
    x *= pose[k] / 4096
    y *= pose[k + 1] / 4096
    z *= pose[k + 2] / 4096
    const rx = pose[k + 3] * rad, ry = pose[k + 4] * rad, rz = pose[k + 5] * rad
    const a = x * Math.cos(rz) - y * Math.sin(rz)
    const b = x * Math.sin(rz) + y * Math.cos(rz)
    const c = z * Math.cos(ry) - a * Math.sin(ry)
    x = a * Math.cos(ry) + z * Math.sin(ry)
    y = b * Math.cos(rx) - c * Math.sin(rx)
    z = b * Math.sin(rx) + c * Math.cos(rx)
    // Incluir o avanço da raiz durante o golpe. É o recuo ou a investida
    // a partir do apoio inicial, omitido na malha de exibição do ATC.
    x += pose[k + 6]
    y += pose[k + 7]
    z += pose[k + 8]
  }
  assert([x, y, z].every(Number.isFinite))
  return [x, y, z].map(n => Math.round(n) || 0)
}

// Odor Spray recalcula o ponto articulado nas onze emissões. A simulação
// aplica o rumo real separadamente. Aqui a origem é o caso local de rumo 0.
function tabelasEmissao() {
  const arq = resolve(existsSync(resolve(aqui,'src/atores.rs')) ? aqui : process.env.DW_GUINDASTE_BASE || resolve(aqui,'../pc'), 'src/atores.rs')
  const fonte = readFileSync(arq, 'utf8')
  const m = /const\s+CLIPES_ODOR\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(m, 'CLIPES_ODOR ausente em atores.rs')
  const trios = JSON.parse('[' + m[1].trim().replace(/,$/,'') + ']')
  assert.deepEqual(trios, [[11,47,46],[39,47,41],[53,50,49],[73,46,41],[87,47,46],[135,46,46]])
  const a = /const\s+CLIPES_AGUA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(a, 'CLIPES_AGUA ausente em atores.rs')
  const usuariosAgua = JSON.parse('[' + a[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosAgua.length, 20)
  assert.equal(usuariosAgua.reduce((s,c) => s+c[2],0), 650)
  const b = /const\s+CLIPES_MAGMA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(b, 'CLIPES_MAGMA ausente em atores.rs')
  const usuariosMagma = JSON.parse('[' + b[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosMagma.length, 23)
  assert.equal(usuariosMagma.reduce((s,c) => s+c[2],0), 973)
  const p = /const\s+CLIPES_PERFUME\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(p, 'CLIPES_PERFUME ausente em atores.rs')
  const usuariosPerfume = JSON.parse('[' + p[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosPerfume.length, 20)
  assert.equal(usuariosPerfume.reduce((s,c) => s+c[2],0), 591)
  const t = /const\s+CLIPES_TOSS\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(t, 'CLIPES_TOSS ausente em atores.rs')
  const usuariosToss = JSON.parse('[' + t[1].trim().replace(/,$/,'') + ']')
  assert.deepEqual(usuariosToss, [[11,51,47],[39,51,45],[53,54,47],[73,48,45],[87,50,47]])
  assert.equal(usuariosToss.reduce((s,c) => s+c[2],0), 231)
  const n = /const\s+CLIPES_NUVEM\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(n, 'CLIPES_NUVEM ausente em atores.rs')
  const usuariosNuvem = JSON.parse('[' + n[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosNuvem.length,21)
  assert.equal(usuariosNuvem.reduce((s,c) => s+c[2],0),731)
  const g = /const\s+CLIPES_GIGA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(g, 'CLIPES_GIGA ausente em atores.rs')
  const usuariosGiga = JSON.parse('[' + g[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosGiga.length,31)
  assert.equal(usuariosGiga.reduce((s,c) => s+c[2],0),1313)
  const inv = /const\s+CLIPES_INVERNO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(inv, 'CLIPES_INVERNO ausente em atores.rs')
  const usuariosInverno = JSON.parse('[' + inv[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosInverno.length,22)
  assert.equal(usuariosInverno.reduce((s,c) => s+c[2],0),1077)
  const ven = /const\s+CLIPES_VENTO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(ven, 'CLIPES_VENTO ausente em atores.rs')
  const usuariosVento = JSON.parse('[' + ven[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosVento.length,20)
  assert.equal(usuariosVento.reduce((s,c) => s+c[2],0),550)
  const gir = /const\s+CLIPES_GIRO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(gir, 'CLIPES_GIRO ausente em atores.rs')
  const usuariosGiro = JSON.parse('[' + gir[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosGiro.length,25)
  assert.equal(usuariosGiro.reduce((s,c) => s+c[2],0),1105)
  const agl = /const\s+CLIPES_AGULHA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(agl, 'CLIPES_AGULHA ausente em atores.rs')
  const usuariosAgulha = JSON.parse('[' + agl[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosAgulha.length,17)
  assert.equal(usuariosAgulha.reduce((s,c) => s+c[2],0),396)
  const mrg = /const\s+CLIPES_MERGULHO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(mrg, 'CLIPES_MERGULHO ausente em atores.rs')
  const usuariosMergulho = JSON.parse('[' + mrg[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosMergulho.length,33)
  assert.equal(usuariosMergulho.reduce((s,c) => s+c[2],0),1697)
  const fx = /const\s+CLIPES_FEIXE\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(fx, 'CLIPES_FEIXE ausente em atores.rs')
  const usuariosFeixe = JSON.parse('[' + fx[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosFeixe.length,17)
  assert.equal(usuariosFeixe.reduce((s,c) => s+c[2],0),747)
  const fc = /const\s+CLIPES_FURACAO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(fc, 'CLIPES_FURACAO ausente em atores.rs')
  const usuariosFuracao = JSON.parse('[' + fc[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosFuracao.length,19)
  assert.equal(usuariosFuracao.reduce((s,c) => s+c[2],0),1497)
  const hl = /const\s+CLIPES_LASER\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(hl, 'CLIPES_LASER ausente em atores.rs')
  const usuariosLaser = JSON.parse('[' + hl[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosLaser.length,17)
  assert.equal(usuariosLaser.reduce((s,c) => s+c[2],0),650)
  const se = /const\s+CLIPES_ESTATICA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(se, 'CLIPES_ESTATICA ausente em atores.rs')
  const usuariosEstatica = JSON.parse('[' + se[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosEstatica.length,21)
  assert.equal(usuariosEstatica.reduce((s,c) => s+c[2],0),581)
  const pp = /const\s+CLIPES_VENENO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(pp, 'CLIPES_VENENO ausente em atores.rs')
  const usuariosVeneno = JSON.parse('[' + pp[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosVeneno.length,18)
  assert.equal(usuariosVeneno.reduce((s,c) => s+c[2],0),774)
  const ptmp = /const\s+CLIPES_TEMPESTADE\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(ptmp, 'CLIPES_TEMPESTADE ausente em atores.rs')
  const usuariosTempestade = JSON.parse('[' + ptmp[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosTempestade.length,18)
  assert.equal(usuariosTempestade.reduce((s,c) => s+c[2],0),1228)
  const ptrm = /const\s+CLIPES_TREMAR\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(ptrm, 'CLIPES_TREMAR ausente em atores.rs')
  const usuariosTremar = JSON.parse('[' + ptrm[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosTremar.length,25)
  assert.equal(usuariosTremar.reduce((s,c) => s+c[2],0),965)
  const plag = /const\s+CLIPES_LAGRIMA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(plag, 'CLIPES_LAGRIMA ausente em atores.rs')
  const usuariosLagrima = JSON.parse('[' + plag[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosLagrima.length,13)
  assert.equal(usuariosLagrima.reduce((s,c) => s+c[2],0),312)
  const parr = /const\s+CLIPES_ARREMESSO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(parr, 'CLIPES_ARREMESSO ausente em atores.rs')
  const usuariosArremesso = JSON.parse('[' + parr[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosArremesso.length,4)
  assert.equal(usuariosArremesso.reduce((s,c) => s+c[2],0),122)
  const paur = /const\s+CLIPES_AURORA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(paur, 'CLIPES_AURORA ausente em atores.rs')
  const usuariosAurora = JSON.parse('[' + paur[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosAurora.length,9)
  assert.equal(usuariosAurora.reduce((s,c) => s+c[2],0),593)
  const pmel = /const\s+CLIPES_MELTDOWN\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(pmel, 'CLIPES_MELTDOWN ausente em atores.rs')
  const usuariosMeltdown = JSON.parse('[' + pmel[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosMeltdown.length,11)
  assert.equal(usuariosMeltdown.reduce((s,c) => s+c[2],0),706)
  const pguin = /const\s+CLIPES_GUINDASTE\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
  assert(pguin, 'CLIPES_GUINDASTE ausente em atores.rs')
  const usuariosGuindaste = JSON.parse('[' + pguin[1].trim().replace(/,$/,'') + ']')
  assert.equal(usuariosGuindaste.length,9)
  assert.equal(usuariosGuindaste.reduce((s,c) => s+c[2],0),527)
  // SLUS_010.32 USA. A tabela de seno e cosseno Q12 ocupa oito setores
  // mais o fragmento inicial no deslocamento 0x87960 do executável.
  const fd = openSync(resolve(base, 'local/disc/Digimon World (USA).bin'), 'r')
  const trig = Buffer.alloc(4096*4)
  try {
    const ler = (alvo,inicio,n,pos) => {
      const p = (148338 + Math.floor(pos/2048))*2352 + 24 + pos%2048
      assert.equal(readSync(fd,alvo,inicio,n,p),n)
    }
    const cab=Buffer.alloc(8)
    ler(cab,0,8,0)
    assert.equal(cab.toString('ascii'),'PS-X EXE')
    for(let i=0;i<trig.length;){
      const pos=0x87960+i, n=Math.min(trig.length-i,2048-pos%2048)
      ler(trig,i,n,pos)
      i+=n
    }
  } finally { closeSync(fd) }
  assert.deepEqual([0,2,4096,4098].map(i=>trig.readInt16LE(i)),[0,4096,4096,0])
  return {trios,trig,usuariosAgua,usuariosMagma,usuariosPerfume,usuariosToss,usuariosNuvem,usuariosGiga,usuariosInverno,usuariosVento,usuariosGiro,usuariosAgulha,usuariosMergulho,usuariosFeixe,usuariosFuracao,usuariosLaser,usuariosEstatica,usuariosVeneno,usuariosTempestade,usuariosTremar,usuariosLagrima,usuariosArremesso,usuariosAurora,usuariosMeltdown,usuariosGuindaste}
}

// Truncamento por canal e por produto de matriz, como em 8009B804 e
// 8009B0C0 do SLUS. Aplicar escala por coluna depois de girar a junta.
function origemQ12(r,clipe,osso,ponto,t,trig,passos,golpe) {
  function quadro({mmd:raw,ossos},clipe,t){
   let p=clipe.inicio
   function ler(){p+=2;return raw.readInt16LE(p-2)}
   const cab=ler()
   assert((cab&32767)>=t)
   const pos=ossos.map((_,i)=>Array.from({length:9},(_,j)=>i&&(j>=3||cab<0)?ler():j<3?4096:0))
   const vel=pos.map(l=>l.map(()=>()=>0))
   function canal(d,n){
     assert(n>0)
     let r=n, s=Math.abs(d%n), v=Math.trunc(d/n)
     return ()=>{r-=s;if(r>0)return v;r+=n;return v+Math.sign(d)}
   }
   for(let i=1;i<=t;i++){
      pos.forEach((l,j)=>l.forEach((_,k)=>l[k]+=vel[j][k]()))
      if (golpe===14 && clipe.id===33 && (raw.readUInt16LE(p)>>>12)===1) p+=2
      while((raw.readUInt16LE(p)&4095)===i){
        const op=(ler()&65535)>>12
        if(op===0){
          while(raw.readInt16LE(p)<0){
              let mask=ler(), n=ler()
              for(let u=0;u<9;u++) if(mask&(0x4000>>u))vel[mask&63][u]=canal(ler(),n)
          }
        }else if(op===3)p+=6
        else if([2,4].includes(op))p+=2
        else if(op!==1)throw Error('MMD '+op)
      }
   }
   return pos
  }
  function sc(a){
    const p=4*(a&4095)
    return [trig.readInt16LE(p),trig.readInt16LE(p+2)]
  }
  const q=(x,y)=>(x*y)>>12
  function local([x,y,z]){
    const [sx,cx]=sc(x),[sy,cy]=sc(y),[sz,cz]=sc(z)
    const a=q(cz,-sy), b=q(sz,-sy)
    return [
      [q(cz,cy),q(-sz,cy),sy],
      [q(sz,cx)-q(a,sx),q(cz,cx)+q(b,sx),q(-cy,sx)],
      [q(sz,sx)+q(a,cx),q(cz,sx)-q(b,cx),q(cy,cx)]
    ]
  }
  const dot=(r,v)=>(r[0]*v[0]+r[1]*v[1]+r[2]*v[2])>>12
  const aplicar=(r,t,v)=>r.map((l,i)=>t[i]+dot(l,v))
  function projetar({juntas,ponto},rumo){
    let r=local([0,rumo,0]), t=[0,0,0]
    for (const j of juntas){
      // ScaleMatrix, SLUS 8009B0C0, escala coluna a coluna após a rotação.
      const m=local(j.slice(3)).map(l=>l.map((x,k)=>q(x,j[k])))
      t=aplicar(r,t,j.slice(6))
      r=r.map(l=>[0,1,2].map(k=>dot(l,[m[0][k],m[1][k],m[2][k]])))
    }
    return aplicar(r,t,ponto)
  }
  const clip=modelo(r).clipes.find(c=>c.id===clipe)
  // Em Charm Perfume, 46 e 86 emitem da própria raiz.
  const raizDoPerfume = osso===0 && clipe===47 && [46,86].includes(r.id)
  // Nos 19 demais usuários da nuvem a emissão é da própria raiz.
  const raizDaNuvem = golpe===10 && osso===0 && ![6,14].includes(r.id)
  // Winter Blast não usa a junta do lançador. A origem nominal é nula.
  const raizDoInverno = golpe===18 && osso===0 && ponto.every(v=>v===0)
  // Wind Cutter usa a junta 1 de Birdramon e Saberdramon e a 2 de Piximon.
  const raizDoVento = golpe===13 && osso===0 && ![21,55,106].includes(r.id)
  // No Spinning Shot a junta só difere da raiz em oito fichas.
  const raizDoGiro = golpe===9 && osso===0 && ![5,33,45,50,51,55,95,169].includes(r.id)
  // Apenas Etemon, MetalEtemon e a ficha de campo de Etemon usam a junta 4.
  const raizDoMergulho = golpe===47 && osso===0 && ![42,65,162].includes(r.id)
  const raizDoTremar = golpe===40 && osso===0 && ![12,34,48,63,154].includes(r.id)
  const raizDoArremesso = golpe===50 && osso===0 && [11,53,87].includes(r.id)
  const raizDaLagrima = golpe===23 && osso===0 && ponto.every(v=>v===0)
  const raizDaEstatica = golpe===12 && osso===0 && ponto[0]===0
  const raizNoPiso = (golpe===15 || golpe===7) && osso===0 && ponto.every(v=>v===0)
  const raizDoFeixe = golpe===1 && osso===0 && r.id===56
  const raizDaAgulha = golpe===19 && osso===0 && [23,104,108].includes(r.id)
  assert(clip && (osso>0 || raizDoPerfume || raizDaNuvem || raizDoInverno || raizDoVento || raizDoGiro || raizDaAgulha || raizDoMergulho || raizDoFeixe || raizNoPiso || raizDaEstatica || raizDoTremar || raizDaLagrima || raizDoArremesso) && osso<r.ossos.length)
  const pose=quadro(r,clip,t)
  // A raiz pode ter avançado ou recuado. Conferir a translação contra
  // os passos nominais e deixar a simulação decidir o deslocamento real.
  let x=0,z=0
  if (passos) {
    assert.equal(passos.length,r.mmd.readUInt16LE(clip.inicio)&32767)
    for (const [dx,dz] of passos.slice(0,t)) { x+=dx; z+=dz }
  }
  assert.deepEqual(pose[0],[4096,4096,4096,0,0,0,x,0,z])
  const juntas=[]
  for(let i=osso;i>0;i=r.ossos[i][1])juntas.unshift(pose[i])
  return projetar({juntas,ponto},0)
}

if (!process.argv.includes('--passos')) {
  const {tecnicas} = ler('impactos.json')
  const {especies} = ler('combate.json')
  const resultado = []
  const chutes = [], ferroes = [], punhos = [], gelo = [], raios = [], odor = [], agua = [], magma = [], perfume = [], toss = [], nuvem = [], giga = [], inverno = [], vento = [], giro = [], agulha = [], mergulho = [], feixe = [], furacao = [], laser = [], estatica = [], veneno = [], tempestade = [], tremar = [], lagrima = [], arremesso = [], aurora = [], meltdown = [], guindaste = []
  const {trios, trig, usuariosAgua, usuariosMagma, usuariosPerfume, usuariosToss, usuariosNuvem, usuariosGiga, usuariosInverno, usuariosVento, usuariosGiro, usuariosAgulha, usuariosMergulho, usuariosFeixe, usuariosFuracao, usuariosLaser, usuariosEstatica, usuariosVeneno,usuariosTempestade,usuariosTremar,usuariosLagrima,usuariosArremesso,usuariosAurora,usuariosMeltdown,usuariosGuindaste} = tabelasEmissao()
  const passosAgua = ler('passos-agua.json')
  const passosMagma = ler('passos-magma.json')
  const passosPerfume = ler('passos-perfume.json')
  const passosToss = ler('passos-toss.json')
  const passosNuvem = ler('passos-nuvem.json')
  const passosGiga = ler('passos-giga.json')
  const passosInverno = ler('passos-inverno.json')
  const passosVento = ler('passos-vento.json')
  const passosGiro = ler('passos-giro.json')
  const passosAgulha = ler('passos-agulha.json')
  const passosMergulho = ler('passos-mergulho.json')
  const passosFeixe = ler('passos-feixe.json')
  const passosFuracao = ler('passos-furacao.json')
  const passosLaser = ler('passos-laser.json')
  const passosEstatica = ler('passos-estatica.json')
  const passosGuindaste = ler('passos-guindaste.json')
  const passosMeltdown = ler('passos-meltdown.json')
  const passosAurora = ler('passos-aurora.json')
  const passosArremesso = ler('passos-arremesso.json')
  const passosLagrima = ler('passos-lagrima.json')
  const passosTremar = ler('passos-tremar.json')
  const passosTempestade = ler('passos-tempestade.json')
  const passosVeneno = ler('passos-veneno.json')
  for (const golpe of [2, 3, 37, 43, 44, 48, 38, 46, 17, 11, 49, 20, 4, 36, 54, 10, 16, 18, 13, 9, 19, 47, 1, 15, 5, 12, 32, 14, 40, 23, 50, 22, 7, 24]) {
    const clipes = {24: guindaste, 7: meltdown, 22: aurora, 50: arremesso, 23: lagrima, 40: tremar, 14: tempestade, 32: veneno, 12: estatica, 5: laser, 15: furacao, 1: feixe, 47: mergulho, 19: agulha, 9: giro, 13: vento, 18: inverno, 16: giga, 10: nuvem, 54: toss, 36: perfume, 4: magma, 20: agua, 49: odor, 11: raios, 17: gelo, 38: ferroes, 44: chutes, 46: punhos, 48: chutes}[golpe]
    const {origens, janela, preparacao, intervalo = 1} = tecnicas.find(t => t.id === golpe)
    // O 54 mede a junta em q1..36, mas lança as cinco bolas só em q36.
    const [inicio, fim] = golpe === 54 || golpe === 13 || golpe === 9 || golpe === 19 || golpe === 1 || golpe === 32 || golpe === 14 || golpe === 23 || golpe === 50 || golpe === 22 ? preparacao : janela
    if (golpe === 54) {
      assert.deepEqual(janela,[36,36])
      assert.deepEqual(preparacao,[1,36])
    }
    if (golpe === 10) {
      assert.deepEqual(janela,[21,21])
      assert.deepEqual(preparacao,[1,1])
    }
    if (golpe === 16) assert.deepEqual(janela, [27,41])
    if (golpe === 13) {
      assert.deepEqual(janela, [14,14])
      assert.deepEqual(preparacao,[1,15])
      assert.equal(origens.length,37)
    }
    if (golpe === 18) {
      assert.deepEqual(janela, [10,10])
      assert.equal(origens.length,43)
      assert(origens.every(([,osso,x,y,z])=>osso===0 && x===0 && y===0 && z===0))
    }
    if (golpe === 9) {
      assert.deepEqual(janela,[24,27])
      assert.deepEqual(preparacao,[1,39])
      assert.equal(origens.length,40)
    }
    if (golpe === 19) {
      // A seção 448 só copia a origem final de q12 ao disparar em q13.
      assert.deepEqual(janela,[13,13])
      assert.deepEqual(preparacao,[1,12])
      assert.equal(origens.length,40)
    }
    if (golpe === 22) {
      assert.deepEqual(janela,[1,1])
      assert.deepEqual(preparacao,[1,56])
      assert.equal(origens.length,18)
      for(const o of origens) assert.deepEqual(o.slice(1),[1,0,0,0])
    }
    if (golpe === 50) {
      assert.deepEqual(janela,[21,21])
      assert.deepEqual(preparacao,[1,21])
      assert.equal(origens.length,8)
      assert.deepEqual(origens.filter(o=>especies[o[0]].golpes.includes(50)).map(o=>o.slice(0,2)), [[11,0],[39,12],[53,0],[87,0]])
    }
    if (golpe === 23) {
      assert.deepEqual(janela,[5,12])
      assert.deepEqual(preparacao,[1,14])
      assert.equal(origens.length,22)
      assert(origens.every(o=>o.slice(1).every(v=>v===0)))
    }
    if (golpe === 40) {
      assert.deepEqual(janela,[23,23])
      assert.equal(origens.length,38)
      assert.deepEqual(origens.filter(o=>o[1]>0&&especies[o[0]].golpes.includes(40)).map(o=>o[0]),[12,34,48,63,154])
    }
    if (golpe === 14) {
      assert.deepEqual(janela,[25,25])
      assert.deepEqual(preparacao,[60,81])
      assert.equal(origens.length,25)
      assert(origens.every(o=>o[1]>0))
    }
    if (golpe === 32) {
      assert.deepEqual(janela,[11,11])
      assert.deepEqual(preparacao,[11,31])
      assert.equal(origens.length,26)
      assert(origens.every(o=>o[1]>0))
    }
    if (golpe === 12) {
      assert.deepEqual(janela,[12,14])
      assert.equal(origens.length,34)
      assert(origens.every(([,osso,x,y,z])=>osso===0 && x===0 && y<0 && z<0))
    }
    if (golpe === 5) {
      assert.deepEqual(janela,[21,21])
      assert.equal(origens.length,30)
      assert(origens.every(o=>o[1]>0))
    }
    if (golpe === 24) {
      assert.deepEqual(janela,[21,21])
      assert.equal(origens.length,18)
      assert(origens.every(o=>o[1]>0))
    }
    if (golpe === 7) {
      assert.deepEqual(janela,[7,7])
      assert.equal(origens.length,16)
      assert(origens.every(o=>o.slice(1).every(v=>v===0)))
    }
    if (golpe === 15) {
      assert.deepEqual(janela,[24,24])
      assert.equal(origens.length,33)
      assert(origens.every(o=>o.slice(1).every(v=>v===0)))
    }
    if (golpe === 1) {
      assert.deepEqual(janela,[28,28])
      assert.deepEqual(preparacao,[1,28])
      assert.equal(origens.length,28)
    }
    if (golpe === 47) {
      assert.deepEqual(janela,[23,33])
      assert.equal(origens.length,43)
    }
    assert.equal(intervalo, golpe === 32 ? 10 : golpe === 9 ? 3 : golpe === 49 ? 2 : 1)
    for (const [id, osso, x, y, z] of origens) {
      const r = modelos.get(id)
      if (!r) continue
      // Preservar os espaços vazios entre as 16 técnicas de cada ficha.
      function ataque(fonte) {
        const slot = especies[fonte.id].golpes.indexOf(golpe)
        return slot < 0 ? null : faixa(fonte, 46 + slot)
      }
      let quadros = ataque(r)
      if (clipes && !especies[id].golpes.includes(golpe)) continue
      if (!quadros) {
        const fonte = equivalente(r)
        if (fonte) quadros = ataque(fonte)
      }
      if (!quadros) continue
      if (clipes) {
        const slot = especies[id].golpes.indexOf(golpe)
        // O 14 termina seu clipe de 19 poses antes do disparo da nuvem.
        const terminaAntes = golpe === 14 || (golpe === 10 && id === 14 && quadros.length === 19)
          || (golpe === 9 && ((id === 5 && quadros.length === 37) || (id === 55 && quadros.length === 35)))
        assert(slot >= 0 && (quadros.length >= fim || terminaAntes) && quadros.length < 256)
        clipes.push([id, 46 + slot, quadros.length])
      }
      for (let tick = inicio; tick <= fim; tick += (golpe === 9 ? 1 : intervalo)) {
        if (golpe === 49 || golpe === 20 || golpe === 4 || golpe === 36 || golpe === 54 || golpe === 10 || golpe === 16 || golpe === 18 || golpe === 13 || golpe === 9 || golpe === 19 || golpe === 47 || golpe === 1 || golpe === 15 || golpe === 5 || golpe === 12 || golpe === 32 || golpe === 14 || golpe === 40 || golpe === 23 || golpe === 50 || golpe === 22 || golpe === 7 || golpe === 24) {
          const clipe = 46 + especies[id].golpes.indexOf(golpe)
          if (golpe === 20) assert(passosAgua[id], 'Passos de Water Blit ausentes para '+id)
          if (golpe === 4) assert(passosMagma[id], 'Passos de Magma Bomb ausentes para '+id)
          if (golpe === 36) assert(passosPerfume[id], 'Passos de Charm Perfume ausentes para '+id)
          if (golpe === 54) assert(passosToss[id], 'Passos de Rnd Spd Toss ausentes para '+id)
          if (golpe === 10) assert(passosNuvem[id], 'Passos de Electric Cloud ausentes para '+id)
          if (golpe === 16) assert(passosGiga[id], 'Passos de Giga Freeze ausentes para '+id)
          if (golpe === 18) assert(passosInverno[id], 'Passos de Winter Blast ausentes para '+id)
          if (golpe === 13) assert(passosVento[id], 'Passos de Wind Cutter ausentes para '+id)
          if (golpe === 22) {
            // API45 acompanha a peça 1 até a leitura final em q56.
            // A seção de dano preserva esse centro, inclusive no q64.
            assert.equal(passosAurora[id]?.length,quadros.length)
            const local = origemQ12(r, clipe, osso, [x,y,z], tick, trig, passosAurora[id], golpe)
            resultado.push([golpe,id,tick,...local])
            continue
          }
          if (golpe === 50) {
            // A API05 recalcula a junta em cada ciclo de preparação.
            // O projétil copia a origem de q21 antes do primeiro passo.
            assert.equal(passosArremesso[id]?.length,quadros.length)
            const local = origemQ12(r, clipe, osso, [x,y,z], tick, trig, passosArremesso[id], golpe)
            resultado.push([golpe,id,tick,...local])
            continue
          }
          if (golpe === 23) {
            // A API05 abre a raiz e repete nos pares de q2 a q14 para
            // os respingos. A mira da gota sobre o alvo é independente.
            if (tick!==1 && tick%2) continue
            assert.equal(passosLagrima[id]?.length,quadros.length)
            const local = origemQ12(r, clipe, osso, [x,y,z], tick, trig, passosLagrima[id], golpe)
            assert.deepEqual(local,[0,0,0])
            resultado.push([golpe,id,tick,...local])
            continue
          }
          if (golpe === 40) {
            // A raiz chama API05 em q23. O filho copia a posição e zera Y.
            assert.equal(passosTremar[id]?.length,quadros.length)
            const local = origemQ12(r, clipe, osso, [x,y,z], tick, trig, passosTremar[id], golpe)
            resultado.push([golpe,id,tick,...local])
            continue
          }
          if (golpe === 14) {
            // API45, estrelas da decoração. A primeira pose de #33 entra
            // após manter o último quadro do ataque por mais um ciclo.
            const n = quadros.length
            assert.equal(passosTempestade[id]?.length,n)
            const repouso = tick > n + 1
            const t = repouso ? (tick-n-2) % faixa(r,33).length + 1 : Math.min(n,tick)
            const local = origemQ12(r, repouso ? 33 : clipe, osso, [x,y,z], t, trig,
                repouso ? null : passosTempestade[id], golpe)
            resultado.push([golpe,id,tick,...local])
            continue
          }
          if (golpe === 32) {
            assert.equal(passosVeneno[id]?.length,quadros.length)
            const fonte = id===169 ? equivalente(r) : r
            const canal = 46 + especies[fonte.id].golpes.indexOf(golpe)
            if (id===169) assert(fonte.id===51 && clipe===50 && canal===54)
            const local = origemQ12(fonte, canal, osso, [x,y,z], tick, trig, passosVeneno[id], golpe)
            resultado.push([golpe,id,tick,...local])
            continue
          }
          if (golpe === 12) assert.equal(passosEstatica[id]?.length,quadros.length)
          if (golpe === 5) assert.equal(passosLaser[id]?.length,quadros.length)
          if (golpe === 24) assert.equal(passosGuindaste[id]?.length,quadros.length)
          if (golpe === 7) assert.equal(passosMeltdown[id]?.length,quadros.length)
          if (golpe === 15) assert.equal(passosFuracao[id]?.length,quadros.length)
          if (golpe === 1) assert.equal(passosFeixe[id]?.length,quadros.length)
          if (golpe === 47) assert.equal(passosMergulho[id]?.length,quadros.length)
          if (golpe === 19) assert.equal(passosAgulha[id]?.length,quadros.length)
          if (golpe === 9) {
            const passos = passosGiro[id]
            const n = quadros.length
            assert.equal(passos?.length,n)
            const fonte = id===169 ? equivalente(r) : r
            if (id===169) assert(fonte.id===51 && clipe===48)
            const canal = 46 + especies[fonte.id].golpes.indexOf(golpe)
            // Greymon e Piximon retêm a última pose por um ciclo, depois
            // retornam ao repouso de combate #33. As emissões já ocorreram.
            const repouso = tick > n+1
            const t = repouso ? tick-n-1 : Math.min(tick,n)
            const local = origemQ12(fonte, repouso ? 33 : canal, osso, [x,y,z], t, trig, repouso ? null : passos, golpe)
            // Retomada de Piximon em 55base+.efe, depois dos disparos.
            // #33 isolado começa em Y=-200, a transição sai a +5/ciclo.
            if (id===55 && tick>=38) {
              assert.deepEqual(local,[0,-200,0])
              local[1]+=5*(tick-37)
            }
            resultado.push([golpe,id,tick,...local])
            continue
          }
          // A chave é a idade do evento. Em Magma Bomb a raiz encerra em q27
          // e o tiro conserva a última pose e os pés armazenados em q26.
          const passos = golpe===20 ? passosAgua[id] : golpe===4 ? passosMagma[id] :
            golpe===36 ? passosPerfume[id] : golpe===54 ? passosToss[id] :
            golpe===10 ? passosNuvem[id] : golpe===16 ? passosGiga[id] : golpe===18 ? passosInverno[id] :
            golpe===13 ? passosVento[id] : golpe===19 ? passosAgulha[id] : golpe===47 ? passosMergulho[id] :
            golpe===1 ? passosFeixe[id] : golpe===15 ? passosFuracao[id] : golpe===7 ? passosMeltdown[id] : golpe===24 ? passosGuindaste[id] : golpe===5 ? passosLaser[id] : golpe===12 ? passosEstatica[id] : null
          // Electric Cloud lê a junta uma vez ao iniciar. A chave é o
          // disparo em q21. Somar os pés de q1, independentemente da marcha.
          const pose = golpe===10 ? preparacao[0] : golpe===4 ? tick-1 : tick
          const local = origemQ12(r, clipe, osso, [x,y,z], pose, trig, passos, golpe)
          resultado.push([golpe, id, tick, ...local])
          continue
        }
        // Os eventos do MMD contam a pose inicial como 1. O fim da janela
        // de Red Inferno pode ultrapassar o clipe (Agumon termina em 35).
        let pose = quadros[Math.min(tick, quadros.length) - 1]
        if (golpe === 11 || golpe === 46 || golpe === 17) {
          // A simulação avança a raiz com passos inteiros e pode barrá-los.
          // Preservar apenas o movimento articulado neste vetor local.
          pose = pose.slice()
          pose.fill(0, 6, 9)
        }
        const local = ancorar(r.ossos, pose, osso, [x, y, z])
        if (golpe === 17 && (id === 6 || id === 130)) {
          // Mesma pose nas duas fichas de Devimon. Em MAYO00 a rotação
          // 1025 leva a junta 2 de (1400,0,1300) a (1148,-168,1299).
          // Compensar o arredondamento da matriz nesta única emissão.
          assert.deepEqual(local, [0,-167,-251])
          local.splice(0,3, 1,-168,-251)
        }
        resultado.push([golpe, id, tick, ...local])
      }
    }
  }
  assert.deepEqual(resultado.find(([g, id]) => g === 2 && id === 3), [2, 3, 11, 0, -178, -137])
  assert.deepEqual(resultado.find(([g, id, t]) => g === 37 && id === 19 && t === 7),
    [37, 19, 7, 20, -110, -650])
  // A investida de Sonic Jab deve cobrir os seis ticks de cada ficha apta.
  for (const [id, ficha] of especies.entries()) {
    if (!ficha.golpes.includes(43)) continue
    const linhas = resultado.filter(([g, especie]) => g === 43 && especie === id)
    assert.deepEqual(linhas.map(r => r[2]), [9, 10, 11, 12, 13, 14])
    if (id === 3) assert.deepEqual(linhas[0], [43, 3, 9, 0, -85, -335])
  }
  assert.equal(new Set(resultado.map(r => r.slice(0, 3).join('/'))).size, resultado.length)
  // Os dois chutes têm o mesmo nome, mas fichas e clipes distintos.
  chutes.sort((a, b) => a[0] - b[0])
  const tardios = [[26, 47, 35], [33, 46, 59], [36, 53, 45], [75, 46, 59], [148, 46, 35]]
  assert.deepEqual(chutes.filter(([id]) => especies[id].golpes.includes(48)), tardios)
  assert.equal(new Set(chutes.map(c => c[0])).size, 45)
  for (const [id] of tardios) {
    const linhas = resultado.filter(([g, e]) => g === 48 && e === id)
    assert.deepEqual(linhas.map(r => r[2]), [23, 24, 25, 26])
    assert.deepEqual(linhas.map(r => r[5]), id === 36 ? [-500, -487, -475, -462]
      : id === 26 || id === 148 ? [-1060, -1055, -1050, -1050] : [-442, -499, -485, -471])
  }
  const ids = especies.flatMap((f, id) => f.golpes.includes(44) ? [id] : [])
  assert.equal(ids.length, 40)
  assert.deepEqual(chutes.filter(([id]) => especies[id].golpes.includes(44)).map(c => c[0]), ids)
  for (const id of ids) {
    const linhas = resultado.filter(([g, especie]) => g === 44 && especie === id)
    assert.deepEqual(linhas.map(r => r[2]), [11, 12, 13, 14])
    if (id === 5) assert.deepEqual(linhas[0], [44, 5, 11, 0, -110, -470])
    if (id === 175) assert.deepEqual(linhas[0], [44, 175, 11, 0, -100, -405])
  }
  // Ninjamon domina as duas técnicas. A vaga 52 do ferrão não é a 49 do chute.
  ferroes.sort((a,b) => a[0] - b[0])
  assert.deepEqual(ferroes.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(38) ? [id] : []))
  assert.equal(ferroes.length, 16)
  assert.equal(ferroes.reduce((s, c) => s + c[2], 0), 429)
  assert.deepEqual(ferroes.find(c => c[0] === 58), [58,52,51])
  assert.deepEqual(chutes.find(c => c[0] === 58), [58,49,31])
  for (const [id] of ferroes) {
    const linhas = resultado.filter(([g,e]) => g === 38 && e === id)
    assert.deepEqual(linhas.map(r => r[2]), [10,11,12,13])
    if (id === 19) assert.deepEqual(linhas[0], [38,19,10,0,-110,-615])
  }
  punhos.sort((a,b) => a[0] - b[0])
  assert.deepEqual(punhos.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(46) ? [id] : []))
  assert.equal(punhos.length, 49)
  assert.equal(punhos.reduce((s, c) => s + c[2], 0), 1151)
  for (const [id] of punhos) {
    const linhas = resultado.filter(([g,e]) => g === 46 && e === id)
    assert.deepEqual(linhas.map(r => r[2]), [11,12,13,14])
    if (id === 40) assert.deepEqual(linhas[0].slice(3), [-12,-237,-439])
    if (id === 92) assert.deepEqual(linhas[0].slice(3), [60,-170,-345])
    if ([80,97,103].includes(id)) assert.deepEqual(linhas.map(r => r.slice(3)),
      [[7,-50,-276],[6,-52,-278],[4,-53,-281],[4,-53,-281]])
  }
  gelo.sort((a,b) => a[0] - b[0])
  assert.deepEqual(gelo.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(17) ? [id] : []))
  assert.equal(gelo.length, 18)
  assert.equal(gelo.reduce((s, c) => s + c[2], 0), 621)
  const emissao = resultado.filter(([g]) => g === 17)
  assert.equal(emissao.length, 18)
  assert.deepEqual(emissao.find(r => r[1] === 22), [17,22,16,0,0,-200])
  assert.deepEqual(emissao.find(r => r[1] === 23), [17,23,16,0,-200,-250])
  raios.sort((a,b) => a[0] - b[0])
  assert.deepEqual(raios.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(11) ? [id] : []))
  assert.equal(raios.length, 26)
  assert.equal(raios.reduce((s, c) => s + c[2], 0), 858)
  const centros = resultado.filter(([g]) => g === 11)
  assert.equal(centros.length, 26)
  assert.deepEqual(centros.find(r => r[1] === 50), [11,50,16,0,-140,-260])
  odor.sort((a,b) => a[0] - b[0])
  assert.deepEqual(odor, trios)
  assert.deepEqual(odor.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(49) ? [id] : []))
  const nuvens = resultado.filter(([g]) => g === 49)
  assert.equal(nuvens.length,66)
  for(const [id] of odor) {
    const linhas = nuvens.filter(r => r[1] === id)
    assert.deepEqual(linhas.map(r => r[2]), [15,17,19,21,23,25,27,29,31,33,35])
  }
  assert.deepEqual(nuvens.find(r => r[1] === 53), [49,53,15,-2,-45,31])
  assert.deepEqual(nuvens.find(r => r[1] === 53 && r[2] === 35), [49,53,35,0,-73,16])
  assert.deepEqual(nuvens.find(r => r[1] === 135), [49,135,15,0,-72,-64])
  assert.deepEqual(nuvens.find(r => r[1] === 73), [49,73,15,0,-98,-37])
  agua.sort((a,b) => a[0] - b[0])
  assert.deepEqual(agua, usuariosAgua)
  assert.deepEqual(agua.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(20) ? [id] : []))
  assert.deepEqual(agua.map(c => c[0]), Object.keys(passosAgua).map(Number))
  const jatos = resultado.filter(([g]) => g === 20)
  assert.equal(jatos.length,20)
  assert(jatos.every(r => r[2]===20))
  // Rumo 0, sem translação da raiz. Em q20 Seadramon já recuou 13 em Z,
  // Coelamon está em +30, Otamamon em (-15,+89). Não somar duas vezes.
  for (const [id,x,y,z] of [[10,-46,-227,-107],[23,6,-255,-175],[49,0,-266,-112],
                             [109,57,-57,-177],[164,0,-146,-49]]) {
    assert.deepEqual(jatos.find(r => r[1]===id), [20,id,20,x,y,z])
  }
  magma.sort((a,b) => a[0] - b[0])
  assert.deepEqual(magma, usuariosMagma)
  assert.deepEqual(magma.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(4) ? [id] : []))
  assert.deepEqual(magma.map(c => c[0]), Object.keys(passosMagma).map(Number))
  const bombas = resultado.filter(([g]) => g === 4)
  assert.equal(bombas.length,23)
  assert(bombas.every(r => r[2]===27))
  for (const [id,x,y,z] of [[3,0,-172,-110],[5,5,-149,-245],[9,0,-513,-18],
                             [10,-1,-435,-185],[154,215,-283,204],[175,0,-362,75]]) {
    assert.deepEqual(bombas.find(r => r[1]===id), [4,id,27,x,y,z])
  }
  perfume.sort((a,b) => a[0] - b[0])
  assert.deepEqual(perfume, usuariosPerfume)
  assert.deepEqual(perfume.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(36) ? [id] : []))
  assert.deepEqual(perfume.map(c => c[0]), Object.keys(passosPerfume).map(Number))
  const flores = resultado.filter(([g]) => g === 36)
  assert.equal(flores.length,320)
  for (const [id] of perfume) {
    assert.deepEqual(flores.filter(r => r[1]===id).map(r => r[2]), Array.from({length:16},(_,k)=>6+k))
  }
  for (const [id,x,y,z] of [[10,44,-499,-23],[25,0,-218,-6],[46,0,-170,30],
                             [111,0,-299,-92],[141,-5,-181,-139],[175,0,-119,-98]]) {
    assert.deepEqual(flores.find(r => r[1]===id && r[2]===21), [36,id,21,x,y,z])
  }
  toss.sort((a,b) => a[0] - b[0])
  assert.deepEqual(toss, usuariosToss)
  assert.deepEqual(toss.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(54) ? [id] : []))
  assert.deepEqual(toss.map(c => c[0]), Object.keys(passosToss).map(Number))
  const cargas = resultado.filter(([g]) => g === 54)
  assert.equal(cargas.length,180)
  for (const [id,x,y,z] of [[11,-20,-448,-8],[39,-79,-302,-273],[53,0,-261,-32],
                             [73,-79,-302,-273],[87,-20,-448,-8]]) {
    const linhas = cargas.filter(r => r[1]===id)
    assert.deepEqual(linhas.map(r => r[2]), Array.from({length:36},(_,k)=>1+k))
    assert.deepEqual(linhas.at(-1), [54,id,36,x,y,z])
  }
  nuvem.sort((a,b) => a[0] - b[0])
  assert.deepEqual(nuvem, usuariosNuvem)
  assert.deepEqual(nuvem.map(c => c[0]), especies.flatMap((f,id) => f.golpes.includes(10) ? [id] : []))
  assert.deepEqual(nuvem.map(c => c[0]), Object.keys(passosNuvem).map(Number))
  const eletricas = resultado.filter(([g]) => g === 10)
  assert.equal(eletricas.length,21)
  assert(eletricas.every(r=>r[2]===21))
  for (const [id,x,y,z] of [[6,-50,-491,-163],[14,0,-422,-70],[20,-49,-537,-56],
                             [33,0,-650,150],[37,0,-515,-40],[67,0,-800,0],[107,0,-655,-40]]) {
    assert.deepEqual(eletricas.find(r=>r[1]===id), [10,id,21,x,y,z])
  }
  // Mesmo nos cinco múltiplos de três, o visual da emissão usa esta junta.
  giga.sort((a,b) => a[0] - b[0])
  assert.deepEqual(giga, usuariosGiga)
  assert.deepEqual(giga.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(16) ? [id] : []))
  assert.deepEqual(giga.map(c=>c[0]), Object.keys(passosGiga).map(Number))
  const cristais = resultado.filter(([g]) => g === 16)
  assert.equal(cristais.length,465)
  for(const [id] of giga) {
    const idades = cristais.filter(r=>r[1]===id).map(r=>r[2])
    assert.deepEqual(idades,Array.from({length:15},(_,i)=>27+i))
  }
  for(const [id,q,x,y,z] of [[6,27,0,-224,-132],[6,41,0,-268,-106],
      [10,27,18,-163,-154],[22,41,-32,-140,-211],[35,41,-7,-150,-194],
      [104,27,-54,-153,-111],[130,41,0,-268,-106],[144,27,5,-127,-201],
      [172,41,-18,-380,-194]]) {
    assert.deepEqual(cristais.find(r=>r[1]===id && r[2]===q), [16,id,q,x,y,z])
  }
  inverno.sort((a,b) => a[0] - b[0])
  assert.deepEqual(inverno, usuariosInverno)
  assert.deepEqual(inverno.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(18) ? [id] : []))
  assert.deepEqual(inverno.map(c=>c[0]), Object.keys(passosInverno).map(Number))
  // O EFE 274 usa a junta 1 de cada alvo na idade 47 da seção, sem trajetória.
  assert.deepEqual(resultado.filter(([g])=>g===18), inverno.map(([id])=>[18,id,10,0,0,0]))
  vento.sort((a,b) => a[0] - b[0])
  assert.deepEqual(vento, usuariosVento)
  assert.deepEqual(vento.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(13) ? [id] : []))
  assert.deepEqual(vento.map(c=>c[0]), Object.keys(passosVento).map(Number))
  const rajadas = resultado.filter(([g])=>g===13)
  assert.equal(rajadas.length,300)
  for (const [id] of vento) {
    assert.deepEqual(rajadas.filter(r=>r[1]===id).map(r=>r[2]),Array.from({length:15},(_,i)=>i+1))
  }
  for (const [id,x,y,z] of [[7,0,-180,-170],[21,0,-248,-100],[33,0,-650,150],
      [55,109,-451,-210],[67,0,-350,-80],[106,0,-248,-100],[151,0,-125,0]]) {
    assert.deepEqual(rajadas.find(r=>r[1]===id && r[2]===14), [13,id,14,x,y,z])
  }
  giro.sort((a,b) => a[0] - b[0])
  assert.deepEqual(giro, usuariosGiro)
  assert.deepEqual(giro.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(9) ? [id] : []))
  assert.deepEqual(giro.map(c=>c[0]), Object.keys(passosGiro).map(Number))
  const arcos = resultado.filter(([g])=>g===9)
  assert.equal(arcos.length,975)
  for (const [id] of giro) {
    assert.deepEqual(arcos.filter(r=>r[1]===id).map(r=>r[2]),Array.from({length:39},(_,i)=>i+1))
  }
  assert.deepEqual(arcos.filter(r=>r[1]===169).map(r=>r.slice(2)), arcos.filter(r=>r[1]===51).map(r=>r.slice(2)))
  for(const [id,q,x,y,z] of [[5,24,0,-160,15],[5,27,0,-165,15],[33,24,0,-164,18],
      [33,27,0,-180,16],[55,24,0,-216,0],[55,39,0,-190,0],[6,24,1,2,3]]) {
    assert.deepEqual(arcos.find(r=>r[1]===id&&r[2]===q),[9,id,q,x,y,z])
  }
  agulha.sort((a,b) => a[0] - b[0])
  assert.deepEqual(agulha, usuariosAgulha)
  assert.deepEqual(agulha.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(19) ? [id] : []))
  assert.deepEqual(agulha.map(c=>c[0]), Object.keys(passosAgulha).map(Number))
  const agulhas = resultado.filter(([g])=>g===19)
  assert.equal(agulhas.length,204)
  for (const [id] of agulha) {
    assert.deepEqual(agulhas.filter(r=>r[1]===id).map(r=>r[2]),Array.from({length:12},(_,i)=>i+1))
  }
  mergulho.sort((a,b) => a[0] - b[0])
  assert.deepEqual(mergulho, usuariosMergulho)
  assert.deepEqual(mergulho.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(47) ? [id] : []))
  assert.deepEqual(mergulho.map(c=>c[0]), Object.keys(passosMergulho).map(Number))
  const investidas = resultado.filter(([g])=>g===47)
  assert.equal(investidas.length,363)
  for (const [id] of mergulho) {
    assert.deepEqual(investidas.filter(r=>r[1]===id).map(r=>r[2]),Array.from({length:11},(_,i)=>i+23))
  }
  for (const id of [65,162]) {
    assert.deepEqual(investidas.filter(r=>r[1]===id).map(r=>r.slice(2)), investidas.filter(r=>r[1]===42).map(r=>r.slice(2)))
  }
  feixe.sort((a,b) => a[0] - b[0])
  assert.deepEqual(feixe, usuariosFeixe)
  assert.deepEqual(feixe.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(1) ? [id] : []))
  assert.deepEqual(feixe.map(c=>c[0]), Object.keys(passosFeixe).map(Number))
  const origensFeixe = resultado.filter(([g])=>g===1)
  assert.equal(origensFeixe.length,476)
  for (const [id] of feixe) {
    assert.deepEqual(origensFeixe.filter(r=>r[1]===id).map(r=>r[2]),Array.from({length:28},(_,i)=>i+1))
  }
  for (const [id,base] of [[104,9],[106,21],[141,19],[143,21],[88,47]]) {
    assert.deepEqual(origensFeixe.filter(r=>r[1]===id).map(r=>r.slice(2)), origensFeixe.filter(r=>r[1]===base).map(r=>r.slice(2)))
  }
  furacao.sort((a,b) => a[0] - b[0])
  assert.deepEqual(furacao, usuariosFuracao)
  assert.deepEqual(furacao.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(15) ? [id] : []))
  assert.deepEqual(furacao.map(c=>c[0]), Object.keys(passosFuracao).map(Number))
  // A seção +5CE de Hurricane toma os pés do ciclo 24 e zera a altura.
  const origensFuracao = resultado.filter(([g])=>g===15)
  assert.deepEqual(origensFuracao,furacao.map(([id])=>[15,id,24,0,0,0]))
  laser.sort((a,b) => a[0] - b[0])
  assert.deepEqual(laser, usuariosLaser)
  assert.deepEqual(laser.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(5) ? [id] : []))
  assert.deepEqual(laser.map(c=>c[0]), Object.keys(passosLaser).map(Number))
  const origensLaser = resultado.filter(([g])=>g===5)
  assert.deepEqual(origensLaser.map(r=>r.slice(1,3)),laser.map(([id])=>[id,21]))
  for(const [id,base] of [[84,3],[98,3],[88,47],[101,69],[133,9]]){
    assert.deepEqual(origensLaser.find(r=>r[1]===id).slice(2),origensLaser.find(r=>r[1]===base).slice(2))
  }
  estatica.sort((a,b) => a[0] - b[0])
  assert.deepEqual(estatica, usuariosEstatica)
  assert.deepEqual(estatica.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(12) ? [id] : []))
  assert.deepEqual(estatica.map(c=>c[0]), Object.keys(passosEstatica).map(Number))
  const origensEstatica = tecnicas.find(t=>t.id===12).origens
  assert.deepEqual(resultado.filter(([g])=>g===12),estatica.flatMap(([id])=>{
    const ponto = origensEstatica.find(r=>r[0]===id).slice(2)
    return [12,13,14].map(q=>[12,id,q,...ponto])
  }))
  tremar.sort((a,b) => a[0] - b[0])
  assert.deepEqual(tremar, usuariosTremar)
  assert.deepEqual(tremar.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(40) ? [id] : []))
  assert.deepEqual(tremar.map(c=>c[0]), Object.keys(passosTremar).map(Number))
  const origensTremar = resultado.filter(([g])=>g===40)
  assert.deepEqual(origensTremar.map(r=>r.slice(1,3)),tremar.map(([id])=>[id,23]))
  // TRM1, LAG1, ARR1, AUR1, MEL1 e PCR1 compartilham somente poses idênticas. Incluir no
  // confronto as faixas guardadas no canal 2 dos ATCs de Tear Drop.
  function conferirBanco(nome, assinatura, blocos, gestosEsperados) {
    const pasta = completo ? dir :
      resolve(process.env.DW_GUINDASTE_BASE || process.env.DW_MELTDOWN_BASE || process.env.DW_AURORA_BASE || process.env.DW_ARREMESSO_BASE || process.env.DW_LAGRIMA_BASE || resolve(base,'pc'),'recursos/dados')
    const bytes = readFileSync(resolve(pasta,nome))
    assert.equal(bytes.toString('ascii',0,4),assinatura)
    const gestos = []
    let bloco = 0
    for (let pos = 4; pos < bytes.length; bloco++) {
      const tamanho = bytes.readUInt32LE(pos), quantidade = bytes.readUInt32LE(pos+4)
      pos += 8
      assert(quantidade>0 && quantidade<=gestosEsperados.length && tamanho>0 && pos+quantidade*4+tamanho<=bytes.length)
      const ids = Array.from({length:quantidade},(_,i)=>bytes.readUInt32LE(pos+i*4))
      pos += quantidade*4
      const dados = inflateSync(bytes.subarray(pos,pos+tamanho), {maxOutputLength:20000000})
      assert(dados.readUInt32LE(0)>0 && !dados.readUInt32LE(4) && !dados.readUInt32LE(8))
      for(const id of ids)gestos.push([id,dados.readUInt32LE(12)])
      pos += tamanho
    }
    assert.equal(bloco,blocos)
    assert.deepEqual(gestos.sort((a,b)=>a[0]-b[0]), gestosEsperados.map(([id,_,n])=>[id,n]))
    console.log("Banco",assinatura,bloco,"blocos",gestos.length,"gestos")
  }
  conferirBanco('poses-tremar.dat','TRM1',18,tremar)
  guindaste.sort((a,b)=>a[0]-b[0])
  assert.deepEqual(guindaste,usuariosGuindaste)
  assert.deepEqual(guindaste.map(c=>c[0]),especies.flatMap((f,id)=>f.golpes.includes(24)?[id]:[]))
  assert.deepEqual(guindaste.map(c=>c[0]),Object.keys(passosGuindaste).map(Number))
  const origensGuindaste = resultado.filter(([g])=>g===24)
  assert.deepEqual(origensGuindaste.map(r=>r.slice(1,3)),guindaste.map(([id])=>[id,21]))
  assert.deepEqual(guindaste.filter(r=>r[1]===46),[[161,46,61]])
  assert.deepEqual(origensGuindaste.find(r=>r[1]===41).slice(2),origensGuindaste.find(r=>r[1]===161).slice(2))
  conferirBanco('poses-guindaste.dat','PCR1',8,guindaste.filter(r=>r[1]!==46))
  console.log("CLIPES_GUINDASTE",guindaste.length,"fichas",guindaste.reduce((n,f)=>n+f[2],0),"amostras de movimento",origensGuindaste.length,"origens q21, 1 canal do ATC")
  meltdown.sort((a,b)=>a[0]-b[0])
  assert.deepEqual(meltdown,usuariosMeltdown)
  assert.deepEqual(meltdown.map(c=>c[0]),especies.flatMap((f,id)=>f.golpes.includes(7)?[id]:[]))
  assert.deepEqual(meltdown.map(c=>c[0]),Object.keys(passosMeltdown).map(Number))
  // A raiz já deu o passo de q7. O filho preserva esse XZ, sem outro avanço.
  const origensMeltdown = resultado.filter(([g])=>g===7)
  assert.deepEqual(origensMeltdown,meltdown.map(([id])=>[7,id,7,0,0,0]))
  const doMonte = ([id])=>id===136 || id===174
  assert.deepEqual(meltdown.filter(doMonte),[[136,47,61],[174,46,86]])
  conferirBanco('poses-meltdown.dat','MEL1',9,meltdown.filter(c=>!doMonte(c)))
  console.log("CLIPES_MELTDOWN",meltdown.length,"fichas",meltdown.reduce((n,f)=>n+f[2],0),"amostras de movimento",origensMeltdown.length,"origens locais, 2 canais do Monte")
  aurora.sort((a,b)=>a[0]-b[0])
  assert.deepEqual(aurora,usuariosAurora)
  assert.deepEqual(aurora.map(c=>c[0]),especies.flatMap((f,id)=>f.golpes.includes(22)?[id]:[]))
  assert.deepEqual(aurora.map(c=>c[0]),Object.keys(passosAurora).map(Number))
  const origensAurora = resultado.filter(([g])=>g===22)
  assert.deepEqual(origensAurora.map(r=>r.slice(1,3)),aurora.flatMap(([id])=>Array.from({length:56},(_,i)=>[id,i+1])))
  conferirBanco('poses-aurora.dat','AUR1',9,aurora)
  console.log("CLIPES_AURORA",aurora.length,"fichas",aurora.reduce((n,f)=>n+f[2],0),"amostras de movimento",origensAurora.length,"origens locais")
  arremesso.sort((a,b)=>a[0]-b[0])
  assert.deepEqual(arremesso,usuariosArremesso)
  assert.deepEqual(arremesso.map(c=>c[0]),especies.flatMap((f,id)=>f.golpes.includes(50)?[id]:[]))
  assert.deepEqual(arremesso.map(c=>c[0]),Object.keys(passosArremesso).map(Number))
  const origensArremesso = resultado.filter(([g])=>g===50)
  assert.deepEqual(origensArremesso.map(r=>r.slice(1,3)),arremesso.flatMap(([id])=>Array.from({length:21},(_,i)=>[id,i+1])))
  conferirBanco('poses-arremesso.dat','ARR1',3,arremesso)
  console.log("CLIPES_ARREMESSO",arremesso.length,"fichas",arremesso.reduce((n,f)=>n+f[2],0),"amostras de movimento",origensArremesso.length,"origens locais")
  lagrima.sort((a,b)=>a[0]-b[0])
  assert.deepEqual(lagrima,usuariosLagrima)
  assert.deepEqual(lagrima.map(c=>c[0]),especies.flatMap((f,id)=>f.golpes.includes(23)?[id]:[]))
  assert.deepEqual(lagrima.map(c=>c[0]),Object.keys(passosLagrima).map(Number))
  const origensLagrima = resultado.filter(([g])=>g===23)
  assert.deepEqual(origensLagrima,lagrima.flatMap(([id])=>[1,2,4,6,8,10,12,14].map(q=>[23,id,q,0,0,0])))
  conferirBanco('poses-lagrima.dat','LAG1',8,lagrima.filter(r=>r[1]!==46))
  const nativos = lagrima.filter(r=>r[1]===46)
  assert.deepEqual(nativos.map(r=>r[0]),[49,61,109,110])
  const pcAtc = completo ? aqui : process.env.DW_GUINDASTE_BASE || process.env.DW_MELTDOWN_BASE || process.env.DW_AURORA_BASE || process.env.DW_ARREMESSO_BASE || process.env.DW_LAGRIMA_BASE || resolve(base,'pc')
  for(const [id,_,n] of [...nativos,...guindaste.filter(r=>r[1]===46)]) {
    const fd = openSync(resolve(pcAtc,'recursos/atores',id+'.atc'),'r')
    try {
      const cab = Buffer.alloc(40)
      assert.equal(readSync(fd,cab,0,cab.length,0),40)
      assert.equal(cab.readUInt32LE(4),id)
      assert.equal(cab.readUInt32LE(36),n)
    } finally { closeSync(fd) }
  }
  console.log("CLIPES_LAGRIMA",lagrima.length,"fichas",lagrima.reduce((n,f)=>n+f[2],0),"amostras de movimento",nativos.length,"canais do ATC",origensLagrima.length,"origens locais")
  console.log("CLIPES_TREMAR",tremar.length,"fichas",tremar.reduce((n,f)=>n+f[2],0),"amostras de movimento",origensTremar.length,"origens q23")
  const pontoTremar = id=>origensTremar.find(r=>r[1]===id).slice(2)
  for(const [id,base] of [[132,8],[139,17],[154,34],[158,38],[113,68],[63,48]]) {
    assert.deepEqual(pontoTremar(id),pontoTremar(base))
  }
  tempestade.sort((a,b) => a[0] - b[0])
  assert.deepEqual(tempestade, usuariosTempestade)
  assert.deepEqual(tempestade.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(14) ? [id] : []))
  assert.deepEqual(tempestade.map(c=>c[0]), Object.keys(passosTempestade).map(Number))
  const origensTempestade = resultado.filter(([g])=>g===14)
  assert.deepEqual(origensTempestade.map(r=>r.slice(1,3)),
    tempestade.flatMap(([id])=>Array.from({length:22},(_,i)=>[id,i+60])))
  veneno.sort((a,b) => a[0] - b[0])
  assert.deepEqual(veneno, usuariosVeneno)
  assert.deepEqual(veneno.map(c=>c[0]), especies.flatMap((f,id) => f.golpes.includes(32) ? [id] : []))
  assert.deepEqual(veneno.map(c=>c[0]), Object.keys(passosVeneno).map(Number))
  const origensVeneno = resultado.filter(([g])=>g===32)
  assert.deepEqual(origensVeneno.map(r=>r.slice(1,3)),veneno.flatMap(([id])=>[11,21,31].map(q=>[id,q])))
  for(const [id,base] of [[25,77],[25,99],[35,91],[46,164],[51,169]]) {
    const pontos = i=>origensVeneno.filter(r=>r[1]===i).map(r=>r.slice(2))
    assert.deepEqual(pontos(id),pontos(base))
  }
  emitir('clipes-megalo.json', raios)
  emitir('clipes-estatua.json', gelo)
  emitir('clipes-megaton.json', punhos)
  emitir('clipes-ferrao.json', ferroes)
  emitir('ancoras.json', resultado)
  emitir('clipes-chute.json', chutes)
}
if (!process.argv.includes('--ancoras')) emitir('passos.json', deslocamentos())
