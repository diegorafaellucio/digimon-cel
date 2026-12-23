// Inclusão em ensaio_continuo.rs. Mesma ficha da cela da mansão.
// As saídas coloridas do Monte carregam a chegada de rotas.bin, que
// nem sempre coincide com a posição central de um spawn do MAP.
fn quadro_do_monte(p: &mut Percurso) {
    if std::env::var_os("DW_VIDEO_MONTE").is_some() {
        if let (Some(m),Some((s,i)))=(p.j.pc.cena_monte.as_ref(),p.j.f.campanha.fala_monte()) {
            let q=(m.q / (DT * 20.)).round() as usize;
            let nome=format!("video-monte-{s:?}-{i}-{}-{q:04}",m.entrada);
            foto_de_cena(p,&nome);
        }
    }
    p.atualizar(0, DT);
}

fn esperar_monte(p: &mut Percurso) {
    for _ in 0..1_200 {
        if p.j.modo != Modo::Conversa || p.j.pc.cena_monte.is_none() {
            return;
        }
        quadro_do_monte(p);
    }
    panic!(
        "Monte, animação presa em {} {:?}",
        p.cena.id,
        p.j.f.campanha.fala_monte()
    );
}

fn falas_monte(p: &mut Percurso, n: usize, captura: usize, nome: &str) {
    esperar_monte(p);
    for i in 0..n {
        assert_eq!(
            p.j.modo,
            Modo::Conversa,
            "{nome}, página {i} em {}",
            p.cena.id
        );
        if i == captura {
            foto_de_cena(p, nome);
        }
        let antes = p.j.f.minutos;
        p.atualizar(OK, DT);
        esperar_monte(p);
        assert_eq!(p.j.f.minutos, antes);
    }
}

fn roteiro_monte(p: &mut Percurso, destino: (usize, usize)) {
    let (id, k) = p.j.f.campanha.travessia().expect("embarque do roteiro");
    assert_eq!((id, k), destino);
    assert_eq!(p.j.modo, Modo::Atlas);
    let a = p.ilha.area(id).unwrap();
    let origem = a.spawn(k).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(origem)).unwrap();
    p.campo(0, 0.26);
    assert_eq!((p.cena.id, p.cena.p), (id, origem));
}

fn duelo_monte(p: &mut Percurso, id: u32, pv: i32, premio: i32, nome: &str) {
    let saldo = p.j.f.dinheiro;
    p.campo(0, DT);
    let l =
        p.j.luta
            .as_ref()
            .unwrap_or_else(|| panic!("sem duelo {nome}: {}", p.j.fala));
    assert_eq!(
        (l.ativo().id, l.ativo().max, l.oponentes().len()),
        (id, pv, 1)
    );
    p.foto(&format!("monte-duelo-{nome}"));
    combate_com_curas(p);
    let l = p.j.luta.as_ref().unwrap();
    println!(
        "Monte {nome} em {} {:?}, fase {}, rival {} PV, parceiro {} PV {} PM, {} curas, {} discos, {} Bits, dia {} min {:.2}",
        p.cena.id, p.cena.p, l.fase, l.ativo().pv, p.j.f.pv, p.j.f.pm,
        bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4), p.j.f.dinheiro,
        p.j.f.dia, p.j.f.minutos
    );
    assert_eq!((l.fase, l.ativo().pv), (3, 0), "{nome}");
    assert_eq!(p.j.f.dinheiro - saldo, premio, "{nome}");
    p.atualizar(OK, DT);
    assert!(p.j.luta.is_none());
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    esperar_monte(p);
}

fn cuidar_no_monte(p: &mut Percurso) {
    // Usar o menu no primeiro patamar em que houver pedido de sono.
    // O horário depende dos confrontos encontrados durante a subida.
    if p.j.f.sono() {
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        let antes = (p.j.f.dia, p.j.f.minutos);
        let local = (p.cena.id, p.cena.p);
        let libertou = p.j.f.campanha.flag(321);
        let pontos = p.j.f.campanha.prosperidade();
        p.foto(&format!("monte-descanso-{}", local.0));
        p.dormir_sem_cartao();
        assert_eq!((p.cena.id, p.cena.p), local);
        assert_eq!(p.j.f.campanha.flag(321), libertou);
        assert_eq!(p.j.f.campanha.prosperidade(), pontos);
        assert!(!p.j.f.sono());
        println!("Repouso no monte em {}, de {:?} a {:?}.",local.0,antes,(p.j.f.dia,p.j.f.minutos));
    }
    cuidar_etemon(p);
}

fn recrutar_megadramon(p: &mut Percurso) {
    use campanha::CenaMonte::Megadramon;

    // Portas em que a ligação real do Passeio substitui a do mapa base.
    fn porta(p: &mut Percurso, id: usize, k: usize) {
        let esperado = p.ilha.area(id).unwrap().spawn(k).unwrap();
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (id, esperado));
    }

    assert_eq!((p.cena.id, p.j.f.amigo), (67, 42));
    assert!(p.j.f.campanha.flag(226) && p.j.f.campanha.recrutou(26));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (43, 83)
    );
    assert!(![354, 88, 321, 254, 326, 50]
        .iter()
        .any(|&f| p.j.f.campanha.flag(f)));
    assert!(!p.j.pc.salva());

    usar_no_campo(p, 22);
    cuidar_no_monte(p);
    abrir_balcao_etemon(p);
    let saldo = p.j.f.dinheiro;
    // A primeira compra assegura os consumíveis. Só completar os dois
    // estoques com Bits de fato existentes depois da mansão.
    comprar_etemon(p, &[(22, 2, 300), (32, 3, 300), (4, 19, 300)]);
    let curas = (bolsa::quantidade(&p.j.f, 0) + p.j.f.dinheiro / 100).min(99);
    comprar_etemon(p, &[(0, curas, 100)]);
    // A subida até MetalGreymon usa 19 discos de PM na rota de teste.
    // Comprar as curas médias antes de destinar o saldo a discos extras.
    let preco=p.j.itens.preco(1);
    if preco>0 && bolsa::lista(&p.j).contains(&1) {
        let meta=(bolsa::quantidade(&p.j.f,1)+p.j.f.dinheiro/preco).min(6);
        comprar_etemon(p,&[(1,meta,preco)]);
    }
    println!("Reserva para MetalGreymon, {} curas médias a {} Bits",bolsa::quantidade(&p.j.f,1),preco);
    let discos = (bolsa::quantidade(&p.j.f, 4) + p.j.f.dinheiro / 300).min(27);
    comprar_etemon(p, &[(4, discos, 300)]);
    println!("Suprimentos Monte, {} Bits gastos e {} restantes, {} curas, {} discos, {} penicos, {} Pilotos",
        saldo - p.j.f.dinheiro, p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4), bolsa::quantidade(&p.j.f, 32), bolsa::quantidade(&p.j.f, 22));
    sair_balcao_etemon(p);
    p.andar(&[(DIR, 64.), (CIMA, 153.)]);
    p.cruzar(52, 204);
    // Casa reformada. A convocação é anterior às notícias de moradores.
    p.andar(&[(ESQ, 64.), (CIMA, 281.)]);
    porta(p, 205, 0);
    p.andar(&[(ESQ, 88.), (CIMA, 72.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Jijimon");
    falas_monte(p, 9, 4, "monte-jijimon");
    assert!(p.j.f.campanha.flag(354) && !p.j.f.campanha.flag(88));
    cuidar_no_monte(p);
    p.andar(&[(BAIXO, 72.), (DIR, 112.), (BAIXO, 40.)]);
    porta(p, 204, 2);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    falas_monte(p, 4, 2, "monte-emboscada");
    duelo_monte(p, 131, 4400, 2600, "airdramon");
    falas_monte(p, 2, 1, "monte-socorro");
    assert!(p.j.f.campanha.flag(88) && p.j.f.campanha.flag(355));
    roteiro_monte(p, (206, 1));
    falas_monte(p, 4, 0, "monte-recuperacao");
    roteiro_monte(p, (204, 2));
    cuidar_no_monte(p);
    p.andar(&[
        (DIR, 112.),
        (CIMA, 144.),
        (ESQ, 104.),
        (CIMA, 160.),
        (DIR, 180.),
    ]);
    let a = p.ilha.area(204).unwrap();
    assert!(p
        .j
        .f
        .campanha
        .passagem_monte(a.grade(p.cena.p.0, p.cena.p.1)));
    p.foto("monte-cachoeira");
    porta(p, 166, 0);

    primeiro_ao_sexto(p);
    p.andar(&[(DIR, 136.)]);
    assert_eq!(p.ilha.area(247).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
    falas_monte(p, 3, 0, "monte-devimon");
    duelo_monte(p, 130, 6800, 4800, "devimon");
    falas_monte(p, 4, 3, "monte-devimon-liberto");
    assert!(p.j.f.campanha.flag(321));
    assert!(!p.j.f.campanha.recrutou(12));
    cuidar_no_monte(p);
    p.andar(&[(BAIXO, 20.), (DIR, 440.), (BAIXO, 24.), (DIR, 128.)]);
    p.cruzar(51, 248);

    setimo_ao_decimo(p);
    p.andar(&[(ESQ, 8.), (BAIXO, 264.), (ESQ, 225.), (CIMA, 248.)]);
    assert_eq!(p.ilha.area(254).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
    for i in 0..=8 {
        esperar_monte(p);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.f.campanha.fala_monte(), Some((Megadramon, i)));
        assert_eq!(p.j.f.campanha.prosperidade(), 83);
        assert!(!p.j.f.campanha.flag(254) && !p.j.f.campanha.recrutou(54));
        match i {
            0 => foto_de_cena(p, "monte-megadramon"),
            5 => foto_de_cena(p, "monte-megadramon-escolha"),
            6 => foto_de_cena(p, "monte-megadramon-desafio"),
            8 => foto_de_cena(p, "monte-megadramon-cidade"),
            _ => (),
        }
        // Na pergunta X segue a viagem e C aceita enfrentar Megadramon.
        p.atualizar(if i == 5 { COMPARAR } else { OK }, DT);
        if i == 7 {
            for _ in 0..48 {
                assert!(p.j.pc.cena_monte.is_some());
                quadro_do_monte(p);
            }
            foto_de_cena(p, "monte-megadramon-partida");
        }
        esperar_monte(p);
        if i == 6 {
            duelo_monte(p, 172, 7500, 5500, "megadramon");
        }
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    let c = &p.j.f.campanha;
    assert!(c.flag(254) && c.recrutou(54));
    assert_eq!((c.cidade().len(), c.prosperidade()), (44, 86));
    assert!(!c.finalizou() && !c.flag(326));
    assert!([6, 7, 12].into_iter().all(|id| !c.recrutou(id)));
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(!p.j.pc.salva());
    println!(
        "Megadramon, 44 moradores e 86 de prosperidade. {} Bits.",
        p.j.f.dinheiro
    );
    situacao_do_treino(p);
}

fn primeiro_ao_sexto(p: &mut Percurso) {
    p.andar(&[(BAIXO, 288.), (DIR, 152.)]);
    p.cruzar(51, 167);
    p.andar(&[
        (ESQ, 104.),
        (CIMA, 112.),
        (ESQ, 280.),
        (BAIXO, 164.),
        (DIR, 118.),
    ]);
    p.cruzar(52, 210);

    // MGEN03. Rockmon fecha toda a faixa entre as duas plataformas.
    // Atacar do lado oeste deixa os Piddomon sem linha de aproximação.
    p.andar(&[(DIR, 28.)]);
    // Na segunda subida do mesmo dia o encontro já foi resolvido.
    if guarda_do_monte(p, 108, (299.541, 85.811)) {
        p.campo(OK, DT);
        let nome = if p.j.f.campanha.finalizou() { "rockmon-volta" } else { "rockmon" };
        duelo_monte(p, 108, 3400, 1600, nome);
    } else {
        // A dupla já libertou Devimon e MetalGreymon ao voltar à loja.
        assert!(p.j.f.campanha.flag(321) && p.j.f.campanha.flag(326));
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    cuidar_no_monte(p);
    p.andar(&[(BAIXO, 24.), (DIR, 164.), (BAIXO, 186.), (DIR, 200.)]);
    p.cruzar(51, 212);
    p.andar(&[(CIMA, 76.), (DIR, 120.), (CIMA, 8.), (DIR, 8.), (CIMA, 14.)]);
    p.cruzar(51, 219);
    p.andar(&[
        (ESQ, 120.),
        (BAIXO, 112.),
        (DIR, 224.),
        (BAIXO, 192.),
        (ESQ, 200.),
    ]);
    p.cruzar(51, 247);
    cuidar_no_monte(p);
}

fn setimo_ao_decimo(p: &mut Percurso) {
    // MGEN07. Contornar o primeiro Rockmon pela direita e o último
    // pelo vão do meio. Sair do alcance antes da abordagem automática.
    p.andar(&[
        (CIMA, 120.),
        (DIR, 56.),
        (CIMA, 59.),
        (ESQ, 8.),
        (CIMA, 10.),
        (ESQ, 14.),
        (CIMA, 13.),
        (ESQ, 55.),
        (ESQ, 47.),
        (CIMA, 90.),
        (ESQ, 94.),
        (CIMA, 15.),
        (ESQ, 132.),
        (BAIXO, 124.),
        (DIR, 10.),
        (BAIXO, 15.),
        (DIR, 5.),
        (BAIXO, 64.),
        (BAIXO, 82.),
    ]);
    p.cruzar(51, 249);
    p.andar(&[
        (CIMA, 60.),
        (DIR, 50.),
        (CIMA, 90.),
        (DIR, 275.),
        (BAIXO, 45.),
        (DIR, 50.),
        (BAIXO, 16.),
    ]);
    p.cruzar(51, 253);
    p.andar(&[
        (ESQ, 72.),
        (CIMA, 180.),
        (ESQ, 224.),
        (CIMA, 148.),
        (ESQ, 84.),
        (CIMA, 40.),
        (ESQ, 58.),
    ]);
    p.cruzar(51, 254);
    cuidar_no_monte(p);
}

include!("ensaio_desfecho_continuo.rs");
