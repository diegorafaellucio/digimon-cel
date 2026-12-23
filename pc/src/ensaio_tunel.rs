// Pontos de prova da grade física. Não se escreve nos arquivos do jogador.
fn escavacao(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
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
    j.f.criacao.atributos = [5800, 6200, 700, 670, 580, 550];
    j.f.pv = 5800;
    j.f.max = 5800;
    j.f.pm = 6200;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    let (tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let mut q = abrir(25, (478., 610.));
    cruzar(&mut q, &mut j, t, 26);
    let mut q = abrir(26, (118., 302.));
    cruzar(&mut q, &mut j, t, 25);
    let mut q = abrir(27, (336., 299.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    foto("drimogemon-calor", t, &j, &q);
    fim(&mut j, &mut s);
    luta(
        &mut q,
        &mut j,
        t,
        &mut s,
        158,
        1200,
        100,
        "drimogemon-duelo",
    );
    assert_eq!(j.f.campanha.prosperidade(), 0);
    let mut q = abrir(28, (743., 204.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    fim(&mut j, &mut s);
    m.aguardar(paisagem::CAIXA_TERRA);
    assert!(m.obter(paisagem::CAIXA_TERRA).is_some());
    let mut q = abrir(28, (678., 249.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto("transporte", t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    fim(&mut j, &mut s);
    assert!(j.f.campanha.carregando());
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    let mut q = abrir(25, (377., 375.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Goburimon");
    assert!(j.luta.is_none());
    foto("goburimon", t, &j, &q);
    fim(&mut j, &mut s);
    let mut q = abrir(24, (471., 180.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    fim(&mut j, &mut s);
    let antes = j.f.criacao.atributos;
    let mut q = abrir(28, (743., 204.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    foto("pagamento", t, &j, &q);
    fim(&mut j, &mut s);
    assert!(!j.f.campanha.carregando());
    assert_eq!(j.f.dinheiro, 600);
    for (i, ganho) in [(0, 50), (2, 5), (3, 5)] {
        assert_eq!(j.f.criacao.atributos[i], antes[i] + ganho)
    }
    j.f.dia += 5;
    let mut q = abrir(28, (713., 93.));
    cruzar(&mut q, &mut j, t, 29);
    m.aguardar(paisagem::ROCHA_FECHADA);
    assert!(m.obter(paisagem::ROCHA_FECHADA).is_some());
    let mut q = abrir(29, (168., 175.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto("rocha", t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    for _ in 0..6 {
        j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    }
    for i in 0..296 {
        assert!(j.pc.obra.em_movimento());
        assert!(!j.f.campanha.rocha_removida());
        if matches!(i, 0 | 64 | 76 | 151 | 222 | 246 | 260) {
            quadro(&mut q, &mut j, t, 0, 0.);
            foto(&format!("pedra-{i}"), t, &j, &q);
        }
        j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    }
    assert!(!j.pc.obra.em_movimento());
    assert_eq!(j.pc.obra.pedra(), Some(122));
    fim(&mut j, &mut s);
    assert!(j.f.campanha.rocha_removida());
    quadro(&mut q, &mut j, t, 0, 0.06);
    foto("rocha-livre", t, &j, &q);
    assert_eq!(j.f.campanha.travessia(), Some((30, 0)));
    let mut q = abrir(30, ilha.area(30).unwrap().spawn(0).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.26);
    assert_eq!(q.id, 30);
    foto("chegada-lava", t, &j, &q);
    // A lava deve mudar sozinha sem mover a câmera nem o piso.
    let sup = m.obter(atlas::indice_malha("TUNN07").unwrap()).unwrap();
    let cam = paisagem::Camera::nova(sup, (524., 246.), 2.5);
    cam.pintar(sup, t);
    let z = t.z.clone();
    passeio::lava(t, &cam, 30, 0.);
    let quadro_inicial = t.px.clone();
    cam.pintar(sup, t);
    passeio::lava(t, &cam, 30, 1.2);
    assert!(
        t.px.iter()
            .zip(quadro_inicial)
            .filter(|(a, b)| **a != *b)
            .count()
            > 1000
    );
    assert!(t.z == z);
    let mut q = abrir(30, (632., 129.));
    cruzar(&mut q, &mut j, t, 31);
    let mut q = abrir(31, (496., 202.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto("meramon", t, &j, &q);
    for _ in 0..5 {
        j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    }
    for i in 0..210 {
        assert!(campanha::pausa_meramon(&j));
        if matches!(i, 0 | 22 | 60 | 105 | 180) {
            quadro(&mut q, &mut j, t, 0, 0.);
            foto(&format!("meramon-grito-{i}"), t, &j, &q);
        }
        j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    }
    assert!(!campanha::pausa_meramon(&j));
    fim(&mut j, &mut s);
    luta(&mut q, &mut j, t, &mut s, 133, 2600, 2400, "meramon-duelo");
    assert_eq!(j.f.campanha.prosperidade(), 2);
    let mut q = abrir(31, (19., 312.));
    cruzar(&mut q, &mut j, t, 122);
    let atravessar = |de, para, j: &mut Jogo, t: &mut Tela| {
        let origem = ilha.area(de).unwrap();
        let s = origem.saidas.iter().find(|s| s.destino == para).unwrap();
        let mut q = abrir(de, (s.x, s.y));
        cruzar(&mut q, j, t, para);
    };
    atravessar(122, 124, &mut j, t);
    atravessar(124, 122, &mut j, t);
    let mut q = abrir(122, (220., 302.));
    cruzar(&mut q, &mut j, t, 123);
    for (de, para) in [(123, 33), (33, 125), (125, 33), (33, 123)] {
        atravessar(de, para, &mut j, t)
    }
    let mut q = abrir(123, (378., 495.));
    cruzar(&mut q, &mut j, t, 32);
    for d in [0, 2, 1] {
        // Sair de TUNN09 de verdade. Restaurar o cartão dentro do túnel
        // preserva a área e não executa o evento de entrada 32/254.
        if d > 0 {
            let mut volta = abrir(123, (378., 495.));
            quadro(&mut volta, &mut j, t, 0, 0.3);
        }
        j.f.dia += d;
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        let mut q = abrir(32, (98., 116.));
        quadro(&mut q, &mut j, t, 0, 0.3);
        quadro(&mut q, &mut j, t, OK, 0.04);
        if d == 1 {
            assert!(j.f.campanha.atalho_aberto());
            assert!(!j.f.campanha.recrutou(38));
            foto("atalho", t, &j, &q);
            for _ in 0..6 {
                j.atualizar(tecla(OK), 1. / 30., &mut s, m);
            }
            for i in 0..132 {
                assert!(j.pc.obra.em_movimento() && !j.f.campanha.recrutou(38));
                if matches!(i, 0 | 35 | 78 | 127) {
                    quadro(&mut q, &mut j, t, 0, 0.);
                    foto(&format!("drimogemon-saida-{i}"), t, &j, &q);
                }
                j.atualizar(tecla(OK), 1. / 30., &mut s, m);
            }
            assert!(!j.pc.obra.em_movimento() && !j.f.campanha.recrutou(38));
        }
        fim(&mut j, &mut s);
        assert_eq!(j.f.campanha.recrutou(38), d == 1)
    }
    assert_eq!(j.f.campanha.prosperidade(), 4);
    let mut q = abrir(32, (44., 113.));
    cruzar(&mut q, &mut j, t, 23);
    let mut norte = abrir(23, (670., 19.));
    cruzar(&mut norte, &mut j, t, 20);
    let mut q = abrir(23, (662., 471.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.modo, Modo::Conversa);
    foto("atalho-escolha", t, &j, &q);
    j.atualizar(tecla(COMPARAR), 1. / 30., &mut s, m);
    assert_eq!(j.modo, Modo::Atlas);
    let (id, entrada) = j.f.campanha.travessia().unwrap();
    assert_eq!((id, entrada), (32, 1));
    let mut q = abrir(id, ilha.area(id).unwrap().spawn(entrada).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert_eq!((q.id, q.p), (32, ilha.area(32).unwrap().spawn(1).unwrap()));

    // A vitória e o retorno de Drimogemon habilitam a loja ao norte.
    use crate::campanha::tesouros::Etapa;
    m.aguardar(crate::paisagem::VILA_TESOUROS);
    assert!(m.obter(crate::paisagem::VILA_TESOUROS).is_some());
    j.f.amigo = 3;
    j.f.parceiro = "Agumon".into();
    j.f.minutos = 600.;
    j.f.dinheiro = 6000;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    let vila = ilha.area(204).unwrap();
    let mut q = abrir(204, vila.projetar(54.5, 13.5));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto("loja-tesouros", t, &j, &q);
    cruzar(&mut q, &mut j, t, 209);
    let loja = ilha.area(209).unwrap();
    assert_eq!(q.p, loja.spawn(0).unwrap());
    let mut q = abrir(209, loja.projetar(50.5, 48.5));
    let falar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela| {
        quadro(q, j, t, 0, 0.3);
        assert_eq!(loja.celula(q.p.0, q.p.1), 81);
        quadro(q, j, t, OK, 0.04);
        assert_eq!(j.modo, Modo::Conversa);
    };
    let teclas = |j: &mut Jogo, s: &mut Som, ks: &[u32]| {
        for &k in ks {
            j.atualizar(tecla(k), 1. / 30., s, m)
        }
    };
    falar(&mut q, &mut j, t);
    assert_eq!(j.pc.tesouros, Etapa::BoasVindas);
    teclas(&mut j, &mut s, &[OK, OK, OK, OK, OK, OK, OK]);
    assert_eq!(j.pc.tesouros, Etapa::Repetir);
    teclas(&mut j, &mut s, &[OK, COMPARAR]);
    assert_eq!((j.modo, j.f.dinheiro), (Modo::Atlas, 6000));
    for (dias, saldo) in [(3, 5000), (10, 0)] {
        falar(&mut q, &mut j, t);
        assert_eq!(j.pc.tesouros, Etapa::Pedido);
        teclas(&mut j, &mut s, &[BAIXO, OK]);
        assert_eq!(j.pc.tesouros, Etapa::Planos);
        if dias == 3 {
            foto("planos-tesouros", t, &j, &q)
        } else {
            teclas(&mut j, &mut s, &[BAIXO])
        }
        teclas(&mut j, &mut s, &[OK, OK]);
        assert_eq!((j.modo, j.f.dinheiro), (Modo::Atlas, saldo));
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        j.f.dia += dias - 1;
        falar(&mut q, &mut j, t);
        assert!(j.fala.contains("amanhã"));
        fim(&mut j, &mut s);
        j.f.dia += 1;
        falar(&mut q, &mut j, t);
        assert_eq!(j.pc.tesouros, Etapa::Encontrou);
        teclas(&mut j, &mut s, &[OK]);
        assert_eq!(j.pc.tesouros, Etapa::Recebeu);
        assert_eq!(j.f.dinheiro, saldo);
        if dias == 10 {
            foto("premio-tesouros", t, &j, &q)
        }
        fim(&mut j, &mut s);
    }
    assert_eq!(j.f.campanha.prosperidade(), 4);
    let mut q = abrir(209, (11., 346.));
    cruzar(&mut q, &mut j, t, 204);
    assert!(q.p.0 > 410. && q.p.0 < 435. && q.p.1 > 90. && q.p.1 < 120.);
}

// A ficha isolada já tem Drimogemon. O resto é o percurso com as teclas do campo.
#[test]
fn atalho_tunel_entre_floresta_e_planicie() {
    let dir = Path::new("recursos");
    let mundo = Mundo::novo(dir);
    let atores = Atores::carregar(dir);
    let ilha = Ilha::nova(dir);
    let mut t = Tela::nova();
    let mut som = Som::silencioso();
    let mut j = Jogo::novo(dir, Default::default());
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.amigo = 5;
    j.f.minutos = 540.;
    j.f.campanha = serde_json::from_value(serde_json::json!({
        "flags": [203, 140, 120, 209, 353, 126, 238],
        "sorte": 784
    }))
    .unwrap();
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    assert!(j.f.campanha.atalho_aberto() && j.f.campanha.recrutou(38));
    let tecla = |b| Teclas {
        novas: b,
        pressionadas: b,
        ..Default::default()
    };
    let mut quadro = |q: &mut Passeio, j: &mut Jogo, b, dt| {
        assert_eq!(j.modo, Modo::Atlas, "{} / {}", j.autor, j.fala);
        j.pc.posicao = Some((q.id, q.p));
        j.explorando = Some(q.id);
        assert!(!q.quadro(dir, &mundo, &ilha, &mut t, &atores, j, tecla(b), dt));
        assert!(j.luta.is_none());
    };
    let entrada = |id, k| ilha.area(id).unwrap().spawn(k).expect("entrada do MAPHEAD");
    let mut q = Passeio::abrir(dir, &mundo, ilha.area(7).unwrap(), Some(entrada(7, 1))).unwrap();
    quadro(&mut q, &mut j, 0, 0.30);
    assert_eq!(q.p, entrada(7, 1));

    // C entra na mina. Voltar pelo corredor que acabamos de entrar e
    // pedir a travessia completa com X. Repetir a partir do outro lado.
    for (de, zona, escolha, para, k) in [
        (7, 53, COMPARAR, 24, 0),
        (7, 53, OK, 23, 2),
        (23, 51, COMPARAR, 32, 1),
        (23, 51, OK, 7, 1),
    ] {
        assert_eq!(q.id, de);
        let area = ilha.area(de).unwrap();
        assert_eq!(area.celula(q.p.0, q.p.1), 0);
        // As células com a pergunta ficam ANTES das saídas 111 e 112.
        // O retorno da ligação estática pode diferir alguns pixels do spawn.
        let (dir_mov, tempo) = if de == 7 {
            (CIMA, (q.p.1 - 340.) / (112. * 0.8))
        } else {
            (DIR, 46. / 112.)
        };
        assert!(tempo > 0.);
        quadro(&mut q, &mut j, dir_mov | CORRER, tempo);
        assert_eq!(area.celula(q.p.0, q.p.1), zona, "área {de}, {:?}", q.p);
        if j.modo == Modo::Atlas {
            quadro(&mut q, &mut j, OK, 0.04);
        }
        assert_eq!(j.modo, Modo::Conversa, "decisão ausente em {de}/{zona}");
        assert_eq!(q.id, de);
        assert!(j.f.campanha.travessia().is_none());
        j.atualizar(tecla(escolha), 1. / 30., &mut som, &mundo);
        assert_eq!(j.modo, Modo::Atlas, "{}", j.fala);
        // O laço principal consome o destino ao fechar a conversa.
        let destino = j.f.campanha.travessia().expect("faltou travessia");
        assert_eq!(destino, (para, k), "escolha {escolha} em {de}/{zona}");
        assert!(j.f.campanha.travessia().is_none(), "travessia duplicada");
        let destino = ilha.area(destino.0).unwrap();
        q = Passeio::abrir(dir, &mundo, destino, destino.spawn(k)).unwrap();
        quadro(&mut q, &mut j, 0, 0.30);
        assert_eq!((q.id, q.p), (para, entrada(para, k)));
        assert_eq!(j.modo, Modo::Atlas);
        if escolha == COMPARAR {
            let (d, px, cel) = if para == 24 {
                (DIR, 52., 110)
            } else {
                (ESQ, 38., 51)
            };
            quadro(&mut q, &mut j, d | CORRER, px / 112.);
            assert_eq!(destino.celula(q.p.0, q.p.1), cel);
            quadro(&mut q, &mut j, OK, 0.04);
            quadro(&mut q, &mut j, 0, 0.26);
            quadro(&mut q, &mut j, 0, 0.26);
            assert_eq!(q.id, de, "saída de {para}/{cel}");
            assert!(j.f.campanha.travessia().is_none());
        }
    }
    assert_eq!((q.id, q.p), (7, entrada(7, 1)));
}

// DG.SCN 48090 e 94690. Com Ogremon em fuga, a passagem não é simétrica.
#[test]
fn atalho_tunel_durante_e_apos_perseguicao() {
    let dir = Path::new("recursos");
    let m = &Mundo::novo(dir);
    let a = &Atores::carregar(dir);
    let ilha = &Ilha::nova(dir);
    let t = &mut Tela::nova();
    let mut s = Som::silencioso();
    let mut j = Jogo::novo(dir, Default::default());
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.amigo = 5;
    j.f.minutos = 540.;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    let tecla = |b| Teclas {
        novas: b,
        pressionadas: b,
        ..Default::default()
    };
    let quadro = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, b, dt| {
        j.pc.posicao = Some((q.id, q.p));
        j.explorando = Some(q.id);
        assert!(!q.quadro(dir, m, ilha, t, a, j, tecla(b), dt));
        assert!(j.luta.is_none());
    };
    let entrar = |id, k| {
        let area = ilha.area(id).unwrap();
        Passeio::abrir(dir, m, area, area.spawn(k)).unwrap()
    };
    // São duas fichas de teste, antes e depois da última batalha de Ogremon.
    for concluida in [false, true] {
        let mut flags = vec![203, 140, 120, 209, 353, 126, 238, 150];
        if concluida {
            flags.push(234);
        }
        j.f.campanha = serde_json::from_value(serde_json::json!({"flags": flags})).unwrap();
        assert!(j.f.campanha.recrutou(38));
        assert_eq!(j.f.campanha.recrutou(34), concluida);
        for (id, k, sentido, dt, sim) in [
            (7, 1, CIMA, 12. / (112. * 0.8), (23, 2)),
            (23, 2, DIR, 46. / 112., (7, 1)),
        ] {
            let mut q = entrar(id, k);
            quadro(&mut q, &mut j, t, 0, 0.30);
            quadro(&mut q, &mut j, t, sentido | CORRER, dt);
            if j.modo == Modo::Atlas {
                quadro(&mut q, &mut j, t, OK, 0.04);
            }
            if concluida {
                assert_eq!(j.modo, Modo::Conversa);
                j.atualizar(tecla(OK), 1. / 30., &mut s, m);
                assert_eq!(j.modo, Modo::Atlas);
                assert_eq!(j.f.campanha.travessia(), Some(sim));
            } else if id == 7 {
                // A floresta ainda permite entrar no trecho inicial a pé.
                assert_eq!(j.modo, Modo::Atlas);
                quadro(&mut q, &mut j, t, 0, 0.26);
                quadro(&mut q, &mut j, t, 0, 0.26);
                assert_eq!((q.id, q.p), (24, ilha.area(24).unwrap().spawn(0).unwrap()));
            } else {
                // A fachada do monte recua o treinador sem embarcar.
                assert_eq!(j.modo, Modo::Conversa);
                let primeira = j.fala.clone();
                j.atualizar(tecla(OK), 1. / 30., &mut s, m);
                for _ in 0..60 {
                    if j.pc.cena_canion.is_none() {break;}
                    j.atualizar(tecla(0), 1. / 30., &mut s, m);
                }
                assert!(j.pc.cena_canion.is_none());
                assert_eq!(j.modo, Modo::Conversa);
                assert_ne!(j.fala, primeira);
                j.atualizar(tecla(OK), 1. / 30., &mut s, m);
                for _ in 0..60 {
                    if j.pc.cena_canion.is_none() {break;}
                    j.atualizar(tecla(0), 1. / 30., &mut s, m);
                }
                assert!(j.pc.cena_canion.is_none());
                assert_eq!(j.modo, Modo::Atlas);
                quadro(&mut q, &mut j, t, 0, 0.30);
                assert_eq!(q.id, 23);
                assert!((q.p.0 - 579.956).hypot(q.p.1 - 451.233) < 1., "{:?}", q.p);
                assert_eq!(ilha.area(23).unwrap().celula(q.p.0, q.p.1), 0);
                assert_eq!(j.modo, Modo::Atlas);
            }
            assert!(j.f.campanha.travessia().is_none());
        }
    }
}

#[test]
fn percurso_tunel() {
    let dir = Path::new("recursos");
    let fotos = std::env::var_os("DW_FOTOS_CAMPANHA");
    let dst = fotos
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join(format!("dw-tunel-{}", std::process::id())));
    if fotos.is_none() {
        fs::create_dir(&dst).unwrap();
    }
    escavacao(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if fotos.is_none() {
        for entrada in fs::read_dir(&dst).unwrap() {
            fs::remove_file(entrada.unwrap().path()).unwrap();
        }
        fs::remove_dir(&dst).unwrap();
    }
}
