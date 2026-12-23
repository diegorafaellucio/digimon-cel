// Teste local de Comparar.html. Use "node testar-galeria.cjs" depois do
// percurso --teste. O jogo e a galeria não precisam do Node para funcionar.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const vm = require("node:vm");

const arquivo = nome => path.join(__dirname, nome);
const ler = nome => fs.readFileSync(arquivo(nome), "utf8");
const html = ler("Comparar.html");
const imagens = new Set();
const elementos = {};
class Elemento {
  constructor() {
    this.value = "";
    this.filhos = [];
    this.style = { setProperty(chave, valor) { this[chave] = valor; } };
  }
  getAttribute(k) { return this[k]; }
  setAttribute(k, v) { this[k] = v; }
  addEventListener(k, f) { this[k] = f; }
  append(...itens) { this.filhos.push(...itens); }
  replaceChildren() { this.filhos = []; }
  set src(v) { this.foto = v; imagens.add(v); }
  get src() { return this.foto; }
}
const id = k => elementos[k] ??= new Elemento();
const botoes = [...html.matchAll(/<button[^>]*>([^<]+)/g)]
  .map(m => Object.assign(new Elemento(), { textContent: m[1] }));
const opcoes = k => [...html.split('<select id="' + k + '"')[1].split("</select>")[0]
  .matchAll(/<option value="([^"]*)">([^<]+)/g)].map(m => ({ value:m[1], textContent:m[2] }));
const window = new Elemento();
const contexto = vm.createContext({window, Image: Elemento, document: {
  getElementById: id,
  createElement: () => new Elemento(),
  querySelectorAll(seletor) { assert.equal(seletor, "nav button"); return botoes; }
}});
id("grupoPares").options = opcoes("grupoPares");
id("estadoMarco").value = "pendente";
for (const [, src, corpo] of html.matchAll(/<script(?: src="([^"]+)")?>([\s\S]*?)<\/script>/g)) {
  vm.runInContext(src ? ler(src) : corpo, contexto, {filename:src || "Comparar.html"});
}

const proporcao = nome => {
  const fd = fs.openSync(arquivo(nome), "r");
  try {
    const b = Buffer.alloc(24);
    assert.equal(fs.readSync(fd, b, 0, 24, 0), 24, nome);
    assert.equal(b.readUInt32BE(0), 0x89504e47, nome);
    return b.readUInt32BE(16) / b.readUInt32BE(20);
  } finally { fs.closeSync(fd); }
};
const telas = opcoes("par");
assert(telas.length >= 9);
for (const item of telas) {
  const seletor = id("par");
  seletor.value = item.value;
  seletor.selectedOptions = [item];
  seletor.change();
  window.pageshow();
  for (const [imagem, link, razao] of [["imgPs", "originalMenu", 4/3],["imgPc", "atualMenu", 16/9]]) {
    assert.equal(id(imagem).src, id(link).href);
    assert.equal(proporcao(id(imagem).src), razao, item.value);
    assert(id(imagem).alt.includes(item.textContent));
  }
}

const atalhos = new Set();
for (const b of botoes) {
  b.click();
  assert(id("antes").alt.includes(b.textContent));
  assert.equal(id("antes").src, id("a").href);
  assert.equal(id("depois").src, id("b").href);
  if (!id("jogo").hidden) imagens.add(id("jogo").href);
  if (!id("atalhoMapa").hidden) {
    const hash = id("atalhoMapa").href;
    assert(!atalhos.has(hash), hash);
    atalhos.add(hash);
    window.location = {hash};
    window.hashchange();
    assert.equal(b.hidden, false, hash);
    assert.equal(b["aria-pressed"], "true", hash);
  }
}
// Cada filtro regional precisa alcançar os seus pares, inclusive quando
// há duas comparações para a mesma área (mudança de malha e de entrada).
for (const {value} of id("grupoPares").options) {
  if (!/^[A-Z]{4}$/.test(value)) continue;
  id("grupoPares").value = value;
  id("grupoPares").change();
  const ativos = botoes.filter(b => !b.hidden);
  const esperados = [...atalhos].filter(s => s.startsWith("#mapa-" + value));
  assert.equal(ativos.length, esperados.length, value);
  assert(ativos.length > 0 && ativos.some(b => b["aria-pressed"] === "true"), value);
}
id("grupoPares").value = "";
id("grupoPares").change();
assert.equal(botoes.filter(b => !b.hidden).length, botoes.length);
for (const n of [0, 38, 100]) {
  id("corte").value = n;
  id("corte").input();
  assert.equal(id("quadro").style["--x"], n + "%");
}
for (const m of imagens) assert(proporcao(m) > 0, m);
// Cada versão física da praça e da vila precisa de um destino próprio na galeria.
// Detectar a falta da fachada mesmo que o Atlas consiga mostrar o relevo.
const praca = new Set();
const resumoPng = nome => require('node:crypto').createHash('sha256').update(fs.readFileSync(arquivo(nome))).digest('hex');
for (const [regiao, fim] of [['TWNA',13],['TWNB',24]]) for (let n = 2; n <= fim; n++) {
  const cod = regiao + String(n).padStart(2,'0');
  const hash = '#mapa-' + cod;
  assert(atalhos.has(hash),hash);
  window.location = {hash};
  window.hashchange();
  const antes = 'testes/' + cod + '-antes.png', depois = 'testes/passeio-' + cod + '.png';
  assert.equal(id('antes').src,antes);
  assert.equal(id('depois').src,depois);
  assert.equal(proporcao(antes),6/5);
  assert.equal(proporcao(depois),6/5);
  const assinatura = resumoPng(depois);
  assert.notEqual(assinatura,resumoPng(antes),cod);
  assert(!praca.has(assinatura),'Variante repetida em ' + cod);
  praca.add(assinatura);
}
assert.equal(id("fotos").filhos.filter(el => el.id === "copa").length, 1);
for (const [codigo, arquivo] of [["merito","merito"],["premios","vara-incrivel"],["combate","luta"],["grupo","area"],["duelo","simultaneo"]]) {
  window.location = {hash:"#mapa-interface-" + codigo};
  window.hashchange();
  assert.equal(id("grupoPares").value, "interface");
  assert.equal(id("antes").src, "testes/pc-anterior-" + arquivo + ".png");
  assert.equal(id("depois").src, "testes/classico-" + arquivo + ".png");
  assert.equal(proporcao(id("antes").src), 16/9);
  assert.equal(proporcao(id("depois").src), 16/9);
  assert.notEqual(resumoPng(id("antes").src),resumoPng(id("depois").src));
}
const pantano = id("fotos").filhos.filter(el => el.id === "pantano");
assert.equal(pantano.length,1);
assert.equal(pantano[0].href,"testes/classico-pantano-otamamon.png");
const fotosPantano = new Set();
for (const nome of ['otamamon','duelo','audiencia','feitico','cartas','vila','nevoa','encanto','guardiao','livre']) {
  const foto = 'testes/classico-pantano-' + nome + '.png';
  assert(imagens.has(foto),foto);
  assert.equal(proporcao(foto),16/9);
  fotosPantano.add(resumoPng(foto));
}
assert.equal(fotosPantano.size,10);
const arena = id("fotos").filhos.filter(el => el.id === "arena");
assert.equal(arena.length,1);
assert.equal(arena[0].href,"testes/classico-arena-greymon.png");
const fotosArena = new Set();
for (const nome of ['arena-greymon','arena-agenda','arena-ficha','arena-chave','arena-luta','arena-final','arena-premio','arena-recordes','copa-balcao','copa-regras','copa-chave','copa-coliseu','copa-luta','copa-final','copa-premio','horta-tanemon','horta-palmon','horta-vegiemon','expresso-entrada','expresso-balcao','expresso-destinos','restaurante-entrada','restaurante-balcao','restaurante-pratos','restaurante-refeicao','restaurante-giromon','vitrola','banca-vendedores','banca-compra']) {
  const foto = 'testes/classico-' + nome + '.png';
  assert(imagens.has(foto),foto);
  assert.equal(proporcao(foto),16/9);
  if (nome.startsWith("arena-")) fotosArena.add(resumoPng(foto));
}
assert.equal(fotosArena.size,8);
for (const [, ref] of ler("LEIA-ME.md").matchAll(/\]\(([^)]+)\)/g)) {
  if (ref.startsWith("https://")) continue;
  const [nome,ancora] = decodeURI(ref).split("#");
  assert(fs.existsSync(arquivo(nome)), nome);
  if (ancora?.startsWith("mapa-")) assert(atalhos.has("#" + ancora), ancora);
}

const linhas = nome => ler("testes/" + nome + ".tsv").trimEnd()
  .split(/\r?\n/).slice(1).map(l => l.split("\t"));
const areas = linhas("cenarios");
const marcos = linhas("recrutamentos");
const concluidos = marcos.filter(m => m[3] === "Implementado");
assert.equal(areas.length, 242);
assert.equal(marcos.length, 48);
assert.equal(id("pMarcos").value, concluidos.length);
const faltam = marcos.length - concluidos.length;
assert.equal(id("marcos").filhos.length, faltam || concluidos.length);
for (const [estado, quantidade] of [["pronto",concluidos.length],["pendente",faltam],["",marcos.length]]) {
  id("estadoMarco").value=estado;
  id("estadoMarco").change();
  assert.equal(id("marcos").filhos.length,quantidade);
}
assert(id("faltamMarcos").textContent.includes(concluidos.reduce((s,m) => s + Number(m[2]),0) + " de 100"));
const feitas = areas.filter(a => ["própria", "compartilhada"].includes(a[3])).length;
assert.equal(id("percentual").value, feitas);
assert(html.includes('value="' + feitas + '" max="242"'), "Atualize o resumo inicial");
for (const tipo of new Set(areas.map(a => a[3]))) {
  id("visual").value = tipo;
  id("visual").input();
  const n = id("regioes").filhos.reduce((s,r) => s + r.filhos.length - 1,0);
  assert.equal(n, areas.filter(a => a[3] === tipo).length, tipo);
}
window.location={hash:"#pendentes"};
window.hashchange();
assert.equal(id("visual").value,"terreno");
assert(id("regioes").filhos.every(grupo => grupo.open));
const faltantes = id("regioes").filhos.reduce((s,g)=>s+g.filhos.length-1,0);
assert.equal(faltantes,areas.filter(a=>a[3]==="terreno").length);
if (!faltantes) assert.equal(id("filtroInfo").textContent, "Nenhuma área usa terreno automático.");
id("visual").value="";id("visual").input();
for(const grupo of id("regioes").filhos){
  for(const linha of grupo.filhos.slice(1)){
    const link=linha.filhos[1].href;
    if(link) assert(atalhos.has(link),link);
  }
}
console.log(telas.length, "menus,", botoes.length, "pares,", atalhos.size, "atalhos,", imagens.size, "capturas.");
console.log(id("andamento").textContent, id("nMarcos").textContent);
