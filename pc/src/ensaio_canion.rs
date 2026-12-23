// Pontos de prova da grade física. Não se escreve nos arquivos do jogador.
fn grande_canion(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use campanha::CenaCanion::{
        Atracar, Bando, CabineOgro, CaisVila, Chao, ConviteMar, Desembarque, Elevador, Formacao,
        Fortaleza, Guarda, Ninho, NovaFortaleza, Perigo, Ponte, Queda, Resgate, RumorBando,
        RumorPonte, Sentinela, Shellmon, Tremor, VoltaMar, Voz,
    };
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
    let (tecla, abrir, quadro, foto, fim, _luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);

    j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[203,231,209,246,204],"sorte":38458}))
            .unwrap();
    let inicial = j.f.campanha.prosperidade();
    assert_eq!(inicial, 6);
    let esperar = |j: &mut Jogo, s: &mut Som| {
        // As marchas também bloqueiam a primeira página e a saída da última.
        for _ in 0..1800 {
            if j.modo != Modo::Conversa || j.pc.cena_canion.is_none() {
                return;
            }
            j.atualizar(tecla(0), 1. / 30., s, m);
        }
        panic!(
            "Pausa do Cânion em {:?}, {}",
            j.f.campanha.fala_canion(),
            j.fala
        );
    };
    let avancar = |j: &mut Jogo, s: &mut Som, b| {
        assert_eq!(j.modo, Modo::Conversa);
        assert!(j.pc.cena_canion.is_none());
        j.atualizar(tecla(b), 1. / 30., s, m);
        esperar(j, s);
    };
    let pagina = |j: &Jogo, cena, i| {
        assert_eq!(j.modo, Modo::Conversa);
        assert_eq!(j.f.campanha.fala_canion(), Some((cena, i)), "{}", j.fala);
    };
    let inicio = |a, p, j: &mut Jogo, t: &mut Tela, s: &mut Som| {
        let mut q = abrir(a, p);
        j.pc.posicao = Some((a, q.p));
        j.explorando = Some(a);
        quadro(&mut q, j, t, 0, 0.3);
        if j.modo == Modo::Atlas {
            quadro(&mut q, j, t, OK, 0.04)
        }
        assert_eq!(j.modo, Modo::Conversa, "{a} {:?} {}", q.p, j.fala);
        esperar(j, s);
        q
    };
    let cena = |nome: &str, q: &mut Passeio, j: &mut Jogo, t: &mut Tela| {
        assert_eq!(j.modo, Modo::Conversa);
        quadro(q, j, t, 0, 0.);
        foto(nome, t, j, q);
    };
    // Enquanto o roteiro está em movimento, manter as mãos fora dos
    // controles. Os tempos das amostras são ciclos de 20 Hz do DG.SCN.
    let animar = |q: &mut Passeio,
                  j: &mut Jogo,
                  t: &mut Tela,
                  s: &mut Som,
                  amostras: &[(u32, &str)],
                  pendente: u16| {
        assert_eq!(j.modo, Modo::Conversa);
        assert!(j.pc.cena_canion.is_none());
        j.atualizar(tecla(OK), 1. / 30., s, m);
        let mut n = 0u32;
        let mut capturas = 0;
        while j.modo == Modo::Conversa && j.pc.cena_canion.is_some() {
            assert!(
                n < 1800,
                "movimento em {:?} não terminou",
                j.f.campanha.fala_canion()
            );
            assert!(!j.f.campanha.flag(pendente));
            assert!(j.f.campanha.travessia().is_none());
            for &(ciclo, nome) in amostras {
                if n == (ciclo * 3 + 1) / 2 {
                    cena(nome, q, j, t);
                    capturas += 1;
                }
            }
            j.atualizar(tecla(0), 1. / 30., s, m);
            n += 1;
        }
        assert_eq!(capturas, amostras.len(), "movimento de {n} quadros");
        n
    };
    let destino = |j: &mut Jogo, x, k| {
        assert_eq!(j.modo, Modo::Atlas);
        let y = j.f.campanha.travessia();
        assert_eq!(y, Some((x, k)), "{} / {}", j.autor, j.fala);
        assert!(ilha.area(x).unwrap().spawn(k).is_some(), "{x} entrada {k}");
        assert!(j.f.campanha.travessia().is_none())
    };
    let duelo = |q: &mut Passeio,
                 ids: &[(u32, i32)],
                 bits: i32,
                 j: &mut Jogo,
                 t: &mut Tela,
                 s: &mut Som,
                 nome: &str| {
        let a = q.id;
        let inimigos = j
            .luta
            .as_ref()
            .unwrap_or_else(|| panic!("Sem luta em {a}"))
            .oponentes();
        assert_eq!(
            inimigos.iter().map(|n| (n.id, n.max)).collect::<Vec<_>>(),
            ids
        );
        let saldo = j.f.dinheiro;
        let mut capturou = false;
        for i in 0..10000 {
            let b = if capturou && j.luta.as_ref().unwrap().aceita_comando_final()
            {
                if i % 2 == 0 {
                    ESPECIAL
                } else {
                    EXTRA
                }
            } else {
                0
            };
            j.atualizar(tecla(b), 1. / 30., s, m);
            let l = j.luta.as_ref().unwrap();
            if !capturou
                && (if ids.len() == 1 && ids[0].1 > 1100 {
                    l.fase == 1 && l.tempo >= 0.44
                } else {
                    i == 7
                })
            {
                quadro(q, j, t, 0, 0.04);
                foto(nome, t, j, q);
                capturou = true;
            }
            if j.luta.as_ref().unwrap().fase >= 3 {
                break;
            }
        }
        assert!(capturou);
        assert_eq!(
            j.luta.as_ref().unwrap().fase,
            3,
            "luta {a}, {} PV, {} PM, rivais {:?}",
            j.f.pv,
            j.f.pm,
            j.luta
                .as_ref()
                .unwrap()
                .oponentes()
                .iter()
                .map(|r| r.pv)
                .collect::<Vec<_>>()
        );
        assert_eq!(j.f.dinheiro - saldo, bits);
        j.atualizar(tecla(OK), 1. / 30., s, m);
        assert!(j.luta.is_none());
        quadro(q, j, t, 0, 0.05);
        esperar(j, s);
    };
    let mut bloqueio = abrir(71, (462., 159.));
    quadro(&mut bloqueio, &mut j, t, 0, 0.3);
    quadro(&mut bloqueio, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("trancada"));
    fim(&mut j, &mut s);

    // Antes da emboscada, enfrentar o vigia não abre o portão. Na
    // primeira visita recusar, sair do mapa e voltar para aceitar.
    let mut q = inicio(40, (365., 386.), &mut j, t, &mut s);
    assert!(!j.f.campanha.flag(198) && j.f.campanha.flag(199));
    for i in 4..=9 {
        pagina(&j, Guarda, i);
        if i == 9 {
            cena("guarda-desafio", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, if i == 9 { COMPARAR } else { OK });
    }
    pagina(&j, Guarda, 10);
    avancar(&mut j, &mut s, OK);
    assert!(j.luta.is_none() && !j.f.campanha.flag(200));
    assert!(j.f.campanha.travessia().is_none());
    let mut q = abrir(41, ilha.area(41).unwrap().spawn(0).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.30);
    let mut q = inicio(40, (365., 386.), &mut j, t, &mut s);
    for i in 7..=9 {
        pagina(&j, Guarda, i);
        avancar(&mut j, &mut s, OK);
    }
    duelo(&mut q, &[(3, 900)], 300, &mut j, t, &mut s, "guarda-duelo");
    for i in 11..=16 {
        pagina(&j, Guarda, i);
        if i == 13 {
            cena("guarda-portao", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.portao_ogro(40) && !j.f.campanha.flag(200));
    assert!(j.f.campanha.travessia().is_none());
    assert_eq!(j.f.campanha.prosperidade(), inicial);
    // A mesma faixa antes e depois do aviso. O terceiro texto da ponte
    // ainda não autoriza a porta para GCAN09 até receber a confirmação.
    let mut q = inicio(36, (383., 155.), &mut j, t, &mut s);
    pagina(&j, Perigo(53), 0);
    cena("canion-perigo", &mut q, &mut j, t);
    avancar(&mut j, &mut s, OK);
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert!(!j.f.campanha.ponte_canion());
    let mut q = inicio(204, (214., 541.), &mut j, t, &mut s);
    for i in 0..2 {
        pagina(&j, RumorPonte, i);
        assert!(j.f.campanha.flag(124));
        if i == 1 {
            assert!(j.fala.contains("ponte"));
            cena("yuramon-ponte", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    let mut q = inicio(36, (383., 155.), &mut j, t, &mut s);
    for i in 0..3 {
        pagina(&j, Ponte, i);
        assert!(!j.f.campanha.ponte_canion());
        if i == 2 {
            cena("ponte-invisivel", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    assert!(j.f.campanha.ponte_canion());
    assert!(!j.f.campanha.flag(197));
    quadro(&mut q, &mut j, t, 0, 0.04);
    let mut q = inicio(204, (214., 541.), &mut j, t, &mut s);
    for i in 0..5 {
        pagina(&j, RumorBando, i);
        assert!(j.f.campanha.flag(197));
        if i == 1 {
            cena("yuramon-bando", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }

    // Entrar pelo norte impede a emboscada nesta visita.
    for pos in [(618., 244.), (619., 262.)] {
        let mut q = abrir(43, pos);
        quadro(&mut q, &mut j, t, 0, 0.3);
        assert!(j.f.campanha.flag(98));
        assert!(j.luta.is_none());
        assert_eq!(j.modo, Modo::Atlas);
    }
    let elevador = |a, p, j: &mut Jogo, t: &mut Tela, s: &mut Som| {
        let mut q = inicio(a, p, j, t, s);
        pagina(j, Elevador, 0);
        if !j.f.campanha.flag(155) {
            cena("canion-elevador-titulo", &mut q, j, t);
        }
        avancar(j, s, OK);
        pagina(j, Elevador, 1);
        q
    };
    // Antes da vitória, C na parada intermediária não desce.
    let _ = elevador(38, (341., 244.), &mut j, t, &mut s);
    avancar(&mut j, &mut s, COMPARAR);
    for i in 2..=3 {
        pagina(&j, Elevador, i);
        avancar(&mut j, &mut s, OK);
    }
    assert!(!j.f.campanha.flag(155));
    assert!(j.f.campanha.travessia().is_none());

    let mut q = inicio(43, (216., 144.), &mut j, t, &mut s);
    assert!(!j.f.campanha.flag(98));
    for i in 0..2 {
        pagina(&j, Tremor, i);
        assert!(j.f.campanha.flag(141) && j.f.campanha.flag(143));
        assert!(!j.f.campanha.flag(142));
        if i == 1 {
            cena("canion-tremor", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    quadro(&mut q, &mut j, t, 0, 0.04);
    // Entrar pela célula 51 sem passar pela 52 e guardar as duas
    // ocorrências distintas de Agumon na ordem da formação do roteiro.
    let mut q = inicio(43, (619., 262.), &mut j, t, &mut s);
    for i in 0..11 {
        pagina(&j, Bando, i);
        assert!(!j.f.campanha.flag(198));
        match i {
            2 => cena("canion-emboscada", &mut q, &mut j, t),
            5 => cena("canion-ameaca", &mut q, &mut j, t),
            _ => {}
        }
        avancar(&mut j, &mut s, OK);
    }
    duelo(
        &mut q,
        &[(154, 3600), (3, 900), (3, 900)],
        650,
        &mut j,
        t,
        &mut s,
        "ogremon-canion",
    );
    for i in 11..=12 {
        pagina(&j, Bando, i);
        assert!(!j.f.campanha.flag(198) && !j.f.campanha.flag(155));
        if i == 11 {
            cena("canion-ogremon-fuga", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    assert!(j.f.campanha.flag(198) && j.f.campanha.flag(155));
    assert_eq!(j.f.campanha.prosperidade(), inicial);
    quadro(&mut q, &mut j, t, 0, 0.04);

    // Sair da borda por 54 e pisar nela outra vez. Greymon não voa.
    assert!(j.f.campanha.flag(143));
    let mut q = abrir(43, (216., 198.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert!(!j.f.campanha.flag(143));
    let mut q = inicio(43, (216., 144.), &mut j, t, &mut s);
    for i in 0..2 {
        pagina(&j, Queda, i);
        assert!(j.f.campanha.flag(142));
        if i == 0 {
            cena("canion-desabamento", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    destino(&mut j, 42, 1);
    let pos = ilha.area(42).unwrap().spawn(1).unwrap();
    let mut q = inicio(42, pos, &mut j, t, &mut s);
    for i in 0..5 {
        pagina(&j, Chao(false), i);
        if i == 2 {
            cena("canion-fundo", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    assert_eq!(j.f.campanha.penhasco(), 128);
    assert_eq!(j.modo, Modo::Atlas);

    let mut q = elevador(38, (341., 244.), &mut j, t, &mut s);
    cena("elevador-canion", &mut q, &mut j, t);
    avancar(&mut j, &mut s, OK);
    destino(&mut j, 129, 0);
    let mut q = inicio(129, (197., 279.), &mut j, t, &mut s);
    for i in 0..3 {
        pagina(&j, Ninho, i);
        assert!(!j.f.campanha.flag(221));
        if i == 1 {
            cena("birdramon", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    duelo(
        &mut q,
        &[(143, 3700)],
        1000,
        &mut j,
        t,
        &mut s,
        "birdramon-duelo",
    );
    for i in 3..=16 {
        pagina(&j, Ninho, i);
        assert!(!j.f.campanha.recrutou(21));
        assert_eq!(j.f.campanha.prosperidade(), inicial);
        match i {
            3 => cena("birdramon-conversa", &mut q, &mut j, t),
            16 => cena("birdramon-anuncio", &mut q, &mut j, t),
            _ => {}
        }
        if i != 16 {
            avancar(&mut j, &mut s, OK);
        }
    }
    // Fechar o anúncio concede os pontos. O voo de 40 ciclos do roteiro
    // a 20 Hz precisa terminar antes de liberar uma única viagem.
    j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    assert!(j.f.campanha.recrutou(21));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 2);
    let mut passos = 0;
    while j.modo == Modo::Conversa && j.pc.cena_canion.is_some() {
        assert!(passos < 64);
        assert!(j.f.campanha.travessia().is_none());
        if passos == 30 {
            cena("birdramon-voo", &mut q, &mut j, t);
        }
        j.atualizar(tecla(0), 1. / 30., &mut s, m);
        passos += 1;
    }
    assert!((59..=61).contains(&passos), "voo em {passos} quadros");
    destino(&mut j, 204, 0);
    let pos = ilha.area(204).unwrap().spawn(0).unwrap();
    let mut q = abrir(204, pos);
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(q.p, pos);
    foto("birdramon-vila", t, &j, &q);

    let _ = elevador(38, (341., 244.), &mut j, t, &mut s);
    avancar(&mut j, &mut s, VOLTAR);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.travessia().is_none());
    let _ = elevador(38, (341., 244.), &mut j, t, &mut s);
    avancar(&mut j, &mut s, COMPARAR);
    destino(&mut j, 41, 2);
    let mut q = inicio(40, (365., 386.), &mut j, t, &mut s);
    assert!(j.f.campanha.flag(198) && j.f.campanha.flag(199));
    for i in 0..=3 {
        pagina(&j, Guarda, i);
        assert!(!j.f.campanha.flag(200));
        match i {
            0 => cena("guarda-ogro", &mut q, &mut j, t),
            2 => cena("guarda-rendicao", &mut q, &mut j, t),
            _ => {}
        }
        if i == 3 {
            animar(&mut q, &mut j, t, &mut s, &[(5, "guarda-fuga")], 200);
        } else {
            avancar(&mut j, &mut s, OK);
        }
    }
    assert!(j.luta.is_none() && j.f.campanha.flag(200));
    assert!(!j.f.campanha.portao_ogro(40));
    destino(&mut j, 45, 0);

    // Vigias normais, formação obrigatória e chefe são encontros distintos.
    let mut q = inicio(45, (176., 248.), &mut j, t, &mut s);
    pagina(&j, Sentinela, 0);
    cena("fortaleza-gabumon", &mut q, &mut j, t);
    avancar(&mut j, &mut s, OK);
    duelo(
        &mut q,
        &[(139, 1100)],
        100,
        &mut j,
        t,
        &mut s,
        "fortaleza-vigia",
    );
    assert_eq!(j.modo, Modo::Atlas);
    let mut q = inicio(47, (326., 169.), &mut j, t, &mut s);
    pagina(&j, Formacao(5), 0);
    cena("fortaleza-formacao", &mut q, &mut j, t);
    avancar(&mut j, &mut s, OK);
    duelo(
        &mut q,
        &[(3, 1100); 3],
        1200,
        &mut j,
        t,
        &mut s,
        "fortaleza-agumons",
    );
    assert_eq!(j.modo, Modo::Atlas);
    let mut q = inicio(48, (355., 356.), &mut j, t, &mut s);
    pagina(&j, Sentinela, 0);
    avancar(&mut j, &mut s, OK);
    duelo(
        &mut q,
        &[(3, 1100)],
        400,
        &mut j,
        t,
        &mut s,
        "fortaleza-sentinela",
    );
    assert_eq!(j.modo, Modo::Atlas);
    assert!(!j.f.campanha.flag(175) && !j.f.campanha.flag(176));

    let mut q = inicio(48, (168., 153.), &mut j, t, &mut s);
    for i in 0..=4 {
        pagina(&j, Fortaleza, i);
        match i {
            0 => cena("fortaleza-salao", &mut q, &mut j, t),
            3 => cena("fortaleza-chefe", &mut q, &mut j, t),
            _ => {}
        }
        avancar(&mut j, &mut s, OK);
    }
    duelo(
        &mut q,
        &[(154, 4000), (3, 1100), (3, 1100)],
        900,
        &mut j,
        t,
        &mut s,
        "ogremon-fortaleza",
    );
    for i in 5..=11 {
        pagina(&j, Fortaleza, i);
        assert!(!j.f.campanha.flag(175));
        assert_eq!(j.f.campanha.flag(176), i >= 10);
        match i {
            6 => {
                let n = animar(&mut q, &mut j, t, &mut s, &[(20, "fortaleza-fuga")], 175);
                assert!((116..=118).contains(&n), "fuga em {n} quadros");
            }
            7 => {
                let n = animar(
                    &mut q,
                    &mut j,
                    t,
                    &mut s,
                    &[
                        (26, "fortaleza-gesto"),
                        (50, "fortaleza-fumaca"),
                        (104, "fortaleza-clarao"),
                    ],
                    175,
                );
                assert!((187..=189).contains(&n), "fumaça em {n} quadros");
            }
            _ => {
                match i {
                    9 => cena("fortaleza-cabine", &mut q, &mut j, t),
                    11 => cena("fortaleza-porta", &mut q, &mut j, t),
                    _ => {}
                }
                avancar(&mut j, &mut s, OK);
            }
        }
    }
    assert!(j.f.campanha.flag(175) && j.f.campanha.flag(176));
    assert!(!j.f.campanha.recrutou(34));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 2);
    quadro(&mut q, &mut j, t, 0, 0.05);
    assert!(
        (q.p.0 - 420.293).hypot(q.p.1 - 118.659) < 0.25,
        "saída {:?}",
        q.p
    );
    let mut q = abrir(46, (243., 76.));
    cruzar(&mut q, &mut j, t, 130);
    assert_eq!(j.f.no_chao.len(), 4);
    let mut q = abrir(130, (141., 124.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto("tesouro-ogro", t, &j, &q);
    let antes = bolsa::quantidade(&j.f, 19);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(bolsa::quantidade(&j.f, 19), antes + 1);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert_eq!(j.f.no_chao.len(), 3);
    // A subida é automática ao pisar na zona 51. Recusar precisa tirar o
    // treinador da faixa, sem armar a variante alta antes do embarque.
    let mut q = inicio(48, (414., 82.), &mut j, t, &mut s);
    pagina(&j, CabineOgro, 1);
    cena("elevador-ogro", &mut q, &mut j, t);
    avancar(&mut j, &mut s, COMPARAR);
    assert_eq!(j.modo, Modo::Atlas);
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert_ne!(ilha.area(48).unwrap().celula(q.p.0, q.p.1), 51);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.travessia().is_none());
    assert!(!j.f.campanha.flag(180) && !j.f.campanha.flag(181));
    let _ = inicio(48, (414., 82.), &mut j, t, &mut s);
    pagina(&j, CabineOgro, 1);
    avancar(&mut j, &mut s, OK);
    destino(&mut j, 37, 3);
    let mut q = abrir(37, ilha.area(37).unwrap().spawn(3).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert!(j.f.campanha.flag(180) && !j.f.campanha.flag(181));
    assert_eq!(j.f.campanha.plataforma(), 39);
    let mut q = abrir(37, (512., 99.));
    cruzar(&mut q, &mut j, t, 39);
    let mut q = inicio(39, (430., 317.), &mut j, t, &mut s);
    pagina(&j, Sentinela, 0);
    cena("shellmon-passagem", &mut q, &mut j, t);
    avancar(&mut j, &mut s, OK);
    duelo(
        &mut q,
        &[(80, 1000)],
        300,
        &mut j,
        t,
        &mut s,
        "shellmon-goburimon",
    );
    assert_eq!(j.modo, Modo::Atlas);
    let mut q = inicio(39, (344., 137.), &mut j, t, &mut s);
    for i in 0..=10 {
        pagina(&j, Voz, i);
        assert!(!j.f.campanha.flag(182) && !j.f.campanha.flag(235));
        match i {
            0 => cena("shellmon-alto", &mut q, &mut j, t),
            6 => cena("shellmon-maquina", &mut q, &mut j, t),
            _ => {}
        }
        if i == 10 {
            let n = animar(&mut q, &mut j, t, &mut s, &[], 182);
            assert!((14..=16).contains(&n), "resposta em {n} quadros");
        } else {
            avancar(&mut j, &mut s, OK);
        }
    }
    assert!(j.f.campanha.flag(182) && !j.f.campanha.flag(235));
    assert_eq!(j.modo, Modo::Atlas);
    // Força o segundo sorteio de GCAN02, com um item a 34 px do painel.
    j.f.coleta = serde_json::from_value(serde_json::json!({"sorte":38})).unwrap();
    let mut q = inicio(37, (199., 152.), &mut j, t, &mut s);
    assert!(j.f.no_chao.iter().any(|q| q.area == 37 && q.item == 44));
    pagina(&j, CabineOgro, 0);
    avancar(&mut j, &mut s, OK);
    pagina(&j, CabineOgro, 1);
    cena("shellmon-descida", &mut q, &mut j, t);
    avancar(&mut j, &mut s, COMPARAR);
    assert!(j.f.campanha.travessia().is_none());
    assert!(j.f.campanha.flag(180) && !j.f.campanha.flag(181));
    let _ = inicio(37, (199., 152.), &mut j, t, &mut s);
    pagina(&j, CabineOgro, 0);
    avancar(&mut j, &mut s, OK);
    pagina(&j, CabineOgro, 1);
    avancar(&mut j, &mut s, OK);
    destino(&mut j, 48, 1);
    let mut q = abrir(48, ilha.area(48).unwrap().spawn(1).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert!(!j.f.campanha.flag(180) && j.f.campanha.flag(181));
    assert_eq!(j.f.campanha.plataforma(), 127);
    let _ = inicio(48, (414., 82.), &mut j, t, &mut s);
    pagina(&j, CabineOgro, 0);
    avancar(&mut j, &mut s, OK);
    pagina(&j, CabineOgro, 1);
    avancar(&mut j, &mut s, COMPARAR);
    assert!(j.f.campanha.travessia().is_none());
    assert_eq!(j.f.campanha.plataforma(), 127);

    // O acesso norte a partir de FRZL01 resolve agora a variante baixa.
    let mut q = abrir(88, (108., 404.));
    cruzar(&mut q, &mut j, t, 127);
    let mut q = inicio(127, (303., 106.), &mut j, t, &mut s);
    for i in 0..=11 {
        pagina(&j, Shellmon, i);
        assert!(!j.f.campanha.flag(235));
        assert_eq!(j.f.campanha.prosperidade(), inicial + 2);
        match i {
            0 => cena("shellmon", &mut q, &mut j, t),
            8 => cena("shellmon-convite", &mut q, &mut j, t),
            11 => cena("shellmon-anuncio", &mut q, &mut j, t),
            _ => {}
        }
        if i == 10 {
            let n = animar(&mut q, &mut j, t, &mut s, &[(40, "shellmon-corrida")], 235);
            assert!((119..=121).contains(&n), "despedida em {n} quadros");
        } else {
            avancar(&mut j, &mut s, OK);
        }
    }
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.recrutou(35));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 4);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(j.f.campanha.prosperidade(), inicial + 4);
    let mut q = inicio(180, (656., 332.), &mut j, t, &mut s);
    assert!(matches!(j.pc.bosque, campanha::EventoBosque::Jornal(_)));
    j.atualizar(tecla(0), 0.30, &mut s, m);
    cena("shellmon-jornal", &mut q, &mut j, t);
    fim(&mut j, &mut s);

    // Enseada de FRZL16. A missão fica disponível com 175. A recusa
    // conserva 352, inclusive ao serializar a ficha apenas em memória.
    // Segunda ficha de combate do ensaio isolado. Restaram apenas
    // 110 PM na primeira. O percurso contínuo compra e usa os discos.
    j.f.pm = j.f.criacao.atributos[1];
    let saldo_mar = j.f.dinheiro;
    let ovo = bolsa::quantidade(&j.f, 110);
    for f in [83, 150, 224, 352, 672] {
        assert!(!j.f.campanha.flag(f), "flag inicial {f}");
    }
    let mut q = inicio(135, (489., 573.), &mut j, t, &mut s);
    for i in 0..=11 {
        pagina(&j, ConviteMar, i);
        assert!(j.f.campanha.flag(352));
        match i {
            2 => cena("whamon", &mut q, &mut j, t),
            5 => assert!(j.fala.contains(j.f.parceiro.as_str())),
            11 => cena("whamon-pedido", &mut q, &mut j, t),
            _ => {}
        }
        avancar(&mut j, &mut s, if i == 11 { COMPARAR } else { OK });
    }
    pagina(&j, ConviteMar, 14);
    cena("whamon-recusa", &mut q, &mut j, t);
    avancar(&mut j, &mut s, OK);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.travessia().is_none());
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    assert!(j.f.campanha.flag(352));

    // 142/81 também oferece saída de emergência antes do resgate.
    // A segunda viagem deve repor o evento 60 sem repetir a apresentação.
    m.aguardar(paisagem::SUBMARINO);
    let voltar = |area: usize, botao: u32, nome: &str, j: &mut Jogo, s: &mut Som, t: &mut Tela| {
        let pos = match area {
            142 => (334., 209.),
            152 => (153., 375.),
            _ => unreachable!(),
        };
        let mut q = inicio(area, pos, j, t, s);
        pagina(j, VoltaMar, 0);
        if !nome.is_empty() {
            cena(nome, &mut q, j, t);
        }
        avancar(j, s, OK);
        pagina(j, VoltaMar, 1);
        avancar(j, s, botao);
        if botao == OK {
            destino(j, 204, 0);
            let mut vila = abrir(204, ilha.area(204).unwrap().spawn(0).unwrap());
            quadro(&mut vila, j, t, 0, 0.30);
            assert_eq!(vila.p, ilha.area(204).unwrap().spawn(0).unwrap());
        } else {
            assert_eq!(j.modo, Modo::Atlas);
            assert!(j.f.campanha.travessia().is_none());
            quadro(&mut q, j, t, 0, 0.04);
            assert_eq!(q.p, pos);
        }
    };
    for tentativa in 0..2 {
        let mut q = inicio(135, (489., 573.), &mut j, t, &mut s);
        for i in 12..=13 {
            pagina(&j, ConviteMar, i);
            avancar(&mut j, &mut s, OK);
        }
        pagina(&j, ConviteMar, 15);
        if tentativa == 0 {
            avancar(&mut j, &mut s, OK);
        } else {
            let n = animar(
                &mut q,
                &mut j,
                t,
                &mut s,
                &[(25, "whamon-embarque"), (90, "whamon-giro")],
                150,
            );
            assert!(n >= 153, "embarque em {n} quadros");
        }
        pagina(&j, ConviteMar, 16);
        if tentativa == 0 {
            avancar(&mut j, &mut s, OK);
        } else {
            cena("whamon-costas", &mut q, &mut j, t);
            let n = animar(&mut q, &mut j, t, &mut s, &[(30, "whamon-partida")], 150);
            assert!((89..=91).contains(&n), "partida em {n} quadros");
        }
        destino(&mut j, 142, 1);
        let mut q = abrir(142, ilha.area(142).unwrap().spawn(1).unwrap());
        j.pc.posicao = Some((142, q.p));
        j.explorando = Some(142);
        quadro(&mut q, &mut j, t, 0, 0.30);
        esperar(&mut j, &mut s);
        pagina(&j, Desembarque, 0);
        if tentativa == 1 {
            cena("whamon-desembarque", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
        quadro(&mut q, &mut j, t, 0, 0.04);
        assert_eq!(j.modo, Modo::Atlas);
        assert!(
            (q.p.0 - 482.050).hypot(q.p.1 - 235.672) < 0.25,
            "desembarque {:?}",
            q.p
        );
        assert!(j.f.campanha.submarino());
        assert!(!j.f.campanha.flag(150) && !j.f.campanha.flag(224));
        if tentativa == 0 {
            voltar(142, OK, "whamon-saida", &mut j, &mut s, t);
        } else {
            foto("submarino", t, &j, &q);
        }
        assert_eq!(j.f.dinheiro, saldo_mar);
    }

    // A posição aproximada do atalho do Atlas não cai sobre a única
    // célula 51. Validar o spawn do MAP acionado pela saída verdadeira.
    let mut q = abrir(142, (608., 244.));
    cruzar(&mut q, &mut j, t, 143);
    j.pc.posicao = Some((143, q.p));
    j.explorando = Some(143);
    assert_eq!(q.p, ilha.area(143).unwrap().spawn(0).unwrap());
    assert_eq!(ilha.area(143).unwrap().celula(q.p.0, q.p.1), 51);
    esperar(&mut j, &mut s);
    for i in 0..=15 {
        pagina(&j, NovaFortaleza, i);
        assert!(!j.f.campanha.flag(150) && !j.f.campanha.flag(224));
        if matches!(i, 5 | 13) {
            let mut ns = Vec::new();
            j.f.campanha.povoar_hora(143, 8, &mut ns);
            let mut ids: Vec<_> = ns.iter().map(|n| n.id).collect();
            ids.sort_unstable();
            if i == 5 {
                assert_eq!(ids, [139, 139, 154]);
                cena("whamon-bando", &mut q, &mut j, t);
            } else {
                assert_eq!(ids, [112, 139, 154]);
                for (id, x, y) in [(139, 312.115, 282.800), (112, 255.586, 230.305)] {
                    let (u, v) = ns.iter().find(|n| n.id == id).unwrap().p;
                    assert!((u - x).hypot(v - y) < 0.25, "ator {id} em ({u},{v})");
                }
                cena("whamon-guarda-costas", &mut q, &mut j, t);
            }
        }
        avancar(&mut j, &mut s, OK);
    }
    duelo(
        &mut q,
        &[(154, 4400), (139, 1800), (112, 4500)],
        3000,
        &mut j,
        t,
        &mut s,
        "ogremon-caverna",
    );
    assert_eq!(j.f.dinheiro, saldo_mar + 3000);
    for i in 16..=18 {
        pagina(&j, NovaFortaleza, i);
        assert!(!j.f.campanha.flag(150));
        if i == 18 {
            let mut ns = Vec::new();
            j.f.campanha.povoar_hora(143, 8, &mut ns);
            assert!(ns.is_empty());
            cena("whamon-perseguicao", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    assert!(j.f.campanha.flag(150) && !j.f.campanha.flag(224));
    destino(&mut j, 142, 0);
    let mut q = inicio(
        142,
        ilha.area(142).unwrap().spawn(0).unwrap(),
        &mut j,
        t,
        &mut s,
    );
    for i in 0..=21 {
        pagina(&j, Resgate, i);
        assert!(!j.f.campanha.flag(224));
        assert_eq!(j.f.campanha.prosperidade(), inicial + 4);
        assert_eq!(j.f.campanha.submarino(), i <= 9, "casco na fala {i}");
        match i {
            2 => {
                let n = animar(&mut q, &mut j, t, &mut s, &[(28, "whamon-bloqueio")], 224);
                assert!((96..=99).contains(&n), "bloqueio em {n} quadros");
            }
            9 => {
                cena("whamon-engano", &mut q, &mut j, t);
                let n = animar(
                    &mut q,
                    &mut j,
                    t,
                    &mut s,
                    &[(117, "submarino-ondas"), (194, "submarino-fuga")],
                    224,
                );
                assert!(n >= 310, "fuga em {n} quadros");
            }
            _ => {
                match i {
                    4 => cena("whamon-resgate", &mut q, &mut j, t),
                    11 => cena("whamon-caverna", &mut q, &mut j, t),
                    16 => cena("whamon-convite", &mut q, &mut j, t),
                    21 => cena("whamon-anuncio", &mut q, &mut j, t),
                    _ => {}
                }
                avancar(&mut j, &mut s, OK);
            }
        }
    }
    destino(&mut j, 135, 0);
    assert!(j.f.campanha.recrutou(24) && j.f.campanha.flag(224));
    assert!(!j.f.campanha.recrutou(34));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 6);
    assert!(!j.f.campanha.flag(672));
    assert_eq!(bolsa::quantidade(&j.f, 110), ovo);
    let mut q = abrir(135, ilha.area(135).unwrap().spawn(0).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(j.modo, Modo::Atlas);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();

    // O cais de TWNA é uma passagem automática. A abertura só aparece
    // na primeira visita, ainda que o jogador decida ficar na cidade.
    let cais = |j: &mut Jogo, s: &mut Som, t: &mut Tela, primeira: bool| {
        let mut q = abrir(204, (606., 250.));
        j.pc.posicao = Some((204, q.p));
        j.explorando = Some(204);
        quadro(&mut q, j, t, 0, 0.30);
        esperar(j, s);
        if primeira {
            for i in 0..3 {
                pagina(j, CaisVila, i);
                assert!(j.f.campanha.flag(83));
                if i == 0 {
                    cena("whamon-vila", &mut q, j, t);
                }
                avancar(j, s, OK);
            }
        }
        pagina(j, CaisVila, 3);
        avancar(j, s, OK);
        pagina(j, CaisVila, 4);
        q
    };
    assert!(!j.f.campanha.flag(83));
    let mut q = cais(&mut j, &mut s, t, true);
    cena("whamon-rotas", &mut q, &mut j, t);
    avancar(&mut j, &mut s, VOLTAR);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.travessia().is_none());
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert!(
        (q.p.0 - 572.123).hypot(q.p.1 - 257.492) < 0.25,
        "recuo {:?}",
        q.p
    );
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert_eq!(j.modo, Modo::Atlas);
    foto("whamon-recuo", t, &j, &q);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    assert!(j.f.campanha.flag(83));

    let _ = cais(&mut j, &mut s, t, false);
    avancar(&mut j, &mut s, OK);
    destino(&mut j, 152, 1);
    let mut q = abrir(152, ilha.area(152).unwrap().spawn(1).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(j.modo, Modo::Atlas);
    foto("whamon-fatorial", t, &j, &q);
    voltar(152, COMPARAR, "whamon-porto", &mut j, &mut s, t);
    voltar(152, OK, "", &mut j, &mut s, t);
    assert_eq!(j.f.dinheiro, saldo_mar + 3000);

    let _ = cais(&mut j, &mut s, t, false);
    avancar(&mut j, &mut s, COMPARAR);
    destino(&mut j, 142, 2);
    let mut q = abrir(142, ilha.area(142).unwrap().spawn(2).unwrap());
    j.pc.posicao = Some((142, q.p));
    j.explorando = Some(142);
    quadro(&mut q, &mut j, t, 0, 0.30);
    pagina(&j, Atracar, 0);
    esperar(&mut j, &mut s);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(!j.f.campanha.submarino());
    assert!(j.f.campanha.travessia().is_none());
    quadro(&mut q, &mut j, t, 0, 0.04);
    foto("whamon-atracar", t, &j, &q);
    voltar(142, VOLTAR, "whamon-volta", &mut j, &mut s, t);

    // O presente permanece no fundo da caverna. Coletá-lo uma vez,
    // recarregar apenas na memória e voltar ao local não deve duplicá-lo.
    let mut q = abrir(142, (608., 244.));
    cruzar(&mut q, &mut j, t, 143);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.luta.is_none());
    let mut q = abrir(143, (486., 154.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(j.f.no_chao.iter().filter(|q| q.item == 110).count(), 1);
    foto("whamon-bau", t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.f.campanha.flag(672));
    assert_eq!(bolsa::quantidade(&j.f, 110), ovo + 1);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert!(!j.f.no_chao.iter().any(|q| q.item == 110));
    let mut q = abrir(143, (13., 189.));
    cruzar(&mut q, &mut j, t, 142);
    assert_eq!(j.modo, Modo::Atlas);
    voltar(142, OK, "", &mut j, &mut s, t);
    assert_eq!(j.f.dinheiro, saldo_mar + 3000);
    assert_eq!(j.f.campanha.prosperidade(), inicial + 6);
    assert_eq!(bolsa::quantidade(&j.f, 110), ovo + 1);
    // Sem 234 a passagem do monte recua o treinador. A entrada pela
    // floresta, por outro lado, leva à galeria a pé.
    use campanha::CenaCanion::{Jornalista, Patrulha, Pressentimento, Tunel, Vencido};
    assert!(j.f.campanha.perseguicao_tunel());
    let mut q = inicio(23, (638., 468.), &mut j, t, &mut s);
    pagina(&j, Pressentimento, 0);
    cena("ogremon-pressentimento", &mut q, &mut j, t);
    let n = animar(&mut q, &mut j, t, &mut s, &[], 234);
    assert!((7..=9).contains(&n), "pausa de {n} quadros na entrada");
    pagina(&j, Pressentimento, 1);
    avancar(&mut j, &mut s, OK);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.travessia().is_none());
    quadro(&mut q, &mut j, t, 0, 0.05);
    assert!(
        (q.p.0 - 579.956).hypot(q.p.1 - 451.233) < 1.,
        "recuo {:?}",
        q.p
    );
    assert_eq!(ilha.area(23).unwrap().celula(q.p.0, q.p.1), 0);

    let mut q = abrir(7, (137.3, 343.));
    cruzar(&mut q, &mut j, t, 24);
    assert_eq!(q.p, ilha.area(24).unwrap().spawn(0).unwrap());
    let mut q = abrir(24, (246., 494.));
    cruzar(&mut q, &mut j, t, 25);
    j.pc.posicao = Some((25, q.p));
    j.explorando = Some(25);
    if ilha.area(25).unwrap().celula(q.p.0, q.p.1) != 51 {
        // A chegada em rotas.bin fica oito pixels acima da faixa 51.
        let dt = (278. - q.p.1) / (112. * 0.8);
        assert!((0.0..0.2).contains(&dt));
        quadro(&mut q, &mut j, t, BAIXO | CORRER, dt);
    }
    esperar(&mut j, &mut s);
    for i in 0..=5 {
        pagina(&j, Tunel, i);
        assert!(!j.f.campanha.flag(234));
        assert_eq!(j.f.campanha.prosperidade(), inicial + 6);
        match i {
            0 => cena("ogremon-bloqueio", &mut q, &mut j, t),
            4 => cena("ogremon-revanche", &mut q, &mut j, t),
            _ => {}
        }
        avancar(&mut j, &mut s, OK);
    }
    duelo(
        &mut q,
        &[(3, 500), (3, 500), (154, 3600)],
        450,
        &mut j,
        t,
        &mut s,
        "ogremon-tunel",
    );
    let saldo = j.f.dinheiro;
    for i in 6..=21 {
        pagina(&j, Tunel, i);
        assert!(!j.f.campanha.flag(234));
        assert_eq!(j.f.campanha.prosperidade(), inicial + 6);
        if matches!(i, 6 | 19 | 21) {
            let mut ns = Vec::new();
            j.f.campanha.povoar_hora(25, 8, &mut ns);
            assert_eq!(ns.iter().filter(|n| n.id == 3).count(), 2);
            assert_eq!(
                ns.iter().filter(|n| n.id == 154).count(),
                usize::from(i < 21)
            );
        }
        match i {
            6 => cena("ogremon-caidos", &mut q, &mut j, t),
            10 => cena("ogremon-confissao", &mut q, &mut j, t),
            13 => cena("ogremon-convite", &mut q, &mut j, t),
            19 => cena("ogremon-promessa", &mut q, &mut j, t),
            21 => cena("ogremon-anuncio", &mut q, &mut j, t),
            _ => {}
        }
        if i == 20 {
            let n = animar(&mut q, &mut j, t, &mut s, &[(16, "ogremon-partida")], 234);
            assert!((40..=42).contains(&n), "corrida de Ogremon em {n} quadros");
        } else {
            avancar(&mut j, &mut s, OK);
        }
    }
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.f.campanha.flag(234) && j.f.campanha.recrutou(34));
    assert_eq!(j.f.campanha.prosperidade(), inicial + 8);
    assert!(!j.f.campanha.perseguicao_tunel());
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert!(j.f.campanha.ogremon_caidos());
    assert!(
        (q.p.0 - 460.717).hypot(q.p.1 - 358.052) < 0.25,
        "retomada {:?}",
        q.p
    );
    let mut ns = Vec::new();
    j.f.campanha.povoar_hora(25, 8, &mut ns);
    assert_eq!(ns.len(), 2);
    assert!(ns.iter().all(|n| n.id == 3 && !n.combate));

    // A conversa alcança um pouco além dos 44 px do recolhimento de
    // objetos. Passar por cima sem gastar o X dos guardas nas curas.
    quadro(&mut q, &mut j, t, DIR | CORRER, 2. / 112.);
    quadro(&mut q, &mut j, t, CIMA | CORRER, 39. / (112. * 0.8));
    for (evento, nome) in [(10, "ogremon-direita"), (9, "ogremon-esquerda")] {
        if evento == 9 {
            quadro(&mut q, &mut j, t, ESQ | CORRER, 32. / 112.);
        }
        j.pc.posicao = Some((25, q.p));
        quadro(&mut q, &mut j, t, OK, 0.04);
        esperar(&mut j, &mut s);
        pagina(&j, Vencido(evento), 0);
        cena(nome, &mut q, &mut j, t);
        avancar(&mut j, &mut s, OK);
        assert_eq!(j.modo, Modo::Atlas);
        assert!(j.luta.is_none() && j.f.campanha.ogremon_caidos());
    }
    let mut q = abrir(25, (430., 229.));
    cruzar(&mut q, &mut j, t, 24);
    assert!(!j.f.campanha.ogremon_caidos());
    let mut q = abrir(25, (429., 278.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(j.luta.is_none() && !j.f.campanha.ogremon_caidos());
    assert_eq!(j.f.dinheiro, saldo);
    assert_eq!(j.f.campanha.prosperidade(), inicial + 8);

    // Ficha descartável da praça com vagas para os dois moradores.
    // O encontro na mina já concedeu 234 e a edição do jornal já se
    // tornou possível com Shellmon. 78 ainda não foi acionada.
    j.f.campanha = serde_json::from_value(serde_json::json!({
        "flags":[150, 234, 235], "sorte":1
    }))
    .unwrap();
    let pontos = j.f.campanha.prosperidade();
    assert!(j.f.campanha.recrutou(34));
    let mut q = inicio(180, (425., 465.), &mut j, t, &mut s);
    for i in 0..=1 {
        pagina(&j, Patrulha, i);
        if i == 0 {
            assert!(j.fala.contains(j.f.jogador.as_str()));
            cena("ogremon-patrulha", &mut q, &mut j, t);
        }
        avancar(&mut j, &mut s, OK);
    }
    assert_eq!(j.modo, Modo::Atlas);

    // Na mesma visita, a primeira edição do jornal e a patrulha cabem
    // nas três vagas. A apresentação não deve se repetir ao apertar X.
    assert!(!j.f.campanha.flag(78));
    quadro(&mut q, &mut j, t, CIMA | CORRER, 86. / (112. * 0.8));
    quadro(&mut q, &mut j, t, DIR | CORRER, 206. / 112.);
    for paginas in [0..=2, 3..=3] {
        j.pc.posicao = Some((180, q.p));
        quadro(&mut q, &mut j, t, OK, 0.04);
        esperar(&mut j, &mut s);
        for i in paginas {
            pagina(&j, Jornalista, i);
            if i == 0 {
                cena("ogremon-jornal", &mut q, &mut j, t);
            }
            avancar(&mut j, &mut s, OK);
        }
        assert!(j.f.campanha.flag(78));
        assert_eq!(j.modo, Modo::Atlas);
    }
    assert_eq!(j.f.campanha.prosperidade(), pontos);
    assert_eq!(j.f.dinheiro, saldo);
}

#[test]
fn percurso_canion() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-canion-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    grande_canion(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    let manter = std::env::var_os("DW_PREVIA_CANION").is_some();
    for nome in [
        "canion-perigo",
        "yuramon-ponte",
        "ponte-invisivel",
        "yuramon-bando",
        "canion-elevador-titulo",
        "canion-tremor",
        "canion-emboscada",
        "canion-ameaca",
        "ogremon-canion",
        "canion-ogremon-fuga",
        "canion-desabamento",
        "canion-fundo",
        "elevador-canion",
        "birdramon",
        "birdramon-duelo",
        "birdramon-conversa",
        "birdramon-anuncio",
        "birdramon-voo",
        "birdramon-vila",
        "guarda-desafio",
        "guarda-duelo",
        "guarda-portao",
        "guarda-ogro",
        "guarda-rendicao",
        "guarda-fuga",
        "fortaleza-gabumon",
        "fortaleza-vigia",
        "fortaleza-formacao",
        "fortaleza-agumons",
        "fortaleza-sentinela",
        "fortaleza-salao",
        "fortaleza-chefe",
        "ogremon-fortaleza",
        "fortaleza-fuga",
        "fortaleza-gesto",
        "fortaleza-fumaca",
        "fortaleza-clarao",
        "fortaleza-cabine",
        "fortaleza-porta",
        "tesouro-ogro",
        "elevador-ogro",
        "shellmon-passagem",
        "shellmon-goburimon",
        "shellmon-alto",
        "shellmon-maquina",
        "shellmon-descida",
        "shellmon",
        "shellmon-convite",
        "shellmon-corrida",
        "shellmon-anuncio",
        "shellmon-jornal",
        "whamon",
        "whamon-pedido",
        "whamon-recusa",
        "whamon-embarque",
        "whamon-giro",
        "whamon-costas",
        "whamon-partida",
        "whamon-desembarque",
        "whamon-saida",
        "submarino",
        "whamon-bando",
        "whamon-guarda-costas",
        "ogremon-caverna",
        "whamon-perseguicao",
        "whamon-bloqueio",
        "whamon-engano",
        "submarino-ondas",
        "submarino-fuga",
        "whamon-resgate",
        "whamon-caverna",
        "whamon-convite",
        "whamon-anuncio",
        "whamon-vila",
        "whamon-rotas",
        "whamon-recuo",
        "whamon-fatorial",
        "whamon-porto",
        "whamon-atracar",
        "whamon-volta",
        "whamon-bau",
        "ogremon-pressentimento",
        "ogremon-bloqueio",
        "ogremon-revanche",
        "ogremon-tunel",
        "ogremon-caidos",
        "ogremon-confissao",
        "ogremon-convite",
        "ogremon-promessa",
        "ogremon-anuncio",
        "ogremon-partida",
        "ogremon-direita",
        "ogremon-esquerda",
        "ogremon-patrulha",
        "ogremon-jornal",
    ] {
        let arquivo = dst.join(format!("classico-{nome}.png"));
        assert!(arquivo.is_file(), "captura {nome} ausente");
        if !manter {
            fs::remove_file(arquivo).unwrap();
        }
    }
    if manter {
        println!("Capturas em {}", dst.display());
    } else {
        fs::remove_dir(&dst).unwrap();
    }
}
