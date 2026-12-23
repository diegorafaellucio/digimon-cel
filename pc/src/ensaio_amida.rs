fn amida_clinica(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Agumon".into();
    j.f.minutos = 480.;
    j.f.dinheiro = 600;
    j.f.bolsa = bolsa::vazia();
    j.f.comida = 0;
    j.f.campanha = serde_json::from_value(serde_json::json!({"sorte": 177})).unwrap();
    j.preparar(true);
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    let tecla = |k| Teclas {
        novas: k,
        pressionadas: k,
        ..Default::default()
    };
    let abrir = |id, p| {
        let c = Passeio::abrir(dir, m, ilha.area(id).unwrap(), Some(p)).unwrap();
        assert_eq!(c.p, p, "posição inicial bloqueada em {id}");
        c
    };
    let andar = |c: &mut Passeio, t: &mut Tela, j: &mut Jogo, b, dt| {
        assert!(!c.quadro(dir, m, ilha, t, a, j, tecla(b), dt));
    };
    let falar = |j: &mut Jogo, ks: &[u32], s: &mut Som| {
        for &k in ks {
            j.atualizar(tecla(k), 1. / 30., s, m)
        }
    };
    let foto = |j: &Jogo, t: &mut Tela, c: &Passeio, nome: &str| {
        t.px.copy_from_slice(&c.fundo);
        if j.modo == Modo::Conversa {
            interface::conversa(t, j)
        }
        t.salvar(&dst.join(format!("classico-{nome}.png")));
    };
    let mata = ilha.area(17).unwrap();
    let mut c = abrir(17, mata.spawn(0).unwrap());
    andar(&mut c, t, &mut j, 0, 0.3);
    assert_eq!(j.modo, Modo::Conversa);
    falar(&mut j, &[OK; 3], &mut s);
    assert_eq!(j.modo, Modo::Atlas);
    let alvo = j.f.campanha.alvo_amida().unwrap();
    let antes = j.f.pv;
    for lin in [82., 67., 54.] {
        c = abrir(17, mata.projetar(50., lin));
        andar(&mut c, t, &mut j, 0, 0.3);
    }
    assert_eq!(j.f.pv, antes - j.f.max / 2);
    andar(&mut c, t, &mut j, 0, 0.23);
    foto(&j, t, &c, "disparo");
    andar(&mut c, t, &mut j, 0, 0.64);
    assert!(c.p.1 > mata.projetar(50., 54.).1 && mata.livre(c.p.0, c.p.1));
    let col = [34., 50., 65.5][(alvo - 68) as usize];
    c = abrir(17, mata.projetar(50., 16.));
    andar(&mut c, t, &mut j, 0, 0.3);
    foto(&j, t, &c, "amida");
    c = abrir(17, mata.projetar(col, 10.5));
    andar(&mut c, t, &mut j, 0, 0.3);
    assert_eq!(j.modo, Modo::Conversa);
    assert!(j.f.campanha.recrutou(36));
    falar(&mut j, &[OK, OK], &mut s);
    foto(&j, t, &c, "centarumon");
    falar(&mut j, &[OK; 6], &mut s);
    assert_eq!(j.f.campanha.travessia(), Some((79, 0)));
    assert!(ilha.area(79).unwrap().spawn(0).is_some());
    assert_eq!(j.f.campanha.prosperidade(), 2);
    m.aguardar(paisagem::PRACA_CLINICA);
    assert!(m.obter(paisagem::PRACA_CLINICA).is_some());
    let mut praca = abrir(180, (210., 451.));
    andar(&mut praca, t, &mut j, 0, 0.3);
    foto(&j, t, &praca, "clinica-praca");
    andar(&mut praca, t, &mut j, OK, 0.04);
    for _ in 0..11 {
        andar(&mut praca, t, &mut j, 0, 0.05)
    }
    assert_eq!(praca.id, 213);
    foto(&j, t, &praca, "consultorio");
    let mut sala = abrir(213, (342., 446.));
    andar(&mut sala, t, &mut j, 0, 0.3);
    andar(&mut sala, t, &mut j, OK, 0.04);
    assert!(j.fala.contains("Diego"));
    falar(&mut j, &[OK, OK], &mut s);
    foto(&j, t, &sala, "clinica");
    j.f.criacao.cansaco = 64;
    j.f.pv = 120;
    j.f.pm = 10;
    falar(&mut j, &[OK, OK], &mut s);
    assert_eq!(j.f.minutos, 540.);
    assert_eq!(j.f.criacao.cansaco, 44);
    assert_eq!(j.f.pv, 620);
    assert_eq!(j.f.pm, 510.min(j.f.criacao.atributos[1]));
    falar(&mut j, &[OK, BAIXO, OK], &mut s);
    assert_eq!(j.pc.consulta, clinica::Consulta::Farmacia);
    foto(&j, t, &sala, "farmacia");
    falar(&mut j, &[OK], &mut s);
    assert_eq!(j.f.dinheiro, 200);
    assert_eq!(bolsa::quantidade(&j.f, 13), 1);
    falar(&mut j, &[OK, COMPARAR, OK, OK], &mut s);
    assert_eq!(j.modo, Modo::Atlas);
    andar(&mut sala, t, &mut j, 0, 0.05);
    assert_eq!(Some(sala.p), ilha.area(213).unwrap().spawn(1));
    let mut saida = abrir(213, (469., 224.));
    andar(&mut saida, t, &mut j, 0, 0.3);
    andar(&mut saida, t, &mut j, OK, 0.04);
    for _ in 0..11 {
        andar(&mut saida, t, &mut j, 0, 0.05)
    }
    assert_eq!(saida.id, 180);
    assert_eq!(saida.p, campanha::praca());
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    let mut trilha = abrir(233, (360., 215.));
    andar(&mut trilha, t, &mut j, 0, 0.3);
    andar(&mut trilha, t, &mut j, OK, 0.04);
    assert_eq!(j.pc.feira, feira::Etapa::Socorrer);
    foto(&j, t, &trilha, "unimon");
    falar(&mut j, &[OK; 4], &mut s);
    assert_eq!(j.pc.feira, feira::Etapa::Curativo);
    foto(&j, t, &trilha, "asa");
    falar(&mut j, &[OK], &mut s);
    assert_eq!(bolsa::quantidade(&j.f, 13), 0);
    assert!(j.f.campanha.recrutou(33));
    assert_eq!(j.f.campanha.prosperidade(), 4);
    falar(&mut j, &[OK; 8], &mut s);
    assert_eq!(j.modo, Modo::Atlas);
}
