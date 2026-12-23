// Continuação de ensaio_continuo.rs. As três funções públicas ao roteiro
// terminam no piso 35/51. O chamador controla o X e os eventos de 52/57.
fn acesso_mansao(p: &mut Percurso) {
    assert_eq!((p.cena.id, p.j.f.amigo), (137, 42));
    assert_eq!((p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()), (42, 80));
    assert!(p.j.dados.virus(p.j.f.amigo));
    assert!(p.j.f.campanha.recrutou(23) && p.j.f.campanha.recrutou(37));
    assert!(!p.j.f.campanha.flag(128));
    let saldo = p.j.f.dinheiro;
    let media = bolsa::quantidade(&p.j.f, 1);
    usar_no_campo(p, 22);
    cuidar_etemon(p);
    abrir_balcao_etemon(p);
    // Usar o estoque de fato. Conservar a cura M recebida em FRZL15
    // e as restaurações. Separar um Piloto para o jornal e dois de reserva.
    comprar_etemon(p, &[(22, 3, 300), (32, 4, 300), (4, 16, 300)]);
    let pequenas = bolsa::quantidade(&p.j.f, 0);
    let meta = (pequenas + p.j.f.dinheiro / 100).min(55);
    comprar_etemon(p, &[(0, meta, 100)]);
    assert_eq!(bolsa::quantidade(&p.j.f, 1), media);
    assert!(bolsa::quantidade(&p.j.f, 0) >= 30);
    assert!(bolsa::quantidade(&p.j.f, 4) >= 16);
    sair_balcao_etemon(p);
    cuidar_etemon(p);
    println!("Suprimentos na praça para Etemon, {} Bits gastos, {} restantes, {} curas P, {} M, {} discos PM, {} Pilotos",
        saldo - p.j.f.dinheiro, p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 0), media,
        bolsa::quantidade(&p.j.f, 4), bolsa::quantidade(&p.j.f, 22));
    ponte_etemon(p);
    selva_ao_cemiterio(p);
}

fn selva_ao_cemiterio(p: &mut Percurso) {
    assert_eq!(p.cena.id, 9);
    let antes = (p.j.f.pv, p.j.f.pm, p.j.f.dinheiro);
    p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
    p.cruzar(112, 11);
    p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
    p.cruzar(111, 12);
    cuidar_etemon(p);
    p.andar(&[(BAIXO, 64.), (DIR, 224.), (CIMA, 184.), (DIR, 64.)]);
    p.cruzar(110, 13);
    p.andar(&[
        (CIMA, 144.), (DIR, 280.), (CIMA, 160.),
        (DIR, 32.), (CIMA, 216.), (ESQ, 24.),
    ]);
    p.cruzar(110, 34);
    // Alinhar x=416,33 entre os inimigos da trilha de DGHA01.
    p.andar(&[(CIMA, 280.), (DIR, 206.), (CIMA, 284.), (ESQ, 12.)]);
    p.cruzar(110, 35);
    cuidar_etemon(p);
    // Caminho de Bakemon pela direita. Atravessar o cemitério ao norte
    // da árvore, sem tocar nos monstros da visita posterior ao convite.
    p.andar(&[(DIR, 280.), (CIMA, 368.), (ESQ, 232.), (CIMA, 156.)]);
    assert_eq!(p.ilha.area(35).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    assert_eq!(p.j.f.dinheiro, antes.2);
    assert!(p.j.f.pv >= antes.0 && p.j.f.pm >= antes.1);
    assert!(p.j.luta.is_none() && p.j.modo == Modo::Atlas);
    assert_eq!(p.j.f.criacao.erros, 0);
}

fn bife_do_cemiterio(p: &mut Percurso) {
    assert_eq!(p.cena.id, 35);
    assert!(p.j.f.campanha.flag(348) && !p.j.f.campanha.flag(128));
    assert_eq!(bolsa::quantidade(&p.j.f, 122), 0);
    assert!(bolsa::cabe_uma(&p.j.f, 122));
    // 52/58 traz a (321,39;139,56). Também cobre o spawn bruto 35/0.
    let (x, y) = p.cena.p;
    assert!((x - 322.).hypot(y - 138.) < 8.);
    p.andar(&[(BAIXO, 207. - y)]);
    assert!(p.j.f.no_chao.iter().any(|q| q.area == 35 && q.item == 122));
    p.foto("mansao-bife-no-cemiterio");
    p.campo(OK, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, 122), 1);
    p.campo(0, DT);
    assert!(!p.j.f.no_chao.iter().any(|q| q.item == 122));
    cuidar_etemon(p);
    p.andar(&[(CIMA, 110.)]);
    assert_eq!(p.ilha.area(35).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
}

fn jornal_da_mansao(p: &mut Percurso) {
    use campanha::EventoBosque::{Jornal, JornalEscolha};
    assert_eq!(p.cena.id, 52);
    let ponto = p.ilha.area(52).unwrap().spawn(4).unwrap();
    assert!((p.cena.p.0 - ponto.0).hypot(p.cena.p.1 - ponto.1) < 1.);
    let c = &p.j.f.campanha;
    assert!(c.flag(128) && c.flag(266) && !c.flag(356) && !c.flag(226));
    assert!(c.flag(154) && c.recrutou(35));
    let saldo = p.j.f.dinheiro;
    let pilotos = bolsa::quantidade(&p.j.f, 22);
    usar_no_campo(p, 22);
    cuidar_etemon(p);
    p.andar(&[(ESQ, 12.)]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 108.), (DIR, 164.), (BAIXO, 148.), (DIR, 80.)]);
    assert_eq!(p.ilha.area(180).unwrap().celula(p.cena.p.0, p.cena.p.1), 82);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Conversa);
    let minuto = p.j.f.minutos;
    p.atualizar(0, 0.30);
    // A edição 8 já foi lida para Vademon, mas continua sendo a mais
    // recente. A edição 7 só existe depois de recrutar SkullGreymon.
    assert!(matches!(p.j.pc.bosque, Jornal(8)));
    p.atualizar(ESQ, DT);
    assert!(matches!(p.j.pc.bosque, Jornal(6)));
    assert!(p.j.f.campanha.flag(266) && !p.j.f.campanha.flag(356));
    foto_de_cena(p, "mansao-jornal-6");
    p.atualizar(OK, DT);
    assert!(matches!(p.j.pc.bosque, JornalEscolha(6)));
    assert!(!p.j.f.campanha.flag(266) && p.j.f.campanha.flag(356));
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.minutos, minuto);
    p.andar(&[
        (ESQ, 80.), (CIMA, 148.), (ESQ, 164.), (BAIXO, 8.),
        (DIR, 88.), (BAIXO, 88.), (DIR, 248.), (CIMA, 32.),
    ]);
    p.cruzar(53, 9);
    selva_ao_cemiterio(p);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), pilotos - 1);
    assert!(p.j.f.campanha.flag(356));
    assert_eq!(p.j.f.amigo, 42);
}
