//! Atravessa as telas pelo mesmo caminho das teclas no executável.
//! Nenhum caminho de gravação aponta para os cartões do jogador.
use super::*;
use crate::original::{Fluxo, Pagina};
#[cfg(test)]
#[path = "ensaio_continuo.rs"]
mod continuo;
include!("ensaio_amida.rs");
include!("ensaio_campo.rs");
include!("ensaio_tunel.rs");
include!("ensaio_fatorial.rs");

#[test]
fn percurso_fatorial() {
    let dir=Path::new("recursos");
    let fotos=std::env::var_os("DW_FOTOS_CAMPANHA");
    let dst=fotos.as_ref().map(PathBuf::from)
        .unwrap_or_else(||std::env::temp_dir().join(format!("dw-fatorial-{}",std::process::id())));
    if fotos.is_none(){fs::create_dir(&dst).unwrap();}
    cidade_fatorial(dir,&Mundo::novo(dir),&Atores::carregar(dir),&mut Tela::nova(),&dst,&Ilha::nova(dir));
    for nome in ["numemon-doente","guardas","andromon","turno","giromon","giromon-duelo",
                 "numemon","numemon-duelo","andromon-dados","giromon-restaurado"] {
        let foto=dst.join(format!("classico-{nome}.png"));
        assert!(foto.is_file(),"{nome}");
        if fotos.is_none(){fs::remove_file(foto).unwrap();}
    }
    for porta in [159, 160, 162] {
        for etapa in [0, 10, 19] {
            let foto=dst.join(format!("classico-fatorial-porta-{porta}-{etapa}.png"));
            assert!(foto.is_file(),"Faltou a porta {porta}, quadro {etapa}");
            if fotos.is_none(){fs::remove_file(foto).unwrap();}
        }
    }
    if fotos.is_none(){fs::remove_dir(&dst).unwrap();}
}
include!("ensaio_canion.rs");
include!("ensaio_savana.rs");
include!("ensaio_bosque.rs");
include!("ensaio_inverno.rs");
include!("ensaio_curling.rs");
include!("ensaio_expresso.rs");
include!("ensaio_horta.rs");
include!("ensaio_restaurante.rs");
include!("ensaio_lago.rs");
include!("ensaio_torneio.rs");
include!("ensaio_arena.rs");
include!("ensaio_pantano.rs");
include!("ensaio_brinquedos.rs");
include!("ensaio_balcao.rs");

#[test]
fn percurso_loja_monochromon() {
    let dir = Path::new("recursos");
    let fotos = std::env::var_os("DW_FOTOS_CAMPANHA");
    let dst=fotos.as_ref().map(PathBuf::from)
        .unwrap_or_else(||std::env::temp_dir().join(format!("dw-loja-monochromon-{}",std::process::id())));
    if fotos.is_none(){fs::create_dir(&dst).unwrap();}
    loja_canion(dir,&Mundo::novo(dir),&Atores::carregar(dir),&mut Tela::nova(),&dst,&Ilha::nova(dir));
    for nome in ["balcao","trabalho","troca-balcao","encomenda","oferta","pechincha",
                 "lucro","meio-turno","fim-turno","monochromon","salario-monochromon","loja-recrutada"] {
        let foto=dst.join(format!("classico-{nome}.png"));
        assert!(foto.is_file(),"{nome}");
        if fotos.is_none(){fs::remove_file(foto).unwrap();}
    }
    if fotos.is_none(){fs::remove_dir(&dst).unwrap();}
}
include!("ensaio_mansao.rs");
include!("ensaio_nanimon.rs");
include!("ensaio_monte.rs");
include!("ensaio_copias.rs");
include!("ensaio_loja.rs");
pub fn executar(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path) {
    let raiz = dst.join(format!("cartoes-de-teste-{}", std::process::id()));
    fs::create_dir(&raiz).expect("Pasta reservada aos testes");
    let mut j = Jogo::novo(dir, raiz.join("partida-inicial.json"));
    let mut s = Som::silencioso();
    let ilha = Ilha::nova(dir);
    let tecla = |b| Teclas {
        novas: b,
        pressionadas: b,
        ..Default::default()
    };
    let passos = |j: &mut Jogo, s: &mut Som, ks: &[u32]| {
        for &k in ks {
            j.atualizar(tecla(k), 1. / 30., s, m)
        }
    };
    let foto = |j: &Jogo, t: &mut Tela, n: &str| {
        interface::desenhar(t, j, a, m);
        t.salvar(&dst.join(format!("classico-{n}.png")));
    };
    Fluxo::iniciar(&mut j);
    foto(&j, t, "titulo");
    passos(&mut j, &mut s, &[OK]);
    foto(&j, t, "principal");
    passos(
        &mut j,
        &mut s,
        &[
            OK, BAIXO, BAIXO, OK, ESQ, OK, OK, BAIXO, OK, OK, MENU, OK, MENU,
        ],
    );
    assert_eq!(j.pc.tela, Pagina::Cena);
    assert_eq!(j.f.amigo, 17);
    assert_eq!(j.f.equipados, vec![43]);
    assert!(!j.pc.salva());
    j.salvar();
    assert_eq!(fs::read_dir(&raiz).unwrap().count(), 0);
    Fluxo::iniciar(&mut j);
    passos(&mut j, &mut s, &[OK, OK, OK, OK, OK, OK, OK]);
    assert_eq!(j.pc.tela, Pagina::Nome);
    passos(&mut j, &mut s, &[DIR, DIR, DIR, OK, DIR, BAIXO, OK]);
    foto(&j, t, "nome");
    passos(&mut j, &mut s, &[MENU, OK, MENU]);
    assert_eq!(j.f.amigo, 3);
    assert_eq!(j.f.equipados, vec![2]);
    assert_eq!(j.pc.tela, Pagina::Cena);
    assert_eq!(j.f.dinheiro, 0);
    assert_eq!(j.f.minutos, 480.);
    assert_eq!(j.f.comida, 0);
    assert_eq!(j.f.pv, 800);
    foto(&j, t, "jijimon");
    let mut casa = false;
    for f in campanha::abertura() {
        if f.casa && !casa {
            foto(&j, t, "casa");
            casa = true
        }
        passos(&mut j, &mut s, &[OK]);
    }
    assert!(casa);
    assert_eq!(j.modo, Modo::Campo);
    let (id, p) = j.f.exploracao.take().unwrap();
    assert_eq!(id, 204);
    j.pc.posicao = Some((id, p));
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    let mut cena = Passeio::abrir(dir, m, ilha.area(id).unwrap(), Some(p)).unwrap();
    cena.quadro(dir, m, &ilha, t, a, &mut j, tecla(0), 0.26);
    t.salvar(&dst.join("classico-cidade.png"));
    let fundo = cena.fundo.clone();
    original::abrir_menu(&mut j);
    let render = |j: &Jogo, t: &mut Tela, n: &str| {
        t.px.copy_from_slice(&fundo);
        original::painel(t, j, a);
        t.salvar(&dst.join(format!("classico-{n}.png")));
    };
    render(&j, t, "menu");
    passos(&mut j, &mut s, &[DIR, OK]);
    render(&j, t, "status");
    passos(&mut j, &mut s, &[DIR]);
    render(&j, t, "tecnicas");
    passos(&mut j, &mut s, &[VOLTAR, DIR, OK]);
    render(&j, t, "jogador");
    passos(&mut j, &mut s, &[ESQ]);
    render(&j, t, "album");
    passos(&mut j, &mut s, &[DIR]);
    passos(&mut j, &mut s, &[VOLTAR, VOLTAR]);
    assert_eq!(j.modo, Modo::Atlas);
    j.relogio(60.);
    assert_eq!(j.f.minutos, 540.);

    let mut moradores = j.elenco.em(218, 9);
    j.f.campanha.povoar_hora(218, 9, &mut moradores);
    let tokomon = *moradores.iter().find(|n| n.id == 30).unwrap();
    let mut casa =
        Passeio::abrir(dir, m, ilha.area(218).unwrap(), Some((352.589, 245.899))).unwrap();
    casa.abordar(&mut j, tokomon, false);
    assert_eq!(j.f.comida, 3);
    passos(&mut j, &mut s, &[OK]);
    casa.abordar(&mut j, tokomon, false);
    assert_eq!(j.f.comida, 3);
    passos(&mut j, &mut s, &[OK]);
    original::abrir_menu(&mut j);
    passos(&mut j, &mut s, &[OK]);
    assert_eq!(j.modo, Modo::Bolsa);
    t.px.copy_from_slice(&fundo);
    bolsa::desenhar(t, &j);
    t.salvar(&dst.join("classico-itens.png"));
    passos(&mut j, &mut s, &[VOLTAR, 0, VOLTAR]);
    assert_eq!(j.modo, Modo::Atlas);
    portas::colher(&mut j, false);
    assert_eq!(j.f.comida, 6);
    passos(&mut j, &mut s, &[OK]);
    portas::colher(&mut j, false);
    assert_eq!(j.f.comida, 6);
    passos(&mut j, &mut s, &[OK]);
    original::treinar(&mut j, 3);
    render(&j, t, "treino");
    passos(&mut j, &mut s, &[OK, OK, OK]);
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(j.f.minutos, 600.);
    assert!(j.f.criacao.atributos[2] > 80);
    let mut npcs = j.elenco.em(109, 10);
    j.f.campanha.povoar_hora(109, 10, &mut npcs);
    let n = *npcs.iter().find(|n| n.id == 3).unwrap();
    let mut mata = Passeio::abrir(dir, m, ilha.area(109).unwrap(), Some(n.p)).unwrap();
    mata.abordar(&mut j, n, false);
    assert!(j.luta.is_some(), "Agumon deveria iniciar a batalha");
    passos(&mut j, &mut s, &[MENU]);
    mata.quadro(dir, m, &ilha, t, a, &mut j, tecla(0), 0.04);
    t.salvar(&dst.join("classico-discos.png"));
    passos(&mut j, &mut s, &[MENU, OK]);
    let mut capturou = false;
    for _ in 0..4600 {
        passos(&mut j, &mut s, &[0]);
        let l = j.luta.as_ref().unwrap();
        if l.fase == 1 && l.tempo >= 0.45 && l.ativo().pv < l.ativo().max && !capturou {
            mata.quadro(dir, m, &ilha, t, a, &mut j, tecla(0), 0.04);
            t.salvar(&dst.join("classico-luta.png"));
            capturou = true;
        }
        if j.luta.as_ref().unwrap().fase >= 3 {
            break;
        }
    }
    assert!(capturou);
    assert_eq!(j.luta.as_ref().unwrap().fase, 3);
    assert_eq!(j.f.xp, 0);
    assert_eq!(j.f.comida, 6);
    assert!(j.f.campanha.recrutou(3));
    mata.quadro(dir, m, &ilha, t, a, &mut j, tecla(0), 0.04);
    t.salvar(&dst.join("classico-resultado.png"));
    passos(&mut j, &mut s, &[OK]);
    assert!(j.luta.is_none());
    mata.quadro(dir, m, &ilha, t, a, &mut j, tecla(0), 0.04);
    assert_eq!(j.modo, Modo::Conversa);
    let mut l = 0;
    while j.modo == Modo::Conversa && l < 25 {
        l += 1;
        passos(&mut j, &mut s, &[OK]);
    }
    assert_eq!(l, 12);
    assert_eq!(j.modo, Modo::Atlas);
    original::salvar(&mut j);
    let valor = j.f.dinheiro;
    let min_antes = j.f.minutos;
    original::treinar(&mut j, 3);
    passos(&mut j, &mut s, &[OK, BAIXO, OK, OK]);
    assert_eq!(j.pc.tela, Pagina::Bonus);
    passos(&mut j, &mut s, &[0; 18]);
    render(&j, t, "bonus");
    for _ in 0..3 {
        passos(&mut j, &mut s, &[OK]);
        passos(&mut j, &mut s, &[0; 25]);
    }
    passos(&mut j, &mut s, &[0; 50]);
    assert_eq!(j.f.minutos, min_antes + 60.);
    render(&j, t, "bonus-result");
    passos(&mut j, &mut s, &[OK]);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(valor > 0);
    let path = j.arquivo.clone();
    let mut recarga = Jogo::novo(dir, raiz.join("teste.json"));
    Fluxo::iniciar(&mut recarga);
    passos(&mut recarga, &mut s, &[OK, BAIXO, OK, OK]);
    foto(&recarga, t, "cartao");
    passos(&mut recarga, &mut s, &[OK, OK]);
    assert_eq!(recarga.modo, Modo::Campo);
    assert_eq!(recarga.f.exploracao, Some((id, p)));
    assert_eq!(recarga.f.dinheiro, valor);
    assert!(recarga.f.campanha.recrutou(3));
    assert_eq!(recarga.f.equipados, vec![2]);
    assert_eq!(path, recarga.arquivo);
    recarga.modo = Modo::Atlas;
    recarga.pc.posicao = recarga.f.exploracao.take();
    // Esta ficha de teste acelerava quatro dias sem nenhum cuidado.
    // Atender ao parceiro entre as viradas do relógio, sem pular a
    // primeira evolução elegível nem mascarar uma doença ou derrota.
    let antes = recarga.f.vidas();
    for _ in 0..660 {
        if recarga.f.banheiro() { assert!(recarga.f.usar_banheiro()); }
        if recarga.f.pede_comida() { recarga.f.ingerir(38); }
        if recarga.f.sono() {
            recarga.f.repousar();
        } else {
            recarga.relogio(10.);
        }
        passos(&mut recarga, &mut s, &[0]);
        if recarga.modo != Modo::Atlas {break;}
    }
    assert_eq!(recarga.f.vidas(),antes);
    assert_eq!(recarga.modo, Modo::Evoluir,"{} h, {} kg, {} erros. {}",recarga.f.progresso(11).horas,recarga.f.criacao.peso,recarga.f.criacao.erros,recarga.fala);
    passos(&mut recarga, &mut s, &[0; 75]);
    assert_eq!(recarga.modo, Modo::Atlas);
    assert_ne!(recarga.f.amigo, 3);
    assert_eq!(recarga.f.criados.len(), 2);
    assert!(!recarga.f.equipados.is_empty());
    original::abrir_menu(&mut recarga);
    passos(&mut recarga, &mut s, &[DIR, DIR, OK, DIR]);
    render(&recarga, t, "evolucao");
    passos(&mut recarga, &mut s, &[VOLTAR, VOLTAR]);
    let mut locais = vec![];
    recarga.f.campanha.povoar_hora(35, 10, &mut locais);
    let bakemon = *locais.iter().find(|n| n.id == 157).unwrap();
    assert!(original::encontro(&mut recarga, 35, bakemon, false));
    passos(&mut recarga, &mut s, &[OK,OK,OK,OK,OK,OK,COMPARAR]);
    assert!(!recarga.f.campanha.recrutou(37));
    for _ in 0..320 {
        if recarga.modo != Modo::Conversa {
            break;
        }
        passos(&mut recarga, &mut s, &[OK]);
    }
    assert_eq!(recarga.modo, Modo::Atlas);
    assert!(recarga.f.campanha.recrutou(37));
    locais.clear();
    recarga.f.campanha.povoar_hora(1, 10, &mut locais);
    let kunemon = *locais.iter().find(|n| n.id == 152).unwrap();
    let carne = recarga.f.comida;
    assert!(original::encontro(&mut recarga, 1, kunemon, false));
    passos(&mut recarga, &mut s, &[COMPARAR]);
    assert_eq!(recarga.f.comida, carne - 1);
    assert!(recarga.luta.is_some());
    let mut tecnica = Jogo::novo(dir, raiz.join("progresso.json"));
    Fluxo::iniciar(&mut tecnica);
    tecnica.f.original = true;
    tecnica.preparar(true);
    tecnica.f.aprender(41);
    tecnica.f.equipados = vec![2, 41];
    original::abrir_menu(&mut tecnica);
    passos(&mut tecnica, &mut s, &[DIR, OK, DIR]);
    tecnica.escolha = combate::aprendidos(&tecnica)
        .iter()
        .position(|v| v.0 == 2)
        .unwrap();
    passos(&mut tecnica, &mut s, &[OK]);
    assert_eq!(tecnica.f.equipados, vec![2, 41]);
    fs::copy(&path, raiz.join("progresso.bak")).unwrap();
    Fluxo::iniciar(&mut tecnica);
    passos(&mut tecnica, &mut s, &[PREVIA]);
    assert!(tecnica.salvo);
    fs::remove_file(raiz.join("progresso.bak")).unwrap();
    fs::remove_file(path.with_extension("bak")).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(raiz).unwrap();
    let mut h = Jogo::novo(dir, dst.join("sem-gravacao.json"));
    Fluxo::iniciar(&mut h);
    h.modo = Modo::Atlas;
    h.veio = Modo::Campo;
    h.pc.tela = Pagina::Fora;
    h.f.original = true;
    h.f.dia = 15;
    h.f.jogador = "Diego".into();
    h.f.bolsa = bolsa::vazia();
    h.f.comida = 0;
    h.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[203,246,232,217,204,218,231,250,239]}))
            .unwrap();
    h.preparar(true);
    let mut vila = Passeio::abrir(dir, m, ilha.area(204).unwrap(), Some((547.09, 239.34))).unwrap();
    vila.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.3);
    assert_eq!(h.f.campanha.prosperidade(), 10);
    t.salvar(&dst.join("classico-chuva.png"));
    vila.quadro(dir, m, &ilha, t, a, &mut h, tecla(OK), 0.04);
    assert_eq!(bolsa::quantidade(&h.f, 121), 0);
    passos(&mut h, &mut s, &[OK]);
    assert_eq!(bolsa::quantidade(&h.f, 121), 1);
    passos(&mut h, &mut s, &[OK]);
    assert_eq!(h.f.dia_fruta, 15);
    feira::iniciar(&mut h, campanha::PontoVerde::Tanemon);
    passos(&mut h, &mut s, &[OK]);
    assert!(h.f.campanha.flag(86));
    let mut selva = Passeio::abrir(dir, m, ilha.area(14).unwrap(), Some((223.31, 325.65))).unwrap();
    selva.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.3);
    if h.modo == Modo::Atlas {
        selva.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.04);
    }
    let aguardar_vegiemon = |j: &mut Jogo, s: &mut Som| {
        for _ in 0..700 {
            if j.pc.cena_vegiemon.is_none() {
                return;
            }
            passos(j, s, &[0]);
        }
        panic!("A cena da planta não terminou");
    };
    aguardar_vegiemon(&mut h, &mut s);
    selva.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.);
    t.salvar(&dst.join("classico-broto.png"));
    for i in 2..=6 {
        assert_eq!(h.f.campanha.fala_vegiemon(), Some((campanha::CenaVegiemon::Broto, i)));
        passos(&mut h, &mut s, &[OK]);
        aguardar_vegiemon(&mut h, &mut s);
    }
    assert_eq!(h.pc.feira, feira::Etapa::Oferta);
    passos(&mut h, &mut s, &[OK]);
    assert_eq!(bolsa::quantidade(&h.f, 121), 0);
    aguardar_vegiemon(&mut h, &mut s);
    for i in (10..=15).chain(18..=27) {
        assert_eq!(h.f.campanha.fala_vegiemon(), Some((campanha::CenaVegiemon::Broto, i)));
        if i == 11 {
            selva.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.);
            t.px.copy_from_slice(&selva.fundo);
            interface::conversa(t, &h);
            t.salvar(&dst.join("classico-vegiemon.png"));
        }
        if i == 15 {
            passos(&mut h, &mut s, &[VOLTAR]);
            assert_eq!(h.pc.feira, feira::Etapa::Legumes);
        }
        passos(&mut h, &mut s, &[if i == 15 {COMPARAR} else {OK}]);
        assert!(!h.f.campanha.recrutou(25));
        aguardar_vegiemon(&mut h, &mut s);
    }
    assert_eq!(h.f.campanha.prosperidade(), 12);
    assert_eq!(h.modo, Modo::Atlas);
    selva.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.);
    h.f.dinheiro = 500;
    // Aproximação ao lado de Vegiemon. O centro do canteiro é um
    // obstáculo no MAP e não um ponto de nascimento do treinador.
    let cidade = ilha.area(204).unwrap();
    let pos = (358., 174.);
    assert!(cidade.livre(pos.0, pos.1));
    let mut vila = Passeio::abrir(dir, m, cidade, Some(pos)).unwrap();
    assert_eq!(vila.p, pos);
    vila.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.3);
    vila.quadro(dir, m, &ilha, t, a, &mut h, tecla(OK), 0.04);
    assert!(bolsa::quantidade(&h.f, 40) >= 3);
    passos(&mut h, &mut s, &[OK]);
    assert_eq!(h.pc.feira, feira::Etapa::Comprar);
    t.px.copy_from_slice(&vila.fundo);
    interface::conversa(t, &h);
    t.salvar(&dst.join("classico-feira.png"));
    passos(&mut h, &mut s, &[BAIXO, OK]);
    assert_eq!(h.f.dinheiro, 0);
    assert_eq!(bolsa::quantidade(&h.f, 42), 1);
    passos(&mut h, &mut s, &[OK, OK, COMPARAR]);
    assert_eq!(bolsa::quantidade(&h.f, 41), 0);
    let entregue = bolsa::quantidade(&h.f, 40);
    // Na vila de Vegiemon o velho ponto (343, 215) fica dentro da
    // construção. A célula a leste do balcão dá acesso à mesma compra.
    let faixa = cidade.projetar(46.5, 37.5);
    let mut placa = Passeio::abrir(dir, m, cidade, Some(faixa)).unwrap();
    placa.quadro(dir, m, &ilha, t, a, &mut h, tecla(0), 0.3);
    assert_eq!(placa.p, faixa);
    placa.quadro(dir, m, &ilha, t, a, &mut h, tecla(OK), 0.04);
    assert_eq!(h.pc.feira, feira::Etapa::Vender);
    assert_eq!(bolsa::quantidade(&h.f, 40), entregue);
    // Uma ficha isolada para medir a batalha inteira, do contato pelo X
    // até o retorno ao mesmo campo, inclusive duplicatas de uma espécie.
    let gelo = ilha.area(102).unwrap();
    for qtd in [2, 3] {
        let mut b = Jogo::novo(dir, Default::default());
        Fluxo::iniciar(&mut b);
        b.modo = Modo::Atlas;
        b.veio = Modo::Campo;
        b.pc.tela = Pagina::Fora;
        b.f.original = true;
        b.f.minutos = 480.;
        b.preparar(true);
        b.f.criacao.atributos = [8800, 7200, 775, 770, 620, 550];
        b.f.pv = 8800;
        b.f.max = 8800;
        b.f.pm = 7200;
        b.f.aprender(3);
        b.f.equipados = vec![3];
        let lista = b.elenco.em(102, 8);
        if qtd == 2 {
            b.f.derrotou
                .push((102, elenco::encontro(lista[2].id, lista[2].p)));
        }
        let (x, y) = lista[0].p;
        let pos = (20..40)
            .map(|dy| (x, y + dy as f32))
            .find(|&(x, y)| gelo.livre(x, y))
            .unwrap();
        let mut arena = Passeio::abrir(dir, m, gelo, Some(pos)).unwrap();
        arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(0), 0.3);
        arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(OK), 0.04);
        let oposicao = b.luta.as_ref().expect("contato no gelo").oponentes();
        assert_eq!(oposicao.len(), qtd);
        assert_eq!(oposicao[0].id, 94);
        assert_eq!(oposicao[1].id, 72);
        passos(&mut b, &mut s, &[ESQ, ESQ, OK]);
        if qtd == 3 {
            passos(&mut b, &mut s, &[OK, OK]);
        }
        arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(0), 0.04);
        t.salvar(&dst.join(format!("classico-grupo{qtd}.png")));
        let dinheiro = b.f.dinheiro;
        let mut foto_area = false;
        // A área se espalha durante o voo. Cada rival precisa ter sido
        // atingido pelo Red Inferno, sem exigir três danos no mesmo quadro.
        let mut danos_area = [false; 4];
        for _ in 0..6400 {
            passos(&mut b, &mut s, &[0]);
            let l = b.luta.as_ref().unwrap();
            if l.fase == 1 && l.atual == 3 {
                for k in 1..=qtd {
                    danos_area[k] |= l.dano(k) > 0;
                }
            }
            if l.fase == 1
                && l.tempo >= 0.425
                && l.tempo < 0.61
                && l.atual == 3
                && (1..=qtd).any(|k| l.dano(k) > 0)
                && !foto_area
            {
                foto_area = true;
                if qtd == 3 {
                    arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(0), 0.04);
                    t.salvar(&dst.join("classico-area.png"));
                }
            }
            if b.luta.as_ref().unwrap().fase >= 3 {
                break;
            }
            assert_eq!(b.f.dinheiro, dinheiro);
        }
        assert!(foto_area && danos_area[1..=qtd].iter().all(|&d| d), "Red Inferno precisa alcançar cada rival. Danos {danos_area:?}");
        assert_eq!(b.luta.as_ref().unwrap().fase, 3);
        assert_eq!(b.f.dinheiro, dinheiro + qtd as i32 * 1200);
        assert_eq!(b.f.criacao.lutas, 1);
        assert_eq!(b.f.minutos, 480.);
        assert!(lista.iter().all(|n| !n.disponivel(102, &b.f.derrotou)));
        if qtd == 3 {
            arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(0), 0.04);
            t.salvar(&dst.join("classico-ganhos.png"));
        }
        passos(&mut b, &mut s, &[OK]);
        assert!(b.luta.is_none());
        assert_eq!(b.modo, Modo::Atlas);
        // Simula um sorteio ganho de PM para verificar coleta no chão.
        b.f.no_chao.clear();
        bolsa::deixar_premio(&mut b, 102, 94, lista[0].p, 0);
        let antes = bolsa::quantidade(&b.f, 5);
        arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(0), 0.04);
        if qtd == 3 {
            t.salvar(&dst.join("classico-coleta.png"));
        }
        arena.quadro(dir, m, &ilha, t, a, &mut b, tecla(OK), 0.04);
        assert_eq!(bolsa::quantidade(&b.f, 5), antes + 1);
        assert!(b.f.no_chao.is_empty());
    }
    amida_clinica(dir, m, a, t, dst, &ilha);
    escavacao(dir, m, a, t, dst, &ilha);
    lojas(dir, m, a, t, dst, &ilha);
    cidade_fatorial(dir, m, a, t, dst, &ilha);
    grande_canion(dir, m, a, t, dst, &ilha);
    savana_floresta(dir, m, a, t, dst, &ilha);
    bosque_antigo(dir, m, a, t, dst, &ilha);
    terra_gelada(dir, m, a, t, dst, &ilha);
    curling(dir,m,a,t,dst,&ilha);
    expresso(dir,m,a,t,dst,&ilha);
    horta(dir,m,a,t,dst,&ilha);
    restaurante(dir,m,a,t,dst,&ilha);
    lago(dir, m, a, t, dst, &ilha);
    torneio(dir, m, a, t, dst, &ilha);
    arena_cidade(dir, m, a, t, dst, &ilha);
    pantano(dir, m, a, t, dst, &ilha);
    brinquedos(dir, m, a, t, dst, &ilha);
    mansao(dir, m, a, t, dst, &ilha);
    nanimon(dir, m, a, t, dst, &ilha);
    monte(dir, m, a, t, dst, &ilha);
    copias(dir,m,a,t,dst,&ilha);
    loja_canion(dir, m, a, t, dst, &ilha);
    cabines_campo(dir, m, a, t, dst, &ilha);
    for (id, pos, nome) in [
        (11, (421., 228.), "maquina-pm"),
        (74, (191., 192.), "maquina-savana"),
    ] {
        let mut b = Jogo::novo(dir, Default::default());
        Fluxo::iniciar(&mut b);
        b.f.original = true;
        b.f.parceiro = "Agumon".into();
        b.pc.tela = Pagina::Fora;
        b.modo = Modo::Atlas;
        b.veio = Modo::Campo;
        b.f.minutos = 480.;
        b.preparar(true);
        b.f.bolsa = bolsa::vazia();
        b.f.dinheiro = 2000;
        b.f.pm = 80;
        let mut p = Passeio::abrir(dir, m, ilha.area(id).unwrap(), Some(pos)).unwrap();
        for escolha in [COMPARAR, OK] {
            p.quadro(dir, m, &ilha, t, a, &mut b, tecla(0), 0.3);
            p.quadro(dir, m, &ilha, t, a, &mut b, tecla(OK), 0.04);
            assert!(b.pc.maquina.is_some(), "Fora da máquina {id} {:?}", p.p);
            t.px.copy_from_slice(&p.fundo);
            interface::conversa(t, &b);
            t.salvar(&dst.join(format!("classico-{nome}.png")));
            passos(&mut b, &mut s, &[escolha]);
            assert!(b.pc.maquina.is_none());
            if escolha == COMPARAR {
                assert_eq!(b.modo, Modo::Atlas);
                assert_eq!(b.f.dinheiro, 2000)
            } else {
                assert_eq!(b.f.dinheiro, 1800);
                if id == 11 {
                    assert_eq!(b.f.pm, 180)
                } else {
                    assert_eq!(bolsa::quantidade(&b.f, 0), 1)
                }
                passos(&mut b, &mut s, &[OK]);
                assert_eq!(b.modo, Modo::Atlas)
            }
        }
    }
    fs::write(dst.join("classico.txt"),format!("Nos duelos de campo do ensaio, a carga natural do golpe final permite os comandos E e Q depois do primeiro ataque.\nAbertura com {} falas. Dois parceiros iniciais, cartões, vila, relógio, mochila, kit único, horta, treino normal e bônus, combate em tempo real, recompensa de {valor} Bits, 12 falas de Agumon, evolução automática, escolhas de Bakemon e Kunemon, técnicas e leitura de cópia de segurança aprovados.\nCenário de teste com Palmon e 10 de prosperidade. Aprovados coleta da Planta da chuva, encontro com Vegiemon, entrega de filé e compra na horta.\nICSA06 aprovado com dois e três inimigos, troca de alvo, Red Inferno, retorno ao campo, 2400 e 3600 Bits e coleta pelo X.\nTROP06, clínica e Unimon aprovados, incluindo recuo, seleção da saída, repouso, compra e entrega da bandagem.\nTúneis aprovados com dois duelos, transporte de terra, pagamento, passagem pelo vulcão e abertura do atalho.\nLoja de tesouros aprovada com entrada, cancelamento, planos de 3 e 10 dias, retirada e retorno à vila.\nLoja, turnos, máquina de cartas, Mamemon, calendário da feira, pacote e navegação no álbum aprovados.\nCidade Fatorial aprovada com os guardas, Giromon (5.700 PV), desligamento, Numemon (200 PV), restauração e Andromon. Estabelecimentos da praça simulados para testar a restauração.\nGrande Cânion aprovado em trechos com Yuramon, Birdramon, quatro grupos de Ogremon, Shellmon, elevadores e as duas rotas de Whamon.\nSavana e floresta aprovadas por trechos com resgate, tabuleta, entrega a Leomon e Etemon (5.600 PV, 7.777 Bits).\nBosque Antigo e Panorama aprovados por trechos com três duelos, duas velocidades do relógio, permissão, máquina surpresa, jornal, círculos, Tyrannomon e Vademon.\nTerra Gelada e Santuário aprovados por trechos com teste de tipo, estátua, oito portais, dois treinos, luz e Angemon. Resgate com doença simulada e volta ao iglu. Nove trocas de Mojyamon com os itens de teste.\nPântano aprovado com recusa, duelo de Otamamon, audiência, mérito, feitiço e Cherrymon. Sorte inicial fixa e atributos elevados.\nArena da cidade aprovada no Grau D com Greymon e ficha de teste, inscrição, chaves, três lutas, prêmio e recordes.\nCopa dos Besouros aprovada com inscrição, cancelamento, três lutas, prêmio e retorno.\nExpresso aprovado com seis voos, cancelamento, saldo e retorno à vila. Horta aprovada nos três estágios com limite diário.\nRestaurante aprovado nas duas salas com fichas preparadas. Testados apresentação, saldo, cancelamento, pedido, fome, recarga, vitrola e saída. Banca aprovada com apresentação, compra e revenda.\nCurling aprovado em partidas por teclado simulado. Demonstração, derrota gratuita, recarga, recusa sem peixe, cancelamento, vitória 10 a -1, medalha, ida à arena, prêmio e volta à praça. Fichas e sementes preparadas.\nLago aprovado em trechos com dois cogumelos, duas varas, compras, três capturas, Flauta azul, travessia, Kabuterimon e Kuwagamon. Ficha de teste com sementes fixas, Greymon e três cartas de 100 pontos preparados.\nCidade dos Brinquedos aprovada em trechos com Numemon, fantasia, Tinmon, porta selada, três armadilhas, escolha da caixa, WaruMonzaemon (5.200 PV e 3.500 Bits), cinco retornos e entrega da Engrenagem. Atributos de combate elevados na ficha de teste.\nBanheiros de MAYO01, GCAN09, YAKA15, GIAS08 e STIC02 verificados com e sem necessidade.\nMansão aprovada em trechos com barreira de tipo, chaves, geladeira, bife, jantar, jornal, Devimon, Tekkamon, SkullGreymon e resgate de Myotismon. Prosperidade prévia e atributos de teste.\nNanimon aprovado nos cinco mapas com pré-requisitos simulados, fuga, 20 e 30 espaços, navegação e recarga entre visitas.\nMonte Infinito aprovado por trechos com anúncio, Airdramon, recuperação, passagem da cachoeira nos dois sentidos, Devimon, desafio opcional de Megadramon e MetalGreymon. Ficha de teste com 50 pontos iniciais e atributos elevados.\nBanco físico aprovado com entrada, depósito, retirada e saída. Casa reformada com ida e volta.\nDesfecho aprovado por trechos. Bloqueio de fuga, derrota, vitória contra Machinedramon, despedida, leitura do cartão temporário, medalha e Digitamamon. Atributos elevados, reposição antes dos confrontos e uso de supercuras.\nCópias de Machinedramon aprovadas em três fichas de teste com a rota fixada. Fuga no gelo, derrota na cripta e vitória na fortaleza com itens e golpe final. Melão com bolsa cheia, recarga e nova tentativa.\nLoja de Monochromon aprovada com ida e volta, convite recusado, 20 vendas, 5 renegociações, metade do turno, 8 horas, 2.000 Bits e 2 pontos de prosperidade. Semente de teste fixa.\nMáquinas de TROP00 e GIAS05 aprovadas, com compra e cancelamento.",campanha::abertura().len())).unwrap();
}

// Uma ficha isolada permite conferir as falas e mudanças de sala antes do
// percurso integral sem interferir nas capturas de --teste.
#[cfg(test)]
#[test]
fn percurso_mansao_com_portas_e_resgate() {
    let dir = Path::new("recursos");
    let saida = std::env::var_os("DW_FOTOS_CAMPANHA");
    let dst = saida.as_ref().map(PathBuf::from)
        .unwrap_or_else(||std::env::temp_dir().join(format!("dw-mansao-{}", std::process::id())));
    if saida.is_none() {fs::create_dir(&dst).unwrap();}
    mansao(dir, &Mundo::novo(dir), &Atores::carregar(dir), &mut Tela::nova(), &dst, &Ilha::nova(dir));
    for nome in ["chave-mansao", "cripta", "geladeira", "bife", "jantar", "jornal-6", "devimon", "resgate-myotismon"] {
        let arquivo=dst.join(format!("classico-{nome}.png"));
        assert!(arquivo.is_file(),"{nome}");
    }
    if saida.is_none() {
        for arq in fs::read_dir(&dst).unwrap() {
            let arq=arq.unwrap().path();
            if arq.extension().is_some_and(|e| e == "png") {fs::remove_file(arq).unwrap();}
        }
        fs::remove_dir(dst).unwrap();
    }
}
#[test]
fn cidade_da_sucata_rei_por_controles() {
    let dir=Path::new("recursos");
    let m=&Mundo::novo(dir);
    let a=&Atores::carregar(dir);
    let t=&mut Tela::nova();
    let ilha=&Ilha::nova(dir);
    let d=std::env::var_os("DW_FOTOS_REI");
    let pasta=d.as_ref().map(PathBuf::from).unwrap_or_else(||
        std::env::temp_dir().join(format!("dw-rei-{}",std::process::id())));
    let dst=pasta.as_path();
    std::fs::create_dir_all(dst).unwrap();
    let (tecla,abrir,quadro,foto,_,_,_)=controles_campo!(dir,m,ilha,a,dst);
    let mut j=Jogo::novo(dir,Default::default());
    let mut s=Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.f.original=true;
    j.f.amigo=5;
    j.f.jogador="Diego".to_owned();
    j.f.parceiro="Greymon".to_owned();
    j.f.minutos=640.;
    j.preparar(true);
    j.f.criacao.atributos=[2001,2003,301,200,333,331];
    j.f.digievoluir(39);
    j.preparar(true);
    j.f=serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    j.preparar(false);
    j.pc.tela=Pagina::Fora;
    j.pc.ativo=true;
    j.modo=Modo::Atlas;
    j.veio=Modo::Campo;
    let mut q=abrir(165,(159.,151.));
    quadro(&mut q,&mut j,t,0,0.4);
    foto("rei-local",t,&j,&q);
    quadro(&mut q,&mut j,t,OK,0.05);
    assert!(j.modo==Modo::Conversa);
    foto("rei-dialogo",t,&j,&q);
    let passo=|j:&mut Jogo,s:&mut Som,b| j.atualizar(tecla(b),1./30.,s,m);
    for _ in 0..15 {passo(&mut j,&mut s,0);}
    passo(&mut j,&mut s,BAIXO);
    assert_eq!(j.escolha,1);
    foto("rei-opcao",t,&j,&q);
    for _ in 0..20 {
        if j.modo!=Modo::Conversa{break}
        passo(&mut j,&mut s,0);
        passo(&mut j,&mut s,OK);
    }
    assert!(j.modo==Modo::Evoluir);
    let mut n=0;
    while j.modo==Modo::Evoluir && n<74 {

        passo(&mut j,&mut s,0);
        n+=1;
    }
    assert_eq!(j.f.amigo,5);
    assert!(j.modo==Modo::Conversa);
    assert!(crate::refazer_apos_evolucao(true,&j));
    assert!(!crate::refazer_apos_evolucao(false,&j));
    let antes=q.fundo.clone();
    quadro(&mut q,&mut j,t,0,0.);
    assert!(antes!=q.fundo);
    assert!(j.modo==Modo::Conversa && j.fala.contains("majestade"));
    foto("rei-voltou",t,&j,&q);
    for _ in 0..15 {
        if j.modo!=Modo::Conversa{break}
        passo(&mut j,&mut s,0);
        passo(&mut j,&mut s,OK);
    }
    assert!(j.modo==Modo::Atlas);
    assert!(j.f.campanha.flag(363));
    quadro(&mut q,&mut j,t,0,0.15);
    foto("rei-retorno",t,&j,&q);
    if d.is_none() {
        for nome in ["local","dialogo","opcao","voltou","retorno"] {
            fs::remove_file(dst.join(format!("classico-rei-{nome}.png"))).unwrap();
        }
        fs::remove_dir(dst).unwrap();
    }
    println!("Restauração da ficha de Greymon em {n} quadros. Área 165");
}
