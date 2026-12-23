fn restaurante(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.amigo = 3;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Agumon".into();
    j.f.minutos = 790.;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    j.f.dinheiro = 1400;
    let mut f = serde_json::to_value(&j.f).unwrap();
    f["criacao"]["refeicao"] = 60.into();
    f["criacao"]["energia"] = 0.into();
    f["criacao"]["cansaco"] = 30.into();
    f["campanha"] = serde_json::json!({"flags":[209,205,236,231],"sorte":70121});
    j.f = serde_json::from_value(f).unwrap();
    assert!(j.f.pede_comida());
    let (tecla, abrir, quadro, foto, fim, _, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);
    let mut q = abrir(180, (597.87, 161.15));
    quadro(&mut q, &mut j, t, 0, 0.31);
    foto("restaurante-entrada", t, &j, &q);
    cruzar(&mut q, &mut j, t, 214);
    assert_eq!(j.f.campanha.cozinheiro(), Some(133));
    assert!(ilha.area(214).unwrap().livre(q.p.0, q.p.1));
    let mut r = abrir(214, (319.73, 196.29));
    quadro(&mut r, &mut j, t, 0, 0.3);
    foto("restaurante-balcao", t, &j, &r);
    quadro(&mut r, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Meramon");
    passo(&mut j, &mut s, OK);
    passo(&mut j, &mut s, CIMA);
    passo(&mut j, &mut s, OK);
    passo(&mut j, &mut s, OK);
    assert!(j.fala.contains("Bits"), "{}", j.fala);
    assert_eq!(j.f.dinheiro, 1400);
    fim(&mut j, &mut s);
    quadro(&mut r, &mut j, t, OK, 0.04);
    passo(&mut j, &mut s, BAIXO);
    t.px.copy_from_slice(&r.fundo);
    assert!(campanha::restaurante::painel(t, &j));
    t.salvar(&dst.join("classico-restaurante-pratos.png"));
    passo(&mut j, &mut s, OK);
    passo(&mut j, &mut s, COMPARAR);
    passo(&mut j, &mut s, VOLTAR);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.pede_comida());
    assert_eq!(j.f.dinheiro, 1400);
    let [pv, pm, atq, def, vel, int] = j.f.criacao.atributos;
    let peso = j.f.criacao.peso;
    quadro(&mut r, &mut j, t, OK, 0.04);
    for b in [BAIXO, OK, OK] {
        passo(&mut j, &mut s, b)
    }
    assert_eq!(j.f.dinheiro, 200);
    assert_eq!(j.f.criacao.atributos, [pv, pm, atq + 3, def, vel, int + 2]);
    assert_eq!(j.f.criacao.peso, peso + 3);
    assert_eq!(j.f.criacao.cansaco, 25);
    assert!(!j.f.pede_comida());
    foto("restaurante-refeicao", t, &j, &r);
    fim(&mut j, &mut s);
    j.f.dinheiro = 800;
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    assert_eq!(j.f.campanha.cozinheiro(), Some(133));
    quadro(&mut r, &mut j, t, OK, 0.04);
    for b in [OK, OK] {
        passo(&mut j, &mut s, b)
    }
    assert!(j.fala.contains("sem fome"), "{}", j.fala);
    assert_eq!(j.f.dinheiro, 800);
    fim(&mut j, &mut s);
    let mut volta = abrir(214, (73.02, 275.45));
    cruzar(&mut volta, &mut j, t, 180);
    assert!((volta.p.0 - 565.11).abs() < 1.);
    j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[208,241],"sorte":12345})).unwrap();
    let mut praca = abrir(180, (597.87, 161.15));
    cruzar(&mut praca, &mut j, t, 215);
    assert_eq!(j.f.campanha.cozinheiro(), Some(132));
    foto("restaurante-giromon", t, &j, &praca);
    let mut vitrola = abrir(215, (120.71, 206.06));
    quadro(&mut vitrola, &mut j, t, 0, 0.30);
    quadro(&mut vitrola, &mut j, t, OK, 0.04);
    assert!(
        j.pc.vitrola.is_some(),
        "{} {} {:?}",
        j.autor,
        j.fala,
        vitrola.p
    );
    for b in [OK, ESQ, ESQ, CIMA, OK, 0, 0, 0] {
        passo(&mut j, &mut s, b)
    }
    assert_eq!(j.faixa(), crate::som::VITROLA);
    t.px.copy_from_slice(&vitrola.fundo);
    assert!(campanha::vitrola::painel(t, &j));
    t.salvar(&dst.join("classico-vitrola.png"));
    passo(&mut j, &mut s, OK);
    assert_ne!(j.faixa(), crate::som::VITROLA);
    passo(&mut j, &mut s, OK);
    passo(&mut j, &mut s, COMPARAR);
    assert_eq!(j.modo, Modo::Atlas);
    assert_ne!(j.faixa(), crate::som::VITROLA);
    let mut volta = abrir(215, (73.02, 275.45));
    cruzar(&mut volta, &mut j, t, 180);
    j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[204,249,209,205,236],"sorte":53}))
            .unwrap();
    let mut banca = abrir(180, ilha.area(180).unwrap().projetar(40.5, 29.5));
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    quadro(&mut banca, &mut j, t, 0, 0.3);
    foto("banca-vendedores", t, &j, &banca);
    quadro(&mut banca, &mut j, t, OK, 0.04);
    fim(&mut j, &mut s);
    quadro(&mut banca, &mut j, t, OK, 0.04);
    assert_eq!(j.modo, Modo::Loja, "{} {} {:?}", j.autor, j.fala, banca.p);
    t.px.copy_from_slice(&banca.fundo);
    bolsa::desenhar(t, &j);
    t.salvar(&dst.join("classico-banca-compra.png"));
    passo(&mut j, &mut s, OK);
    assert_eq!((j.f.dinheiro, bolsa::quantidade(&j.f, 0)), (700, 1));
    for b in [DIR, OK, VOLTAR] {
        passo(&mut j, &mut s, b)
    }
    assert_eq!(
        (j.modo, j.f.dinheiro, bolsa::quantidade(&j.f, 0)),
        (Modo::Atlas, 750, 0)
    );
}

#[test]
fn percurso_restaurante() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-refeicao-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    restaurante(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_RESTAURANTE").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for entrada in fs::read_dir(&dst).unwrap() {
        fs::remove_file(entrada.unwrap().path()).unwrap()
    }
    fs::remove_dir(&dst).unwrap()
}
