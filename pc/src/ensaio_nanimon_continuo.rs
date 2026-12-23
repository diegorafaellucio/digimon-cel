// A primeira pista ocorreu na Fatorial, com Andromon. Receber o segundo
// chaveiro requer outros quatro encontros em mapas distintos, em qualquer ordem.
fn completar_nanimon(p: &mut Percurso) {
    fn visitar(p: &mut Percurso, area: usize, marca: u16, ultima: bool) {
        use campanha::VisitaNanimon::{Fuga, Pergunta, Premio, Resposta};
        assert_eq!(p.cena.id, area);
        let c = &p.j.f.campanha;
        assert!(!c.flag(marca) && !c.flag(48) && !c.flag(253));
        assert_eq!(c.espacos_mochila(), 20);
        let bolso = p.j.f.ordem_itens.clone();
        // KODA07 usa o dobro do ritmo fora da conversa. Iniciar a
        // medição depois que o jogador entra no diálogo.
        p.campo(OK, DT);
        let tempo = p.j.f.minutos;
        assert!(
            matches!(p.j.pc.nanimon,Some(Pergunta(a)) if a==area),
            "sem Nanimon em {} {:?}: {:?} {}",
            p.cena.id,
            p.cena.p,
            p.j.modo,
            p.j.fala
        );
        p.atualizar(OK, DT);
        assert!(matches!(p.j.pc.nanimon,Some(Resposta(a)) if a==area));
        foto_de_cena(p, &format!("geracao-nanimon-{area}"));
        p.atualizar(OK, DT);
        assert!(matches!(p.j.pc.nanimon,Some(Fuga(a,_)) if a==area));
        for i in 0..360 {
            if !matches!(p.j.pc.nanimon, Some(Fuga(..))) {
                break;
            }
            assert!(!p.j.f.campanha.flag(marca));
            if i == 28 {
                foto_de_cena(p, &format!("geracao-corrida-{area}"));
            }
            p.atualizar(0, DT);
        }
        let c = &p.j.f.campanha;
        assert!(c.flag(marca));
        assert_eq!((c.flag(253), c.flag(48)), (ultima, ultima));
        assert_eq!(c.espacos_mochila(), if ultima { 30 } else { 20 });
        assert_eq!(c.recrutou(53), ultima);
        assert_eq!(c.prosperidade(), 99 + u32::from(ultima));
        assert_eq!(p.j.f.minutos, tempo);
        if ultima {
            assert!(matches!(p.j.pc.nanimon, Some(Premio)));
            assert!(p.j.fala.contains("30"));
            foto_de_cena(p, "geracao-segundo-chaveiro");
            p.atualizar(OK, DT);
        }
        assert!(p.j.pc.nanimon.is_none());
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.f.ordem_itens.starts_with(&bolso));
        println!(
            "Nanimon em {area} {:?}, dia {} min {:.2}, {} espaços, {} moradores, {} pontos",
            p.cena.p,
            p.j.f.dia,
            p.j.f.minutos,
            p.j.f.campanha.espacos_mochila(),
            p.j.f.campanha.cidade().len(),
            p.j.f.campanha.prosperidade()
        );
        cuidar_monzaemon(p);
    }

    // Os três corredores estão destrancados após a vitória. Nanimon
    // em OMOC08 só aparece quando a Engrenagem já voltou a Tinmon.
    assert_eq!((p.cena.id, p.j.f.amigo), (146, 14));
    let c = &p.j.f.campanha;
    for f in [47, 336, 214, 350, 270, 248, 150, 313, 208] {
        assert!(c.flag(f));
    }
    for f in [333, 334, 335, 337, 48, 253] {
        assert!(!c.flag(f));
    }
    assert_eq!(c.cidade().len(), 49);
    assert_eq!(c.prosperidade(), 99);
    let geracao = p.j.f.geracao();
    cuidar_monzaemon(p);
    // A marcha da entrega termina no centro do piso. Esperar o
    // retorno do controle antes de percorrer o corredor até a saída.
    p.campo(0,DT);
    assert!((p.cena.p.0-375.854).hypot(p.cena.p.1-271.996)<1.);
    p.andar(&[(ESQ, p.cena.p.0-372.), (BAIXO, 626.7-p.cena.p.1)]);
    p.cruzar(110, 144);
    p.andar(&[(ESQ, 224.), (CIMA, 184.)]);
    p.cruzar(113, 147);
    p.andar(&[(ESQ, 64.), (CIMA, 152.)]);
    porta_monzaemon(p, 148, 0);
    p.andar(&[(ESQ, 12.), (CIMA, 104.), (DIR, 16.)]);
    porta_monzaemon(p, 149, 0);
    p.andar(&[(CIMA, 16.)]);
    porta_monzaemon(p, 150, 0);
    p.andar(&[(CIMA, 112.), (ESQ, 24.)]);
    porta_monzaemon(p, 151, 0);
    p.andar(&[(CIMA, 120.), (DIR, 38.), (CIMA, 41.)]);
    visitar(p, 151, 337, false);
    usar_no_campo(p, 22);
    abrir_balcao_etemon(p);
    comprar_etemon(p, &[(22, 3, 300), (38, 8, 50)]);
    sair_balcao_etemon(p);
    let saldo = p.j.f.dinheiro;

    // O atalho atravessaria todo o túnel. Recusar e prosseguir a pé
    // pelo ramal 25 → 126 e pelo lado sul do mineiro, sem outra pedra.
    p.andar(&[(BAIXO, 76.), (ESQ, 328.), (CIMA, 16.)]);
    p.cruzar(51, 109);
    p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
    p.cruzar(52, 111);
    p.andar(&[(ESQ, 432.), (BAIXO, 352.), (ESQ, 120.)]);
    p.cruzar(112, 7);
    p.andar(&[(CIMA, 24.), (ESQ, 344.), (CIMA, 56.), (ESQ, 184.)]);
    p.campo(OK, DT);
    assert!(matches!(p.j.pc.tunel, campanha::EventoTunel::Travessia(7)));
    p.atualizar(COMPARAR, DT);
    roteiro_monte(p, (24, 0));
    cuidar_monzaemon(p);
    p.andar(&[(ESQ, 296.), (BAIXO, 296.), (ESQ, 32.)]);
    p.cruzar(111, 25);
    p.andar(&[(BAIXO, 336.)]);
    p.cruzar(52, 126);
    p.andar(&[
        (CIMA, 16.),
        (DIR, 152.),
        (CIMA, 64.),
        (DIR, 184.),
        (BAIXO, 384.),
        (ESQ, 96.),
        (BAIXO, 16.),
    ]);
    p.cruzar(111, 114);
    p.andar(&[
        (ESQ, 80.),
        (BAIXO, 12.),
        (ESQ, 50.),
        (BAIXO, 53.),
        (ESQ, 220.),
        (CIMA, 65.),
        (ESQ, 100.),
    ]);
    p.cruzar(111, 113);
    p.andar(&[(ESQ, 112.), (CIMA, 124.), (ESQ, 224.), (CIMA, 136.)]);
    visitar(p, 113, 333, false);

    fn voar(p: &mut Percurso, destino: usize) {
        usar_no_campo(p, 22);
        let saldo = p.j.f.dinheiro;
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 505.), (DIR, 580. - x)]);
        porta_monzaemon(p, 207, 0);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 205.), (DIR, 163. - x)]);
        p.campo(OK, DT);
        assert!(p.j.pc.voo.is_some());
        if destino == 79 {
            p.atualizar(BAIXO, DT);
            if p.j.f.campanha.flag(190) {
                p.atualizar(BAIXO, DT);
            }
        }
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo);
        p.atualizar(OK, DT);
        assert_eq!(
            p.j.f.dinheiro,
            saldo - if destino == 79 { 1500 } else { 1000 }
        );
        p.falas(1);
        roteiro_monte(p, (destino, 9));
        cuidar_monzaemon(p);
    }
    // Descer do mirante. A fortaleza continua desocupada depois
    // da última luta de Ogremon no túnel.
    voar(p, 38);
    p.andar(&[(CIMA, 30.), (DIR, 58.)]);
    p.campo(OK, DT);
    p.esperar_canion();
    for i in 0..=1 {
        assert_eq!(
            p.j.f.campanha.fala_canion(),
            Some((campanha::CenaCanion::Elevador, i))
        );
        p.atualizar(if i == 0 { OK } else { COMPARAR }, DT);
        p.esperar_canion();
    }
    roteiro_monte(p, (41, 2));
    p.andar(&[(ESQ, 139.558), (BAIXO, 416.611), (ESQ, 62.)]);
    p.cruzar(110, 40);
    p.andar(&[(ESQ, 96.), (BAIXO, 8.), (ESQ, 360.), (CIMA, 56.)]);
    p.cruzar(51, 45);
    p.andar(&[
        (CIMA, 70.728),
        (DIR, 38.256),
        (CIMA, 64.),
        (DIR, 38.),
        (CIMA, 88.),
        (ESQ, 29.),
        (CIMA, 10.),
    ]);
    p.cruzar(111, 46);
    p.andar(&[
        (ESQ, 113.404),
        (CIMA, 93.435),
        (ESQ, 79.),
        (CIMA, 82.),
        (DIR, 24.),
    ]);
    p.cruzar(111, 47);
    p.andar(&[(CIMA, 69.), (DIR, 256.), (CIMA, 39.)]);
    p.cruzar(111, 48);
    p.andar(&[(CIMA, 220.), (ESQ, 136.), (CIMA, 96.)]);
    visitar(p, 48, 334, false);

    // No Bosque Antigo, desviar dos dois selvagens pelo sul. A
    // passagem estreita por 80/111 é dinâmica, como na primeira ida.
    voar(p, 79);
    let (x, y) = p.cena.p;
    p.andar(&[(BAIXO, 317.442 - y), (ESQ, x - 19.738), (CIMA, 64.)]);
    p.cruzar(111, 80);
    p.andar(&[(DIR, 56.), (CIMA, 312.), (ESQ, 40.), (CIMA, 28.)]);
    porta_monzaemon(p, 81, 0);
    p.andar(&[(ESQ, 104.), (CIMA, 496.)]);
    p.cruzar(111, 82);
    p.andar(&[(DIR, 72.), (CIMA, 428.), (ESQ, 32.)]);
    p.cruzar(111, 83);
    cuidar_monzaemon(p);
    p.andar(&[
        (CIMA, 32.),
        (ESQ, 352.),
        (CIMA, 184.),
        (ESQ, 32.),
        (CIMA, 24.),
        (ESQ, 16.),
        (CIMA, 160.),
        (ESQ, 104.),
        (CIMA, 24.),
    ]);
    p.cruzar(111, 84);
    p.andar(&[(ESQ, 102.)]);
    p.cruzar(112, 87);
    p.andar(&[(ESQ, 120.), (CIMA, 384.)]);
    p.cruzar(111, 86);
    p.andar(&[(DIR, 34.), (CIMA, 210.)]);
    visitar(p, 86, 335, true);
    assert_eq!(p.j.f.campanha.cidade().len(), 50);
    assert_eq!(p.j.f.campanha.prosperidade(), 100);
    assert_eq!(p.j.f.dinheiro, saldo - 2500);
    assert_eq!(p.j.f.geracao(), geracao);
    assert!(!p.j.pc.salva());
    usar_no_campo(p, 22);
    assert_eq!(p.cena.id, 204);
    p.foto("geracao-vila-completa");
}
