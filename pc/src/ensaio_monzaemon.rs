// Continuação direta da última evolução do ensaio de gerações.
// Nem o estado do parceiro nem os sorteios da névoa são preparados aqui.
fn cuidar_monzaemon(p: &mut Percurso) {
    assert_eq!(p.j.modo, Modo::Atlas);
    if p.j.f.banheiro() {
        usar_no_campo(p, 32);
    }
    alimentar_greymon(p);
    if p.j.f.sono() {
        p.dormir_sem_cartao();
        alimentar_greymon(p);
    }
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(p.j.luta.is_none() && !p.j.pc.salva());
}

fn porta_monzaemon(p: &mut Percurso, id: usize, k: usize) {
    let destino = p.ilha.area(id).unwrap().spawn(k).unwrap();
    let origem = (p.cena.id, p.cena.p);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, id, "saída de {origem:?}");
    // Em OMOC05/3 o ajuste de colisão afasta o treinador 8 px do sentinela.
    let tolerancia = if (id, k) == (148, 3) { 8.01 } else { 0.01 };
    assert!(
        (p.cena.p.0 - destino.0).hypot(p.cena.p.1 - destino.1) < tolerancia,
        "de {origem:?} para {} {:?}, esperado {destino:?}",
        p.cena.id,
        p.cena.p
    );
}

fn vestir_monzaemon(p: &mut Percurso) {
    assert_eq!((p.j.f.amigo, p.cena.id), (11, 205));
    assert!(p.j.f.campanha.finalizou() && p.j.f.campanha.nevoa_densa());
    assert_eq!(p.j.f.campanha.cidade().len(), 48);
    assert!(!p.j.f.campanha.recrutou(14));
    let geracao = p.j.f.geracao();
    let saldo = p.j.f.dinheiro;
    assert!(saldo >= 2000);

    // Numemon adormece às 22 h e acorda às 7 h. Sair pelo sul de
    // ROOM10 com tempo para a fantasia, mesmo na décima tentativa.
    for _ in 0..180 {
        cuidar_monzaemon(p);
        if (420.0..840.0).contains(&p.j.f.minutos) {
            break;
        }
        p.atualizar(0, 6.);
    }
    assert!((420.0..840.0).contains(&p.j.f.minutos));
    p.andar(&[(BAIXO, 40.)]);
    porta_monzaemon(p, 204, 2);
    p.andar(&[(BAIXO, 174.)]);
    // Nem todos os Etemon gastam o mesmo número de discos no cume.
    // Cobrir a vida da fantasia e o custo de cada armadilha pelos preços
    // normais da loja. Preservar o dinheiro da passagem no Expresso.
    if bolsa::quantidade(&p.j.f, 0) < 36 || bolsa::quantidade(&p.j.f, 4) < 12 {
        let (x, y) = p.cena.p;
        p.andar(&[(BAIXO, 617. - y), (DIR, 452. - x)]);
        abrir_balcao_etemon(p);
        comprar_etemon(p, &[(0, 36, 100), (4, 12, 300)]);
        sair_balcao_etemon(p);
        p.andar(&[(DIR, 64.), (CIMA, 153.)]);
        p.cruzar(52, 204);
        cuidar_monzaemon(p);
    }
    let saldo = p.j.f.dinheiro;
    assert!(saldo >= 2000);
    p.expresso_da_vila_ao_gelo(saldo);
    p.andar(&[(CIMA, 90.), (DIR, 110.)]);
    p.cruzar(111, 94);
    p.andar(&[(ESQ, 150.), (BAIXO, 180.), (ESQ, 132.), (BAIXO, 144.)]);
    p.cruzar(111, 95);
    p.andar(&[
        (ESQ, 64.),
        (BAIXO, 88.),
        (ESQ, 96.),
        (BAIXO, 104.),
        (ESQ, 640.),
    ]);
    p.cruzar(111, 121);
    assert_eq!(p.j.f.dinheiro, saldo - 2000);

    // MIST07/52 é o caminho de Cherrymon. Sem o encanto, a grade pode
    // levar de volta a MIST03 ou à própria área. Contar só os cruzamentos
    // efetivos, incluindo a volta imprevista à entrada leste (MIST07/2).
    let mut tentativas = 0;
    for _ in 0..100 {
        if p.cena.id == 119 {
            break;
        }
        cuidar_monzaemon(p);
        let (x, y) = p.cena.p;
        let gatilho = match p.cena.id {
            121 => {
                if y > 600. {
                    p.andar(&[(CIMA, 56.), (DIR, 104.), (CIMA, 464.), (ESQ, 152.)]);
                } else if x > 300. {
                    p.andar(&[(ESQ, 48.), (CIMA, 40.), (ESQ, x - 57.)]);
                } else {
                    p.andar(&[(ESQ, 64.)]);
                }
                tentativas += 1;
                assert!(tentativas <= 10);
                52
            }
            117 => {
                if x > 600. {
                    p.andar(&[(DIR, 48.)]);
                } else {
                    p.andar(&[(CIMA, 32.), (DIR, 680.)]);
                }
                53
            }
            116 => {
                p.andar(&[(BAIXO, 112.), (DIR, 664.), (CIMA, 8.)]);
                51
            }
            a => panic!("área inesperada na névoa {a}"),
        };
        let a = p.ilha.area(p.cena.id).unwrap();
        assert_eq!(
            a.saida(p.cena.p.0, p.cena.p.1).map(|s| s.gatilho),
            Some(gatilho),
            "mapa {} {:?} → {:?}",
            p.cena.id,
            (x, y),
            p.cena.p
        );
        let (destino, entrada) = p.j.f.campanha.porta_nevoa(p.cena.id, gatilho).unwrap();
        porta_monzaemon(p, destino, entrada);
    }
    assert_eq!(p.cena.id, 119);
    println!(
        "Cherrymon após {tentativas} passagens por MIST07/52, dia {} min {:.2}",
        p.j.f.dia, p.j.f.minutos
    );
    // 119/51 reposiciona o treinador no púlpito de Cherrymon ao fim da caminhada.
    p.campo(ESQ | CORRER, 408. / 112.);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    assert_eq!(p.j.modo, Modo::Conversa);
    assert!(p.j.f.campanha.flag(147));
    foto_conversa(p, "geracao-cherrymon");
    p.falas(27);
    assert!(!p.j.f.campanha.ver_nevoa());
    cuidar_monzaemon(p);
    assert!((p.cena.p.0 - 190.306).hypot(p.cena.p.1 - 191.123) < 0.1);
    p.andar(&[(BAIXO, 16.), (ESQ, 96.), (CIMA, 136.)]);
    p.cruzar(112, 144);
    p.foto("geracao-brinquedos");
    p.andar(&[(ESQ, 96.), (CIMA, 264.), (ESQ, 296.)]);
    p.cruzar(111, 145);
    p.andar(&[(ESQ, 96.), (CIMA, 192.)]);
    cuidar_monzaemon(p);
    let antes = p.j.f.criacao.atributos;
    let nivel = p.j.f.campanha.nivel_treinador();
    let (pv, pm) = (p.j.f.pv, p.j.f.pm);
    assert!(!p.j.f.campanha.flag(116));
    p.campo(OK, DT);
    assert!(p.j.pc.fantasia.is_some());
    fn aguardar(p: &mut Percurso) {
        for _ in 0..680 {
            if !campanha::pausa_fantasia(&p.j) {
                return;
            }
            p.atualizar(0, DT);
        }
        panic!("pausa longa em OMOC02/81");
    }
    let hora = p.j.f.minutos;
    assert!(campanha::pausa_fantasia(&p.j));
    aguardar(p);
    for i in 0..3 {
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.pc.fantasia.unwrap().i, i);
        if i == 1 {
            assert!(p.j.f.campanha.flag(116));
            foto_de_cena(p, "geracao-fantasia");
        }
        p.atualizar(OK, DT);
        aguardar(p);
    }
    assert_eq!(p.j.modo, Modo::Evoluir);
    assert_eq!(p.j.formas[p.j.escolha], 14);
    assert!(!p.j.f.campanha.flag(116));
    let vida = p.j.f.longevidade();
    for _ in 0..120 {
        if p.j.modo != Modo::Evoluir {
            break;
        }
        p.atualizar(0, DT);
    }
    assert_eq!(p.j.modo, Modo::Conversa);
    aguardar(p);
    assert_eq!(p.j.pc.fantasia.unwrap().i, 3);
    foto_de_cena(p, "geracao-monzaemon");
    assert_eq!(p.j.f.amigo, 14);
    let esperado = std::array::from_fn(|i| (antes[i] + if i < 2 { 5000 } else { 500 }) / 2);
    assert_eq!(p.j.f.criacao.atributos, esperado);
    assert_eq!((p.j.f.pv, p.j.f.pm), (pv, pm));
    assert_eq!(p.j.f.longevidade(), vida + 96);
    assert_eq!(p.j.f.campanha.nivel_treinador(), (nivel + 1).min(10));
    assert_eq!(p.j.f.geracao(), geracao);
    assert!(p.j.f.criados.contains(&14));
    p.atualizar(OK, DT);
    aguardar(p);
    assert!(p.j.pc.fantasia.is_none() && !p.j.f.campanha.mais_falas());
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.minutos, hora);
    p.campo(0, DT);
    assert!(p.j.f.sabe(11) && !p.j.f.equipados.is_empty());
    println!(
        "Fantasia, nível {} dia {} min {:.2}, {} h restantes, {:?} PV {} PM {}, técnicas {:?}",
        p.j.f.campanha.nivel_treinador(),
        p.j.f.dia,
        p.j.f.minutos,
        p.j.f.longevidade(),
        p.j.f.criacao.atributos,
        p.j.f.pv,
        p.j.f.pm,
        p.j.f.equipados
    );

    // A forma 14 ainda não está na cidade. A chave do salão é o pedido
    // de Tinmon, sem entrega artificial da peça de Hagurumon.
    let (x, y) = p.cena.p;
    // A cena termina junto do zíper. Contornar a estante a oeste
    // antes de voltar à soleira da oficina na extremidade sul.
    if x > 440.1 {
        p.andar(&[(ESQ, x - 440.)]);
    } else if x < 439.9 {
        p.andar(&[(DIR, 440. - x)]);
    }
    p.andar(&[(BAIXO, 489. - y), (DIR, 144.)]);
    p.cruzar(110, 144);
    p.andar(&[(CIMA, 208.), (DIR, 280.)]);
    p.cruzar(112, 146);
    p.andar(&[(CIMA, 280.), (DIR, 40.)]);
    p.campo(OK, DT);
    assert!(!p.j.f.campanha.flag(349) && !p.j.f.campanha.flag(270));
    foto_de_cena(p,"geracao-tinmon");
    falar_tinmon(p,21..=32);
    assert!(p.j.f.campanha.flag(349) && !p.j.f.campanha.flag(270));
    assert!(!p.j.f.campanha.recrutou(14));
    assert_eq!(p.j.f.campanha.prosperidade(), 96);
    assert_eq!(bolsa::quantidade(&p.j.f, 120), 0);
    assert_eq!(p.j.f.dinheiro, saldo - 2000);
    assert!(!p.j.pc.salva());
}

fn falar_tinmon(p:&mut Percurso,paginas:std::ops::RangeInclusive<u8>){
    let minutos=p.j.f.minutos;
    for i in paginas {
        for _ in 0..900 {
            if !campanha::pausa_tinmon(&p.j){break;}
            if i==4 && std::env::var_os("DW_VIDEO_BRINQUEDOS").is_some() {
                let q=(p.j.pc.tinmon.unwrap().q/(20.*DT)).round() as usize;
                foto_de_cena(p,&format!("video-coral-{q:04}"));
            }
            if p.j.pc.tinmon.is_some_and(|f|f.i==4 && (f.q-45.).abs() < DT*10.) {
                foto_de_cena(p,"geracao-marcha");
            }
            p.atualizar(0,DT);
        }
        assert_eq!(p.j.modo,Modo::Conversa);
        assert!(!campanha::pausa_tinmon(&p.j));
        let f=p.j.pc.tinmon.unwrap();
        assert_eq!(f.i,i);
        assert_eq!(p.j.f.minutos,minutos);
        if i>=21 {assert_eq!(p.j.f.campanha.flag(349),i>=31);}
        if i<=15 {
            assert_eq!(p.j.f.campanha.flag(350),i>=10);
            assert_eq!(p.j.f.campanha.recrutou(14),i==15);
            assert_eq!(p.j.faixa()==crate::som::VITROLA,(4..=9).contains(&i));
            match i {
                1=>foto_de_cena(p,"geracao-hagurumon"),
                4=>foto_de_cena(p,"geracao-coral"),
                15=>foto_de_cena(p,"geracao-cidade"),
                _=>{}
            }
        }
        p.atualizar(OK,DT);
    }
    for _ in 0..80 {
        if !campanha::pausa_tinmon(&p.j){break;}
        p.atualizar(0,DT);
    }
    assert!(p.j.pc.tinmon.is_none() && !p.j.f.campanha.mais_falas());
    assert_eq!(p.j.modo,Modo::Atlas);
    assert_eq!(p.j.f.minutos,minutos);
}
