// Ensaio isolado. Sorte inicial 1 gera 270369, o ramo zero de STIC02.
fn pantano(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let (tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);
    let mut s = Som::silencioso();
    let mut j = Jogo::novo(dir, Default::default());
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Agumon".into();
    j.f.amigo = 3;
    j.f.dia = 1;
    j.f.minutos = 540.;
    j.preparar(true);
    j.f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
    j.f.max = 9999;
    j.f.pv = 9999;
    j.f.pm = 9999;
    j.f.aprender(1);
    j.f.equipados = vec![1];
    let pos = |id: usize, k: u8| {
        let ar = ilha.area(id).unwrap();
        let s = ar
            .saidas
            .iter()
            .find(|s| s.gatilho == k)
            .unwrap_or_else(|| panic!("Falta a saída {id}/{k}"));
        (s.x, s.y)
    };
    let bosque = (449., 435.);
    let mut q = abrir(116, bosque);
    quadro(&mut q, &mut j, t, 0, 0.32);
    foto("pantano-nevoa", t, &j, &q);
    j.f.campanha =
        serde_json::from_value(serde_json::json!({"sorte":1,"album":{"copias":[1,3,1]}})).unwrap();
    let mut q = abrir(139, (370., 612.));
    quadro(&mut q, &mut j, t, 0, 0.31);
    let provocar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, s: &mut Som| {
        quadro(q, j, t, OK, 0.04);
        assert_eq!(j.modo, Modo::Conversa, "Otamamon {:?} {}", q.p, j.fala);
        for _ in 0..6 {
            passo(j, s, OK);
        }
        assert_eq!(j.pc.pantano, campanha::EventoPantano::Desafio);
        assert!(!j.f.campanha.mais_falas());
    };
    provocar(&mut q, &mut j, t, &mut s);
    foto("pantano-otamamon", t, &j, &q);
    passo(&mut j, &mut s, COMPARAR);
    fim(&mut j, &mut s);
    assert!(j.luta.is_none());
    provocar(&mut q, &mut j, t, &mut s);
    passo(&mut j, &mut s, OK);
    luta(&mut q, &mut j, t, &mut s, 109, 1100, 50, "pantano-duelo");
    assert_eq!(j.f.campanha.travessia(), Some((141, 0)));
    let mut q = abrir(141, ilha.area(141).unwrap().spawn(0).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.31);
    assert_eq!(j.pc.pantano, campanha::EventoPantano::Encantamento);
    foto("pantano-audiencia", t, &j, &q);
    while j.f.campanha.mais_falas() {
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(j.pc.pantano, campanha::EventoPantano::Encantamento);
    j.pc.tempo_fala = 0.56;
    quadro(&mut q, &mut j, t, 0, 0.04);
    foto("pantano-feitico", t, &j, &q);
    fim(&mut j, &mut s);
    assert!(j.f.campanha.vila_gekomon() && !j.f.campanha.nevoa_densa());
    let mut q = abrir(141, (441., 291.));
    quadro(&mut q, &mut j, t, 0, 0.31);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.modo, Modo::Conversa, "guia de cartas {:?}", q.p);
    fim(&mut j, &mut s);
    let mut q = abrir(141, (353.50, 252.07));
    quadro(&mut q, &mut j, t, 0, 0.31);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.pc.lago, campanha::EventoLago::Merito);
    passo(&mut j, &mut s, OK);
    foto("pantano-cartas", t, &j, &q);
    passo(&mut j, &mut s, COMPARAR);
    passo(&mut j, &mut s, COMPARAR);
    assert_eq!(j.modo, Modo::Atlas);
    let mut q = abrir(140, ilha.area(140).unwrap().inicio());
    quadro(&mut q, &mut j, t, 0, 0.31);
    foto("pantano-vila", t, &j, &q);
    let mut q = abrir(116, bosque);
    quadro(&mut q, &mut j, t, 0, 0.32);
    foto("pantano-encanto", t, &j, &q);
    for (id, k, d) in [
        (139, 111, 140),
        (140, 111, 141),
        (141, 110, 140),
        (140, 110, 139),
        (139, 112, 115),
        (115, 111, 116),
        (116, 52, 118),
        (118, 52, 119),
    ] {
        let mut q = abrir(id, pos(id, k));
        cruzar(&mut q, &mut j, t, d);
    }
    let mut q = abrir(119, (190.306, 191.123));
    quadro(&mut q, &mut j, t, 0, 0.31);
    if j.modo == Modo::Atlas {
        quadro(&mut q, &mut j, t, OK, 0.04)
    }
    assert_eq!(j.modo, Modo::Conversa, "Cherrymon {:?}", q.p);
    foto("pantano-guardiao", t, &j, &q);
    fim(&mut j, &mut s);
    assert!(!j.f.campanha.ver_nevoa());
    let mut q = abrir(116, bosque);
    quadro(&mut q, &mut j, t, 0, 0.32);
    foto("pantano-livre", t, &j, &q);
}
#[test]
fn percurso_pantano() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-pantano-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    println!("Capturas em {}", dst.display());
    pantano(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_PANTANO").is_none() {
        for nome in [
            "nevoa",
            "otamamon",
            "duelo",
            "audiencia",
            "feitico",
            "cartas",
            "vila",
            "encanto",
            "guardiao",
            "livre",
        ] {
            fs::remove_file(dst.join(format!("classico-pantano-{nome}.png"))).unwrap();
        }
        fs::remove_dir(&dst).unwrap();
    }
}
