fn expresso(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.amigo = 3;
    j.f.parceiro = "Agumon".into();
    j.f.minutos = 650.;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    j.f.campanha = serde_json::from_value(serde_json::json!({
        "flags":[203,221,248,188,210,190,147,351],"sorte":73011
    }))
    .unwrap();
    j.f.dinheiro = 999;
    let (tecla, abrir, quadro, foto, fim, _, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);
    let sala = ilha.area(207).unwrap();
    let entrada = ilha.area(204).unwrap().projetar(63.5, 76.5);
    let mut cidade = abrir(204, entrada);
    quadro(&mut cidade, &mut j, t, 0, 0.31);
    foto("expresso-entrada", t, &j, &cidade);
    cruzar(&mut cidade, &mut j, t, 207);
    assert_eq!(Some(cidade.p), sala.spawn(0));

    let mut balcao = abrir(207, sala.projetar(49.5, 53.5));
    quadro(&mut balcao, &mut j, t, 0, 0.31);
    assert_eq!(sala.celula(balcao.p.0, balcao.p.1), 81);
    foto("expresso-balcao", t, &j, &balcao);
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Birdramon");
    assert!(j.fala.contains("Diego") && j.fala.contains("Agumon"));
    for _ in 0..5 {
        assert!(j.pc.voo.is_some());
        assert!(!campanha::expresso::painel(t, &j));
        passo(&mut j, &mut s, OK);
    }
    // Nem mesmo o primeiro destino pode ser confirmado com 999 Bits.
    assert!(campanha::expresso::painel(t, &j));
    for b in [OK, OK, VOLTAR] {
        passo(&mut j, &mut s, b);
    }
    assert!(j.pc.voo.is_none());
    fim(&mut j, &mut s);
    assert_eq!(j.f.dinheiro, 999);
    assert_eq!(j.f.campanha.travessia(), None);

    // A lembrança da apresentação sobrevive à restauração da ficha em memória.
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    j.f.dinheiro = 3600;
    quadro(&mut balcao, &mut j, t, OK, 0.04);
    for b in [BAIXO, BAIXO, BAIXO] {
        passo(&mut j, &mut s, b);
    }
    t.px.copy_from_slice(&balcao.fundo);
    assert!(campanha::expresso::painel(t, &j));
    t.salvar(&dst.join("classico-expresso-destinos.png"));
    for b in [OK, COMPARAR] {
        passo(&mut j, &mut s, b);
    }
    assert!(j.pc.voo.is_some());
    passo(&mut j, &mut s, VOLTAR);
    assert!(j.pc.voo.is_none());
    fim(&mut j, &mut s);
    assert_eq!(j.f.dinheiro, 3600);
    assert!(j.f.campanha.travessia().is_none());

    let mut saida = abrir(207, sala.projetar(49.5, 57.5));
    cruzar(&mut saida, &mut j, t, 204);
    assert_eq!(saida.p, campanha::expresso::RETORNO);

    // Casos independentes. Cada partida começa no balcão e só tem ida.
    let rotas = [
        (38, 9, 1000),
        (70, 9, 1000),
        (79, 9, 1500),
        (93, 9, 2000),
        (119, 9, 2500),
        (105, 0, 2500),
    ];
    for (i, (destino, indice, preco)) in rotas.into_iter().enumerate() {
        let mut q = abrir(207, sala.projetar(49.5, 53.5));
        let sobra = i as i32 * 17;
        j.f.dinheiro = preco + sobra;
        quadro(&mut q, &mut j, t, 0, 0.30);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert!(j.pc.voo.is_some());
        for _ in 0..i {
            passo(&mut j, &mut s, BAIXO);
        }
        passo(&mut j, &mut s, OK);
        assert_eq!(j.f.dinheiro, preco + sobra);
        assert!(j.f.campanha.travessia().is_none());
        passo(&mut j, &mut s, OK);
        assert!(j.pc.voo.is_none());
        assert_eq!(j.f.dinheiro, sobra);
        assert_eq!(j.fala, "Segurem firme!");
        fim(&mut j, &mut s);
        let (id, n) = j.f.campanha.travessia().expect("Embarque confirmado");
        assert_eq!((id, n), (destino, indice));
        assert!(j.f.campanha.travessia().is_none());
        let area = ilha.area(id).unwrap();
        let p = area.spawn(n).expect("Pouso do Expresso");
        let chegada = abrir(id, p);
        assert_eq!(chegada.id, destino);
        assert!(area.livre(chegada.p.0, chegada.p.1));
        assert_eq!(j.f.dinheiro, sobra);
    }
}

#[test]
fn percurso_expresso() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-expresso-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    expresso(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_EXPRESSO").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for nome in ["entrada", "balcao", "destinos"] {
        fs::remove_file(dst.join(format!("classico-expresso-{nome}.png"))).unwrap();
    }
    fs::remove_dir(&dst).unwrap();
}
