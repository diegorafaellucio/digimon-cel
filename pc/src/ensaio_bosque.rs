// Pontos de prova da grade física. Não se escreve nos arquivos do jogador.
fn bosque_antigo(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use campanha::CenaBosque::{Entrada, Meteoro, Portao, Regresso, Tempo};
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Greymon".into();
    j.f.amigo = 5;
    j.f.minutos = 480.;
    j.f.dinheiro = 0;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    j.f.criacao.atributos = [9999, 6200, 990, 990, 990, 990];
    j.f.pv = 9999;
    j.f.max = 9999;
    j.f.pm = 6200;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    let (_tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let esperar = |j: &mut Jogo, s: &mut Som| {
        // Uma abertura oculta a fala já carregada. Os outros movimentos
        // passam à próxima fala por conta própria ao encerrar o gesto.
        for _ in 0..840 {
            if j.pc.koda.is_none() && j.pc.cena_vademon.is_none() {
                return;
            }
            j.atualizar(_tecla(0), 1. / 30., s, m);
        }
        panic!("Movimento pendente em {:?} / {:?}", j.f.campanha.fala_bosque(),j.f.campanha.fala_vademon());
    };
    let passo = |j: &mut Jogo, s: &mut Som, b| {
        assert_eq!(j.modo, Modo::Conversa);
        assert!(j.pc.koda.is_none());
        j.atualizar(_tecla(b), 1. / 30., s, m);
        esperar(j, s);
    };
    let cena = |nome: &str, q: &mut Passeio, j: &mut Jogo, t: &mut Tela| {
        assert_eq!(j.modo, Modo::Conversa);
        assert!(j.pc.koda.is_none());
        quadro(q, j, t, 0, 0.);
        foto(nome, t, j, q);
    };
    let fugir = |j: &mut Jogo, s: &mut Som| {
        let saldo = j.f.dinheiro;
        assert!(j.luta.is_some());
        for b in [VOLTAR, OK] {
            j.atualizar(_tecla(b), 1. / 30., s, m);
        }
        assert!(j.luta.is_none());
        assert_eq!(j.f.dinheiro, saldo);
    };

    j.f.campanha=serde_json::from_value(serde_json::json!({"flags":[203,246,232,217,204,218,231,250,237,239,255,213,227,205,258,222,249,245,225,236,233,209,238,241,211,234,221,235],"sorte":4345})).unwrap();
    let inicial = j.f.campanha.prosperidade();
    let mut q = abrir(79, (366., 336.));
    j.pc.posicao = Some((79, q.p));
    quadro(&mut q, &mut j, t, 0, 0.3);
    esperar(&mut j, &mut s);
    assert_eq!(j.f.campanha.fala_bosque(), Some((Entrada, 0)));
    assert!(j.fala.contains("bagunçar"));
    cena("guarda-bosque", &mut q, &mut j, t);
    fim(&mut j, &mut s);
    // A ordem de recuo deve funcionar aqui, sem conceder Bits nem passagem.
    fugir(&mut j, &mut s);
    assert!(j.f.campanha.bloqueio_bosque(79, 80));
    assert_eq!(j.f.dinheiro, 0);
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert_eq!(j.modo, Modo::Atlas);
    quadro(&mut q, &mut j, t, OK, 0.04);
    fim(&mut j, &mut s);
    assert!(
        !j.luta.as_ref().unwrap().solo,
        "As ordens devem estar acessíveis"
    );
    luta(
        &mut q,
        &mut j,
        t,
        &mut s,
        132,
        3100,
        2500,
        "tyrannomon-duelo",
    );
    assert!(j.f.campanha.flag(144));
    assert!(!j.f.campanha.recrutou(8));
    let mut q = abrir(79, (18., 256.));
    cruzar(&mut q, &mut j, t, 80);
    // KODA01: a coleta de número 49 pode surgir a 34,89 pixels da
    // passagem, menos que o alcance de 44 pixels do botão de ação.
    // Verificar as duas ações com o mesmo objeto, sem depender do sorteio.
    let item = bolsa::Queda { area:80, pos:(229.805,263.094), item:49 };
    let antes = bolsa::quantidade(&j.f,49);
    let mut coleta = abrir(80, item.pos);
    quadro(&mut coleta,&mut j,t,0,0.30);
    assert_eq!(ilha.area(80).unwrap().celula(coleta.p.0,coleta.p.1),0);
    if !j.f.no_chao.iter().any(|v|v.item==49){j.f.no_chao.push(item);}
    quadro(&mut coleta,&mut j,t,OK,0.04);
    assert_eq!(bolsa::quantidade(&j.f,49),antes+1);
    assert_eq!(coleta.id,80);
    assert!(!j.f.no_chao.iter().any(|v|v.item==49));
    let mut q = abrir(80,(203.176,240.544));
    let a=ilha.area(80).unwrap();
    assert_eq!(a.celula(q.p.0,q.p.1),111);
    j.f.no_chao.push(item);
    cruzar(&mut q,&mut j,t,81);
    assert_eq!(bolsa::quantidade(&j.f,49),antes+1);
    // A outra extremidade também deve continuar acessível.
    let mut q = abrir(80, (56., 245.));
    cruzar(&mut q, &mut j, t, 81);
    let mut q = abrir(81, (696., 597.));
    cruzar(&mut q, &mut j, t, 80);
    let mut q = abrir(81, (116., 334.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto("tempo-lento", t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("200 Bits"));
    j.atualizar(_tecla(COMPARAR), 1. / 30., &mut s, m);
    assert_eq!(j.f.dinheiro, 2500);
    quadro(&mut q, &mut j, t, OK, 0.04);
    fim(&mut j, &mut s);
    assert_eq!(j.f.dinheiro, 2300);
    let mut q = abrir(81, (555., 352.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Brachiomon");
    foto("brachiomon", t, &j, &q);
    fim(&mut j, &mut s);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("Acelerado"));
    fim(&mut j, &mut s);
    let mut q = abrir(81, (223., 26.));
    cruzar(&mut q, &mut j, t, 82);
    let faixa = (251.55, 117.66);
    assert_eq!(ilha.area(82).unwrap().celula(faixa.0, faixa.1), 51);
    let mut q = abrir(82, faixa);
    quadro(&mut q, &mut j, t, 0, 0.3);
    esperar(&mut j, &mut s);
    for i in 0..4 {
        assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, i)));
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, 4)));
    assert!(j.fala.contains("ajudar"));
    cena("tyrannomon-portao", &mut q, &mut j, t);
    passo(&mut j, &mut s, COMPARAR);
    assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, 16)));
    passo(&mut j, &mut s, OK);
    assert!(j.f.campanha.bloqueio_bosque(82, 83));
    // A recusa retira o treinador da faixa. O aviso direto do guarda
    // não oferece nova escolha, por isso entrar novamente na célula 51.
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(q.p, (211.685, 157.786));
    assert_ne!(ilha.area(82).unwrap().celula(q.p.0, q.p.1), 51);
    let mut q = abrir(82, faixa);
    quadro(&mut q, &mut j, t, 0, 0.30);
    esperar(&mut j, &mut s);
    for i in 0..=15 {
        assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, i)));
        assert_eq!(j.f.campanha.flag(187), i >= 14);
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(j.modo, Modo::Atlas);
    assert!(!j.f.campanha.bloqueio_bosque(82, 83));
    let mut q = abrir(82, (222., 22.));
    cruzar(&mut q, &mut j, t, 83);
    let mut q = abrir(83, (649., 362.));
    j.pc.posicao = Some((83, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    esperar(&mut j, &mut s);
    for i in 0..=1 {
        assert_eq!(j.f.campanha.fala_bosque(), Some((Tempo, i)));
        assert!(!j.f.campanha.flag(188));
        passo(&mut j, &mut s, OK);
    }
    assert!(j.f.campanha.flag(188));
    quadro(&mut q, &mut j, t, 0, 0.04);
    foto("tempo-acelerado", t, &j, &q);
    let mut q = abrir(83, (187., 20.));
    cruzar(&mut q, &mut j, t, 84);
    let mut q = abrir(84, (183., 230.));
    cruzar(&mut q, &mut j, t, 85);
    let mut q = abrir(85, (360., 167.));
    j.f.pv = 9999;
    j.f.pm = 6200;
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("Sei o que"));
    fim(&mut j, &mut s);
    assert!(
        !j.luta.as_ref().unwrap().solo,
        "As ordens devem estar acessíveis"
    );
    luta(
        &mut q,
        &mut j,
        t,
        &mut s,
        106,
        2900,
        1800,
        "saberdramon-duelo",
    );
    let mut q = abrir(84, (123., 230.));
    cruzar(&mut q, &mut j, t, 87);
    let mut q = abrir(87, (451., 211.));
    cruzar(&mut q, &mut j, t, 86);
    let mut q = abrir(86, (161., 154.));
    j.f.pv = 9999;
    j.f.pm = 6200;
    quadro(&mut q, &mut j, t, 0, 0.30);
    // Conferir os dois desvios de 82/5 com o mesmo inventário. Na
    // primeira tentativa fugir para poder examinar a pedra outra vez.
    for tecla in [OK, COMPARAR] {
        quadro(&mut q, &mut j, t, OK, 0.04);
        esperar(&mut j, &mut s);
        assert_eq!(j.f.campanha.fala_bosque(), Some((Meteoro, 0)));
        assert!(j.fala.contains("meteorito"));
        passo(&mut j, &mut s, OK);
        assert_eq!(j.f.campanha.fala_bosque(), Some((Meteoro, 1)));
        if tecla == OK {
            cena("escolha-meteorito", &mut q, &mut j, t);
        }
        passo(&mut j, &mut s, tecla);
        let ramo = if tecla == OK { 2..5 } else { 22..24 };
        for i in ramo.chain(5..13) {
            assert_eq!(j.f.campanha.fala_bosque(), Some((Meteoro, i)));
            assert!(!j.f.campanha.flag(313));
            match i {
                2 => {
                    assert!(j.fala.contains("Hmm"));
                    cena("meteormon-exame", &mut q, &mut j, t);
                }
                22 => assert!(j.fala.contains("Vamos quebrar")),
                4 | 7 | 23 => {
                    assert_eq!(j.autor, "???mon");
                    if i == 4 {
                        cena("meteormon-voz", &mut q, &mut j, t);
                    }
                }
                _ => {}
            }
            passo(&mut j, &mut s, OK);
        }
        assert_eq!(j.luta.as_ref().unwrap().ativo().id, 113);
        if tecla == OK {
            fugir(&mut j, &mut s);
            assert!(!j.f.campanha.flag(313));
            quadro(&mut q, &mut j, t, 0, 0.04);
        }
    }
    assert!(
        !j.luta.as_ref().unwrap().solo,
        "As ordens devem estar acessíveis"
    );
    luta(
        &mut q,
        &mut j,
        t,
        &mut s,
        113,
        3400,
        2800,
        "meteormon-duelo",
    );
    assert!(j.f.campanha.flag(313));
    assert_eq!(j.f.campanha.prosperidade(), inicial);
    let mut q = abrir(82, (169., 136.));
    j.pc.posicao = Some((82, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    esperar(&mut j, &mut s);
    assert!(j.fala.contains("O que era"));
    for i in 6..=25 {
        assert_eq!(j.f.campanha.fala_bosque(), Some((Regresso, i)));
        assert_eq!(j.f.campanha.flag(208), i == 25);
        assert_eq!(j.f.campanha.prosperidade(), inicial + if i == 25 { 2 } else { 0 });
        match i {
            6 => cena("tyrannomon-volta", &mut q, &mut j, t),
            11 => cena("tyrannomon-mestre", &mut q, &mut j, t),
            24 => cena("tyrannomon-anuncio", &mut q, &mut j, t),
            _ => {}
        }
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.recrutou(8));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 2);
    j.pc.posicao = None;
    let mut q = abrir(234, (165., 330.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    esperar(&mut j,&mut s);
    assert_eq!(j.f.campanha.fala_vademon(),Some(0));
    cena("circulos-1", &mut q, &mut j, t);
    passo(&mut j,&mut s,OK);
    assert_eq!(j.f.campanha.fala_vademon(),Some(1));
    assert!(!j.f.campanha.flag(118));
    passo(&mut j,&mut s,OK);
    assert!(j.f.campanha.flag(118));
    assert_eq!(j.modo,Modo::Atlas);
    let mut q = abrir(180, (656., 332.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    foto("mural", t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(matches!(j.pc.bosque, campanha::EventoBosque::Jornal(5)));
    j.atualizar(_tecla(0), 0.30, &mut s, m);
    assert_eq!(j.f.campanha.circulos(), None);
    for _ in 0..3 {
        j.atualizar(_tecla(ESQ), 1. / 30., &mut s, m)
    }
    assert!(matches!(j.pc.bosque, campanha::EventoBosque::Jornal(2)));
    assert!(!j.f.campanha.flag(152));
    foto("jornal-2", t, &j, &q);
    j.atualizar(_tecla(OK), 1. / 30., &mut s, m);
    assert!(matches!(j.pc.bosque, campanha::EventoBosque::JornalEscolha(2)));
    assert!(j.f.campanha.flag(152));
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.circulos(), Some(paisagem::CIRCULO_2));
    assert!(m.obter(paisagem::CIRCULO_2).is_some());
    let mut q = abrir(234, (292.299, 329.922));
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert!(j.fala.contains("mais círculos"));
    assert_eq!(j.f.campanha.fala_vademon(),Some(2));
    esperar(&mut j,&mut s);
    cena("circulos-2", &mut q, &mut j, t);
    assert!(!j.f.campanha.flag(154));
    passo(&mut j,&mut s,OK);
    assert!(j.f.campanha.flag(154));
    quadro(&mut q,&mut j,t,0,0.05);
    assert_eq!(j.modo,Modo::Atlas);
    assert_eq!(q.p,(381.979,337.229));
    let mut q = abrir(180, (656., 332.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(matches!(j.pc.bosque, campanha::EventoBosque::Jornal(8)));
    assert!(!j.f.campanha.flag(153));
    j.atualizar(_tecla(0), 0.30, &mut s, m);
    assert!(j.f.campanha.flag(153));
    foto("jornal-8", t, &j, &q);
    fim(&mut j, &mut s);
    assert!(m.obter(paisagem::CIRCULO_3).is_some());
    let mut q = abrir(234, (165., 330.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    esperar(&mut j,&mut s);
    for i in 3..=21 {
        assert_eq!(j.f.campanha.fala_vademon(),Some(i));
        assert!(!j.f.campanha.flag(228));
        if i == 7 { cena("circulos-3", &mut q, &mut j, t); }
        passo(&mut j,&mut s,OK);
    }
    assert_eq!(j.modo,Modo::Atlas);
    quadro(&mut q,&mut j,t,0,0.05);
    assert_eq!(q.p,(189.063,317.839));
    assert_eq!(j.f.campanha.fala_vademon(),None);
    assert!(j.f.campanha.recrutou(28));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 5);
}

#[test]
fn percurso_bosque_antigo() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-bosque-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    bosque_antigo(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_BOSQUE").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for nome in [
        "guarda-bosque", "tyrannomon-duelo", "tempo-lento", "brachiomon",
        "tyrannomon-portao", "tempo-acelerado", "saberdramon-duelo",
        "escolha-meteorito", "meteormon-exame", "meteormon-voz", "meteormon-duelo",
        "tyrannomon-volta", "tyrannomon-mestre", "tyrannomon-anuncio",
        "circulos-1", "mural", "jornal-2", "circulos-2", "jornal-8", "circulos-3",
    ] {
        fs::remove_file(dst.join(format!("classico-{nome}.png"))).unwrap();
    }
    fs::remove_dir(&dst).unwrap();
}
