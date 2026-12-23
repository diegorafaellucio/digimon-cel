// Exercita a simulação local sem escrever dados na pasta do jogo.
const fs=require("node:fs"), path=require("node:path"), vm=require("node:vm");
const assert=require("node:assert/strict");
const html=fs.readFileSync(path.join(__dirname,"Progresso.html"),"utf8");
const itens=new Map();
for(const [tag,id] of html.matchAll(/<[^>]+?\bid="([^"]+)"[^>]*>/g)){
  assert(!itens.has(id),id);
  itens.set(id,{style:{setProperty(k,v){this[k]=v}},value:Number(tag.match(/value="(\d+)"/)?.[1]),addEventListener(k,fn){this[k]=fn}});
}
let links=0;
for(const [,ref] of html.matchAll(/(?:src|href)="(.*?)"/g)){
  const [arq,fragmento]=ref.split("#");
  if(arq)assert(fs.existsSync(path.join(__dirname,arq)),arq);
  else assert(itens.has(fragmento),fragmento);
  links++;
}
// A tabela da página tem de refletir a medição, inclusive o bloqueio.
const tsv=nome=>fs.readFileSync(path.join(__dirname,"testes",nome+".tsv"),"utf8")
  .trimEnd().split(/\r?\n/).slice(1).map(l=>l.split("\t"));
const mapas=tsv("cenarios"),roteiros=tsv("recrutamentos");
const regras=nome=>JSON.parse(fs.readFileSync(path.join(__dirname,"recursos","dados",nome+".json"),"utf8"));
const golpesComTrajeto=new Set(regras("impactos").tecnicas.map(t=>t.id));
const fichasRivais=regras("combate").npcs;
assert.equal(fichasRivais.length,392);
assert.equal(new Set(fichasRivais.map(n=>n.area)).size,99);
assert.equal(mapas.filter(m=>m[3]==="própria").length,205);
assert.equal(mapas.filter(m=>m[3]==="compartilhada").length,37);
assert.equal(mapas.reduce((s,m)=>s+Number(m[5]),0),372);
assert.equal(roteiros.reduce((s,m)=>s+Number(m[2]),0),100);
assert.equal(roteiros.filter(m=>m[3]==="Implementado").length,48);
assert.equal(roteiros.flatMap(m=>m[1].split(",")).length,50);
for(const [valor,max] of [[roteiros.length,48],[mapas.length,242],[15,15],[golpesComTrajeto.size,58]]) {
  assert.ok(html.includes('<progress value="'+valor+'" max="'+max+'"'));
  assert.ok(html.includes(valor+"/"+max+" · "+(valor*100/max).toLocaleString("pt-BR",{maximumFractionDigits:1})+"%"));
}
assert.ok(!html.includes("20–30%"));
const casos=tsv("plano-colisoes");
assert.equal(casos.length,18);
assert.equal(new Set(casos.map(r=>r[0])).size,18);
const duelos=casos.filter(r=>r[6]);
assert.equal(duelos.length,17);
assert.equal(duelos.filter(r=>r[6]===r[7]).length,16);
assert.equal(duelos.filter(r=>r[9]===r[10]).length,13);
assert.equal(tsv("colisoes-ps1-livre").filter(r=>r[15]==="interrompido").length,4);
for(const r of duelos) {
  assert.equal(r[11],r[12],r[0]);
  assert.equal(r[13],"1",r[0]);assert.equal(r[14],"1",r[0]);
  assert.deepEqual(r[9].split(",").map(Number).map(Boolean),r[10].split(",").map(Number).map(Boolean),r[0]);
}
const segundos=t=>!t?"Sem ataque":t.split(",").map(n=>+n?(+n/20).toFixed(2).replace(".",","):"—").join(" · ");
for(const r of casos.filter(r=>r[9]!==r[10])) {
  const distancia={"Média distância":"Média","Perto":"Curta","Longe":"Longa"}[r[4]];
  const linha=[r[2],distancia,r[5],segundos(r[9]),segundos(r[10])].map(s=>"<td>"+s+"</td>").join("");
  assert.ok(html.includes(linha),r[0]);
}
const obter=k=>itens.get(k);
vm.runInNewContext(html.split("<script>")[1].split("</script>")[0],{document:{getElementById:obter}});
const choques=tsv("interrupcoes-ps1");
assert.equal(choques.length,7);
assert.deepEqual(choques.slice(0,3).map(r=>[r[5]-r[1],Number(r[8])]),[[11,82],[10,0],[9,0]]);
assert.deepEqual(choques.find(r=>r[0]==="sim-2").slice(3,7),["11","11","12","12"]);
assert.ok(html.includes('0,50 s') && html.includes('0,55 s'));
const abertura=tsv("duelo-ps1-mayo00");
const rodadas=tsv("sementes-mayo00");
const anteriores=tsv("sementes-B63418E9");
const ps1=tsv("sementes-ps1-mayo00").filter(r=>r[1]==="0")
  .map(r=>[r[2],r[16],r[8],r[9],r[10],r[4],r[6],r[5]]);
const series=[ps1,anteriores,rodadas];
for (const serie of series) {
  assert.equal(serie.length,32);
  assert.equal(new Set(serie.map(r=>r[0])).size,32);
  assert.ok(serie.every(r=>Number(r[4])<=Number(r[3])&&Number(r[5])*Number(r[6])===0));
}
const somar=(serie,k)=>serie.reduce((s,r)=>s+Number(r[k]),0);
const mediana=(serie,k)=>{
  const v=serie.map(r=>Number(r[k])).sort((a,b)=>a-b);
  return (v[15]+v[16])/2;
};
const campo=(nome,op)=>{
  const linha=[nome,...series.map(op)].map(v=>"<td>"+String(v).replace(".",",")+"</td>").join("");
  assert.ok(html.includes(linha),linha);
};
campo("Vitórias do parceiro",s=>s.filter(r=>Number(r[5])>0).length+"/32");
campo("Sonic Jab do rival",s=>somar(s,4));
campo("Spit Fire do rival",s=>somar(s,3)-somar(s,4));
campo("Golpes iniciados pelo rival",s=>somar(s,3));
campo("PV finais do parceiro · mediana",s=>mediana(s,5));
campo("PM finais do parceiro · mediana",s=>mediana(s,7));
campo("Até o dano decisivo · mediana",s=>(Math.round(mediana(s,1)*5)/100).toFixed(2)+" s");
for (const s of series){
  const pct=(100*somar(s,4)/somar(s,3)).toFixed(1);
  assert.ok(html.includes('width:'+pct+'%"></i></div><b>'+pct.replace(".",",")+'%</b>'));
}
assert.deepEqual(series.map(s=>somar(s,4)),[92,89,90]);
assert.deepEqual(series.map(s=>somar(s,3)),[219,193,193]);
assert.equal(800-abertura.filter(r=>r[0]==="rival").reduce((s,r)=>s+Number(r[25]),0),377);
assert.equal(600-abertura.filter(r=>r[0]==="parceiro").reduce((s,r)=>s+Number(r[11]),0),270);
assert.equal(abertura.filter(r=>r[1]==="43").length,6);
for (const [dados,nome] of [[anteriores,"duelo-pc-B63418E9"],[rodadas,"duelo-pc-mayo00"]]){
  const pc=tsv(nome), r=dados[0];
  assert.equal(pc[0][1],abertura[0][9]);
  assert.equal(pc.filter(v=>v[3]==="43").length,Number(r[4]));
  assert.equal(pc.filter(v=>v[2]).length,Number(r[2]));
  assert.equal(pc.filter(v=>v[3]).length,Number(r[3]));
  assert.deepEqual(pc.at(-1).slice(4,8),[r[5],r[6],r[7],"300"]);
  assert.equal(pc.at(-1)[0],r[1]);
}
// Validar posições diretamente nas ações das 32 variações sem o controle.
for (const [nome,grupo,esperado] of [["sementes-ps1-golpes",ps1,"221,03"],["acoes-B63418E9",anteriores,"232,42"],["acoes-BD0BC162",rodadas,"234,13"]]) {
  const acoes=tsv(nome).filter(l=>Number(l[0])!==0);
  assert.equal(acoes.length, somar(grupo,2)+somar(grupo,3));
  const dist=acoes.filter(l=>l[3]==="rival"&&l[4]==="43").map(l=>Math.hypot(l.at(-4)-l.at(-2),l.at(-3)-l.at(-1))).sort((a,b)=>a-b);
  assert.equal(dist.length,somar(grupo,4));
  const m=Math.floor(dist.length/2);
  assert.equal(((dist[m]+dist[dist.length-1-m])/2).toFixed(2).replace(".",","),esperado);
  assert.ok(html.includes(esperado));
}
const referencias=tsv("distracoes-ps1").filter(r=>r[1]==="0");
const pausas=tsv("pausas-BD0BC162");
for (const [lado,nome,periodo] of [[0,"parceiro",720],[1,"rival",520]]) {
  const tentativas=referencias.filter(r=>r[3]===nome);
  const gravadas=tentativas.filter(r=>r[10]==="1").length;
  const oportunidades=rodadas.reduce((s,r)=>s+Math.floor(Number(r[1])/periodo),0);
  const eventos=pausas.filter(r=>Number(r[3])===lado && Number(r[2])%periodo===0);
  const esperado="<td>"+gravadas+"/"+tentativas.length+"</td><td>"+eventos.length+"/"+oportunidades+"</td>";
  assert.ok(html.includes(esperado),esperado);
}
const antes=fs.readFileSync(path.join(__dirname,"testes/distraido-repouso.png"));
const depois=fs.readFileSync(path.join(__dirname,"testes/distraido-C3BE8173.png"));
assert.ok(!antes.equals(depois));
const captura=nome=>fs.readFileSync(path.join(__dirname,"testes","reacao-"+nome+".png"));
assert.ok(!captura("repouso").equals(captura("CC70B748")));
for (const [lado,indice] of [["parceiro",2],["rival",3]]) {
  campo("Ataques do "+lado+" por minuto",s=>(1200*somar(s,indice)/somar(s,1)).toFixed(2));
}
const escolhas=tsv("pausa-parceiro");
assert.equal(escolhas.length,89);
assert.equal(escolhas.filter(r=>+r[1]===1).length,32);
assert.equal(escolhas.filter(r=>+r[4]===1).length,62);
assert.equal(escolhas.filter(r=>+r[1]===1 && +r[4]===1).length,5);
assert.ok(escolhas.every(r=>(+r[3]>=55?80:0)===+r[5]));
const duracoes=tsv("duracao-pausa");
assert.equal(duracoes.length,62);
assert.equal(duracoes.filter(r=>r[4]-r[1]===80).length,57);
assert.ok(duracoes.every(r=>+r[4]===Math.max(+r[1]+80,+r[2]+2)&&r[4]-r[3]===1));
const percurso=fs.readFileSync(path.join(__dirname,"testes","continuo-BD0BC162.txt"),"utf8");
for (const [id,nome,pv,pm,bits,n] of [[3,"Agumon",591,390,100,1],[164,"Palmon",407,180,1100,2],[152,"Kunemon",208,530,2300,3]]) {
 assert.ok(percurso.includes(`ator ${id}: ${pv} PV, ${pm} PM, ${bits} Bits, prosperidade ${n}`));
 assert.ok(html.includes([nome,pv,pm,bits.toLocaleString("pt-BR"),n].map(s=>"<td>"+s+"</td>").join("")));
}
const retorno=fs.readFileSync(path.join(__dirname,"testes","retorno-BD0BC162.txt"),"utf8");
assert.ok(retorno.includes("Betamon, ponte, banca e banco: 292 PV, 530 PM, 2200 Bits, prosperidade 4"));
assert.ok(retorno.includes("test result: ok. 1 passed"));
assert.ok(html.includes("48 de 48 marcos demonstrados em sequência"));
assert.ok(html.includes("48 marcos foram verificados na mesma ficha."));
assert.ok(html.includes("50 de 50 moradores"));
const relatorioCoral=fs.readFileSync(path.join(__dirname,"testes","coral-F4AAFDA4.txt"),"utf8");
for(const trecho of ["Digitamamon, 48 moradores, 96 de prosperidade", "Evolução natural 3 → 11 às 96 h", "WaruMonzaemon fase 3, PV 0", "Monzaemon, 49 moradores e 99 de prosperidade", "30 espaços, 50 moradores, 100 pontos", "Cidade próspera após 40 conversas, nível 3 e 100 de prosperidade.", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 21 passed; 0 failed;"])assert.ok(relatorioCoral.includes(trecho),trecho);
assert.ok(html.includes('id="cidade-prospera"'));
const relatorioCiclo=fs.readFileSync(path.join(__dirname,"testes","ciclo-C0A187F5.txt"),"utf8");
for(const trecho of ["Megadramon, 44 moradores e 86 de prosperidade", "Monte metalgreymon em 222", "Monte machinedramon em 225", "Desfecho, 47 moradores e 93 de prosperidade", "Monte digitamamon em 225", "Digitamamon, 48 moradores, 96 de prosperidade", "Botamon dia", "Evolução natural 1 → 2", "Evolução natural 2 →", "→ 11 às", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "berco_despedida_escolha_e_retorno_na_mesma_partida ... ok", "test result: ok."])assert.ok(relatorioCiclo.includes(trecho),trecho);
assert.ok(html.includes('id="renascimento"'));
const relatorioFim=fs.readFileSync(path.join(__dirname,"testes","desfecho-4ACD57BB.txt"),"utf8");
for(const trecho of ["Megadramon, 44 moradores e 86 de prosperidade", "Monte metalgreymon em 222", "Monte machinedramon em 225", "Desfecho, 47 moradores e 93 de prosperidade", "Na entrada da arena, repouso de", "Monte digitamamon em 225", "Digitamamon, 48 moradores, 96 de prosperidade", "filmes_reproduzem_todos_os_quadros_sem_pular_o_retorno ... ok", "recusar_cartao_mantem_ficha_no_titulo_e_preserva_pv_e_pm_ate_voltar ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 66 passed; 0 failed"])assert.ok(relatorioFim.includes(trecho),trecho);
const relatorioMega=fs.readFileSync(path.join(__dirname,"testes","megadramon-AB1190D5.txt"),"utf8");
for(const trecho of ["SkullGreymon, 43 moradores e 83 de prosperidade", "Monte airdramon em 204", "Monte rockmon em 210", "Monte devimon em 247", "Monte megadramon em 254", "Megadramon, 44 moradores e 86 de prosperidade", "airdramon_atinge_no_ciclo_sessenta_e_somente_a_vitoria_abre_a_cachoeira ... ok", "megadramon_recusa_deixa_passar_e_permite_tentar_de_novo ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 62 passed; 0 failed"])assert.ok(relatorioMega.includes(trecho),trecho);
const relatorioSkull=fs.readFileSync(path.join(__dirname,"testes","skullgreymon-F76A8F3A.txt"),"utf8");
for(const trecho of ["Frigimon, 42 moradores e 80 de prosperidade", "Mansão adversário 90, fase 3, rival 0 PV", "Mansão adversário 148, fase 3, rival 0 PV", "SkullGreymon, 43 moradores e 83 de prosperidade", "retomar_apenas_posicoes_presas_na_cela_antiga ... ok", "percurso_mansao_com_portas_e_resgate ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 58 passed; 0 failed"])assert.ok(relatorioSkull.includes(trecho),trecho);
const relatorioFri=fs.readFileSync(path.join(__dirname,"testes","frigimon-086D1648.txt"),"utf8");
for(const trecho of ["Mojyamon, nove trocas, 41 moradores, 78 de prosperidade", "Banana dourada: Greymon → Etemon", "Frigimon, 42 moradores e 80 de prosperidade", "frigimon_dupla_e_queda_com_as_dezessete_especies ... ok", "doenca_e_resgate_ate_a_saida_do_iglu ... ok", "convite_por_especie_e_anuncio_antes_dos_pontos ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 49 passed; 0 failed"])assert.ok(relatorioFri.includes(trecho),trecho);
const relatorioMoj=fs.readFileSync(path.join(__dirname,"testes","mojyamon-B7E1E7DC.txt"),"utf8");
for(const trecho of ["Raros, 40 moradores e 76 de prosperidade", "Mojyamon, nove trocas, 41 moradores, 78 de prosperidade", "Pesca na margem sul", "Cogumelos em MAYO02", "mojya_entrada_sul_usa_o_comerciante_e_nao_o_resgate_por_frio ... ok", "mojya_duas_entradas_distintas_em_frzl15 ... ok", "mojya_repetir_as_35_entregas_de_etemon_preserva_o_progresso_anterior ... ok", "mojyamon_tres_trajetos_e_discursos ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 38 passed; 0 failed"])assert.ok(relatorioMoj.includes(trecho),trecho);
const relatorioRaros=fs.readFileSync(path.join(__dirname,"testes","raros-4EAE37C9.txt"),"utf8");
for(const trecho of ["Raros, 40 moradores e 76 de prosperidade", "Vegiemon, 37 moradores, 67 de prosperidade", "Safra de 3 filés", "Piximon, fase 3, rival 0 PV", "Mamemon, fase 3, rival 0 PV", "MetalMamemon, fase 3, rival 0 PV", "raros_mamemon_percurso_da_patrulha ... ok", "raros_contato_congela_posicao_ate_a_despedida ... ok", "raros_sem_fuga_mantem_ordens_itens_e_um_adversario ... ok", "vegiemon_chuva_escolhas_e_credito_depois_da_camera ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 79 passed; 0 failed"])assert.ok(relatorioRaros.includes(trecho),trecho);
const relatorioGaru=fs.readFileSync(path.join(__dirname,"testes","garurumon-610C6377.txt"),"utf8");
for(const trecho of ["Garurumon solo=false, fase 3", "Garurumon solo=true, fase 3", "Garurumon, 36 moradores, 65 de prosperidade", "Planta da Chuva coletada no dia 15", "garurumon_revanche_ignora_ordens_itens_fuga_e_finalizador_manual ... ok", "garurumon_dois_desafios_sem_fuga_so_em_frzl08 ... ok", "maphead_trava_a_ficha_mas_a_fala_consulta_o_relogio_do_contato ... ok", "garurumon_notas_dos_dois_duelos ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 54 passed; 0 failed"])assert.ok(relatorioGaru.includes(trecho),trecho);
const relatorioMono=fs.readFileSync(path.join(__dirname,"testes","monochromon-B7B7498E.txt"),"utf8");
for(const trecho of ["Monochromon, turno 1 dia 12", "lucro 1705, pagamento 500", "lucro 2655, pagamento 1500", "lucro 2805, pagamento 1500", "14 vendas, lucro 3290, pagamento 2000", "Monochromon, 35 moradores, 63 de prosperidade, 9875 Bits", "Dia 14 min 722.18 área 44", "monochromon_abre_e_fecha_em_gcan11 ... ok", "monochromon_esperas_e_pistas_sonoras ... ok", "percurso_loja_monochromon ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 59 passed; 0 failed"])assert.ok(relatorioMono.includes(trecho),trecho);
const relatorioVademon=fs.readFileSync(path.join(__dirname,"testes","vademon-8AA6E59D.txt"),"utf8");
for(const trecho of ["Etemon, fase 3, rival 0 PV", "Banana dourada, viagem 2, 19 negócios, saldo 58425 Bits", "Vademon, 34 moradores, 61 de prosperidade, 8125 Bits", "Dia 12 min 719.64 área 234", "etemon_joelhada_e_reacao_de_mayo04a ... ok", "vademon_anuncio_na_19_e_credito_ao_fechar_21_antes_da_camera ... ok", "jornal_distingue_abrir_e_concluir_e_respeita_as_extremidades ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 110 passed; 0 failed"])assert.ok(relatorioVademon.includes(trecho),trecho);
const relatorioKokatorimon=fs.readFileSync(path.join(__dirname,"testes","kokatorimon-5C8C5E73.txt"),"utf8");
for(const trecho of ["Leomon recrutado no dia 11, 31 moradores, 53 de prosperidade, 7298 Bits", "Dia 12, minuto 240.59", "Kokatorimon, fase 3, rival 0 PV, Greymon 1845 PV 822 PM", "Dia 12 min 357.51 área 204", "kokatorimon_sem_fuga_apenas_no_encontro_de_mist03 ... ok", "seis_celulas_da_estatua_e_duas_conversas_sem_retroceder_o_turno ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 88 passed; 0 failed", "kokatorimon_escultura_antes_e_depois ... ok", "test result: ok. 1 passed; 0 failed"])assert.ok(relatorioKokatorimon.includes(trecho),trecho);
const relatorioLeomon=fs.readFileSync(path.join(__dirname,"testes","leomon-0368BCC8.txt"),"utf8");
for(const trecho of ["Leomon, dia 2", "Leomon recrutado no dia 11, 31 moradores, 53 de prosperidade, 7298 Bits", "min 752.39 área 78", "leomon_resgate_som_da_leitura_sem_passos_em_dobro ... ok", "leomon_retirada_apaga_o_objeto_antes_da_segunda_fala ... ok", "savana_descarte_exige_confirmacao_reabre_e_entrega_uma_vez ... ok", "agumon_palmon_e_kunemon_desde_a_abertura ... ok", "test result: ok. 60 passed; 0 failed"])assert.ok(relatorioLeomon.includes(trecho),trecho);
const relatorioNinjamon=fs.readFileSync(path.join(__dirname,"testes","ninjamon-83B0B6EC.txt"),"utf8");
for(const trecho of ["Ninjamon, fase 3, rival 0 PV","Dia 11 min","Após Ninjamon, compras de","ninjamon_treinador_em_terra ... ok","ninjamon_parceiro_contorna_rival ... ok","duas_respostas_mesma_ficha_credito_unico_apos_anuncio ... ok","ninjamon_voz_e_passo_uma_vez_por_golpe ... ok","test result: ok. 75 passed; 0 failed"])assert.ok(relatorioNinjamon.includes(trecho),trecho);
const relatorioFatorial=fs.readFileSync(path.join(__dirname,"testes","fatorial-3DE80D55.txt"),"utf8");
for(const trecho of ["Fatorial 161, fase 3, rival 0 PV","Fatorial 135, fase 3, rival 0 PV","Dia 11 min","Reparos e vitrola em","percurso_fatorial ... ok","fatorial_vigia_cliques_respeitam_bordas_e_respostas ... ok","vinte_ciclos_antes_da_marcha_sem_repetir_som ... ok","test result: ok. 57 passed; 0 failed"])assert.ok(relatorioFatorial.includes(trecho),trecho);
const relatorioOgremon=fs.readFileSync(path.join(__dirname,"testes","ogremon-D5B851E2.txt"),"utf8");
for(const trecho of ["Ogremon [(3, 500), (3, 500), (154, 3600)], fase 3, rivais [0, 0, 0]","Dia 10 min 654.21 área 204","percurso_canion ... ok","ogremon_mina_corrida_livre_entre_os_protagonistas ... ok","atalho_tunel_durante_e_apos_perseguicao ... ok","praca_jornalista_e_patrulha_mantem_os_outros_moradores ... ok","tunel_separa_o_gatilho_os_dois_agumon_e_o_credito ... ok","test result: ok. 61 passed; 0 failed"])assert.ok(relatorioOgremon.includes(trecho),trecho);
const relatorioWhamon=fs.readFileSync(path.join(__dirname,"testes","whamon-C8A0B95D.txt"),"utf8");
for(const trecho of ["Whamon [(154, 4400), (139, 1800), (112, 4500)], fase 3, rivais [0, 0, 0]","Dia 10 min 547.24 área 135","percurso_canion ... ok","whamon_recuo_e_dupla_no_dorso ... ok","submarino_malha_sombra_e_oclusao ... ok","ovo_mistico_no_bau_so_marca_672_quando_cabe ... ok","balsa_cancelamento_dois_destinos_e_retorno_sem_cobranca ... ok","test result: ok. 42 passed; 0 failed"])assert.ok(relatorioWhamon.includes(trecho),trecho);
const relatorioShellmon=fs.readFileSync(path.join(__dirname,"testes","shellmon-08977D5A.txt"),"utf8");
for(const trecho of ["Shellmon [(3, 1100), (3, 1100), (3, 1100)], fase 3","Shellmon [(154, 4000), (3, 1100), (3, 1100)], fase 3","Shellmon [(80, 1000)], fase 3","Dia 10 min 493.38 área 127","shellmon_marcha_pelos_quatro_trechos_antes_do_anuncio ... ok","shellmon_corrida_da_ponte_e_fumaca_de_ogremon ... ok","tres_formacoes_preservam_as_ocorrencias_ao_encerrar ... ok","percurso_canion ... ok","test result: ok. 28 passed; 0 failed"])assert.ok(relatorioShellmon.includes(trecho),trecho);
const relatorioCanion=fs.readFileSync(path.join(__dirname,"testes","canion-B6C989A7.txt"),"utf8");
for(const trecho of ["Cânion [(154, 3600), (3, 900), (3, 900)], fase 3, rivais [0, 0, 0]","Cânion [(143, 3700)], fase 3, rivais [0]","Dia 10 min 393.16 área 204","canion_sons_uma_vez_por_cruzamento ... ok","canion_falas_mantem_os_tres_rostos_separados ... ok","percurso_canion ... ok","test result: ok. 18 passed; 0 failed"])assert.ok(relatorioCanion.includes(trecho),trecho);
const espacoGreymon=fs.readFileSync(path.join(__dirname,"testes","espaco-227EA7DB.txt"),"utf8");
for(const trecho of ["greymon_deixa_livre_a_mochila_ao_parar_na_vila ... ok","greymon_retorno_a_cabine_pelo_oeste ... ok","22 moradores e prosperidade 34","Dia 10 min","test result: ok. 9 passed"])assert.ok(espacoGreymon.includes(trecho),trecho);
const bosque=fs.readFileSync(path.join(__dirname,"testes","tyrannomon-3E5225A4.txt"),"utf8");
for(const trecho of ["Bosque 132, fase 3, rival 0 PV","Bosque 113, fase 3, rival 0 PV","22 moradores e prosperidade 34","Dia 10 min","bosque_mestre_no_regresso_e_credito_depois_do_anuncio ... ok","koda_mestre_caminha_e_so_credita_apos_o_anuncio ... ok","percurso_bosque_antigo ... ok","test result: ok. 16 passed","test result: ok. 17 passed"])assert.ok(bosque.includes(trecho),trecho);
const besouros=fs.readFileSync(path.join(__dirname,"testes","kabuterimon-B6FF8817.txt"),"utf8");
for(const trecho of ["Kabuterimon no dia 9 min 844.95, 21 moradores e prosperidade 32","Dia 9 min 910.52 área 204","repeticao_decima_sessao_e_multiplicadores ... ok","besouros_desimpedir_corrida_e_manter_colegas ... ok","repeticao_na_roleta_conta_so_ao_girar_mesmo_no_erro ... ok","test result: ok. 15 passed","test result: ok. 27 passed"])assert.ok(besouros.includes(trecho),trecho);
const greymon=fs.readFileSync(path.join(__dirname,"testes","greymon-B5D5D5C2.txt"),"utf8");
for(const trecho of ["Mojyamon: 6 trocas, saldo após venda 12000 Bits","Greymon fase 3, 1969 PV, 540 PM, 40 curas, 4 disquetes, rival 0 PV","Dia 9 min 782.06 área 204","greymon_no_piso_das_duas_casas_sem_botao ... ok","greymon_e_ninjamon_respeitam_gatilhos ... ok","greymon_passos_iguais_em_diferentes_taxas_de_quadro ... ok"])assert.ok(greymon.includes(trecho),trecho);
assert.equal((greymon.match(/test result: ok. 13 passed/g)||[]).length,2);
const tunel=fs.readFileSync(path.join(__dirname,"testes","tunel-D612A01E.txt"),"utf8");
for(const trecho of ["Frete 10, 2000 Bits","Meramon fase 3, 1594 PV, 490 PM, 21 curas, rival 0 PV","Começo do atalho, dia 6 min 1007.76, 4400 Bits","Drimogemon recrutado no dia 9 min 488.11, prosperidade 28","Dia 9 min 527.60 área 204","test result: ok. 20 passed","test result: ok. 19 passed","cronologia_da_rocha ... ok","drimogemon_edor_repete_as_cinco_faixas_e_respeita_oclusao ... ok"])assert.ok(tunel.includes(trecho),trecho);
const santuario=fs.readFileSync(path.join(__dirname,"testes","angemon-6A9EFAE6.txt"),"utf8");
for(const trecho of ["Frete 6, 3100 Bits","Após os fretes, 1763/1763 PV, 1190 PM, 33 curas","ICSA04 adversário 105, fase 3, 1419 PV, 470 PM, 15 curas","Angemon, dia 6 min 692.70, 1419 PV, 470 PM, 2100 Bits, prosperidade 24","Dia 6 min 753.49 área 204","angemon_pouso_nao_repete_e_corrida_respeita_oclusao ... ok","test result: ok. 29 passed","test result: ok. 30 passed","test result: ok. 7 passed"])assert.ok(santuario.includes(trecho),trecho);
const percursoGelo=fs.readFileSync(path.join(__dirname,"testes","mojyamon-201EBB15.txt"),"utf8");
for (const trecho of ["test result: ok. 79 passed","test result: ok. 26 passed","72 h, [924, 879, 107, 106, 108, 105] peso 25","Greymon na academia, dia 4 min 900.42, 1462 PV, 1189 PM","anuncio_no_leste_preserva_o_oeste_e_adia_os_dois_pontos ... ok","percurso_inverno ... ok"])assert.ok(percursoGelo.includes(trecho),trecho);
const penguinmon=fs.readFileSync(path.join(__dirname,"testes","penguinmon-5C67D5EB.txt"),"utf8");
for(const trecho of ["Praia dos Icebergs, dia 3","penguinmon_entra_na_caverna_sem_cruzar_a_parede ... ok","prosperidade 22","test result: ok. 38 passed"]) assert.ok(penguinmon.includes(trecho),trecho);
const lancesCurling=[...penguinmon.matchAll(/Curling (\d): mira (-?\d+), força (\d+), placar \[(-?\d+), (-?\d+)\]/g)];
assert.equal(lancesCurling.length,5);
for(const r of lancesCurling)assert.ok(html.includes("<tr>"+r.slice(1,6).map(v=>"<td>"+v+"</td>").join("")+"</tr>"));
assert.ok(Number(lancesCurling[4][4])>Number(lancesCurling[4][5]));
const fotosPista=["convite","entrada-12","entrada-30","entrada-42","mira","placar","promessa","saida-7","anuncio"];
assert.equal(new Set(fotosPista.map(n=>require("node:crypto").createHash("sha256").update(fs.readFileSync(path.join(__dirname,"testes","penguinmon-"+n+"-5C67D5EB.png"))).digest("hex"))).size,fotosPista.length);
const patamon=fs.readFileSync(path.join(__dirname,"testes","patamon-CB9421DB.txt"),"utf8");
for(const trecho of ["GIAS03, dia 3","Prévia de Patamon, 662 quadros","prosperidade 21","test result: ok. 24 passed"]) assert.ok(patamon.includes(trecho),trecho);
for(const [i,pv,pm,curas,discos] of [[1,539,253,11,2],[2,890,453,6,1],[3,800,153,2,1]]) {
 assert.ok(patamon.includes("Patamon "+i+": fase 3, "+pv+" PV, "+pm+" PM, "+curas+" curas, "+discos+" discos de PM, rival 0 PV"));
 assert.ok(html.includes([pv,pm,curas,discos].map(v=>"<td>"+v+"</td>").join("")));
}
const hashPatamon=nome=>require("node:crypto").createHash("sha256").update(fs.readFileSync(path.join(__dirname,"testes","patamon-"+nome))).digest("hex");
assert.equal(hashPatamon("CB9421DB.mp4"),"8856e5c284e4ea5b9e397c350e5abe2c0a4cd6898bd2864467ea8a5b1bd37c78");
assert.equal(new Set(["antes","abertura","revanche-1","revanche-2","gesto-16","gesto-39","saida-6","anuncio"].map(n=>hashPatamon(n+"-CB9421DB.png"))).size,8);
const gestos=fs.readFileSync(path.join(__dirname,"testes","gestos-bakemon-7BE537FE.txt"),"utf8");
for(const trecho of ["Prévia de Bakemon, 434 quadros a 30 por segundo","Kuwagamon, dia 3","prosperidade 20","test result: ok. 43 passed"]) assert.ok(gestos.includes(trecho),trecho);
const filmeBakemon=fs.readFileSync(path.join(__dirname,"testes","bakemon-7BE537FE.mp4"));
assert.equal(require("node:crypto").createHash("sha256").update(filmeBakemon).digest("hex"),"7be54393d189e99f0d76afc6beee91874d4a64ec56fb3e8cc8692e65a7a3e351");
assert.ok(!fs.readFileSync(path.join(__dirname,"testes","kuwagamon-resposta-045E31A8.png")).equals(fs.readFileSync(path.join(__dirname,"testes","kuwagamon-resposta-7BE537FE.png"))));
const lago=fs.readFileSync(path.join(__dirname,"testes","lago-besouros-045E31A8.txt"),"utf8");
for(const trecho of ["Bakemon, dia 3","Seadramon, dia 3","uma isca, Flauta azul e prosperidade 18","Kuwagamon, dia 3","prosperidade 20","test result: ok. 34 passed"]) assert.ok(lago.includes(trecho),trecho);
const etapasLago=new Set(["seadramon-mordida","seadramon-fisgada","seadramon-amizade","seadramon-flauta","kuwagamon-academia","kuwagamon-resposta"].map(nome=>require("node:crypto").createHash("sha256").update(fs.readFileSync(path.join(__dirname,"testes",nome+"-045E31A8.png"))).digest("hex")));
assert.equal(etapasLago.size,6);
const cemiterio=fs.readFileSync(path.join(__dirname,"testes","cemiterio-horta-969425CE.txt"),"utf8");
for(const trecho of ["Coelamon, dia 2","Horta, dia 3","Bakemon, dia 3 minuto 355.49, 888 PV, 613 PM e prosperidade 16","test result: ok. 30 passed"]) assert.ok(cemiterio.includes(trecho),trecho);
const cenaAtual=(nome,versao="969425CE")=>fs.readFileSync(path.join(__dirname,"testes",nome+"-"+versao+".png"));
assert.ok(!cenaAtual("horta-dia3").equals(cenaAtual("horta-dia3","88FFF43D")));
const conjuntoBakemon=new Set(["antes-bakemon-pergunta","bakemon-pergunta","bakemon-opcoes","bakemon-resposta","bakemon-anuncio"].map(nome=>require("node:crypto").createHash("sha256").update(cenaAtual(nome)).digest("hex")));
assert.equal(conjuntoBakemon.size,5);
const praia=fs.readFileSync(path.join(__dirname,"testes","retorno-coelamon-88FFF43D.txt"),"utf8");
for(const trecho of ["Biyomon, dia 2","Coelamon, dia 2","93 PV, 248 PM e prosperidade 14","Horta, dia 3","888 PV, 613 PM, safra 3, 4 carnes grandes e 0 erros","test result: ok. 24 passed"]) assert.ok(praia.includes(trecho),trecho);
const enquadramento=nome=>fs.readFileSync(path.join(__dirname,"testes",nome+"-88FFF43D.png"));
assert.equal(new Set([51,52,53,54].map(n=>enquadramento("biyomon-canto-"+n).toString("base64"))).size,4);
assert.ok(!enquadramento("biyomon-canto-53").equals(enquadramento("antes-biyomon-canto-53")));
assert.ok(!enquadramento("biyomon-emboscada").equals(enquadramento("biyomon-anuncio")));
const savana=fs.readFileSync(path.join(__dirname,"testes","savana-32BBB095.txt"),"utf8");
for(const trecho of ["Elecmon, dia 2","308 PV, 128 PM e prosperidade 11","Biyomon, dia 2","2 tentativas, 378 PV, 128 PM e prosperidade 12","test result: ok. 22 passed"]) assert.ok(savana.includes(trecho),trecho);
for(const [ator,n,total] of [[3,10,12],[164,5,6],[152,3,4],[139,8,10]]){
 assert.ok(savana.includes("Despedida do ator "+ator+": presente em "+n+" de "+total+" falas"));
 const foto=nome=>fs.readFileSync(path.join(__dirname,"testes",nome+"-"+ator+"-32BBB095.png"));
 assert.ok(!foto("despedida").equals(foto("anuncio")));
}
const mirante=fs.readFileSync(path.join(__dirname,"testes","mirante-C5F69A5B.txt"),"utf8");
for (const parte of ["Treino 1, dia 2","Mirante, dia 2","Gabumon, dia 2: 839 PV, 128 PM, 1000 Bits, 4 curas, 2 discos de PM e prosperidade 9","Sukamon, dia 2","Vara antiga e prosperidade 10","test result: ok. 21 passed"]) assert.ok(mirante.includes(parte),parte);
for (const [nome,n] of [["Gabumon",9],["Sukamon",10]]) assert.ok(html.includes([nome,839,128,"1.000",n].map(v=>"<td>"+v+"</td>").join("")));
const clinica=fs.readFileSync(path.join(__dirname,"testes","clinica-48F189A5.txt"),"utf8");
assert.ok(clinica.includes("Unimon no dia 2: 805 PV, 608 PM, 1700 Bits, prosperidade 8"));
assert.ok(clinica.includes("test result: ok. 19 passed"));
const amida=fs.readFileSync(path.join(__dirname,"testes","amida-970A646E.txt"),"utf8");
for(const porta of [68,69,70])assert.ok(amida.includes("Centarumon, porta "+porta+": 800 PV, 600 PM, 0 Bits, prosperidade 2"));
assert.ok(amida.includes("292 PV, 530 PM, 2200 Bits, prosperidade 6"));
assert.ok(amida.includes("test result: ok. 7 passed"));
const guiche=fs.readFileSync(path.join(__dirname,"Guiche.html"),"utf8");
for(const [,arq] of guiche.matchAll(/(?:src|href)="([^"#]+)/g))assert.ok(fs.existsSync(path.join(__dirname,arq)),arq);
const fotoBanco=nome=>fs.readFileSync(path.join(__dirname,"testes",nome+".png"));
assert.ok(!fotoBanco("rota-banco-BD0BC162").equals(fotoBanco("guiche-corrigido")));
const roteiroBanco=fs.readFileSync(path.join(__dirname,"testes","banco-3481172A.txt"),"utf8");
assert.ok(roteiroBanco.includes("Guichê em 24 instantes"));
assert.ok(roteiroBanco.includes("prosperidade 4"));
const voos=tsv("chama-mayo00");
assert.equal(voos.length,354);
const imediatas=voos.filter(r=>Number(r[13])===0);
assert.equal(imediatas.length,52);
assert.deepEqual([20,8,21].map(i=>imediatas.filter(r=>r[i]===r[12]).length),[16,52,39]);
const recuos=tsv("recuo-mayo00");
assert.equal(recuos.length,205);
assert.equal(somar(recuos,7),137);
assert.equal(tsv("mira-escolhas").length,13);
const camera=tsv("projecao-escolhas");
const trajetoria=tsv("projecao-mayo00");
assert.equal(trajetoria.length,1233);
assert.equal(camera.length,13);
assert.deepEqual(camera.filter(v=>v[2]==="2").map(v=>v[0]),["55","129"]);
for (const r of camera) {
  assert.equal(+r[0],Number(r[10])+1);
  const x=Number(r[26]),y=Number(r[27]);
  assert.equal(r[2]==="2",x<60 || x>260 || y<40 || y>200);
  if (["1","55","129"].includes(r[0])) {
    assert.ok(html.includes("<td>"+r[0]+"</td><td>"+x+", "+y+"</td>"));
  }
}
const cancelados=abertura.filter(r=>r[12]==="interrompido");
assert.equal(cancelados.length,3);
for (const [indice,cancelado] of cancelados.entries()) {
  const ataque=abertura.find(r=>r[19]===cancelado[26]&&r[12]==="dano");
  obter("exemplo").value=indice+1;
  obter("exemplo").input();
  assert.equal(Number(obter("intervalos").style["--n"]),ataque[20]-ataque[4]);
  assert.equal(Number(obter("espera").style["--n"]),Number(cancelado[27]));
  assert.ok(obter("cancelado").textContent.includes(cancelado[2]));
  assert.ok(obter("atraso").textContent.includes(ataque[25]+" de dano"));
}
const versao=html.match(/Versão ([0-9A-F]{8})/)[1];
const registro=fs.readFileSync(path.join(__dirname,"testes","modulos-"+versao+".txt"),"utf8");
assert.ok(registro.includes("SHA-256    "+versao));
for(const caso of ["ebak_tem_tres_faixas_e_quatro_expressoes","corrida_repete_gestos_terminam_e_parede_oculta","bakemon_clique_e_reacao_de_quarenta_ciclos","kuwagamon_recusa_e_cancelamento_mantem_os_tres_na_academia","previa_bakemon_na_janela","bakemon_tres_erros_e_retorno_ao_cemiterio","da_cidade_ate_cada_encontro","percurso_horta","biyomon_visivel_nos_quatro_cantos","biyomon_so_entra_apos_emboscada","grupo_do_mirante_so_reaparece_na_proxima_visita","tres_choques_de_elecmon_sem_nocaute","gabumon_espera_o_fim_da_fala_antes_do_duelo","consulta_e_farmacia_deixam_os_personagens_visiveis","campo_e_treino_nao_saltam_a_refeicao_das_nove","campo_atravessa_meia_noite_uma_unica_vez","voltar_do_bosque_sem_repetir_a_travessia","caminhar_pelos_tres_corredores_de_amida","agumon_visivel_atras_do_balcao","agumon_palmon_e_kunemon_desde_a_abertura","pausa_livre_termina_apos_reacao","voce_decide_pode_pausar_sem_gastar_pm","trajetoria_de_cada_chama_de_agumon_ate_o_contato","colisao_nos_cinco_recuos_sem_fornecer_bloqueios","posicao_real_da_junta_nas_treze_escolhas","marcha_repouso_e_cansaco_tem_ciclos_distintos","agumon_por_passeio_da_praca_e_da_academia","cinco_reacoes_de_agumon_em_mayo00","impacto_da_abertura_no_ciclo_doze","defesa_e_reacoes_do_campo","bloquear_segura_doze_ciclos_inteiros","distracao_do_rival_no_ciclo_520","distracao_ignora_defesa_ate_a_primeira_reacao","distracao_suspende_marcha_e_ritmo_sem_apagar_o_preparo","agumon_muda_de_expressao_e_espera_no_quadro_11","distracao_disponivel_para_cada_rival_de_campo","ultima_passada_antes_do_soco_da_abertura","carga_guarda_a_tecnica_sem_resortear","opcao_vazia_do_mapa_cria_pausa_sem_gastar_pm","abertura_mayo00_sem_comandos","ritmo_e_pausa_do_campo_independem_da_taxa_de_video","recuperacao_comeca_ao_terminar_o_disparo","tres_interrupcoes_da_abertura","dois_disparos_simultaneos_com_miras_independentes","defesa_anula_chama_mas_recebe_parte_do_soco","aproximacao_sem_reposicionar_inicia_resposta","interrupcao_antes_do_lancamento_nao_cria_chama","dois_contatos_no_mesmo_ciclo_resolvem_juntos","chama_em_voo_sobrevive_ao_soco"]){
  assert.ok(registro.includes("::"+caso+" ... ok"),caso);
}
assert.ok(html.includes('id="tempo-campo"'));
const campanha=fs.readFileSync(path.join(__dirname,"testes","campanha-"+versao+".txt"),"utf8");
for (const trecho of ["Repouso no monte em 254","Botamon dia 19, geração 2","30 espaços, 50 moradores, 100 pontos"])assert.ok(campanha.includes(trecho),trecho);
for (const caso of ["retrato_hd_pivo_fixo_por_clipe_e_giro","retrato_hd_preserva_campo_e_outras_formas","horta_variantes_vegiemon","virada_de_hora_so_conta_para_vida_e_saude","pedido_aberto_e_higiene_so_vencem_uma_vez","revisar_vinte_janelas_abrem_uma_vez_na_fuga"]) assert.ok(registro.includes("::"+caso+" ... ok"),caso);
assert.ok(html.includes('id="novas-medalhas"'));
const painel=fs.readFileSync(path.join(__dirname,"testes","visor-medalhas-EAF873AD.html"),"utf8");
for(const [,nome] of painel.matchAll(/(?:src|href)="(.*?)"/g)){
  assert.ok(fs.existsSync(path.resolve(__dirname,"testes",nome)),nome);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","repousos-EAF873AD.mp4")).toString("ascii",4,8),"ftyp");
const filmeVisor=fs.readFileSync(path.join(__dirname,"testes","digitamamon-EAF873AD.mp4"));
assert.equal(filmeVisor.toString("ascii",4,8),"ftyp");
for(const caso of ["carteira_exata_sem_acumular_compras_ou_repetir_credito","seis_parametros_simultaneos_independem_da_vida_e_dos_pm_atuais","dez_anos_apos_trezentas_viradas_e_reinicio_do_calendario","tres_no_mesmo_quadro_e_recarga_sem_alterar_o_restante_da_ficha","apenas_na_exploracao_e_aviso_unico_sem_sobrescrever_o_anterior","album_do_jogador_exibe_as_tres_estampas_sem_mudar_as_demais","ciclos_do_retrato_nao_substituem_a_entrada_de_cena","digitamamon_salta_no_visor_sem_encolher_nas_bordas"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
assert.ok(html.includes('id="album-completo"'));
const albumCompleto=fs.readFileSync(path.join(__dirname,"testes","album-C2C69EF8.html"),"utf8");
for(const [,nome] of albumCompleto.matchAll(/(?:src|href|poster)="(.*?)"/g)){
    assert.ok(fs.existsSync(path.resolve(__dirname,"testes",nome)),nome);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","evolucoes-C2C69EF8.mp4")).toString("ascii",4,8),"ftyp");
assert.equal((albumCompleto.match(/<tbody>/g)||[]).length,2);
assert.equal((albumCompleto.match(/<tr>/g)||[]).length,120);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","rei-C2C69EF8.mp4")).toString("ascii",4,8),"ftyp");
for(const caso of ["origem_apos_recarga_e_restauracao_sem_duplicar","cancelar_morar_ou_faltar_historico_nao_reverte","cem_capturas_com_controles","album_quatro_criterios_mudam_apenas_as_posicoes_do_disco","tecnicas_confere_cada_bit_de_zero_a_cinquenta_e_seis","formas_exige_um_de_cada_sem_contar_repetidos_e_so_sobe_um_nivel","cem_peixes_concede_uma_vez_e_persiste_quando_reabre","ultima_carta_volta_ao_campo_e_muda_so_o_decimo_terceiro_espaco","so_o_decimo_sexto_acidente_dispara_sukamon","respeita_acoes_e_registra_apenas_apos_a_animacao","quatro_infantis_mapa_e_limite_do_sorteio"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
assert.ok(html.includes('id="chute"') && html.includes('34/58 · 58,6%'));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","chute-F264BB51.mp4")).toString("ascii",4,8),"ftyp");
for(const caso of ["chute_greymon_mayo00","chute_tangencia_e_entrada_no_ultimo_ciclo","chute_grupo_um_alvo_por_ciclo_e_sem_repetir_dano","chute_cancelado_pelo_sonic_jab_no_decimo_ciclo","chute_troca_simultanea_mantem_o_dano_sem_repetir_a_pose","chute_voz_e_passo_no_duelo_mesmo_sem_contato","cidade_da_sucata_rei_por_controles","preservar_os_canais_existentes_e_usar_as_poses_do_44"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
for(const nome of ["chute","conversa-rei"])assert.ok(!cenaAtual(nome,"F264BB51-antes").equals(cenaAtual(nome,"F264BB51-depois")));
for(let i=1;i<=3;i++)assert.ok(campanha.includes("Patamon "+i+": fase 3"));
assert.ok(html.includes('id="centarumon"') && html.includes("Em 24 técnicas, ou 41,4%"));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","centarumon-D813FA60.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("centarumon","D813FA60-antes").equals(cenaAtual("centarumon","D813FA60-depois")));
for(const caso of ["chute_48_cinco_fichas_vinte_pontos","chute_unimon_bloqueio_e_tangencia_no_disco","chute_unimon_48_janela_e_fim_da_acao","chute_guardiao_48_voz_antes_do_contato","chute_cancelado_pelo_sonic_jab_unimon_48","chute_48_tres_alvos_e_imunidade","previa_centarumon_48"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
assert.ok(html.includes('id="ferrao"') && html.includes("34 técnicas com trajetória"));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","ferrao-C951E9C4.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("ferrao","C951E9C4-antes").equals(cenaAtual("ferrao","C951E9C4-depois")));
for(const caso of ["ferrao_38_dezesseis_clipes_e_sessenta_quatro_contatos","ferrao_kabuterimon_alcance_e_ultimo_ciclo","ferrao_usa_o_clipe_de_cada_ficha_sem_substituir_o_chute","ferrao_ninjamon_limite_exato_do_avanco","ferrao_achatamento_requer_contato","ferrao_piximon_voz_uma_vez","ferrao_seis_campeoes_custo_duracao_e_reacao","ferrao_grupo_e_imunidade","ferrao_ninjamon_interrompido_pelo_soco","ferrao_ninjamon_passada_tardia_nao_reabre_o_contato","previa_kabuterimon_38"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
for (const [ciclo,nome,trecho] of [[6,"preparar","giro"],[11,"reagir","178 pontos"],[10,"poses","400 PV"]]) {
  obter("ferrao-"+ciclo).change();
  const img=obter("ferrao-imagem");
  assert.ok(img.src.includes("/"+nome+"-38-")&&fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("ferrao-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo));
  assert.ok(obter("ferrao-texto").textContent.includes(trecho));
}
assert.ok(html.includes('id="megaton"'));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","megaton-8359CF7D.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("megaton","8359CF7D-antes").equals(cenaAtual("megaton","8359CF7D-depois")));
for (const caso of ["megaton_todas_as_fichas_juntas_e_janela","megaton_seis_lutadores_custo_duracao_e_reacao","megaton_devimon_borda_axial_e_paralisia_exigem_contato","megaton_vozes_de_encontro_no_ciclo_do_clipe","megaton_devimon_contra_sonic_jab_um_ciclo_muda_a_troca","megaton_interrompido_pelo_soco","megaton_grupo_e_imunidade","previa_devimon_46","megaton_respeita_a_ficha_os_encontros_e_as_outras_tecnicas"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[6,"preparar","Devimon"],[12,"reagir","366 pontos"],[11,"poses","900 PV"]]) {
  const anterior=obter("ferrao-imagem").src;
  obter("megaton-"+ciclo).change();
  const img=obter("megaton-imagem");
  assert.equal(img.src,"testes/"+nome+"-46-8359CF7D.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("megaton-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo));
  assert.ok(obter("megaton-texto").textContent.includes(trecho));
  assert.equal(obter("ferrao-imagem").src,anterior);
}
const semTrajeto=regras("combate").golpes.filter(g=>g.id<58 && !golpesComTrajeto.has(g.id));
assert.deepEqual(semTrajeto.filter(g=>g.poder===0).map(g=>g.id),[21,30,34,41,42]);
assert.equal(semTrajeto.filter(g=>g.poder>0 && g.id!==45).length,18);
assert.equal(semTrajeto.find(g=>g.id===45).nome,"Counter");
assert.equal(tsv("tecnicas-"+versao).length,semTrajeto.length);
const pontosCombate=new Set(regras("ancoras").map(([g,id])=>[g,id].join("/")));
const trajetoRival=fichasRivais.map(n=>n.golpes.filter((g,i)=>n.pesos[i]>0 && golpesComTrajeto.has(g) && pontosCombate.has(g+"/"+n.id)));
assert.equal(trajetoRival.filter(gs=>gs.includes(46)).length,122);
assert.equal(trajetoRival.filter(gs=>gs.length>0).length,392);
assert.equal(fichasRivais.filter((n,k)=>!trajetoRival[k].length && n.golpes.some((g,i)=>g===10 && n.pesos[i]>0)).length,0);
assert.equal(tsv("campo-24-"+versao).length,392);
assert.ok(html.includes("293 de 392 fichas"));
assert.ok(html.includes('id="ice-statue"'));
assert.ok(html.includes("326 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(17)).length,51);
assert.equal(tsv("ps1-17-resumo").length,5);
assert.equal(tsv("praca-17-5C790158").length,6);
assert.equal(tsv("ps1-17-extras-resumo").length,21);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","estatua-5C790158.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("estatua","5C790158-antes").equals(cenaAtual("estatua","5C790158-depois")));
for (const caso of ["estatua_todas_as_fichas_e_pontos_de_lancamento","estatua_garurumon_frigimon_devimon_emissao_contato_reacao","estatua_diagonal_e_mira_fixa_apos_lancar","estatua_decimo_passo_borda_e_paralisia","estatua_garurumon_vozes_na_area_95","estatua_interrupcao_antes_e_depois_da_emissao","estatua_caixa_diagonal_usa_os_dois_eixos","estatua_grupo_um_disparo_nao_acerta_duas_vezes","previa_garurumon_17","estatua_usa_a_faixa_de_gelo_e_preserva_garurumon","estatua_marcas_mmd_preservam_a_academia_e_a_voz_de_egar"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[12,"preparar","carga"],[17,"segundo","já reage"],[19,"reagir","726 pontos"],[16,"poses","Frigimon"]]) {
  const anterior=obter("megaton-imagem").src;
  obter("estatua-"+ciclo).change();
  const img=obter("estatua-imagem");
  assert.equal(img.src,"testes/"+nome+"-17-5C790158.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("estatua-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Dezoito"));
  assert.ok(obter("estatua-texto").textContent.includes(trecho));
  assert.equal(obter("megaton-imagem").src,anterior);
}
assert.ok(html.includes('id="megalo"'));
assert.ok(html.includes("346 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(11)).length,27);
assert.equal(tsv("ps1-11-resumo").length,3);
assert.equal(tsv("ps1-11-extras-resumo").length,21);
const disparosPC=tsv("praca-11-60632BB2");
assert.equal(disparosPC.length,3);
tsv("ps1-11-resumo").forEach((c,i)=>{
  assert.deepEqual(disparosPC[i].map(Number),[Number(c[2].split(",")[0]),Number(c[4]),Number(c[8]),Number(c[5]),Number(c[11])+1,Number(c[14])+1,Number(c[24]),600-Number(c[22])]);
});
assert.equal(tsv("rumos-11-60632BB2").length,208);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","megalo-60632BB2.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("megalo","60632BB2-antes").equals(cenaAtual("megalo","60632BB2-depois")));
for(const caso of ["origem_megalo_no_disparo_usa","origem_megalo_todas_as_fichas_e_rumos","megalo_todas_as_fichas_e_pontos_de_lancamento","megalo_diagonal_borda_da_caixa","megalo_contato_apos_o_fim_do_clipe","megalo_soco_antes_e_depois_da_soltura","megalo_tres_lancamentos_e_um_unico_desconto","megalo_marcas_dos_clipes_sem_repetir_as_missoes","megalo_vozes_monte_e_kokatorimon","megalo_preserva_os_tres_encontros_e_os_canais_do_parceiro","previa_greymon_11"])assert.ok(registro.includes("::"+caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[12,"preparar","carga"],[17,"segundo","atingir Agumon"],[19,"reagir","900 PV"],[16,"poses","altura"]]) {
  const anterior=obter("estatua-imagem").src;
  obter("megalo-"+ciclo).change();
  const img=obter("megalo-imagem");
  assert.equal(img.src,"testes/"+nome+"-11-60632BB2.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("megalo-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte e seis"));
  assert.ok(obter("megalo-texto").textContent.includes(trecho));
  assert.equal(obter("estatua-imagem").src,anterior);
}
assert.ok(html.includes('id="odor"'));
assert.ok(html.includes("366 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(49)).length,20);
assert.equal(tsv("ps1-49-origens").length,66);
assert.equal(tsv("ps1-49-particulas").length,33);
const odoresPC=tsv("praca-49-7900514E");
const desvios=tsv("dispersao-49-7900514E");
assert.equal(odoresPC.length,5);
assert.equal(desvios.length,5);
tsv("ps1-49-resumo").slice(0,5).forEach((c,i)=>{
  const [id,d,ini,dist,t,reacao,duracao,pm]=odoresPC[i].map(Number);
  assert.deepEqual([id,d,ini,dist,duracao,pm],[53,Number(c[4]),Number(c[8]),Number(c[5]),Number(c[24]),525]);
  assert.equal(t-Number(c[11])-1,[1,0,4,0,0][i]);
  assert.equal(reacao,t+1);
  const [a,b,min,max,ref,casos,total]=desvios[i].map(Number);
  assert.deepEqual([a,b,ref,total],[d,dist,Number(c[11])+1,256]);
  assert.ok(casos>0 && min<=ref && max>=ref);
});
assert.equal(tsv("rumos-49-7900514E").length,48);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","odor-7900514E.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("odor","7900514E-antes").equals(cenaAtual("odor","7900514E-depois")));
for(const caso of ["odor_reproduz_as_nuvens_e_a_ultima_caixa","odor_soco_no_limite_da_primeira_nuvem","odor_defesa_em_grupo_so_renova_a_guarda_de_quem_bloqueou","odor_marcado_nao_esconde_o_segundo_alvo","odor_um_desconto_e_uma_reacao_por_rival"])assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[12,"preparar","soco"],[19,"segundo","terceira"],[30,"reagir","99 PV"],[15,"poses","primeira nuvem"]]){
  const anterior=obter("megalo-imagem").src;
  obter("odor-"+ciclo).change();
  const img=obter("odor-imagem");
  assert.equal(img.src,"testes/"+nome+"-49-7900514E.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("odor-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Seis"));
  assert.ok(obter("odor-texto").textContent.includes(trecho));
  assert.equal(obter("megalo-imagem").src,anterior);
}
assert.equal(tsv("ps1-49-vetores").length,55);
const contatosOdor=tsv("pares-49-7900514E");
assert.equal(contatosOdor.length,166);
for(const linha of contatosOdor)assert.deepEqual(linha.slice(2,5),linha.slice(5,8));
for(const c of tsv("ps1-49-resumo").slice(0,5)){
 const registros=contatosOdor.filter(a=>Number(a[0])===Number(c[4]));
 assert.equal(registros.length,Number(c[27]));
 assert.equal(Number(registros[0][1]),Number(c[11])+1);
}
assert.ok(html.includes('id="agua"'));
assert.ok(html.includes("378 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(20)).length,32);
assert.equal(tsv("ps1-20-usuarios").length,20);
assert.equal(tsv("ps1-20-origens").length,40);
assert.equal(tsv("ps1-20-passos").length,173);
assert.equal(tsv("ps1-20-sondagens").length,11);
const jatosPC=tsv("praca-20-8109A90F");
assert.equal(jatosPC.length,4);
assert.equal(tsv("ps1-20-resumo").length,7);
tsv("ps1-20-resumo").slice(0,4).forEach((c,i)=>{
  const pe=c[26].match(/-?\d+/g).map(Number);
  const toque=c[28].match(/-?\d+/g).map(Number);
  assert.deepEqual(jatosPC[i].map(Number),[Number(c[2].split(",")[0]),Number(c[4]),Number(c[8]),Number(c[5]),Number(c[11])+1,Number(c[14])+1,Number(c[24]),600-Number(c[22]),pe[0],pe[2],...toque]);
});
const rumosAgua=tsv("rumos-20-8109A90F");
assert.equal(rumosAgua.length,160);
assert.equal(new Set(rumosAgua.map(l=>l[0]+" "+l[1])).size,160);
for(const [,rumo,ciclo,pv] of rumosAgua) assert.ok(+rumo>=0 && +rumo<8 && +ciclo>=23 && +ciclo<=27 && +pv===539);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","agua-8109A90F.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("agua","8109A90F-antes").equals(cenaAtual("agua","8109A90F-depois")));
for(const caso of ["agua_tres_clipes_tempos_e_coordenadas_do_disco","agua_frigimon_recua_ate_a_faixa_na_praca","agua_ultimo_passo_e_limite_lateral","agua_bloqueio_tambem_consumiu_o_unico_tiro","agua_antes_do_tiro_no_lancamento_e_depois","agua_mesma_posicao_e_desempate_de_tres_caixas","agua_diagonal_e_limites_da_altura","agua_vinte_fichas_uma_emissao_por_clipe"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[18,"preparar","inclina"],[23,"segundo","altura"],[29,"reagir","361 PV"],[20,"poses","primeiro passo"]]){
  const anterior=obter("odor-imagem").src;
  obter("agua-"+ciclo).change();
  const img=obter("agua-imagem");
  assert.equal(img.src,"testes/"+nome+"-20-8109A90F.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("agua-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte"));
  assert.ok(obter("agua-texto").textContent.includes(trecho));
  assert.equal(obter("odor-imagem").src,anterior);
}
const realKunemon=tsv("rota-20-8109A90F").filter(a=>a[1]==="Kunemon");
for (const [seq,fim] of [["Primeiro",[0,141]],["Segundo",[38,0]]]) {
  const linhas=realKunemon.filter(a=>a[0]===seq);
  const ultimo=linhas[linhas.length-1];
  assert.deepEqual([Number(ultimo[3]),Number(ultimo[6])],fim);
}
const passosDeAgua=tsv("repeticao-20-8109A90F");
assert.equal(passosDeAgua.length,173);
assert.equal(new Set(passosDeAgua.map(l=>l[0])).size,10);
const ps1passos=tsv("ps1-20-passos");
passosDeAgua.forEach((l,i)=>{
  assert.deepEqual(l.slice(2,6),l.slice(6));
  const r=ps1passos[i];
  assert.deepEqual([l[0],l[1],...l.slice(2,6)],[r[0],r[1],r[4],r[5],r[6],r[8]]);
});
assert.ok(html.includes('id="magma"'));
assert.ok(html.includes("385 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(4)).length,66);
assert.equal(tsv("ps1-04-usuarios").length,23);
assert.equal(tsv("ps1-04-origens").length,46);
const bombasPC=tsv("praca-04-48F279F3");
const disco04=tsv("ps1-04-resumo");
assert.equal(bombasPC.length,4);
assert.equal(disco04.length,12);
disco04.filter(c=>c[0].endsWith("padrao")).forEach((c,i)=>{
  const pe=c[2].match(/-?\d+/g).map(Number);
  const toque=c[7].match(/-?\d+/g).map(Number);
  assert.deepEqual(bombasPC[i].map(Number),[Number(c[0].slice(0,2)),900,1,900,Number(c[6]),47,Number(c[4]),600-Number(c[5]),pe[0],pe[2],...toque]);
});
const tiros04=tsv("repeticao-04-48F279F3");
const referencia04=tsv("ps1-04-voos");
assert.equal(tiros04.length,240);
assert.equal(referencia04.length,240);
assert.equal(new Set(tiros04.map(l=>l[0])).size,12);
tiros04.forEach((l,i)=>{
  assert.deepEqual(l.slice(2,5),l.slice(5));
  const r=referencia04[i];
  assert.deepEqual(l.slice(0,5),[r[0],r[1],r[5],r[6],r[7]]);
});
const rumosMagma=tsv("rumos-04-48F279F3");
assert.equal(rumosMagma.length,184);
assert.equal(new Set(rumosMagma.map(l=>l[0]+" "+l[1])).size,184);
for(const [,rumo,ciclo,pv] of rumosMagma) assert.ok(+rumo>=0 && +rumo<8 && +ciclo===46 && +pv===529);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","magma-48F279F3.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("magma","48F279F3-antes").equals(cenaAtual("magma","48F279F3-depois")));
for(const caso of ["magma_vinte_e_tres_fichas_uma_emissao_por_clipe","magma_quatro_lancadores_origem_do_ciclo_anterior_e_dano_posterior","magma_ultimo_desvio_matriz_e_divisoes_negativas","magma_nao_muda_de_alvo_no_grupo_e_nao_repete_a_tentativa","magma_interrupcao_antes_depois_e_empate_com_soco","magma_defesa_unica_mantem_explosao","ninjamon_seleciona_apenas_clipe_visual"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[26,"preparar","articulação"],[35,"segundo","curva"],[47,"reagir","dano"],[27,"poses","Meramon"]]){
  const anterior=obter("agua-imagem").src;
  obter("magma-"+ciclo).change();
  const img=obter("magma-imagem");
  assert.equal(img.src,"testes/"+nome+"-04-48F279F3.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("magma-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte e três"));
  assert.ok(obter("magma-texto").textContent.includes(trecho));
  assert.equal(obter("agua-imagem").src,anterior);
}
const provasGreymon=tsv("estrategias-04-48F279F3");
assert.equal(provasGreymon.length,198);
assert.equal(provasGreymon.filter(l=>l[3]==="3").length,82);
assert.ok(provasGreymon.some(l=>l.join(",")==="410,0,-1,4,0,518,51,4,1040"));
assert.ok(provasGreymon.some(l=>l.join(",")==="350,60,-1,3,1978,338,48,4,0"));
const vila04=tsv("greymon-04-48F279F3");
for(const nome of ["Antes","Depois"]) {
 const linhas=vila04.filter(l=>l[0]===nome);
 assert.ok(linhas.length>50);
 assert.deepEqual(linhas[0].slice(3,7).map(Number),[2051,1178,60,4800]);
}
assert.ok(html.includes('id="perfume"'));
assert.ok(html.includes("389 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(36)).length,13);
assert.equal(trajetoRival.filter(gs=>gs.length===1 && gs[0]===36).length,4);
assert.equal(tsv("ps1-36-usuarios").length,20);
assert.equal(tsv("ps1-36-origens").length,340);
const praca36=tsv("praca-36-20EDF553");
const disco36=tsv("ps1-36-contatos");
assert.equal(praca36.length,5);
assert.equal(disco36.length,30);
const perto36=disco36.filter(c=>c[0].endsWith("d700"));
assert.equal(perto36.length,5);
perto36.forEach((c,i)=>{
  assert.equal(+c[4],210);
  assert.deepEqual(praca36[i].slice(0,3),[c[1],c[3],c[5]]);
  assert.equal(+c[5],36);
});
const repetir36=tsv("repeticao-36-20EDF553");
const referencia36=tsv("ps1-36-emissoes");
assert.equal(repetir36.length,191);
assert.equal(referencia36.length,191);
repetir36.forEach((l,i)=>{
  assert.deepEqual(l.slice(3,6),l.slice(6));
  const r=referencia36[i];
  assert.deepEqual(l.slice(0,6),[r[0],r[1],r[2],r[7],r[8],r[9]]);
});
const emitir36=tsv("emissoes-36-20EDF553");
assert.equal(emitir36.length,80);
const contatos36=referencia36.filter(l=>["10padrao","25padrao"].includes(l[0]));
assert.equal(contatos36.length,32);
for(const r of contatos36){
  const g=emitir36.find(v=>v[0]===r[1] && v[1]===r[2]);
  assert.deepEqual(g.slice(2),[r[4],r[6],r[7],r[8],r[9]]);
}
const rumosPerfume=tsv("rumos-36-20EDF553");
assert.equal(rumosPerfume.length,160);
assert.equal(new Set(rumosPerfume.map(l=>l[0]+" "+l[1])).size,160);
for(const [,rumo,ciclo,pv] of rumosPerfume) assert.ok(+rumo>=0 && +rumo<8 && +ciclo===36 && +pv===695);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","perfume-20EDF553.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("perfume","20EDF553-antes").equals(cenaAtual("perfume","20EDF553-depois")));
for(const caso of ["perfume_usa_a_matriz_e_o_rumo_do_alvo_em_512_posicoes","perfume_emissoes_na_praca_com_o_rumo_inicial","perfume_vinte_fichas_com_janela_de_dezesseis_emissoes","perfume_redvegiemon_atinge_aliado_sem_transferir_dano_ao_parceiro","perfume_soco_antes_e_depois_da_liberacao","perfume_um_ataque_tres_alvos_e_um_bloqueio_individual","perfume_protecao_confusao_defesa_e_distancia","perfume_cinco_duelos_onda_persiste_apos_o_gesto","perfume_confere_vinte_tres_marcas_sem_repetir_ninjamon"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[14,"preparar","origem"],[28,"segundo","onda"],[37,"reagir","Agumon"],[21,"poses","anel"]]){
  const anterior=obter("magma-imagem").src;
  obter("perfume-"+ciclo).change();
  const img=obter("perfume-imagem");
  assert.equal(img.src,"testes/"+nome+"-36-20EDF553.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("perfume-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte"));
  assert.ok(obter("perfume-texto").textContent.includes(trecho));
  assert.equal(obter("magma-imagem").src,anterior);
}
assert.ok(html.includes('id="toss"'));
assert.ok(html.includes("391 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(54)).length,19);
assert.equal(trajetoRival.filter(gs=>gs.length===1 && gs[0]===54).length,2);
assert.equal(tsv("ps1-54-usuarios").length,5);
assert.equal(tsv("ps1-54-origens").length,180);
const lutas54=tsv("ps1-54-lutas");
assert.equal(lutas54.length,33);
assert.equal(lutas54.filter(l=>+l[5]===5).length,31);
assert.ok(lutas54.every(l=>+l[4]===216));
const series54=tsv("repeticao-54-3210D1E6");
assert.equal(series54.length,2696);
assert.deepEqual(series54,tsv("ps1-54-voos"));
assert.equal(series54.filter(l=>l[7]).length,33);
const lancamentos54=tsv("emissoes-54-3210D1E6");
assert.equal(lancamentos54.length,155);
assert.deepEqual(lancamentos54,tsv("ps1-54-lancamentos").map(v=>[v[0],v[2],...v.slice(4,7),...v.slice(8,11)]));
const rumos54=tsv("rumos-54-3210D1E6");
assert.equal(rumos54.length,40);
assert.equal(new Set(rumos54.map(l=>l[0]+"/"+l[1])).size,40);
for(const [,rumo,q,pv,pm,bolas,acertos] of rumos54) {
  assert.ok(+rumo>=0 && +rumo<8 && [36,38,39].includes(+q));
  assert.deepEqual([pv,pm,bolas,acertos],["761","384","5","1"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","toss-3210D1E6.mp4")).toString("ascii",4,8),"ftyp");
assert.equal(fs.readFileSync(path.join(__dirname,"testes","interrupcao-54-3210D1E6.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("toss","3210D1E6-antes").equals(cenaAtual("toss","3210D1E6-depois")));
for(const caso of ["toss_cinco_fichas_custo_clipe_e_uma_rajada","toss_nanimon_cinco_vetores_e_semente_do_disco","toss_fronteira_no_ultimo_passo_e_pouso_sem_dano","toss_soco_antes_e_depois_do_disparo","toss_duas_guardas_seguidas_e_dois_contatos_no_mesmo_ciclo","toss_a_marca_de_dano_impede_acerto_durante_reacao","toss_platinum_sukamon_em_fact03_pode_acertar_o_proprio_lado"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[22,"preparar","terceiro"],[36,"segundo","cinco"],[40,"reagir","Agumon"],[32,"poses","peça"]]){
  const anterior=obter("perfume-imagem").src;
  obter("toss-"+ciclo).change();
  const img=obter("toss-imagem");
  assert.equal(img.src,"testes/"+nome+"-54-3210D1E6.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("toss-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Cinco"));
  assert.ok(obter("toss-texto").textContent.includes(trecho));
  assert.equal(obter("perfume-imagem").src,anterior);
}
for(const [i,nome,n] of [[0,"base700",1],[1,"grupo",3],[2,"154-ia",3]]) {
  obter("ensaio54-"+i).change();
  for(let q=36;q<=55;q++){
    obter("tempo54").value=String(q);
    obter("tempo54").input();
    const svg=obter("voos54").innerHTML;
    assert.equal((svg.match(/<polyline /g)||[]).length,5);
    assert.ok(!/NaN|undefined|Infinity/.test(svg));
    assert.ok(obter("rotulo54").textContent.includes("Ciclo "+q));
    const k=series54.filter(r=>r[0]===nome && +r[1]<=q && r[7]).length;
    assert.equal((obter("placar54").textContent.match(/Ciclo/g)||[]).length,k);
    if(q===55)assert.equal(k,n);
  }
}
assert.ok(obter("placar54").textContent.includes("alvo 2 perde 205 PV"));
assert.ok(html.includes('id="nuvem"'));
assert.ok(html.includes("392 de 392 fichas"));
assert.equal(trajetoRival.filter(gs=>gs.includes(10)).length,23);
assert.equal(trajetoRival.filter(gs=>gs.length===1 && gs[0]===10).length,0);
const antes12=tsv("campo-12-BD9452DD").filter(r=>r[5]==="10");
assert.deepEqual(antes12.map(r=>[r[0],r[2],r[6]]),[["15","83","12,10"]]);
assert.equal(tsv("ps1-10-usuarios").length,21);
const lutas10=tsv("ps1-10-lutas");
assert.equal(lutas10.length,42);
assert.equal(lutas10.filter(l=>+l[15]===1).length,32);
assert.ok(lutas10.every(l=>+l[6]===69));
const series10=tsv("repeticao-10-3EBA6905");
assert.equal(series10.length,776);
assert.deepEqual(series10,tsv("ps1-10-voos").map(l=>[l[0],l[1],...l.slice(5)]));
assert.deepEqual(tsv("inicios-10-3EBA6905"),lutas10.map(l=>[l[0],...l[9].match(/-?\d+/g)]));
assert.deepEqual(tsv("visuais-10-3EBA6905"),tsv("ps1-10-visuais"));
assert.equal(tsv("ps1-10-visuais").length,245);
const rumos10=tsv("rumos-10-3EBA6905");
assert.equal(rumos10.length,168);
assert.equal(new Set(rumos10.map(l=>l[0]+"/"+l[1])).size,168);
for(const [,rumo,q,pv,pm] of rumos10) {
  assert.ok(+rumo>=0 && +rumo<8);
  assert.deepEqual([q,pv,pm],["40","717","531"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","nuvem-3EBA6905.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("nuvem","3EBA6905-antes").equals(cenaAtual("nuvem","3EBA6905-depois")));
for(const caso of ["nuvem_origem_fixa_e_voo_mesmo_depois_do_gesto","nuvem_soco_antes_e_depois_da_saida","nuvem_defesa_disco_e_paralisia","nuvem_mantem_alvo_e_respeita_marca_no_contato"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[14,"preparar","brilho"],[21,"segundo","Monzaemon"],[44,"reagir","sete"],[30,"poses","arco"]]){
  const anterior=obter("toss-imagem").src;
  obter("nuvem-"+ciclo).change();
  const img=obter("nuvem-imagem");
  assert.equal(img.src,"testes/"+nome+"-10-3EBA6905.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("nuvem-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte e uma"));
  assert.ok(obter("nuvem-texto").textContent.includes(trecho));
  assert.equal(obter("toss-imagem").src,anterior);
}
for(let q=20;q<=40;q++){
  obter("tempo10").value=String(q);
  obter("tempo10").input();
  const svg=obter("alturas10").innerHTML;
  assert.equal((svg.match(/<circle /g)||[]).length,3);
  assert.ok(!/NaN|undefined|Infinity/.test(svg));
  assert.ok(obter("rotulo10").textContent.includes("Ciclo "+q));
  for(const [nome,id] of [["Monzaemon","14base"],["Unimon","33longo"],["Phoenixmon","59base"]]) {
    const h=q===20?-tsv("inicios-10-3EBA6905").find(l=>l[0]===id)[2]:-series10.find(l=>l[0]===id&&+l[1]===q)[3];
    assert.ok(obter("leitura10").textContent.includes(nome+" "+h));
  }
}
assert.ok(html.includes('id="giga"'));
const campanha16=fs.readFileSync(path.join(__dirname,"testes","campanha-62663449.txt"),"utf8");
for (const trecho of ["1834 PV 232 PM, 19 curas","Reabastecimento para o túnel: 1300 Bits","Greymon 2087/2090 PV, 518 PM","Greymon 1189/2820 PV, 370 PM","1797 PV 595 PM, 29 curas","1825 PV 333 PM, 0 curas","2715 PV 415 PM, 17 curas"]) assert.ok(campanha16.includes(trecho),trecho);
assert.ok(html.includes("1.189 PV · 370 PM"));
assert.equal(trajetoRival.filter(gs=>gs.includes(16)).length,76);
assert.equal(tsv("ps1-16-usuarios").length,31);
const gelo16=tsv("ps1-16-voos");
const golpes16=tsv("ps1-16-contatos");
assert.equal(gelo16.length,13332);
assert.equal(golpes16.length,289);
assert.equal(tsv("ps1-16-emissoes").length,606);
const rumos16=tsv("rumos-16-62663449");
assert.equal(rumos16.length,248);
assert.equal(new Set(rumos16.map(l=>l[0]+"/"+l[1])).size,248);
for(const [,rumo,d,q,pv,pm,a,b,c,t] of rumos16) {
  assert.ok(+rumo>=0 && +rumo<8 && +q>=28 && +q<=33 && +d>0);
  assert.deepEqual([pv,pm,a,b,c,t],["448","480","10","3","5","62"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","giga-62663449.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("giga","62663449-antes").equals(cenaAtual("giga","62663449-depois")));
for(const caso of ["giga_origem_e_contato_no_duelo_do_devimon","giga_borda_da_ultima_caixa_e_tres_passos_visuais","giga_quarta_pedra_sem_vaga_preserva_sorteio_e_rumo","giga_reacao_depois_do_soco_e_custo_unico","giga_rajada_persiste_no_retorno_e_defesa","giga_ordem_do_mapa_e_passagem_por_dois_aliados","giga_um_dano_em_cada_rival_mesmo_com_particulas_sobrepostas","giga_som_de_abertura_disparo_e_voz_de_devimon","dimensoes_efe_272"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[21,"preparar","postura"],[28,"segundo","primeiro"],[50,"reagir","gesto"],[36,"poses","terceiro"]]){
  const anterior=obter("nuvem-imagem").src;
  obter("giga-"+ciclo).change();
  const img=obter("giga-imagem");
  assert.equal(img.src,"testes/"+nome+"-16-62663449.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("giga-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Trinta e uma"));
  assert.ok(obter("giga-texto").textContent.includes(trecho));
  assert.equal(obter("nuvem-imagem").src,anterior);
}
for(const [indice,nome] of ["06base","23base","23grp3fixo+","06apos940"].entries()){
  obter("giga-caso-"+indice).change();
  for(let q=26;q<=63;q++){
    obter("tempo16").value=String(q);
    obter("tempo16").input();
    const svg=obter("quadro16").innerHTML;
    assert.ok(!/NaN|undefined|Infinity/.test(svg));
    const bolas=gelo16.filter(l=>l[0]===nome&&+l[1]===q);
    const ativas=bolas.filter(l=>l[2]==="A"&&+l[4]<=19).length;
    const contatos=golpes16.filter(l=>l[0]===nome&&+l[1]<=q);
    const dano=contatos.reduce((d,l)=>d+(+l[1]<q?Number(l[11]):0),0);
    assert.equal((svg.match(/<circle /g)||[]).length,contatos.length);
    assert.ok(obter("rotulo16").textContent.includes("Ciclo "+q));
    assert.equal(obter("leitura16").textContent,"Em voo "+bolas.length+" · Com colisão "+ativas+" · Contatos acumulados "+contatos.length+" · PV perdidos "+dano);
  }
}
assert.ok(html.includes('id="inverno"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(18)).length,66);
assert.equal(tsv("ps1-18-usuarios").length,22);
assert.equal(tsv("ps1-18-ancoras").length,38);
assert.equal(tsv("ps1-18-tela").length,65);
assert.equal(tsv("ps1-18-flocos").length,226);
const fila18=tsv("ps1-18-contatos");
assert.equal(fila18.filter(l=>l[5]==="56").length,47);
for(const [nome,danos] of [["23grpbase+",[61,81,0]],["23grpmarca2+",[69,81]],["23grpmarca3+",[61,81]],["23grpmarca4+",[61,81]]]){
  assert.deepEqual(fila18.filter(l=>l[0]===nome).map(l=>Number(l[12])),danos);
}
const rumos18=tsv("rumos-18-74FEDB38");
assert.equal(rumos18.length,176);
assert.equal(new Set(rumos18.map(l=>l[0]+"/"+l[1])).size,176);
for(const [,rumo,d,q,pv,pm,t] of rumos18) {
  assert.ok(+rumo>=0 && +rumo<8 && +d>0);
  assert.deepEqual([q,pv,pm,t],["56","695","435","74"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","inverno-74FEDB38.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("inverno","74FEDB38-antes").equals(cenaAtual("inverno","74FEDB38-depois")));
for(const caso of ["inverno_soco_no_limite_de_liberacao","inverno_uma_marca_nao_protege_os_outros_dois","inverno_aliado_distante_defesa_e_disco_do_parceiro","inverno_nevasca_independe_do_fim_de_cada_gesto","inverno_confere_49_marcas_e_dois_clipes_silenciosos","inverno_todas_as_fichas_e_convivencia_com_giga","inverno_efeito::medidas::duas_camadas","inverno_efeito::medidas::gelo_em_primeiro_plano"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[10,"preparar","começa"],[25,"segundo","movimento"],[57,"reagir","contato"],[40,"poses","SnowAgumon"]]){
  const anterior=obter("giga-imagem").src;
  obter("inverno-"+ciclo).change();
  const img=obter("inverno-imagem");
  assert.equal(img.src,"testes/"+nome+"-18-74FEDB38.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("inverno-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte e duas"));
  assert.ok(obter("inverno-texto").textContent.includes(trecho));
  assert.equal(obter("giga-imagem").src,anterior);
}
const historico18=html.split('id="historico-tecnicas"')[1].split('</details>')[0];
for(let i=12;i<=34;i++){
  const parte=(100*i/58).toFixed(1).replace(".",",");
  assert.ok(historico18.includes("<td>"+i+" · "+parte+"%</td><td>"+(58-i)+"</td>"));
}
const campanha18=fs.readFileSync(path.join(__dirname,"testes","campanha-74FEDB38.txt"),"utf8");
assert.ok(campanha18.includes("1992 PV 412 PM, 28 curas") && campanha18.includes("Reabastecimento para o túnel: 800 Bits"));
assert.ok(html.includes("1.992 PV · 412 PM · 28 curas"));
const reserva18=fs.readFileSync(path.join(__dirname,"testes","reserva-74FEDB38.txt"),"utf8");
assert.ok(reserva18.includes("rival 2735 PV, parceiro 0 PV") && reserva18.includes("Reserva para MetalGreymon"));
assert.equal((reserva18.match(/Monte metalgreymon em/g)||[]).length,2);
assert.ok(html.includes('id="vento"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(13)).length,49);
assert.equal(tsv("ps1-13-usuarios").length,20);
assert.equal(tsv("ps1-13-duelos").length,9);
const provas13=tsv("ps1-13-provas");
assert.equal(provas13.length,37);
const voos13=tsv("ps1-13-voo");
assert.equal(voos13.length,890);
assert.equal(voos13.filter(l=>+l[8]!==0).length,31);
assert.equal(voos13.filter(l=>+l[10]!==0).length,28);
const rumos13=tsv("rumos-13-066E7F46");
assert.equal(rumos13.length,160);
assert.equal(new Set(rumos13.map(l=>l[0]+"/"+l[1])).size,160);
for(const [,rumo,d,q,pv,pm,t] of rumos13) {
  assert.ok(+rumo>=0 && +rumo<8 && +d>0 && +q>=16 && +q<=22);
  assert.deepEqual([pv,pm,+t-Number(q)],["630","507",9]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","vento-066E7F46.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("vento","066E7F46-antes").equals(cenaAtual("vento","066E7F46-depois")));
for(const caso of ["vento_birdramon_emite_uma_vez_e_o_freio_nao_fere","vento_gesto_termina_mas_lamina_segue_o_alvo_ou_expira","vento_interceptacao_pela_ordem_do_mapa_e_alvo_marcado","vento_soco_antes_e_depois_da_emissao","vento_saberdramon_pode_acertar_o_proprio_aliado","vento_todas_as_fichas_e_convivencia_com_inverno","vento_confere_as_vozes_e_os_tres_sons_do_efe","vento_carga_e_paletas","vento_projecao_angular"]) assert.ok(registro.includes(caso+" ... ok"));
for(const [ciclo,nome,trecho] of [[8,"preparar","aro"],[14,"segundo","junta"],[21,"reagir","dano"],[16,"poses","rumo"]]){
  const anterior=obter("inverno-imagem").src;
  obter("vento-"+ciclo).change();
  const img=obter("vento-imagem");
  assert.equal(img.src,"testes/"+nome+"-13-066E7F46.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("vento-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte"));
  assert.ok(obter("vento-texto").textContent.includes(trecho));
  assert.equal(obter("inverno-imagem").src,anterior);
}
for(const [indice,nome] of ["21base+","21giro+","21grpcruza+","21grpcruzamarca+","21grpcruzamarca2+"].entries()){
  const ref=provas13.find(v=>v[0]===nome);
  const [fim,atingido,dano,ultimo]=[10,12,13,15].map(i=>Number(ref[i]));
  obter("vento-caso-"+indice).change();
  assert.equal(+obter("tempo13").max,ultimo);
  assert.equal(+obter("tempo13").value,fim);
  for(let q=14;q<=ultimo;q++){
    obter("tempo13").value=String(q);
    obter("tempo13").input();
    const svg=obter("mapa13").innerHTML;
    assert.ok(!/NaN|undefined|Infinity/.test(svg));
    assert.equal((svg.match(/<ellipse /g)||[]).length,q===ultimo?1:2);
    assert.equal((svg.match(/<polyline /g)||[]).length,q>fim?2:1);
    assert.equal(obter("rotulo13").textContent,"Ciclo "+q+" de "+ultimo);
    const texto=obter("leitura13").textContent;
    assert.ok(texto.endsWith("Atingido "+(q>=fim && atingido?atingido:"—")+" · PV perdidos "+(q>fim?dano:0)));
  }
}
const campanha13=fs.readFileSync(path.join(__dirname,"testes","campanha-066E7F46.txt"),"utf8");
assert.ok(campanha13.includes("Patamon 3: fase 3, 745 PV, 153 PM, 1 curas"));
assert.ok(html.includes("745 PV · 153 PM · 1 cura"));
assert.ok(html.includes('id="giro"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(9)).length,47);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(9)).map(n=>n.area)).size,25);
assert.equal(tsv("ps1-9-usuarios").length,25);
assert.equal(tsv("ps1-9-duelos").length,10);
const provas9=tsv("ps1-9-provas");
assert.equal(provas9.length,52);
const trajetorias9=tsv("ps1-9-trajetorias");
assert.equal(trajetorias9.length,2584);
assert.equal(trajetorias9.filter(l=>+l[11]!==0).length,48);
assert.equal(provas9.reduce((a,b)=>a+Number(b[11]),0),12);
assert.equal(tsv("ps1-9-voo").length,1248);
const rumos9=tsv("rumos-9-5B086670");
assert.equal(rumos9.length,200);
assert.equal(new Set(rumos9.map(l=>l[0]+"/"+l[1])).size,200);
for(const [,rumo,d,q,pv,pm,t] of rumos9) {
  assert.ok(+rumo>=0 && +rumo<8 && +d>0 && +q>=33 && +q<=35);
  assert.deepEqual([pv,pm,+t],["309","450",50]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","giro-5B086670.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("giro","5B086670-antes").equals(cenaAtual("giro","5B086670-depois")));
for(const caso of ["giro_carga_duas_laterais_e_reta_com_um_so_custo","giro_rastros_duram_cinco_ciclos_mesmo_sem_alvo_na_rota","giro_interromper_antes_entre_e_depois_das_emissoes","giro_duas_defesas_consecutivas_do_mesmo_adversario","giro_laterais_em_dois_adversarios_no_mesmo_ciclo","giro_confere_as_vozes_e_os_tres_sons_do_efe","giro_carga_dos_tres_disparos","giro_cinco_quadros_por_copia"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[12,"preparar","junta"],[24,"segundo","laterais"],[36,"reagir","dano"],[31,"poses","reta"]]){
  const anterior=obter("vento-imagem").src;
  obter("giro-"+ciclo).change();
  const img=obter("giro-imagem");
  assert.equal(img.src,"testes/"+nome+"-9-5B086670.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("giro-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte e cinco"));
  assert.ok(obter("giro-texto").textContent.includes(trecho));
  assert.equal(obter("vento-imagem").src,anterior);
}
for(const [indice,nome] of ["05base+","05desvia+","51guarda2+","05gol15+","05gol16+","05gol18+"].entries()){
  obter("giro-caso-"+indice).change();
  for(let q=24;q<=47;q++){
    obter("tempo9").value=q;obter("tempo9").input();
    const mapa=obter("mapa9").innerHTML;
    const tiros=trajetorias9.filter(t=>t[0]===nome && +t[1]===q);
    assert.equal((mapa.match(/r="7"/g)||[]).length,tiros.length);
    assert.equal((mapa.match(/r="16"/g)||[]).length,tiros.filter(t=>+t[11]!==0).length);
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.equal(obter("rotulo9").textContent,"Ciclo "+q);
    assert.ok(obter("descricao9").textContent.length>30);
  }
}
const campanha9=fs.readFileSync(path.join(__dirname,"testes","campanha-5B086670.txt"),"utf8");
assert.ok(campanha9.includes("Patamon 3: fase 3, 693 PV, 93 PM, 3 curas"));
assert.ok(html.includes("693 PV · 93 PM · 3 curas"));
assert.ok(html.includes('id="agulha"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(19)).length,38);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(19)).map(n=>n.area)).size,18);
assert.equal(tsv("ps1-19-usuarios").length,17);
assert.equal(tsv("ps1-19-duelos").length,6);
const provas19=tsv("ps1-19-provas");
assert.equal(provas19.length,39);
const trajetorias19=tsv("ps1-19-trajetorias");
assert.equal(trajetorias19.length,275);
assert.equal(trajetorias19.filter(l=>+l[12]!==0).length,30);
assert.equal(provas19.reduce((a,b)=>a+Number(b[9]),0),10);
assert.equal(tsv("ps1-19-voo").length,802);
const rumos19=tsv("rumos-19-3E28CE7E");
assert.equal(rumos19.length,136);
assert.equal(new Set(rumos19.map(l=>l[0]+"/"+l[1])).size,136);
for(const [,rumo,d,q,pv,pm,t] of rumos19) {
  assert.ok(+rumo>=0 && +rumo<8 && +d>0 && +q>=15 && +q<=18);
  assert.deepEqual([pv,pm,+t],["685","522",+q-1]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","agulha-3E28CE7E.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("agulha","3E28CE7E-antes").equals(cenaAtual("agulha","3E28CE7E-depois")));
for(const caso of ["agulha_frigimon_carga_custo_impacto_e_defesa","agulha_garurumon_dispara_da_junta_anterior_sem_perseguir","agulha_soco_antes_e_depois_da_emissao","agulha_interceptacao_pela_ordem_do_mapa_e_alvo_marcado","agulha_hyogamon_pode_acertar_o_proprio_aliado","agulha_confere_as_vozes_e_os_tres_sons_do_efe","agulha_carga_12_ciclos","agulha_poses_e_floco"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[8,"preparar","articulação"],[13,"segundo","ciclo 12"],[17,"reagir","dano"],[15,"poses","reta"]]){
  const anterior=obter("giro-imagem").src;
  obter("agulha-"+ciclo).change();
  const img=obter("agulha-imagem");
  assert.equal(img.src,"testes/"+nome+"-19-3E28CE7E.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("agulha-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Dezessete"));
  assert.ok(obter("agulha-texto").textContent.includes(trecho));
  assert.equal(obter("giro-imagem").src,anterior);
}
for(const [indice,nome] of ["23base+","23gol4+","23int6+","23grpmirapar+","23grpmiraparmarca+","23grpmiraparmarca2+","23tarde32+","23tarde33+"].entries()){
  obter("agulha-caso-"+indice).change();
  for(let q=13;q<=33;q++){
    obter("tempo19").value=q;obter("tempo19").input();
    const mapa=obter("mapa19").innerHTML;
    const tiros=trajetorias19.filter(t=>t[0]===nome && +t[1]===q);
    assert.equal((mapa.match(/<path /g)||[]).length,tiros.length);
    assert.equal((mapa.match(/r="16"/g)||[]).length,tiros.filter(t=>+t[12]!==0).length);
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.equal(obter("rotulo19").textContent,"Ciclo "+q);
    assert.ok(obter("descricao19").textContent.length>30);
    if(q===14 && indice===3)assert.ok(mapa.includes("Contato · Hyogamon 1"));
    if(q===14 && indice===4)assert.ok(mapa.includes("Contato · Hyogamon 2"));
    if(q===19 && indice===5)assert.ok(mapa.includes("Contato · Icemon"));
  }
}
const campanha19=fs.readFileSync(path.join(__dirname,"testes","campanha-3E28CE7E.txt"),"utf8");
assert.ok(campanha19.includes("Fatorial, compras de 6900 Bits, saldo 7200"));
assert.ok(html.includes("7.200 Bits"));
assert.ok(html.includes('id="mergulho"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(47)).length,34);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(47)).map(n=>n.area)).size,19);
assert.equal(tsv("ps1-47-usuarios").length,33);
assert.equal(tsv("ps1-47-duelos").length,9);
const provas47=tsv("ps1-47-provas");
assert.equal(provas47.length,42);
const posicoes47=tsv("ps1-47-trajetorias");
assert.equal(posicoes47.length,1852);
assert.equal(posicoes47.filter(l=>+l[8]!==0).length,392);
assert.equal(provas47.reduce((a,b)=>a+Number(b[9]),0),86);
const contatos47=tsv("ps1-47-contatos");
assert.equal(contatos47.length,504);
assert.equal(contatos47.filter(t=>+t[27]!==0).length,108);
const rumos47=tsv("rumos-47-3FEA9845");
assert.equal(rumos47.length,264);
assert.equal(new Set(rumos47.map(l=>l[0]+"/"+l[1])).size,264);
for(const [,rumo,d,q,pv,pm,t] of rumos47) {
  assert.ok(+rumo>=0 && +rumo<8 && +d>0 && +q>=23 && +q<=28);
  assert.deepEqual([pv,pm,+t],["328","342",+q+9]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","mergulho-3FEA9845.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("mergulho","3FEA9845-antes").equals(cenaAtual("mergulho","3FEA9845-depois")));
for(const caso of ["mergulho_garurumon_cobra_uma_vez_e_libera_dez_defesas","mergulho_bloqueio_quadrado_inclusivo_e_fracao_preservada","mergulho_soco_cancela_ou_preserva_contato_simultaneo","mergulho_encontra_aliado_antes_do_alvo_e_respeita_protecao","mergulho_confere_todas_as_fichas_idades_e_rumos","mergulho_todas_as_fichas_e_convivencia_com_megaton","tempos_tmd_e_raios","nuvens_q24_q33"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[18,"preparar","rumo"],[23,"segundo","anel"],[30,"reagir","fumaça"],[26,"poses","distância"]]){
  const anterior=obter("agulha-imagem").src;
  obter("mergulho-"+ciclo).change();
  const img=obter("mergulho-imagem");
  assert.equal(img.src,"testes/"+nome+"-47-3FEA9845.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("mergulho-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Trinta e três"));
  assert.ok(obter("mergulho-texto").textContent.includes(trecho));
  assert.equal(obter("agulha-imagem").src,anterior);
}
for(const [indice,nome] of ["22base+","22gol14+","22gol15+","22grpmirapar+","22grpmiraparmarca+","42base+","22tarde33+","22tarde34+"].entries()){
  obter("mergulho-caso-"+indice).change();
  for(let q=23;q<=34;q++){
    obter("tempo47").value=q;obter("tempo47").input();
    const mapa=obter("mapa47").innerHTML;
    const evento=contatos47.find(t=>t[0]===nome && +t[1]===q);
    assert.equal((mapa.match(/<line /g)||[]).length,+evento[2]);
    assert.equal((mapa.match(/r="16"/g)||[]).length,+evento[27]!==0?1:0);
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.equal(obter("rotulo47").textContent,"Ciclo "+q);
    assert.ok(obter("descricao47").textContent.length>30);
    if(q===23 && indice===3)assert.ok(mapa.includes("Contato · Hyogamon 1"));
    if(q===24 && indice===3)assert.ok(mapa.includes("Contato · Hyogamon 2"));
    if(q===23 && indice===4)assert.ok(mapa.includes("Contato · Hyogamon 2"));
    if(q===33 && indice===0)assert.ok(mapa.includes("10 contatos até aqui"));
  }
}
const campanha47=fs.readFileSync(path.join(__dirname,"testes","campanha-3FEA9845.txt"),"utf8");
assert.ok(campanha47.includes("Fatorial, compras de 6900 Bits, saldo 7600"));
assert.ok(campanha47.includes("fase 3, rival 0 PV, parceiro 2035 PV 521 PM, 0 curas, 7 discos"));
assert.ok(campanha47.includes("Antes de Greymon, 30 curas compradas por 3000 Bits. Estoque 60"));
assert.ok(campanha47.includes("Antes do cânion, 34 curas compradas por 3400 Bits. Estoque 84"));
assert.ok(campanha47.includes("1992 PV 382 PM, 28 curas"));
assert.ok(html.includes("1.992 PV · 382 PM · 28 curas"));
assert.ok(html.includes('id="feixe"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(1)).length,26);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(1)).map(n=>n.area)).size,13);
assert.equal(tsv("ps1-1-usuarios").length,17);
const provas1=tsv("ps1-1-provas");
assert.equal(provas1.length,41);
assert.equal(new Set(provas1.map(t=>t[1])).size,11);
assert.equal(provas1.reduce((a,b)=>a+Number(b[10]),0),3);
const pontas1=tsv("ps1-1-trajetorias");
assert.equal(pontas1.length,600);
assert.equal(pontas1.filter(t=>+t[12]!==0).length,36);
const rumos1=tsv("rumos-1-55520D66");
assert.equal(rumos1.length,136);
assert.equal(new Set(rumos1.map(l=>l[0]+"/"+l[1])).size,136);
for(const [,rumo,q,f,,,,pv,pm] of rumos1) {
  assert.ok(+rumo>=0 && +rumo<4096 && +q>=33 && +q<=36 && +f>+q);
  assert.deepEqual([pv,pm],["9408","417"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","feixe-55520D66.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("feixe","55520D66-antes").equals(cenaAtual("feixe","55520D66-depois")));
for(const caso of ["feixe_guardromon_nao_atravessa_aliado","feixe_desvio_no_disparo_e_retracao_no_vazio","feixe_soco_antes_e_depois_do_disparo","feixe_greymon_custo_ponta_impacto_e_cauda","feixe_protecao_e_intercepcao_por_indice_do_mapa","feixe_os_dezessete_autores_em_oito_direcoes"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[24,"preparar","faíscas"],[28,"emitir","direção"],[32,"poses","aros"],[37,"encolher","cauda"],[44,"reagir","explosão"]]){
  const anterior=obter("mergulho-imagem").src;
  obter("feixe-"+ciclo).change();
  const img=obter("feixe-imagem");
  assert.equal(img.src,"testes/"+nome+"-1-55520D66.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("feixe-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Dezessete"));
  assert.ok(obter("feixe-texto").textContent.includes(trecho));
  assert.equal(obter("mergulho-imagem").src,anterior);
}
for(const [indice,nome] of ["05base+","05defesa+","05gol19+","05gol20+","05int21+","05tarde57+","05tarde58+"].entries()){
  obter("feixe-caso-"+indice).change();
  for(let q=28;q<=69;q++){
    obter("tempo1").value=q;obter("tempo1").input();
    const mapa=obter("mapa1").innerHTML;
    const t=pontas1.find(t=>t[0]===nome && +t[1]===q);
    const comprimento=t?Math.max(0,+t[13]):0;
    assert.ok(mapa.includes(">"+comprimento+" / 1.000 unidades"));
    assert.equal(mapa.includes(">Contato<"),!!(t&&+t[12]));
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.equal(obter("rotulo1").textContent,"Ciclo "+q);
    assert.ok(obter("descricao1").textContent.length>30);
  }
}
const registroFuracao=fs.readFileSync(path.join(__dirname,"testes","campanha-B4B978D9.txt"),"utf8");
assert.ok(registroFuracao.includes("2069 PV 202 PM, 37 curas"));
const registroFeixe=fs.readFileSync(path.join(__dirname,"testes","campanha-55520D66.txt"),"utf8");
assert.ok(registroFeixe.includes("2804 PV 215 PM, 62 curas, 12 discos"));
for(const trecho of ["1528 PV 461 PM, 79 curas","2524 PV 567 PM, 10 curas","2804 PV 261 PM, 68 curas, 12 discos"])assert.ok(registroFuracao.includes(trecho),trecho);
const campanhaLaser=fs.readFileSync(path.join(__dirname,"testes","campanha-49C8F469.txt"),"utf8");
for(const trecho of ["Meramon fase 3, 2049 PV, 318 PM, 30 curas","1733 PV 162 PM, 69 curas","1992 PV 642 PM, 39 curas"])assert.ok(campanhaLaser.includes(trecho),trecho);
for(const trecho of ["Meramon fase 3, 2049 PV, 318 PM, 30 curas","2036 PV 348 PM, 71 curas","2069 PV 658 PM, 43 curas"])assert.ok(campanha.includes(trecho),trecho);
assert.ok(html.includes("sexta cura média"));
assert.ok(html.includes('id="furacao"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(15)).length,23);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(15)).map(n=>n.area)).size,10);
assert.equal(tsv("ps1-15-usuarios").length,19);
const contatos15=tsv("ps1-15-contatos"),rivais15=tsv("ps1-15-rivais-extras");
assert.equal(contatos15.length,3036);
assert.equal(new Set(contatos15.map(t=>t[0])).size,46);
assert.equal(new Set([...tsv("ps1-15-provas"),...tsv("ps1-15-provas-extras"),...rivais15].map(t=>t[1])).size,14);
assert.equal(rivais15.filter(t=>t[1]===t[5] && Number(t[10])>0).length,2);
const quantidade15=mascara=>[1,2,4,8].filter(b=>b&mascara).length;
assert.equal(contatos15.reduce((n,t)=>n+quantidade15(+t[37]),0),64);
const rumos15=tsv("rumos-15-B4B978D9");
assert.equal(rumos15.length,152);
assert.equal(new Set(rumos15.map(l=>l[0]+"/"+l[1])).size,152);
for(const [,rumo,,q,,,pv,pm] of rumos15) {
  assert.ok(+rumo>=0 && +rumo<8);
  assert.deepEqual([q,pv,pm],["54","9442","345"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","furacao-B4B978D9.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("furacao","B4B978D9-antes").equals(cenaAtual("furacao","B4B978D9-depois")));
for(const caso of ["furacao_airdramon_cinco_guardas_ou_um_dano","furacao_tres_alvos_no_mesmo_ciclo","furacao_raio_movel_do_alvo_e_centro_fixo","furacao_dezenove_clipes_em_oito_direcoes","furacao_interrompido_antes_e_no_primeiro_contato","furacao_atinge_aliado_e_respeita_protecao","furacao_clipe_curto_de_fugamon_rival","furacao_airdramon_do_monte_sem_duplicar_voz"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[16,"preparar","anéis"],[24,"emitir","pés"],[38,"crescer","espalha"],[54,"poses","contato"],[56,"reagir","protegido"],[62,"encolher","poeira"],[80,"poeira","partículas"]]){
  const anterior=obter("feixe-imagem").src;
  obter("furacao-"+ciclo).change();
  const img=obter("furacao-imagem");
  assert.equal(img.src,"testes/"+nome+"-15-B4B978D9.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("furacao-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Dezenove"));
  assert.ok(obter("furacao-texto").textContent.includes(trecho));
  assert.equal(obter("feixe-imagem").src,anterior);
}
for(const [indice,nome] of ["07mover+","07defesa54+","07grpmira+","07gol45+","07gol46+","07tarde58+","07tarde59+"].entries()){
  obter("furacao-caso-"+indice).change();
  const t=contatos15.filter(r=>r[0]===nome);
  for(let q=22;q<=63;q++){
    obter("tempo15").value=q;obter("tempo15").input();
    const mapa=obter("mapa15").innerHTML;
    const r=t[q-1], n=quantidade15(+r[37]);
    assert.equal((mapa.match(/r="18"/g)||[]).length,n);
    assert.equal(mapa.includes('r="127"'),+r[39]>0);
    assert.equal(mapa.includes(">Área ativa<"),+r[39]>0 && q>=54 && q<=58);
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.ok(obter("rotulo15").textContent.startsWith("Ciclo "+q+" · "+n+" contato"));
    assert.ok(obter("descricao15").textContent.length>30);
    for(const [,x,y] of mapa.matchAll(/cx="([^"]+)" cy="([^"]+)"/g))assert.ok(+x>14 && +x<445 && +y>14 && +y<316,nome+" ciclo "+q+" "+x+","+y);
  }
}
assert.ok(html.includes('id="laser"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(5)).length,21);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(5)).map(n=>n.area)).size,9);
const provas5=tsv("ps1-5-provas"),contatos5=tsv("ps1-5-contatos");
assert.equal(provas5.length,38);
assert.equal(new Set(provas5.map(l=>l[1])).size,17);
assert.equal(tsv("ps1-5-usuarios").length,17);
assert.equal(tsv("ps1-5-quadros").length,1368);
assert.equal(contatos5.length,46);
assert.equal(contatos5.filter(l=>+l[13]===37).length,6);
assert.equal(tsv("ps1-5-origens").length,36);
assert.equal(tsv("ps1-5-raizes").length,1386);
assert.deepEqual(tsv("ps1-5-descontos").map(l=>+l[7]),[2800,2695,1995,2100]);
assert.deepEqual(tsv("ps1-5-meramon").map(l=>+l[5]),[2800,2800,2800,2800]);
const rumos5=tsv("rumos-5-49C8F469");
assert.equal(rumos5.length,136);
assert.equal(new Set(rumos5.map(l=>l[0]+"/"+l[1])).size,136);
for(const [,rumo,,q,,,,pv,pm] of rumos5) {
  assert.ok(+rumo>=0 && +rumo<8);
  assert.deepEqual([q,pv,pm],["35","9888","495"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","laser-49C8F469.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("laser","49C8F469-antes").equals(cenaAtual("laser","49C8F469-depois")));
for(const caso of ["laser_protecao_individual_e_alvo_distante","laser_airdramon_mantem_rumo_mesmo_se_o_alvo_sair","laser_dezessete_clipes_em_oito_direcoes","laser_meramon_preserva_os_pm_do_chefe_em_tunn08","laser_atinge_aliado_distante_e_permite_defesa","laser_soco_antes_depois_ou_no_contato"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[18,"preparar","interrupção"],[21,"emitir","vermelha"],[24,"dourado","dourada"],[29,"crescer","Biyomon"],[35,"poses","alvos"],[36,"reagir","Agumon"],[43,"apos","cenário"],[57,"fim","segundo"]]){
  const anterior=obter("furacao-imagem").src;
  obter("laser-"+ciclo).change();
  const img=obter("laser-imagem");
  assert.equal(img.src,"testes/"+nome+"-5-49C8F469.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("laser-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Dezessete"));
  assert.ok(obter("laser-texto").textContent.includes(trecho));
  assert.equal(obter("furacao-imagem").src,anterior);
}
for(const [indice,nome] of ["05base+","05gol12+","05gol13+","05grplonge+","45base+","231-natural-longo","34-longo"].entries()){
  obter("laser-caso-"+indice).change();
  const p=provas5.find(r=>r[0]===nome),danos=contatos5.filter(r=>r[0]===nome).map(r=>+r[14]);
  for(let q=1;q<=58;q++){
    obter("tempo5").value=q;obter("tempo5").input();
    const mapa=obter("mapa5").innerHTML, n=q>=35?danos.length:0;
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.ok(mapa.includes("Gasto de "+p[4]+" PM"));
    assert.equal(mapa.includes('fill="#ff8269" opacity="1"'),+p[6]===21 && q>=21 && q<=54);
    assert.equal(mapa.includes('fill="#ffd675" opacity="1"'),+p[6]===21 && q>=24 && q<=57);
    assert.equal(mapa.includes('fill="#72ffdc" opacity="1"'),!!danos.length && q===35);
    assert.ok(obter("rotulo5").textContent.startsWith("Ciclo "+q+" · "+n+" contato"));
    assert.ok(obter("descricao5").textContent.length>30);
    if(q>35 && n)assert.ok(mapa.includes(danos.map(d=>d?d+" PV":"Defesa").join("  ·  ")));
  }
}
assert.ok(html.includes('id="estatica"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(12)).length,19);
assert.equal(new Set(fichasRivais.filter((n,k)=>trajetoRival[k].includes(12)).map(n=>n.area)).size,11);
const provas12=tsv("ps1-12-provas"),contatos12=tsv("ps1-12-contatos");
assert.equal(provas12.length,47);
assert.equal(new Set(provas12.map(l=>l[1])).size,18);
assert.equal(tsv("ps1-12-usuarios").length,21);
assert.equal(tsv("ps1-12-quadros").length,329);
assert.equal(contatos12.length,34);
assert.equal(contatos12.filter(l=>+l[9]===37).length,18);
assert.equal(tsv("ps1-12-origens").length,594);
assert.equal(tsv("ps1-12-raizes").length,1262);
assert.equal(tsv("ps1-12-efeitos").length,432);
const rumos12=tsv("rumos-12-BD9452DD");
assert.equal(rumos12.length,168);
assert.equal(new Set(rumos12.map(l=>l[0]+"/"+l[1])).size,168);
for(const [,rumo,,q,,,,pv,pm] of rumos12) {
  assert.ok(+rumo>=0 && +rumo<8);
  assert.deepEqual([q,pv,pm],["12","9871","555"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","estatica-BD9452DD.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("estatica","BD9452DD-antes").equals(cenaAtual("estatica","BD9452DD-depois")));
for(const caso of ["estatica_grupo_apenas_a_primeira_entidade_livre","estatica_unimon_bloqueio_no_canto_da_soma_dos_raios","estatica_vinte_e_uma_fichas_e_oito_rumos","estatica_paralisia_forcada_exige_acerto_e_respeita_disco","estatica_interrompida_antes_ou_depois_do_contato","estatica_atinge_aliado_sem_atravessar_protecao"])assert.ok(registro.includes(caso+" ... ok"),caso);
for(const [ciclo,nome,trecho] of [[1,"preparar","45 PM"],[5,"emitir","peça"],[9,"mira","direção"],[11,"fixar","mira"],[12,"poses","primeiro"],[13,"reagir","128 PV"],[18,"apos","arcos"],[22,"fim","último"]]){
  const anterior=obter("laser-imagem").src;
  obter("estatica-"+ciclo).change();
  const img=obter("estatica-imagem");
  assert.equal(img.src,"testes/"+nome+"-12-BD9452DD.png");
  assert.ok(fs.existsSync(path.join(__dirname,img.src)));
  assert.equal(obter("estatica-abrir").href,img.src);
  assert.ok(img.alt.includes("ciclo "+ciclo) && img.alt.includes("Vinte e uma"));
  assert.ok(obter("estatica-texto").textContent.includes(trecho));
  assert.equal(obter("laser-imagem").src,anterior);
}
for(const [indice,nome] of ["04base+","07ion+","07tarde13+","07tarde14+","07tarde15+","07gol3+","07gol4+","410-inic-fixo-amigo-tarde"].entries()){
  obter("estatica-caso-"+indice).change();
  const p=provas12.find(r=>r[0]===nome),hit=contatos12.find(r=>r[0]===nome);
  const toque=+p[7],fim=+p[9];
  for(let q=1;q<=25;q++){
    obter("tempo12").value=q;obter("tempo12").input();
    const mapa=obter("mapa12").innerHTML;
    assert.ok(!/NaN|undefined|Infinity/.test(mapa));
    assert.ok(mapa.includes("Gasto de 45 PM"));
    assert.equal(mapa.includes('fill="#ffbc79" opacity="1"'),q<=10);
    assert.equal(mapa.includes('fill="#65d8ff" opacity="1"'),q<=fim+10);
    assert.equal(mapa.includes('fill="#ffe07b" opacity="1"'),q>=12 && q<=Math.min(toque||14,+p[4]));
    assert.equal(mapa.includes('fill="#72ffdc" opacity="1"'),!!toque && q>=toque && q<=toque+10);
    assert.ok(obter("rotulo12").textContent.startsWith("Ciclo "+q+" · "));
    assert.ok(obter("descricao12").textContent.length>30);
    if(hit && q>toque)assert.ok(mapa.includes(hit[10]+" PV"));
  }
}

{
assert.ok(html.includes('id="veneno"'));
assert.ok(campanha.includes("Palmon, comando final no quadro 990, 672 PV, 2 curas"));
assert.ok(campanha.includes("Área 1, ator 152: 326 PV, 290 PM"));
assert.equal(trajetoRival.filter(gs=>gs.includes(32)).length,18);
assert.equal(new Set(tsv("campo-32-3C3159B7").filter(l=>l[6].split(",").includes("32")).map(l=>l[0])).size,10);
for(const [arq,n] of Object.entries({usuarios:18,provas:50,quadros:3050,contatos:59,sementes:105,toxina:513,raiz32:731,origens:138,raizes:1862}))assert.equal(tsv("ps1-32-"+arq).length,n);
const eventos=tsv("ps1-32-quadros"),contatos=tsv("ps1-32-contatos");
assert.equal(eventos.filter(x=>+x[3]).length,138);
assert.equal(contatos.filter(l=>l[13]==="37" && l[14]==="0").length,14);
assert.deepEqual(contatos.filter(x=>x[0]==="14-pre594").map(x=>+x[14]),[146,110]);
const tox=tsv("ps1-32-toxina").filter(x=>x[0]==="32dur+");
assert.deepEqual(tox.filter(x=>[61,159,160].includes(+x[1])).map(x=>x.slice(2,5).map(Number)),[[313,29,99],[284,0,1],[283,3,100]]);
const rumos=tsv("rumos-32-3C3159B7");
assert.equal(rumos.length,144);
assert.equal(new Set(rumos.map(x=>x[0]+"/"+x[1])).size,144);
for(const [,r,,q,,,,pv,pm] of rumos){
 assert.ok(+r>=0 && +r<8);
 assert.deepEqual([q,pv,pm],["60","9866","429"]);
}
assert.equal(fs.readFileSync(path.join(__dirname,"testes","veneno-3C3159B7.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("veneno","3C3159B7-antes").equals(cenaAtual("veneno","3C3159B7-depois")));
for(const nome of ["veneno_dezoito_fichas_tres_nuvens_um_contato","veneno_dano_no_ciclo_160_e_protecao","veneno_confere_as_vozes_e_os_tres_sons_do_efe","veneno_grupo_respeita_marcas_e_atinge_um_aliado","veneno_interrupcao_antes_e_depois_da_primeira_emissao"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","171 PM"],[11,"emitir","11 partículas"],[21,"segunda","segundo"],[31,"terceira","33 partículas"],[44,"nuvem","espalha"],[60,"poses","marcados"],[61,"reagir","133 PV"],[80,"fim","brilham"]]){
 const est=obter("estatica-imagem").src;
 obter("veneno-"+q).change();
 const img=obter("veneno-imagem");
 assert.equal(img.src,"testes/"+arq+"-32-3C3159B7.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("veneno-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Dezoito"));
 assert.ok(obter("veneno-texto").textContent.includes(txt));
 assert.equal(obter("estatica-imagem").src,est);
}
for(const [i,k] of ["32dur+","32durres+","25jab2+","25jab3+","25gol2+","19grpmira+","19grpsem+","14-pre594"].entries()){
 obter("veneno-caso-"+i).change();
 let n=0;
 const total=contatos.filter(l=>l[0]===k).length;
 for(const linha of eventos.filter(l=>l[0]===k)){
   const q=+linha[1];n+=+linha[3];
   obter("tempo32").value=q;obter("tempo32").input();
   assert.equal(obter("barra32").value,n);
   assert.equal(obter("nuvens32").textContent,n+" de 3");
   assert.ok(obter("rotulo32").textContent.includes("Ciclo "+q+" de 61"));
   assert.equal(obter("alvos32").textContent,q<60?"Aguardando o ciclo 60":total+(total===1?" contato":" contatos"));
 }
 assert.ok(obter("efeito32").textContent.includes(["116 PV","proteção","sem atingir","bloqueia","125 PV","se defende","nenhum","110 PV"][i]));
}
}

{
assert.ok(html.includes('id="tempestade"'));
for(const trecho of ["Monte digitamamon em 225", "fase 3, rival 0 PV", "Digitamamon, 48 moradores, 96 de prosperidade", "Monzaemon, 49 moradores e 99 de prosperidade", "Cidade próspera após 40 conversas, nível 3 e 100 de prosperidade."])assert.ok(campanha.includes(trecho),trecho);
assert.ok(campanha.split("\n").some(l=>l.startsWith("Monte digitamamon em 225") && l.includes("fase 3, rival 0 PV")));
assert.equal(trajetoRival.filter(gs=>gs.includes(14)).length,16);
assert.equal(new Set(tsv("campo-14-A10248E6").filter(l=>l[6].split(",").includes("14")).map(l=>l[0])).size,6);
for(const [arq,n] of Object.entries({usuarios:18,provas:61,quadros:5160,contatos:64,sementes:10,estados:2792,raiz14:1228,origens:58,raizes:3163,fases:24,visuais:2665}))assert.equal(tsv("ps1-14-"+arq).length,n);
const eventos=tsv("ps1-14-quadros"),contatos=tsv("ps1-14-contatos"),provas=tsv("ps1-14-provas");
assert.equal(new Set(provas.map(r=>r[1])).size,13);
assert.ok(provas.every(r=>r[5]==="216"));
assert.equal(contatos.filter(l=>l[13]==="37" && l[14]==="0").length,4);
assert.ok(contatos.every(l=>+l[5]===48));
assert.deepEqual(contatos.filter(x=>x[0]==="33grpmirantsc+").map(x=>+x[14]),[133,0,178]);
const estados=tsv("ps1-14-estados").filter(x=>x[0]==="31durlongo+");
assert.deepEqual(estados.filter(l=>[49,269,270].includes(+l[1])).map(l=>+l[4]),[221,1,0]);
const sorteio=tsv("ps1-14-sementes");
for(const [k,a,b] of [["31rng8817+",59,199],["31rng2477+",59,299],["31rng6587+",60,0]]){
 const linha=sorteio.find(l=>l[0]===k);assert.equal(+linha[4],a);assert.equal(+linha[7],b);
}
const rumos=tsv("rumos-14-A10248E6");
assert.equal(rumos.length,144);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,144);
assert.equal(new Set(rumos.map(l=>l[0])).size,18);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && +l[3]===48 && +l[7]===9657 && +l[8]===384));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","tempestade-A10248E6.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("tempestade","A10248E6-antes").equals(cenaAtual("tempestade","A10248E6-depois")));
for(const nome of ["kokatorimon_apenas_os_golpes_do_mapa","tempestade_confusao_duracao_limites_e_sem_renovacao","tempestade_grupo_respeita_marcas_e_atinge_um_aliado","tempestade_interrupcao_antes_e_depois_do_ciclo_25","tempestade_confere_as_vozes_e_os_tres_sons_do_efe","tempestade_dezoito_fichas_e_oito_rumos","tempestade_piddomon_confusao_protecao_e_defesa"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","216 PM"],[10,"anel","anel"],[25,"emitir","centro"],[38,"poeira","partícula"],[48,"poses","900 PV"],[49,"reagir","342 PV"],[62,"luz","clarões"],[88,"fim","coluna"]]){
 const est=obter("veneno-imagem").src;
 obter("tempestade-"+q).change();
 const img=obter("tempestade-imagem");
 assert.equal(img.src,"testes/"+arq+"-14-A10248E6.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("tempestade-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Dezoito"));
 assert.ok(obter("tempestade-texto").textContent.includes(txt));
 assert.equal(obter("veneno-imagem").src,est);
}
for(const [i,k] of ["31dur+","31durres+","07jab16+","07jab17+","07jab40+","33grpmirantsc+","07grpsem+","167-natural-longo-fim"].entries()){
 obter("tempestade-caso-"+i).change();
 const total=contatos.filter(l=>l[0]===k).length;
 const quadros=eventos.filter(l=>l[0]===k);
 for(let q=1;q<=62;q++){
   obter("tempo14").value=q;obter("tempo14").input();
   assert.equal(obter("estado14").textContent==="Em movimento",!!Number(quadros[q-1]?.[4]));
   assert.ok(obter("rotulo14").textContent.includes("Ciclo "+q+" de 62"));
   assert.equal(obter("alvos14").textContent,q<48?"Aguardando o ciclo 48":total+(total===1?" contato":" contatos"));
   assert.ok(obter("evento14").textContent.includes("216 PM"));
 }
 assert.ok(obter("efeito14").textContent.includes(["305 PV","proteção","Não há dano","296 PV","296 PV","bloqueia","nenhum","636 PV"][i]));
}
}

{
assert.ok(html.includes('id="tremar"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(40)).length,16);
assert.equal(new Set(tsv("campo-40-720D2F5A").filter(l=>l[6].split(",").includes("40")).map(l=>l[0])).size,7);
for(const [arq,n] of [["usuarios",25],["provas",47],["quadros",2915],["contatos",52],["origens",46],["sementes",46],["raiz40",965],["raizes",1893],["blocos",10198]])assert.equal(tsv("ps1-40-"+arq).length,n);
const eventos=tsv("ps1-40-quadros"),contatos=tsv("ps1-40-contatos"),provas=tsv("ps1-40-provas"),pedras=tsv("ps1-40-blocos");
assert.equal(new Set(provas.map(r=>r[1])).size,19);
assert.ok(provas.every(r=>r[5]==="168"));
assert.equal(contatos.filter(l=>l[10]==="37" && l[11]==="0").length,14);
assert.equal(contatos.filter(l=>l[1]!=="1" && l[3]!=="1").length,3);
assert.deepEqual(contatos.filter(x=>x[0]==="08grpmira+").map(x=>+x[5]),[29,30,37]);
assert.deepEqual(contatos.filter(x=>x[0]==="83-pre457-longo-fim").map(x=>+x[5]),[25,26,27]);
assert.deepEqual(contatos.filter(x=>x[0]==="249-natural-longo-fim").map(x=>+x[11]),[0,310]);
const rumos=tsv("rumos-40-720D2F5A");
assert.equal(rumos.length,200);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,200);
assert.equal(new Set(rumos.map(l=>l[0])).size,25);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && +l[3]>=25 && +l[3]<=31 && +l[7]===9797 && +l[8]===432 && +l[9]===1));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","tremar-720D2F5A.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("tremar","720D2F5A-antes").equals(cenaAtual("tremar","720D2F5A-depois")));
for(const nome of ["tremar_confere_as_vozes_e_os_dois_sons_do_efe","tremar_todas_as_fichas_e_convivencia_com_giro","tremar_interrupcao_antes_e_depois_de_liberar","tremar_vermilimon_pode_atingir_aliado","tremar_vinte_e_cinco_fichas_oito_rumos","tremar_atinge_grupo_e_preserva_marcas_de_reacao"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","168 PM"],[16,"gesto","Gabumon"],[23,"anel","anel"],[25,"emitir","Agumon"],[28,"poses","25 ao 31"],[32,"arco","arco"],[39,"quique","poeira"],[63,"fim","última pedra"]]){
 const est=obter("tempestade-imagem").src;
 obter("tremar-"+q).change();
 const img=obter("tremar-imagem");
 assert.equal(img.src,"testes/"+arq+"-40-720D2F5A.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("tremar-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Vinte e cinco"));
 assert.ok(obter("tremar-texto").textContent.includes(txt));
 assert.equal(obter("tempestade-imagem").src,est);
}
for(const [i,k] of ["38base+","08jab14+","08jab15+","08grpmira+","08grpagrupar+","08grplonge+","83-pre457-longo-fim","249-natural-longo-fim"].entries()){
 obter("tremar-caso-"+i).change();
 const lutas=contatos.filter(l=>l[0]===k),blocos=pedras.filter(l=>l[0]===k);
 assert.ok(eventos.some(l=>l[0]===k));
 for(let q=1;q<=63;q++){
   obter("tempo40").value=q;obter("tempo40").input();
   const campo=obter("campo40").innerHTML;
   assert.doesNotMatch(campo,/NaN|undefined|Infinity/);
   const total=lutas.filter(l=>+l[5]<=q).length;
   assert.ok(obter("rotulo40").textContent.includes("Ciclo "+q+" de 63"));
   assert.equal(obter("alvos40").textContent,total+(total===1?" contato":" contatos"));
   assert.ok(obter("evento40").textContent.includes("168 PM"));
   assert.equal((campo.match(/#ffce76/g)||[]).length,blocos.filter(l=>+l[1]===q).length);
   assert.equal((campo.match(/#ff8797/g)||[]).length,lutas.filter(l=>+l[5]===q).length);
   for(const l of lutas.filter(l=>+l[5]<q))assert.ok(obter("historico40").textContent.includes(+l[11]?"−"+l[11]+" PV":"defesa"));
 }
 assert.ok(obter("efeito40").textContent.includes(["duas pedras","168 PM","sete pedras","29, 30 e 37","Duas pedras","nove pedras","três pedras","310 PV"][i]));
}
}

{
assert.ok(html.includes('id="lagrima"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(23)).length,15);
assert.equal(new Set(tsv("campo-23-4BBAB3F5").filter(l=>l[6].split(",").includes("23")).map(l=>l[0])).size,8);
for(const [arq,n] of [["usuarios",13],["provas",36],["quadros",1996],["contatos",28],["origens",285],["sementes",10],["estados",470],["raizes",763],["tentativas",5],["fuga",5]])assert.equal(tsv("ps1-23-"+arq).length,n);
const eventos=tsv("ps1-23-quadros"),contatos=tsv("ps1-23-contatos"),provas=tsv("ps1-23-provas"),estado=tsv("ps1-23-estados");
assert.equal(new Set(provas.map(r=>r[1])).size,12);
assert.ok(provas.every(r=>+r[5]===(r[1]==="109"?0:42)));
assert.equal(contatos.filter(l=>l[9]==="37" && l[10]==="0").length,14);
assert.deepEqual(contatos.filter(x=>x[0]==="49grpmirafocomarca2+").map(x=>+x[3]),[4]);
for(const [q,n] of [[24,-1],[65,-1],[66,64],[129,1],[130,258],[323,65],[349,65],[350,64],[414,0]])assert.equal(+estado.find(x=>+x[1]===q)[3],n);
assert.deepEqual(tsv("ps1-23-mori-provas").map(l=>[+l[1],+l[8]]),[[91,23],[91,23]]);
assert.ok(tsv("ps1-23-fuga").every(r=>+r[7]-r[8]===(r[6]==="1"?0:42)));
const rumos=tsv("rumos-23-4BBAB3F5");
assert.equal(rumos.length,104);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,104);
assert.equal(new Set(rumos.map(l=>l[0])).size,13);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && +l[3]===23 && +l[7]===9897 && +l[8]===558 && +l[9]===1));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","lagrima-4BBAB3F5.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("lagrima","4BBAB3F5-antes").equals(cenaAtual("lagrima","4BBAB3F5-depois")));
for(const nome of ["lagrima_confere_as_vozes_e_os_tres_sons_do_efe","lagrima_todas_as_fichas_e_convivencia_com_agulha","lagrima_solta_no_doze_e_preserva_respingo_ao_cortar","lagrima_limite_protecao_duracao_e_cura","lagrima_treze_fichas_oito_rumos","lagrima_achatamento_respeita_a_reacao","lagrima_grupo_respeita_guarda_e_marca","lagrima_pantano_distingue_desafio_e_encontro_noturno"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","42 PM"],[5,"emitir","altura"],[10,"formar","pés"],[12,"soltar","escapar"],[18,"cair","vertical"],[23,"poses","30 respingos"],[24,"reagir","102 PV"],[60,"fim","reação"]]){
 const est=obter("tremar-imagem").src;
 obter("lagrima-"+q).change();
 const img=obter("lagrima-imagem");
 assert.equal(img.src,"testes/"+arq+"-23-4BBAB3F5.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("lagrima-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Treze"));
 assert.ok(obter("lagrima-texto").textContent.includes(txt));
 assert.equal(obter("tremar-imagem").src,est);
}
for(const [i,k] of ["49durlongo+","46base+","49jab3+","49jab4+","49grpmira+","49protegido+","339-alcance-pre290-longo-fim","338-alcance-pre475-longo-fim"].entries()){
 obter("lagrima-caso-"+i).change();
 const toque=contatos.find(l=>l[0]===k),prova=provas.find(l=>l[0]===k);
 const linhas=eventos.filter(l=>l[0]===k);
 for(let q=1;q<=60;q++){
   obter("tempo23").value=q;obter("tempo23").input();
   const campo=obter("campo23").innerHTML;
   assert.doesNotMatch(campo,/NaN|undefined|Infinity/);
   assert.ok(obter("rotulo23").textContent.includes("Ciclo "+q+" de 60"));
   assert.ok(obter("evento23").textContent.startsWith(prova[5]+" PM"));
   assert.equal(campo.includes("<circle"),q<=linhas.length && +linhas[q-1][35]>0);
   if(toque && q>+toque[5])assert.equal(obter("fase23").textContent,+toque[10]?"−"+toque[10]+" PV":"defesa");
   if(i===2 && q>=12)assert.equal(obter("fase23").textContent,"Interrompido");
   if(i===4 && q>=27)assert.equal(obter("fase23").textContent,"chão");
 }
 assert.ok(obter("efeito23").textContent.includes(["97 PV","defende","desfaz","100 PV","chão","proteção","1.000 PM","1.958 PM"][i]));
}
}

{
assert.ok(html.includes('id="arremesso"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(50)).length,13);
assert.equal(new Set(tsv("campo-50-546E7077").filter(l=>l[6].split(",").includes("50")).map(l=>l[0])).size,6);
for(const [arq,n] of [["usuarios",4],["provas",48],["quadros",1176],["contatos",41],["origens",1002],["sementes",11],["estados",447],["raizes",1371],["pulsos",4],["bolhas",15]])assert.equal(tsv("ps1-50-"+arq).length,n);
const eventos=tsv("ps1-50-quadros"),contatos=tsv("ps1-50-contatos"),provas=tsv("ps1-50-provas"),estado=tsv("ps1-50-estados");
assert.equal(new Set(provas.map(r=>r[1])).size,4);
assert.ok(provas.every(r=>+r[5]===96));
assert.equal(contatos.filter(l=>l[9]==="37" && l[10]==="0").length,13);
assert.equal(contatos.filter(l=>l[12]==="99").length,5);
assert.deepEqual(contatos.filter(x=>x[0].startsWith("53grpmirasobre")).map(x=>+x[3]),[2,3,4]);
assert.deepEqual(tsv("ps1-50-pulsos").map(l=>[+l[0],+l[4]]),[[123,12],[223,12],[323,8],[423,4]]);
assert.deepEqual(tsv("ps1-50-bolhas").slice(0,1).map(l=>[+l[0],+l[5],+l[6]]),[[24,14,27]]);
assert.equal(estado[0][1],"99");
const rumos=tsv("rumos-50-546E7077");
assert.equal(rumos.length,32);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,32);
assert.equal(new Set(rumos.map(l=>l[0])).size,4);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && +l[3]===({11:25,39:23,53:24,87:25})[l[0]] && +l[8]===504 && +l[9]===1));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","arremesso-546E7077.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("arremesso","546E7077-antes").equals(cenaAtual("arremesso","546E7077-depois")));
for(const nome of ["arremesso_todas_as_fichas_e_convivencia_com_toss","arremesso_veneno_dez_onze_protecao_quatro_pulsos","arremesso_nanimon_interrupcao_e_emissao","arremesso_quatro_fichas_oito_rumos","arremesso_caminho_livre_ou_bloqueado","arremesso_confere_preparo_e_disparo_em_todos_os_rumos","arremesso_usa_a_junta_atual_e_so_os_quatro_usuarios"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","96 PM"],[6,"fumaca","fumaça"],[16,"formar","altura"],[20,"mira","mira"],[21,"emitir","cancelado"],[24,"poses","ciclo 25"],[28,"reagir","Bolhas"],[40,"fim","veneno"]]){
 const est=obter("lagrima-imagem").src;
 obter("arremesso-"+q).change();
 const img=obter("arremesso-imagem");
 assert.equal(img.src,"testes/"+arq+"-50-546E7077.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("arremesso-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Quatro"));
 assert.ok(obter("arremesso-texto").textContent.includes(txt));
 assert.equal(obter("lagrima-imagem").src,est);
}
for(const [i,k] of ["11base+","39base+","53durlongo305+","53jab8+","53corte9+","53grpmira+","53longe+","158-alcance-natural-longo-fim"].entries()){
 obter("arremesso-caso-"+i).change();
 const toque=contatos.find(l=>l[0]===k),prova=provas.find(l=>l[0]===k);
 const linhas=eventos.filter(l=>l[0]===k);
 for(let q=1;q<=40;q++){
   obter("tempo50").value=q;obter("tempo50").input();
   const campo=obter("campo50").innerHTML;
   assert.doesNotMatch(campo,/NaN|undefined|Infinity/);
   assert.ok(obter("rotulo50").textContent.includes("Ciclo "+q+" de 40"));
   assert.ok(obter("evento50").textContent.startsWith(prova[5]+" PM"));
   assert.equal(campo.includes("bola50"),q<=linhas.length && +linhas[q-1][30]>0);
   if(toque && q>+toque[5])assert.equal(obter("fase50").textContent,+toque[10]?"−"+toque[10]+" PV":"Defesa");
   if(i===3 && q>=21)assert.equal(obter("fase50").textContent,"Interrompido");
   if(i===6 && q===40)assert.equal(obter("fase50").textContent,"Sem contato");
 }
 assert.ok(obter("efeito50").textContent.includes(["mantém","bloqueia","140 PV","96 PM","144 PV","69 PV","desaparece","226 PV"][i]));
}
}

{
assert.ok(html.includes('id="aurora"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(22)).length,11);
assert.equal(new Set(tsv("campo-22-0C26C832").filter(l=>l[6].split(",").includes("22")).map(l=>l[0])).size,6);
for(const [arq,n] of [["provas",31],["quadros",3069],["contatos",23],["origens",1441],["alvos",39],["campo-provas",10],["campo-quadros",930],["campo-contatos",14],["campo-origens",479],["sorteios",14],["estado",774]])assert.equal(tsv("ps1-22-"+arq).length,n);
const eventos=tsv("ps1-22-quadros"),contatos=tsv("ps1-22-contatos"),provas=tsv("ps1-22-provas"),estado=tsv("ps1-22-estado");
const grupo=tsv("ps1-22-campo-provas");
assert.equal(new Set([...provas,...grupo].map(r=>r[1])).size,7);
assert.ok(provas.every(r=>+r[2]===258));
assert.ok(grupo.every(r=>+r[10]===(+r[1]===112?0:258)));
assert.equal(contatos.filter(l=>l[8]==="37" && l[9]==="0").length,6);
assert.deepEqual(contatos.filter(x=>x[0]==="23grpmirabloq+").map(x=>+x[2]),[3,4]);
assert.deepEqual(grupo.filter(l=>l[0].startsWith("23som")).map(l=>[+l[4],+l[12],+l[13]]),[[36,35,0],[37,36,1],[53,52,1],[55,54,1]]);
for(const [q,k] of [[65,-1],[106,-1],[107,64],[170,1],[171,270],[376,65],[386,65],[387,64],[451,0]]){
 assert.equal(+estado.find(r=>r[0]==="longo90" && +r[1]===q)[2],k);
}
const rumos=tsv("rumos-22-0C26C832");
assert.equal(rumos.length,72);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,72);
assert.equal(new Set(rumos.map(l=>l[0])).size,9);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && +l[3]===64 && +l[7]===9262 && +l[8]===342 && +l[9]===1));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","aurora-0C26C832.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("aurora","0C26C832-antes").equals(cenaAtual("aurora","0C26C832-depois")));
for(const nome of ["aurora_conta_particulas_e_respeita_as_janelas","aurora_achatamento_limite_e_duracao","aurora_custo_de_rockmon_e_resgate_de_whamon","aurora_pontos_laterais_e_altura","aurora_soco_corta_ate_trinta_e_seis","aurora_grupo_exclui_marca_e_distancia","aurora_nove_fichas_oito_rumos","aurora_reproduz_os_55_ciclos_do_laco_e_aguarda_a_simulacao","aurora_reacao_corta_so_um_autor_mesmo_com_fila_lotada"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","258 PM"],[10,"anel","Quarenta"],[30,"emitir","interrupção"],[40,"altura","gelo"],[55,"centro","som contínuo"],[64,"poses","900 PV"],[65,"reagir","737 PV"],[83,"fim","de pé"]]){
 const est=obter("arremesso-imagem").src;
 obter("aurora-"+q).change();
 const img=obter("aurora-imagem");
 assert.equal(img.src,"testes/"+arq+"-22-0C26C832.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("aurora-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Nove"));
 assert.ok(obter("aurora-texto").textContent.includes(txt));
 assert.equal(obter("arremesso-imagem").src,est);
}
for(const [i,k] of ["23base+","23jab27+","23jab28+","23mover56+","23mover57+","23grpmira+","23raio-587_0_1418+","23raio-587_0_1419+"].entries()){
 obter("aurora-caso-"+i).change();
 const toques=contatos.filter(l=>l[0]===k),prova=provas.find(l=>l[0]===k);
 const linhas=eventos.filter(l=>l[0]===k);
 for(let q=1;q<=93;q++){
   obter("tempo22").value=q;obter("tempo22").input();
   const campo=obter("campo22").innerHTML;
   assert.doesNotMatch(campo,/NaN|undefined|Infinity/);
   assert.ok(obter("rotulo22").textContent.includes("Ciclo "+q+" de 93"));
   assert.ok(obter("evento22").textContent.startsWith(prova[2]+" PM"));
   assert.equal(obter("evento22").textContent.includes("som contínuo"), +linhas[q-1][11]>0);
   assert.equal(campo.includes("area22"),+linhas[q-1][12]>0);
   assert.equal((campo.match(/toque22/g)||[]).length,(q>=64&&q<76)?toques.length:0);
   if(q===64&&i!==1)assert.ok(obter("resumo22").textContent.includes("X "+prova[7]+" e Z "+prova[9]));
   if(i===1&&q>=36)assert.equal(obter("fase22").textContent,"Cancelado");
   if(i===5&&q===64)assert.equal(obter("fase22").textContent,"Três contatos");
   if(i===7&&q===64)assert.equal(obter("fase22").textContent,"Fora de alcance");
 }
 assert.ok(obter("efeito22").textContent.includes(["666 PV","conserva","694 PV","620","mesmo lugar","216 PV","limite","escapar"][i]));
}
}

{
assert.ok(html.includes('id="meltdown"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(7)).length,10);
assert.equal(new Set(tsv("campo-07-C2A84BA7").filter(l=>l[6].split(",").includes("7")).map(l=>l[0])).size,5);
for(const [arq,n] of [["provas",35],["quadros",3465],["alvos",47],["origens",33],["contatos",39],["paralisia",8],["fragmentos",300],["estado",468],["sementes",35]])assert.equal(tsv("ps1-07-"+arq).length,n);
const eventos=tsv("ps1-07-quadros"),contatos=tsv("ps1-07-contatos"),provas=tsv("ps1-07-provas");
assert.equal(new Set(provas.map(l=>l[1])).size,11);
assert.equal(provas.filter(l=>+l[8]===1).length,33);
assert.ok(provas.every(l=>+l[2]===(+l[4]===1?0:318)));
assert.equal(contatos.filter(l=>+l[9]===37).length,5);
assert.ok(contatos.every(l=>+l[1]===47));
const tentativas=tsv("estrategias-07-C2A84BA7");
assert.equal(tentativas.length,37);
assert.equal(tentativas.filter(l=>l[4]==="3" && l[5]==="0").length,4);
assert.ok(tentativas.some(l=>l.slice(0,7).join()==="90,410,900,160,3,0,2767"));
assert.ok(campanha.includes("Monte digitamamon em 225") && campanha.includes("parceiro 2767 PV 609 PM, 92 curas"));
const rumos=tsv("rumos-07-C2A84BA7");
assert.equal(rumos.length,88);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,88);
assert.equal(new Set(rumos.map(l=>l[0])).size,11);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && +l[3]===47 && +l[7]===9466 && +l[8]===282 && +l[9]===1));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","meltdown-C2A84BA7.mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("meltdown","C2A84BA7-antes").equals(cenaAtual("meltdown","C2A84BA7-depois")));
for(const nome of ["meltdown_pm_de_encontro_e_de_campo","meltdown_limites_do_raio_no_plano","meltdown_onze_fichas_oito_rumos","meltdown_grupo_exclui_marca_e_distancia","meltdown_cancelamento_antes_e_depois_da_emissao","meltdown_paralisia_primeiro_desconto_e_protecao","meltdown_onze_fichas_e_trinta_e_uma_marcas_sem_duplicar_o_monte","meltdown_quatro_chamadas_e_duas_vozes_simultaneas_de_sb22","meltdown_todas_as_fichas_e_convivencia_com_monte"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","318 PM"],[7,"emitir","pés"],[23,"chama","centelhas"],[27,"pulso","repete"],[31,"explosao","500 unidades"],[40,"fragmentos","vinte"],[47,"poses","900 PV"],[48,"reagir","533 PV"]]){
 const est=obter("aurora-imagem").src;
 obter("meltdown-"+q).change();
 const img=obter("meltdown-imagem");
 assert.equal(img.src,"testes/"+arq+"-07-C2A84BA7.png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("meltdown-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Onze"));
 assert.ok(obter("meltdown-texto").textContent.includes(txt));
 assert.equal(obter("aurora-imagem").src,est);
}
for(const [i,k] of ["05base+","05fila7+","05fila8+","05mover7+","05mover8+","05grpmira+","05raio-239_0_1419+","05raio-239_0_1420+"].entries()){
 obter("meltdown-caso-"+i).change();
 const toques=contatos.filter(l=>l[0]===k),prova=provas.find(l=>l[0]===k);
 const linhas=eventos.filter(l=>l[0]===k);
 for(let q=1;q<=55;q++){
   obter("tempo07").value=q;obter("tempo07").input();
   const campo=obter("campo07").innerHTML;
   assert.doesNotMatch(campo,/NaN|undefined|Infinity/);
   assert.ok(obter("rotulo07").textContent.includes("Ciclo "+q+" de 55"));
   assert.ok(obter("evento07").textContent.startsWith(prova[2]+" PM"));
   assert.equal(campo.includes("area07"),+linhas[q-1][9]>0||(q===47&&+prova[8]===1));
   assert.equal((campo.match(/toque07/g)||[]).length,(q>=47&&q<55)?toques.length:0);
   if(q===47&&i!==1)assert.ok(obter("resumo07").textContent.includes("X "+prova[9]+" e Z "+prova[11]));
   if(i===1&&q>=7)assert.equal(obter("fase07").textContent,"Cancelado");
   if(i===5&&q===47)assert.equal(obter("fase07").textContent,"Três contatos");
   if(i===7&&q===47)assert.equal(obter("fase07").textContent,"Fora de alcance");
 }
 assert.ok(obter("efeito07").textContent.includes(["477 PV","conserva","528 PV","2030","mesmo lugar","353 PV","limite","escapar"][i]));
}
}

{
assert.ok(html.includes('id="guindaste"'));
assert.equal(trajetoRival.filter(gs=>gs.includes(24)).length,10);
assert.equal(new Set(tsv("campo-24-"+versao).filter(l=>l[6].split(",").includes("24")).map(l=>l[0])).size,4);
for(const [arq,n] of [["provas", 46], ["voo", 802], ["rastro", 241], ["alvos", 392], ["origens", 42], ["matrizes", 124], ["missao", 57], ["base", 8], ["voo-base", 156], ["rastro-base", 44], ["matrizes-base", 21]])assert.equal(tsv("ps1-24-"+arq).length,n);
const voos=tsv("ps1-24-voo"), provas=tsv("ps1-24-provas").concat(tsv("ps1-24-base"));
assert.equal(new Set(provas.map(l=>l[1])).size,9);
assert.equal(provas.filter(l=>+l[7]>0).length,42);
assert.equal(provas.filter(l=>+l[9]===1).length,25);
assert.equal(provas.filter(l=>+l[9]===2).length,17);
assert.ok(provas.every(l=>+l[3]===(+l[1]===161?0:126)));
assert.ok(tsv("ps1-24-missao").every(l=>l[6]==="47,48,49,50" && l[4]==="4800"));
const rumos=tsv("rumos-24-"+versao);
assert.equal(new Set(rumos.map(l=>l[0]+"/"+l[1])).size,72);
assert.equal(new Set(rumos.map(l=>l[0])).size,9);
assert.equal(rumos.filter(l=>+l[3]===21).length,68);
assert.equal(rumos.filter(l=>+l[10]===1).length,28);
assert.ok(rumos.every(l=>+l[1]>=0 && +l[1]<8 && [21,22].includes(+l[3]) && +l[7]===9742 && +l[8]===474 && +l[9]===1 && +l[12]===+l[3]+14));
assert.equal(fs.readFileSync(path.join(__dirname,"testes","guindaste-"+versao+".mp4")).toString("ascii",4,8),"ftyp");
assert.ok(!cenaAtual("guindaste",versao+"-antes").equals(cenaAtual("guindaste",versao+"-depois")));
for(const nome of ["guindaste_nove_fichas_oito_rumos","guindaste_mira_anterior_com_caixa_atual","guindaste_soco_corta_em_vinte_e_um_mas_preserva_no_seguinte","guindaste_limites_da_caixa_e_ponta_quantizada","guindaste_janela_fecha_em_45_e_preserva_o_contato_ate_59","guindaste_grupo_seleciona_so_a_primeira_entidade_livre","guindaste_confere_nove_fichas_e_4096_rumos","guindaste_nove_fichas_e_quatorze_marcas","guindaste_voz_disparo_e_contato_no_mesmo_ciclo","guindaste_todas_as_fichas_e_convivencia_com_meltdown"])assert.ok(registro.includes(nome+" ... ok"),nome);
for(const [q,arq,txt] of [[1,"preparar","126 PM"],[12,"postura","pose"],[20,"mira","emissão"],[21,"emitir","68"],[22,"poses","quatro"],[25,"reagir","fechada"],[30,"luzes","estrelas"],[36,"fim","72"]]){
 const est=obter("meltdown-imagem").src;
 obter("guindaste-"+q).change();
 const img=obter("guindaste-imagem");
 assert.equal(img.src,"testes/"+arq+"-24-"+versao+".png");
 assert.ok(fs.existsSync(path.join(__dirname,img.src)));
 assert.equal(obter("guindaste-abrir").href,img.src);
 assert.ok(img.alt.includes("ciclo "+q) && img.alt.includes("Nove"));
 assert.ok(obter("guindaste-texto").textContent.includes(txt));
 assert.equal(obter("meltdown-imagem").src,est);
}
for(const [i,k] of ["40fila22+","40fila21+","40caixafora+","40caixadentro+","154-colide","154-bloqueio","40janela45+","40janela46+"].entries()){
 obter("guindaste-caso-"+i).change();
 const p=provas.find(l=>l[0]===k), hit=+p[7];
 for(let q=20;q<=59;q++){
   obter("tempo24").value=q;obter("tempo24").input();
   const campo=obter("campo24").innerHTML, f=voos.find(l=>l[0]===k && +l[1]===q);
   assert.doesNotMatch(campo,/NaN|undefined|Infinity/);
   assert.ok(obter("rotulo24").textContent.includes("Ciclo "+q+" de 59"));
   assert.ok(obter("evento24").textContent.startsWith("126 PM"));
   const ativa=q>=21 && q<+p[13];
   assert.equal(campo.includes("pinca24"),ativa);
   assert.equal(campo.includes("toque24"),ativa && hit>0 && q>=hit);
   if(ativa)assert.ok(obter("evento24").textContent.includes(" · "+f[18]+" elo"));
   if(q===hit)assert.ok(obter("resumo24").textContent.includes("X "+p[10]+" e Z "+p[12]));
   if(i===1&&q>=21)assert.equal(obter("fase24").textContent,"Interrompida");
   if(i===6&&q===45)assert.equal(obter("fase24").textContent,"Contato");
   if(i===7&&q===46)assert.equal(obter("fase24").textContent,"Fora de alcance");
 }
 assert.ok(obter("efeito24").textContent.includes(["240 PV","ciclo antes","frente","inverso","313 PV","quarto","58","55"][i]));
}
}
const aprovados=registro.split("\n").filter(s=>s.startsWith("test ")&&s.trim().endsWith(" ... ok"));
assert.equal(new Set(aprovados).size,aprovados.length);
assert.ok(html.includes('id="visor-alta"'));
for(const nome of ['visor_sem_pacote_e_arquivo_invalido','visor_alto_independente_da_partida','visor_comparar_poses_em_alta'])assert.ok(registro.includes("::"+nome+" ... ok"),nome);

assert.ok(html.includes('id="feira-gelo"'));
for (const caso of ["recompra_quantidades_por_capacidade_e_banco","recompra_ordem_lacunas_e_cartao","recompra_limite_e_recusa_sem_debito","recompra_feira_cancelar_comprar_e_sair","fome_pos_combate_somente_na_confirmacao_ou_fuga","refeicao_atendida_cedo_nao_repete_as_onze","gelo_cadencia_e_pontos","gelo_postos_e_resultados"]) assert.ok(registro.includes("::"+caso+" ... ok"),caso);
assert.equal(fs.readFileSync(path.join(__dirname,"testes","treino-gelo-8EE634C3.mp4")).toString("ascii",4,8),"ftyp");

for(const nome of ["atores::cuidados_repeticoes_finitas", "atores::testes_cuidados::cuidados_tempos_e_tons", "luz::testes::transicao_continua_sem_salto_de_minuto", "original::ginasio::testes::ginasio_ciclos_e_impactos_do_disco", "luz::testes::paletas_da_ilha_e_interiores", "som::cuidados_pcm_da_oferta_e_dos_parceiros", "higiene::testes::toda_cabine_da_ilha_tem_um_destino", "higiene::testes::uso_muda_a_ficha_uma_vez_e_mantem_o_controle", "higiene::testes::sem_pedido_nao_anima_nem_consome", "higiene::testes::som_independe_da_frequencia_e_nao_se_repete", "higiene::testes::pedido_vencido_anima_sem_reaplicar_o_erro", "original::ginasio::testes::ginasio_bonus_e_hora_aplicados_uma_vez", "luz::testes::nao_altera_profundidade_ou_transparencia", "original::ginasio::testes::ginasio_um_resultado_por_treino", "atores::ginasio_banco_de_clipes_e_impactos", "atores::testes_cuidados::cuidados_previa_e_altura", "higiene::testes::penico_na_mochila_e_no_campo_e_cabine", "passeio::luz_campo_relogio_e_fundo", "original::ginasio::testes::ginasio_clipes_dos_64_parceiros_e_do_treinador", "atores::testes_cuidados::cuidados_64_parceiros_e_treinador", "ensaio::continuo::refeicao_pela_mochila_sem_custo_duplo", "original::ginasio::testes::ginasio_seis_aparelhos_animados", "higiene::testes::sair_do_penico_e_reabrir_a_mochila_sem_perder_comando"]) assert.ok(aprovados.some(l=>l.trim()==="test "+nome+" ... ok"),nome);
assert.ok(html.includes('id="cuidados"'));
for(const nome of ["dia-204","dia-112","refeicao","academia"]) {
  const filme=path.join(__dirname,"testes",nome+"-D7C96965.mp4");
  assert.equal(fs.readFileSync(filme).toString("ascii",4,8),"ftyp");
}
assert.ok(registro.includes("test result: ok. "+aprovados.length+" passed; 0 failed"));
assert.ok(html.includes(aprovados.length+" testes aprovados"));
assert.equal(obter("total").textContent,"180–500 h");
assert.match(obter("dias").textContent,/23–63 dias/);
obter("horas").value=4;
obter("horas").input();
assert.match(obter("dias").textContent,/46–125 dias/);
obter("ritmo").value=50;
obter("ritmo").input();
assert.equal(obter("total").textContent,"90–250 h");
obter("ritmo").value=160;
obter("ritmo").input();
assert.equal(obter("total").textContent,"290–800 h");
obter("ritmo").value=200;
obter("ritmo").input();
assert.equal(obter("total").textContent,"360–1000 h");
obter("padrao").click();
assert.equal(obter("total").textContent,"180–500 h");
assert.match(obter("dias").textContent,/23–63 dias/);
console.log("Relatório "+versao+" conferido com "+aprovados.length+" testes, "+links+" links e imagens locais, "+casos.length+" ensaios e "+cancelados.length+" interrupções. Simulações de 4 e 8 horas, limites e restauração conferidos.");
