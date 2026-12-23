// Rode auditar.mjs antes de gerar o catálogo. --render recria as miniaturas.
import {base} from './disco.mjs'
import {resolve} from 'node:path'
import {execFileSync} from 'node:child_process'
import {readFileSync,writeFileSync,copyFileSync,mkdirSync} from 'node:fs'
import assert from 'node:assert/strict'
const modelos=JSON.parse(readFileSync(resolve(base,'local/modelos/validacao.json'),'utf8'))
const lotes=[[1,36],[37,73],[74,110],[111,127],[128,153],[154,179]]
const dir=resolve(base,'previas/catalogo')
mkdirSync(dir,{recursive:true})
const cards=[]
for(const [l,[ini,fim]] of lotes.entries()){
  const num=l+1,arquivo=resolve(dir,num+'.png')
  if(process.argv.includes('--render')){
    execFileSync(process.execPath,[resolve(base,'src/modelos/provar.mjs'),'lote'+num,ini+'-'+fim,'204','6','novo','-.67','0','1'])
    copyFileSync(resolve(base,'local/modelos/lote'+num+'.png'),arquivo)
  }
  const grupo=modelos.filter(m=>m.id>=ini&&m.id<=fim),linhas=Math.ceil(grupo.length/6)
  const png=readFileSync(arquivo)
  assert.equal(png.readUInt32BE(16),204*6)
  assert.equal(png.readUInt32BE(20),204*linhas)
  for(const [i,m] of grupo.entries()){
    if(!m.modo)continue
    assert.match(m.nome,/^[^<>"]+$/)
    const pos=(i%6)*20+'% '+Math.floor(i/6)*100/(linhas-1)+'%'
    const n=String(m.id).padStart(3,'0')
    const contagem=m.nivel3.toLocaleString('pt-BR')
    cards.push(`<a class="modelo" href="Modelos.html#${m.id}" data-chave="${m.nome.toLowerCase()} ${n}" data-modo="${m.modo}">
    <i aria-hidden="true" style="background: url('previas/catalogo/${num}.png') ${pos}/600% ${linhas*100}%"></i>
    <div><small>${n}</small><b>${m.nome}</b><span>${contagem} triângulos</span></div></a>`)
  }
}
assert.equal(cards.length,175)
const html=`<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Digimon World Cel • Catálogo 3D</title>
<style>
:root{color-scheme:dark;font:15px/1.4 "Segoe UI",system-ui,sans-serif;color:#f3f9ff;background:#0c1623;--teal:#69f4dc;--line:#29455e}
*{box-sizing:border-box}
body{margin:0 auto;width:min(1460px,94%);padding:32px 0}
h1{font-size:clamp(26px,3.3vw,44px);letter-spacing:-.04em;margin:0}
em{font:700 12px "Segoe UI",sans-serif;color:var(--teal);letter-spacing:.16em}
p,output,span{color:#aac6da}
p{margin:6px 0 16px}
nav,header,section{display:flex;align-items:center;gap:14px;flex-wrap:wrap}
header{justify-content:space-between}
nav{gap:22px}
a{color:var(--teal);text-decoration:none}
section{position:sticky;top:0;background:#0c1623f7;z-index:1;padding:12px 0;border-top:1px solid var(--line)}
input,select{padding:10px 14px;border-radius:9px;background:#162940;border:1px solid #385672;font:inherit;color:inherit;max-width:100%}
input{width:clamp(200px,26vw,420px)}
input::placeholder{color:#b3cadc}
output{margin-left:auto}
main{display:grid;gap:14px;grid-template-columns:repeat(auto-fill,minmax(min(190px,45%),1fr))}
.modelo{overflow:hidden;background:#162635;border-radius:14px;border:1px solid var(--line);display:block}
[hidden]{display:none}
.modelo:hover,.modelo:focus-visible{border-color:var(--teal);background:#183548}
:focus-visible{outline:2px solid #ffda80;outline-offset:2px}
.modelo div{padding:11px 12px;border-top:1px solid var(--line)}
i{display:block;aspect-ratio:1;width:100%}
b{color:white;display:block;overflow-wrap:anywhere}
small{float:right;letter-spacing:.04em;font-variant-numeric:tabular-nums;margin:2px 0 0 5px}
span{font-size:13px}
@media(max-width:600px){section{position:static;gap:8px}select,input{width:100%}main{gap:8px}.modelo div{padding:8px}small{float:none;display:block;margin:0}}
</style></head>
<body>
<header><div><em>DIGIMON WORLD CEL</em><h1>Catálogo 3D</h1></div>
<nav><a href="Modelos.html#3">Agumon</a><a href="Modelos.html#38">Drimogemon</a><a href="Comparar.html">Cenas do jogo</a></nav></header>
<p>Escolha um Digimon para abrir o visor. A contagem de triângulos corresponde ao detalhe máximo. Os números identificam as versões do disco.</p>
<section><input id="busca" type="search" placeholder="Buscar por nome ou número" aria-label="Buscar por nome ou número">
<select id="tipo" aria-label="Tipo de malha"><option value="">Todas as malhas</option><option value="1">Esculpidas à mão</option><option value="2">Originais refinadas</option></select>
<output id="contagem" aria-live="polite"></output></section>
<main>${cards.join('\n')}</main>
<p id="vazio" hidden>Nenhum modelo encontrado. Confira o nome ou selecione todas as malhas.</p>
<script>
const busca=document.querySelector('#busca'),tipo=document.querySelector('#tipo')
const modelos=document.querySelectorAll('.modelo')
function filtrar(){
 let total=0
 for(const a of modelos){
   a.hidden=!a.dataset.chave.includes(busca.value.trim().toLowerCase())||!!tipo.value&&tipo.value!==a.dataset.modo
   if(!a.hidden)total++
 }
 document.querySelector('#contagem').textContent=total+' de '+modelos.length
 document.querySelector('#vazio').hidden=total>0
}
busca.oninput=tipo.onchange=window.onpageshow=filtrar
filtrar()
</script></body></html>`
writeFileSync(resolve(base,'Catalogo.html'),html)
console.log(cards.length,'miniaturas de Digimon')

