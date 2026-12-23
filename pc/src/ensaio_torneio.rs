fn torneio(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use campanha::torneio::{Pergunta, Sessao};
    let (tecla, abrir, quadro, foto, fim, _, _) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, k| j.atualizar(tecla(k), 1. / 30., s, m);
    let painel = |nome: &str, t: &mut Tela, j: &Jogo, q: &Passeio| {
        t.px.copy_from_slice(&q.fundo);
        assert!(campanha::torneio::painel(t, j));
        t.salvar(&dst.join(format!("classico-copa-{nome}.png")));
    };
    let inscricao = |j: &Jogo| {
        let c = serde_json::to_value(&j.f.campanha).unwrap();
        c.get("inscricao").is_some_and(|v| !v.is_null())
    };

    let mut s = Som::silencioso();
    let coliseu = m.obter(crate::paisagem::COLISEU).expect("Coliseu da copa");
    assert_eq!((coliseu.w, coliseu.h), (2048, 1280));
    let mut j = Jogo::novo(dir, Default::default());
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Atlas".into();
    j.f.amigo = 60;
    j.f.dia = 22;
    j.f.minutos = 590.;
    j.f.campanha = serde_json::from_value(serde_json::json!({
        "flags":[203,210], "sorte":73011
    }))
    .unwrap();
    j.preparar(true);
    // H-Kabuterimon tem Prominence Beam (444 de poder) em combate.json.
    j.f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
    j.f.max = 9999;
    j.f.pv = 9999;
    j.f.pm = 9999;
    j.f.aprender(1);
    j.f.equipados = vec![1];
    assert!(crate::combate::aprendidos(&j)
        .iter()
        .any(|v| v.0 == 1 && v.2 == 444));
    j.f.dinheiro = 1300;
    j.f.derrotou = vec![(105, 74)];
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    assert!(bolsa::receber(&mut j.f, 3, 2));
    let atributos = j.f.criacao.atributos;
    let derrotou = j.f.derrotou.clone();
    let saldo = j.f.dinheiro;
    let mapa = ilha.area(106).unwrap();

    let mut balcao = abrir(106, mapa.projetar(53.5, 51.5));
    quadro(&mut balcao, &mut j, t, 0, 0.31);
    assert_eq!(mapa.celula(balcao.p.0, balcao.p.1), 81);
    foto("copa-balcao", t, &j, &balcao);
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    assert!(matches!(
        j.pc.copa.as_ref(),
        Some(Sessao::Balcao(Pergunta::Explicar, 0))
    ));
    passo(&mut j, &mut s, OK);
    assert!(matches!(
        j.pc.copa.as_ref(),
        Some(Sessao::Balcao(Pergunta::Regras, 0))
    ));
    painel("regras", t, &j, &balcao);
    passo(&mut j, &mut s, OK);
    assert!(inscricao(&j));
    fim(&mut j, &mut s);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    assert!(inscricao(&j));
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    assert!(matches!(
        j.pc.copa.as_ref(),
        Some(Sessao::Balcao(Pergunta::Cancelar, 0))
    ));
    for k in [BAIXO, OK] {
        passo(&mut j, &mut s, k);
    }
    assert!(!inscricao(&j));
    fim(&mut j, &mut s);
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    for k in [BAIXO, OK, OK] {
        passo(&mut j, &mut s, k);
    }
    assert!(inscricao(&j));
    fim(&mut j, &mut s);
    assert_eq!(j.f.dinheiro, saldo);

    let mut porta = abrir(106, mapa.projetar(48.5, 37.5));
    quadro(&mut porta, &mut j, t, 0, 0.31);
    assert_eq!(mapa.celula(porta.p.0, porta.p.1), 51);
    quadro(&mut porta, &mut j, t, OK, 0.04);
    assert!(j.pc.copa.is_none() && j.fala.contains("10h"), "{}", j.fala);
    fim(&mut j, &mut s);
    assert!(crate::colisao::distancia(porta.p, (428.975, 310.156)) < 1.);
    let mut porta = abrir(106, mapa.projetar(48.5, 37.5));
    quadro(&mut porta, &mut j, t, 0, 0.3);
    j.f.minutos = 600.;
    let inicio = (j.f.dia, j.f.minutos);
    quadro(&mut porta, &mut j, t, OK, 0.04);
    painel("chave", t, &j, &porta);

    let mut rivais = Vec::new();
    let mut captura = false;
    for rodada in 1..=3 {
        assert!(matches!(j.pc.copa.as_ref(), Some(Sessao::Chaves(_))));
        passo(&mut j, &mut s, OK);
        assert_eq!(j.modo, Modo::Atlas);
        let l = j.luta.as_ref().expect("Duelo da copa");
        assert!(l.competicao() && l.oponentes().len() == 1);
        assert_ne!(l.ativo().id, j.f.amigo);
        assert!(!rivais.contains(&l.ativo().id));
        rivais.push(l.ativo().id);
        if rodada == 1 {
            quadro(&mut porta, &mut j, t, 0, 0.);
            foto("copa-coliseu", t, &j, &porta);
        }
        for k in [COMPARAR, MENU] {
            passo(&mut j, &mut s, k);
            assert_eq!(j.modo, Modo::Atlas);
            assert!(j.luta.as_ref().is_some_and(|l| l.competicao()));
        }
        assert!(j.popup.contains("proibido"), "{}", j.popup);
        // Selecionar a técnica do parceiro e carregar o finalizador quando pronto.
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
            let l = j.luta.as_ref().expect("A luta aguarda a confirmação");
            if l.fase >= 3 {
                break;
            }
            if !captura
                && l.fase == 1
                && l.tempo >= 0.45
                && l.acertou
                && l.condicao(0) == 0
                && l.condicao(1) == 0
            {
                quadro(&mut porta, &mut j, t, 0, 0.);
                foto("copa-luta", t, &j, &porta);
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
        assert_eq!(bolsa::quantidade(&j.f, 3), 2);
        assert_eq!(j.f.dinheiro, saldo);
        assert_eq!((j.f.dia, j.f.minutos), inicio);
        passo(&mut j, &mut s, OK);
        assert!(j.luta.is_none());
        assert_eq!(j.modo, Modo::Conversa);
    }
    assert!(captura);
    assert!(matches!(
        j.pc.copa.as_ref(),
        Some(Sessao::Podio(_, 5000, 112))
    ));
    painel("final", t, &j, &porta);
    assert!(!inscricao(&j));
    assert_eq!(j.f.dinheiro, saldo + 5000);
    assert_eq!((j.f.dia, j.f.minutos), (inicio.0, inicio.1 + 360.));
    assert_eq!(bolsa::quantidade(&j.f, 112), 0);
    passo(&mut j, &mut s, OK);
    assert!(j.pc.copa.is_none());
    assert_eq!(bolsa::quantidade(&j.f, 112), 1);
    foto("copa-premio", t, &j, &porta);
    fim(&mut j, &mut s);
    let (id, n) = j.f.campanha.travessia().expect("Retorno ao coliseu");
    assert_eq!((id, n), (106, 3));
    assert_eq!(j.f.campanha.travessia(), None);
    let mut volta = abrir(id, mapa.spawn(n).unwrap());
    quadro(&mut volta, &mut j, t, 0, 0.31);
    assert!(mapa.livre(volta.p.0, volta.p.1));
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(j.f.criacao.atributos, atributos);
    assert_eq!(j.f.derrotou, derrotou);
    assert_eq!(j.f.dinheiro, saldo + 5000);
    assert_eq!(bolsa::quantidade(&j.f, 112), 1);
}

#[test]
fn percurso_torneio() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-torneio-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    torneio(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_TORNEIO").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for nome in [
        "balcao", "regras", "chave", "coliseu", "luta", "final", "premio",
    ] {
        fs::remove_file(dst.join(format!("classico-copa-{nome}.png"))).unwrap();
    }
    fs::remove_dir(&dst).unwrap();
}
