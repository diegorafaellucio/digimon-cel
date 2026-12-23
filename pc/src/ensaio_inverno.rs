// Pontos de prova da grade física. Não se escreve nos arquivos do jogador.
fn terra_gelada(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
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
    j.f.criacao.atributos = [8500, 6200, 890, 890, 890, 890];
    j.f.pv = 8500;
    j.f.max = 8500;
    j.f.pm = 6200;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    let (tecla, abrir, quadro, foto, fim, _luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);

    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);
    let mut q = abrir(92, (212.85, 225.45));
    j.f.amigo = 17;
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.05);
    assert!(j.fala.contains("Vacina"));
    foto("forca-branca", t, &j, &q);
    fim(&mut j, &mut s);
    j.f.amigo = 5;
    cruzar(&mut q, &mut j, t, 97);
    let mut q = abrir(97, (377., 141.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert!(j.fala.contains("viva"));
    foto("estatua", t, &j, &q);
    assert!(ilha.area(97).unwrap().celula(q.p.0, q.p.1) == 0);
    fim(&mut j, &mut s);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("passos"));
    fim(&mut j, &mut s);
    // Recuar e voltar sem mudar de área nem atravessar o pedestal.
    for _ in 0..5 {
        quadro(&mut q, &mut j, t, BAIXO, 0.05);
    }
    assert!(j.fala.contains("Greymon"));
    fim(&mut j, &mut s);
    for _ in 0..5 {
        quadro(&mut q, &mut j, t, CIMA, 0.05);
    }
    for _ in 0..4 {
        quadro(&mut q, &mut j, t, DIR, 0.05);
    }
    assert!(crate::colisao::distancia(q.p, (418., 140.)) >= crate::colisao::separacao(0, 142));
    cruzar(&mut q, &mut j, t, 98);
    let mut q = abrir(98, (257.40, 71.67));
    cruzar(&mut q, &mut j, t, 99);
    for (p, i) in [((568.27, 162.02), 1), ((633.73, 318.88), 2)] {
        let mut q = abrir(99, p);
        j.pc.posicao = Some((99, p));
        quadro(&mut q, &mut j, t, 0, 0.3);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(j.modo, Modo::Menu);
        assert_eq!(j.pc.posto, i);
        let ini = j.f.minutos;
        let base = j.f.criacao.atributos;
        passo(&mut j, &mut s, BAIXO);
        passo(&mut j, &mut s, OK);
        assert!(j.pc.tela == Pagina::SobreTreino);
        t.px.copy_from_slice(&q.fundo);
        original::painel(t, &j, a);
        t.salvar(&dst.join(format!("classico-gelo-treino-{i}.png")));
        for chave in [OK, OK, OK] {
            passo(&mut j, &mut s, chave)
        }
        assert_eq!(j.f.minutos, ini + 60.);
        let delta: [i32; 6] = std::array::from_fn(|i| j.f.criacao.atributos[i] - base[i]);
        assert_eq!(
            delta,
            if i == 1 {
                [88, 0, 0, 2, 0, 0]
            } else {
                [0, 0, 0, 8, 2, 0]
            }
        );
        fim(&mut j, &mut s);
    }
    j.pc.posicao = None;
    for (id, p, d) in [
        (99, (214.48, 490.84), 98),
        (98, (483.90, 512.88), 103),
        (103, (649.62, 536.80), 92),
        (103, (679.65, 162.72), 100),
        (100, (99.60, 583.13), 99),
        (100, (595.60, 100.73), 101),
        (101, (79.2, 310.05), 98),
        (101, (707.06, 310.05), 99),
        (101, (105.61, 113.50), 97),
        (101, (665.72, 113.50), 102),
    ] {
        let mut q = abrir(id, p);
        if d == 102 {
            quadro(&mut q, &mut j, t, 0, 0.3);
            foto("quatro-portais", t, &j, &q);
        }
        cruzar(&mut q, &mut j, t, d);
    }
    let mut q = abrir(102, (216., 367.1));
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert!(j.fala.contains("luz"));
    foto("luz", t, &j, &q);
    for _ in 0..4 {
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(
        campanha::fase_santuario(&j),
        campanha::FaseSantuario::Escuro
    );
    quadro(&mut q, &mut j, t, 0, 0.);
    foto("angemon-sem-luz", t, &j, &q);
    passo(&mut j, &mut s, OK);
    assert_eq!(j.modo, Modo::Atlas);
    assert!(!j.f.campanha.recrutou(20));
    for (id, p, d) in [(102, (196.52, 150.97), 101), (101, (79.2, 310.05), 98)] {
        let mut q = abrir(id, p);
        cruzar(&mut q, &mut j, t, d);
    }
    let mut q = abrir(98, (153.38, 821.94));
    cruzar(&mut q, &mut j, t, 97);
    for fala in 1..=14 {
        assert_eq!(j.modo, Modo::Conversa);
        assert!(!j.f.campanha.recrutou(20));
        if matches!(fala, 1 | 3 | 5 | 14) {
            quadro(&mut q, &mut j, t, 0, 0.);
            if fala == 5 {
                assert!(j.fala.contains("Angemon"));
                foto("angemon", t, &j, &q);
            } else {
                foto(&format!("angemon-fala-{fala}"), t, &j, &q);
            }
        }
        passo(&mut j, &mut s, OK);
        if matches!(fala, 2 | 13) {
            let (clipe, espera) = if fala == 2 { (28, 90) } else { (4, 144) };
            for frame in 0..espera {
                assert_eq!(j.pc.angemon.unwrap().clipe, clipe);
                assert!(!j.f.campanha.recrutou(20));
                if matches!(frame, 0 | 12 | 45 | 87 | 136) {
                    quadro(&mut q, &mut j, t, 0, 0.);
                    foto(&format!("angemon-{clipe}-{frame}"), t, &j, &q);
                }
                passo(&mut j, &mut s, if frame % 2 == 0 { OK } else { 0 });
            }
            assert!(j.pc.angemon.is_none());
        }
    }
    assert!(j.f.campanha.recrutou(20));
    assert_eq!(j.modo, Modo::Atlas);
    // Depois do anúncio, entrar no ROOM10 pela porta principal.
    let entrada = ilha.area(205).unwrap().spawn(0).unwrap();
    let mut casa = abrir(205, entrada);
    quadro(&mut casa, &mut j, t, 0, 0.3);
    quadro(&mut casa, &mut j, t, CIMA | CORRER, 64. / (112. * 0.8));
    quadro(&mut casa, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Angemon");
    foto("arquivista", t, &j, &casa);
    for _ in 0..4 {
        assert_eq!(j.modo, Modo::Conversa);
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(j.modo, Modo::Atlas);
    quadro(&mut casa, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Angemon");
    foto("arquivista-dicas", t, &j, &casa);
    fim(&mut j, &mut s);
    let mut q = abrir(94, (304.43, 182.29));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("fechada"));
    fim(&mut j, &mut s);
    use campanha::CenaFrigimon::{Abrigo, Convite, Resgate};
    let esperar_neve = |j: &mut Jogo, s: &mut Som| {
        for _ in 0..200 {
            if j.pc.cena_frigimon.is_none() {
                return;
            }
            passo(j, s, 0);
        }
        panic!("Movimento sem fim em {:?}", j.f.campanha.fala_frigimon());
    };
    // O alimento 68 usa a mesma rotina de doença acionada pela mochila.
    j.f.ingerir(68);
    let mut q = abrir(88, (466.20, 217.34));
    quadro(&mut q, &mut j, t, 0, 0.30);
    for i in 0..=1 {
        esperar_neve(&mut j, &mut s);
        assert!(j.f.doente());
        assert_eq!(j.f.campanha.fala_frigimon(), Some((Resgate, i)));
        passo(&mut j, &mut s, OK);
    }
    assert_eq!(j.f.campanha.travessia(), Some((137, 1)));
    let mut q = abrir(137, ilha.area(137).unwrap().spawn(1).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert!(!j.f.doente());
    for i in 0..=13 {
        esperar_neve(&mut j, &mut s);
        assert_eq!(j.f.campanha.fala_frigimon(), Some((Abrigo, i)));
        assert!(!j.f.campanha.flag(133));
        if i == 2 {
            assert!(j.fala.contains("Frigimon"));
            quadro(&mut q, &mut j, t, 0, 0.);
            foto("resgate-neve", t, &j, &q);
        }
        passo(&mut j, &mut s, OK);
    }
    assert!(j.f.campanha.flag(133));
    assert_eq!(j.f.campanha.travessia(), Some((94, 2)));
    let mut q = abrir(94, (304.43, 182.29));
    cruzar(&mut q, &mut j, t, 137);
    for id in [5, 17] {
        j.f.amigo = id;
        let mut q = abrir(137, (213.65, 112.17));
        quadro(&mut q, &mut j, t, 0, 0.3);
        quadro(&mut q, &mut j, t, OK, 0.04);
        let paginas = if id == 5 { 11..=12 } else { 0..=10 };
        for i in paginas {
            esperar_neve(&mut j, &mut s);
            assert_eq!(j.f.campanha.fala_frigimon(), Some((Convite, i)));
            assert!(!j.f.campanha.recrutou(23));
            if i == 1 {
                quadro(&mut q, &mut j, t, 0, 0.);
                foto("frigimon", t, &j, &q);
            }
            passo(&mut j, &mut s, OK);
        }
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.f.campanha.recrutou(23), id == 17);
    }
    // A prova de trocas começa com três ofertas por mercador. Não
    // depende de completar antes a pesca e as coletas da ilha.
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    use campanha::EventoGelo::{
        Anuncio, Colecionador, Confirmar, Despedida, Recibo, Saudacao, Trocas,
    };
    for (n, id, p, ofertas, premios) in [
        (0, 134, (622.584, 219.263), [44, 41, 69], [1, 9, 97]),
        (1, 133, (712.871, 390.686), [39, 65, 17], [22, 11, 14]),
        (2, 133, (466., 387.), [9, 1, 62], [19, 20, 21]),
    ] {
        for x in ofertas {
            assert!(bolsa::receber(&mut j.f, x, 1))
        }
        let mut q = abrir(id, p);
        quadro(&mut q, &mut j, t, 0, 0.30);
        // O SCN fecha o balcão após cada entrega, inclusive se recusada.
        for i in 0..3 {
            assert!(!j.f.campanha.recrutou(52));
            let tentativas = if i == 0 && n < 2 { 2 } else { 1 };
            for tentativa in 1..=tentativas {
                quadro(&mut q, &mut j, t, OK, 0.04);
                assert_eq!(j.pc.inverno, Saudacao { posto: n });
                if i == 0 && tentativa == 1 {
                    foto(&format!("mojyamon-posto-{}", n + 1), t, &j, &q);
                }
                assert!(j.fala.contains(["Mojyamon", "Obrigado", "Diego"][i]));
                passo(&mut j, &mut s, OK);
                assert_eq!(j.pc.inverno, Colecionador { posto: n });
                passo(&mut j, &mut s, OK);
                assert_eq!(j.pc.inverno, Trocas { posto: n, linha: 0 });
                for _ in 0..i {
                    passo(&mut j, &mut s, BAIXO);
                }
                if tentativa == tentativas {
                    break;
                }
                let mochila = serde_json::to_vec(&j.f).unwrap();
                if n == 1 {
                    passo(&mut j, &mut s, OK);
                    assert_eq!(
                        j.pc.inverno,
                        Confirmar {
                            posto: n,
                            linha: i,
                            sim: true
                        }
                    );
                    passo(&mut j, &mut s, DIR);
                    assert_eq!(
                        j.pc.inverno,
                        Confirmar {
                            posto: n,
                            linha: i,
                            sim: false
                        }
                    );
                    passo(&mut j, &mut s, OK);
                } else {
                    passo(&mut j, &mut s, COMPARAR);
                }
                assert_eq!(j.pc.inverno, Recibo { posto: n });
                assert_eq!(mochila, serde_json::to_vec(&j.f).unwrap());
                passo(&mut j, &mut s, OK);
                assert_eq!(j.modo, Modo::Atlas);
            }
            if i == 2 {
                foto(&format!("permutas-{}", n + 1), t, &j, &q)
            }
            let antes = bolsa::quantidade(&j.f, premios[i]);
            let qtd = bolsa::quantidade(&j.f, ofertas[i]);
            passo(&mut j, &mut s, OK);
            assert_eq!(
                j.pc.inverno,
                Confirmar {
                    posto: n,
                    linha: i,
                    sim: true
                }
            );
            assert_eq!(bolsa::quantidade(&j.f, premios[i]), antes);
            assert_eq!(bolsa::quantidade(&j.f, ofertas[i]), qtd);
            if n == 1 && i == 0 {
                foto("confirmar-piloto", t, &j, &q);
            }
            passo(&mut j, &mut s, OK);
            assert_eq!(j.pc.inverno, Recibo { posto: n });
            assert_eq!(bolsa::quantidade(&j.f, premios[i]), antes + 1);
            assert_eq!(bolsa::quantidade(&j.f, ofertas[i]), qtd - 1);
            assert!(!j.f.campanha.recrutou(52));
            passo(&mut j, &mut s, OK);
            if (n, i) != (2, 2) {
                assert_eq!(j.modo, Modo::Atlas);
            }
        }
        if n == 2 {
            assert_eq!(
                j.pc.inverno,
                Despedida {
                    posto: n,
                    segunda: false
                }
            );
            assert!(j.fala.contains("Diego"));
            foto("mojyamon", t, &j, &q);
            passo(&mut j, &mut s, OK);
            assert_eq!(
                j.pc.inverno,
                Despedida {
                    posto: n,
                    segunda: true
                }
            );
            passo(&mut j, &mut s, OK);
            assert_eq!(j.pc.saida_mojyamon, Some(0.));
            for i in 0..100 {
                if j.pc.saida_mojyamon.is_none() { break; }
                passo(&mut j, &mut s, 0);
                if i == 35 {
                    quadro(&mut q, &mut j, t, 0, 0.0);
                    foto("mojyamon-corrida", t, &j, &q);
                }
            }
            assert_eq!(j.pc.saida_mojyamon, None);
            assert_eq!(j.pc.inverno, Anuncio { posto: n });
            assert_eq!(j.autor, "Cidade Arquivo");
            assert_eq!(j.f.campanha.prosperidade(), 4);
            assert!(!j.f.campanha.recrutou(52));
            quadro(&mut q, &mut j, t, 0, 0.04);
            foto("mojyamon-anuncio", t, &j, &q);
            passo(&mut j, &mut s, OK);
            assert_eq!(j.modo, Modo::Atlas);
        }
    }
    assert!(j.f.campanha.recrutou(52));
    assert_eq!(j.f.campanha.prosperidade(), 6);
}

#[test]
fn percurso_inverno() {
    let dir = Path::new("recursos");
    let fotos = std::env::var_os("DW_FOTOS_CAMPANHA");
    let dst = fotos
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join(format!("dw-inverno-{}", std::process::id())));
    if fotos.is_none() {
        fs::create_dir(&dst).unwrap();
    }
    terra_gelada(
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
