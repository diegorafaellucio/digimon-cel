// Exercita a Arena de Greymon pelas mesmas teclas da campanha. A serialização
// intermediária só passa pela memória e verifica a inscrição entre visitas.
fn arena_cidade(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use campanha::torneio::{PaginaArena as Pag, Sessao};
    let (tecla, abrir, quadro, foto, fim, _, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, k| j.atualizar(tecla(k), 1. / 30., s, m);
    let painel = |nome: &str, t: &mut Tela, j: &Jogo, q: &Passeio| {
        t.px.copy_from_slice(&q.fundo);
        assert!(campanha::torneio::painel(t, j));
        t.salvar(&dst.join(format!("classico-arena-{nome}.png")));
    };
    let pagina = |j: &Jogo, alvo: Pag| {
        let Some(Sessao::Cidade(atual)) = j.pc.copa.as_ref() else {
            panic!("Página da arena ausente em {alvo:?} / {}", j.fala);
        };
        assert_eq!(*atual, alvo);
    };
    let estado = |j: &Jogo| serde_json::to_value(&j.f.campanha).unwrap();
    let mut s = Som::silencioso();
    let mut j = Jogo::novo(dir, Default::default());
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Greymon".into();
    j.f.amigo = 5;
    j.f.dia = 1;
    j.f.minutos = 540.;
    j.f.campanha = serde_json::from_value(serde_json::json!({
        "flags":  (203u16..=258).filter(|i|!matches!(i,215|216|229|230|243|244)).collect::<Vec<_>>(),
        "sorte": 73011
    }))
    .unwrap();
    j.preparar(true);
    j.f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
    j.f.max = 9999;
    j.f.pv = 9999;
    j.f.pm = 9999;
    j.f.aprender(1);
    j.f.equipados = vec![1];
    assert!(crate::combate::aprendidos(&j)
        .iter()
        .any(|v| v.0 == 1 && v.2 == 444));
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.f.dinheiro = 1300;
    let saldo = j.f.dinheiro;
    let atributos = j.f.criacao.atributos;
    let derrotou = j.f.derrotou.clone();

    // A praça usa o gatilho 57 da sua variante com estádio. A passagem é
    // resolvida por Passeio, inclusive a escolha entre ROOM13 e ROOM19.
    let mapa = ilha.area(208).unwrap();
    let entrada = ilha.area(184).unwrap().projetar(63.5, 80.5);
    let mut praca = abrir(180, entrada);
    cruzar(&mut praca, &mut j, t, 208);
    assert_eq!(Some(praca.p), mapa.spawn(1));
    let ponto = |x, y, evento| {
        let p = mapa.projetar(x, y);
        assert_eq!(mapa.celula(p.0, p.1), evento);
        abrir(208, p)
    };
    let mut balcao = ponto(49.5, 45.5, 81);
    quadro(&mut balcao, &mut j, t, 0, 0.31);
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    assert!(
        j.pc.copa.is_none() && j.fala.contains("Diego"),
        "{}",
        j.fala
    );
    foto("arena-greymon", t, &j, &balcao);
    fim(&mut j, &mut s);
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    pagina(&j, Pag::Convite(0));
    passo(&mut j, &mut s, OK);
    pagina(&j, Pag::Agenda(0, 0));
    painel("agenda", t, &j, &balcao);
    passo(&mut j, &mut s, OK);
    pagina(&j, Pag::Ficha(0, 0, 0));
    painel("ficha", t, &j, &balcao);
    passo(&mut j, &mut s, OK);
    assert!(
        j.pc.copa.is_none() && j.fala.contains("Grau D"),
        "{}",
        j.fala
    );
    fim(&mut j, &mut s);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    assert_eq!(
        estado(&j)["inscricao"],
        serde_json::json!({"dia":1, "parceiro":5, "cidade":0})
    );
    assert_eq!(j.f.dinheiro, saldo);

    let mut porta = ponto(42.5, 35.5, 54);
    quadro(&mut porta, &mut j, t, 0, 0.31);
    j.f.minutos = 600.;
    let inicio = (j.f.dia, j.f.minutos);
    quadro(&mut porta, &mut j, t, OK, 0.04);
    assert_eq!(campanha::torneio::titulo(&j), "Grau D");
    painel("chave", t, &j, &porta);
    let mut captura = false;
    for rodada in 1..=3 {
        assert!(matches!(j.pc.copa.as_ref(), Some(Sessao::Chaves(_))));
        passo(&mut j, &mut s, OK);
        assert_eq!(j.modo, Modo::Atlas);
        let l = j.luta.as_ref().expect("Duelo de Grau D");
        assert!(l.competicao() && l.oponentes().len() == 1);
        for k in [DIR, OK] {
            passo(&mut j, &mut s, k);
        }
        for i in 0..3200 {
            let k = if i < 120 {
                0
            } else if i % 2 == 0 {
                ESPECIAL
            } else {
                EXTRA
            };
            passo(&mut j, &mut s, k);
            let l = j.luta.as_ref().expect("O duelo aguarda confirmação");
            if l.fase >= 3 {
                break;
            }
            if !captura && l.fase == 1 && l.tempo >= 0.44 && l.acertou {
                quadro(&mut porta, &mut j, t, 0, 0.);
                foto("arena-luta", t, &j, &porta);
                captura = true;
            }
        }
        let l = j.luta.as_ref().unwrap();
        assert_eq!(
            l.fase,
            3,
            "Rodada {rodada} contra {}: {}",
            l.ativo().id,
            l.msg
        );
        assert_eq!(j.f.criacao.atributos, atributos);
        assert_eq!(j.f.derrotou, derrotou);
        assert_eq!(j.f.dinheiro, saldo);
        assert_eq!((j.f.dia, j.f.minutos), inicio);
        passo(&mut j, &mut s, OK);
        assert!(j.luta.is_none());
        assert_eq!(j.modo, Modo::Conversa);
    }
    assert!(captura);
    assert!(matches!(
        j.pc.copa.as_ref(),
        Some(Sessao::Podio(_, 2000, 7))
    ));
    painel("final", t, &j, &porta);
    let registros = estado(&j);
    assert!(registros["inscricao"].is_null());
    assert_eq!(registros["torneios"], serde_json::json!([1, 0, 3]));
    assert!(registros["flags"]
        .as_array()
        .unwrap()
        .contains(&serde_json::json!(15)));
    assert_eq!((j.f.dia, j.f.minutos), (inicio.0, inicio.1 + 360.));
    assert_eq!(j.f.dinheiro, saldo + 2000);
    assert_eq!(bolsa::quantidade(&j.f, 7), 0);
    passo(&mut j, &mut s, OK);
    assert!(j.pc.copa.is_none());
    assert_eq!(bolsa::quantidade(&j.f, 7), 1);
    foto("arena-premio", t, &j, &porta);
    fim(&mut j, &mut s);
    let (id, n) = j.f.campanha.travessia().expect("Retorno à arena");
    assert_eq!((id, n), (208, 3));
    assert!(j.f.campanha.travessia().is_none());
    let mut volta = abrir(id, mapa.spawn(n).unwrap());
    quadro(&mut volta, &mut j, t, 0, 0.31);
    assert!(mapa.livre(volta.p.0, volta.p.1));
    assert_eq!(j.modo, Modo::Atlas);

    let mut maquina = ponto(42.5, 59.5, 82);
    quadro(&mut maquina, &mut j, t, 0, 0.31);
    quadro(&mut maquina, &mut j, t, OK, 0.04);
    pagina(&j, Pag::Informacoes(0));
    painel("recordes", t, &j, &maquina);
    passo(&mut j, &mut s, OK);
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(j.f.dinheiro, saldo + 2000);
    assert_eq!(bolsa::quantidade(&j.f, 7), 1);
    assert_eq!(j.f.criacao.atributos, atributos);
    assert_eq!(j.f.derrotou, derrotou);
}

#[test]
fn percurso_arena_cidade() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-arena-cidade-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    arena_cidade(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_ARENA").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for nome in [
        "greymon", "agenda", "ficha", "chave", "luta", "final", "premio", "recordes",
    ] {
        fs::remove_file(dst.join(format!("classico-arena-{nome}.png"))).unwrap();
    }
    fs::remove_dir(&dst).unwrap();
}
