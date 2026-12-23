// Pontos de prova da grade física. Não se escreve nos arquivos do jogador.
fn cidade_fatorial(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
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
    let (tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);

    let falar = |area, p, j: &mut Jogo, t: &mut Tela, s: &mut Som, nome: &str| {
        let mut q = abrir(area, p);
        quadro(&mut q, j, t, 0, 0.3);
        if j.modo == Modo::Atlas {
            quadro(&mut q, j, t, OK, 0.04)
        }
        assert_eq!(j.modo, Modo::Conversa, "{area} {:?}", q.p);
        if !nome.is_empty() {
            for _ in 0..600 {
                if j.pc.cena_fabrica.is_none() { break; }
                j.atualizar(tecla(0), 1. / 30., s, m);
            }
            assert!(j.pc.cena_fabrica.is_none());
            quadro(&mut q, j, t, 0, 0.);
            foto(nome, t, j, &q)
        }
        fim(j, s);
        q
    };
    // As máquinas paradas não devem deixar partículas residuais.
    for id in [157, 160, 220] {
        let cam = crate::paisagem::Camera {
            x: 0.,
            y: 0.,
            zoom: 1.,
        };
        let antes = t.px.clone();
        let z = t.z.clone();
        crate::passeio::maquinas_fabrica(t, &cam, id, 0.16, true);
        assert!(antes != t.px);
        assert!(z == t.z);
        t.px.clone_from(&antes);
        if id != 157 {
            crate::passeio::maquinas_fabrica(t, &cam, id, 0.16, false);
            assert!(antes == t.px);
        }
    }
    let mut q = abrir(220, (693., 361.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert!(j.fala.contains("isso"));
    fim(&mut j, &mut s);
    quadro(&mut q, &mut j, t, 0, 0.04); // aplicar a caminhada da entrada
    falar(220, (693., 361.), &mut j, t, &mut s, "numemon-doente");
    assert!(j.f.campanha.flag(342));
    falar(155, (381., 138.), &mut j, t, &mut s, "guardas");
    assert!(j.f.campanha.flag(347));
    falar(157, (237., 207.), &mut j, t, &mut s, "andromon");
    assert!(j.f.campanha.flag(343));
    falar(155, (381., 138.), &mut j, t, &mut s, "");
    assert!(j.f.campanha.dica_fabrica().unwrap_or("").contains("turno"));
    j.f.minutos = 720.;
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert!(j.f.campanha.fiscalizacao());
    let mut q = falar(155, (527., 153.), &mut j, t, &mut s, "turno");
    cruzar(&mut q, &mut j, t, 161);
    let mut q = abrir(158, (376., 100.));
    cruzar(&mut q, &mut j, t, 162);
    let mut q = abrir(162, (342., 494.));
    cruzar(&mut q, &mut j, t, 158);
    let mut q = abrir(158, (101., 275.));
    cruzar(&mut q, &mut j, t, 160);
    let mut q = falar(160, (323., 389.), &mut j, t, &mut s, "giromon");
    luta(&mut q, &mut j, t, &mut s, 161, 5700, 3500, "giromon-duelo");
    assert_eq!(j.f.campanha.prosperidade(), 0);
    assert!(j.f.campanha.flag(344));
    quadro(&mut q, &mut j, t, 0, 0.04);
    let mut q = abrir(160, (605., 738.));
    cruzar(&mut q, &mut j, t, 158);
    falar(157, (237., 207.), &mut j, t, &mut s, "");
    assert!(j.f.campanha.flag(341));
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    let mut q = falar(220, (693., 361.), &mut j, t, &mut s, "numemon");
    luta(&mut q, &mut j, t, &mut s, 135, 200, 100, "numemon-duelo");
    assert_eq!(j.f.campanha.prosperidade(), 1);
    falar(157, (237., 207.), &mut j, t, &mut s, "");
    assert_eq!(j.f.campanha.computador(), 160);
    // Simular os quatro estabelecimentos para a mudança à praça TWNB13.
    let mut v = serde_json::to_value(&j.f.campanha).unwrap();
    let flags = v["flags"].as_array_mut().unwrap();
    for x in [231, 209, 236, 205] {
        flags.push(serde_json::json!(x));
    }
    j.f.campanha = serde_json::from_value(v).unwrap();
    j.f.campanha.campo(180, 0, 1);
    assert_eq!(j.f.campanha.computador(), 159);
    let antes = j.f.campanha.prosperidade();
    falar(157, (237., 207.), &mut j, t, &mut s, "andromon-dados");
    falar(157, (237., 207.), &mut j, t, &mut s, "");
    assert_eq!(j.f.campanha.prosperidade(), antes + 3);
    let mut q = abrir(158, (101., 275.));
    cruzar(&mut q, &mut j, t, 159);
    falar(159, (307., 286.), &mut j, t, &mut s, "giromon-restaurado");
    assert_eq!(j.f.campanha.prosperidade(), antes + 6);
    let mut q = abrir(159, (605., 738.));
    cruzar(&mut q, &mut j, t, 158);
    for (parceiro, valor, semente, botao, esperado, saldo) in [
        (5, 2000, 1, OK, 5, 2000),
        (13, 2000, 1, COMPARAR, 13, 2000),
        (13, 1999, 1, OK, 13, 1999),
        (13, 2000, 33, OK, 13, 0),
        (13, 2000, 100, OK, 27, 0),
        (13, 2000, 1, OK, 41, 0),
    ] {
        j.f.campanha =
            serde_json::from_value(serde_json::json!({"local":162,"sorte":semente})).unwrap();
        j.f.amigo = parceiro;
        j.f.dinheiro = valor;
        j.preparar(true);
        let mut q = abrir(162, (158., 86.));
        quadro(&mut q, &mut j, t, 0, 0.3);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert!(j.fala.contains("2.000"), "{}", j.fala);
        j.atualizar(tecla(OK), 1. / 30., &mut s, m);
        if parceiro == 13 {
            j.atualizar(tecla(botao), 1. / 30., &mut s, m);
        }
        if j.modo == Modo::Conversa {
            fim(&mut j, &mut s)
        }
        assert_eq!((j.f.amigo, j.f.dinheiro), (esperado, saldo));
    }
}
