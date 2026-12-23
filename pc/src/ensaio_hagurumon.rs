// Tinmon já abriu a porta. Recuperar a peça de Hagurumon sem editar a
// ficha, sem alterar os sorteios e sem revelar a porta certa ao teste.
fn resgatar_hagurumon(p: &mut Percurso) {
    fn recuperar(p: &mut Percurso) {
        while p.j.f.pv < p.j.f.max && bolsa::quantidade(&p.j.f, 0) > 0 {
            usar_no_campo(p, 0);
        }
        while p.j.f.pm < p.j.f.criacao.atributos[1] && bolsa::quantidade(&p.j.f, 4) > 0 {
            usar_no_campo(p, 4);
        }
    }

    fn tentar(p: &mut Percurso, porta: u8) -> bool {
        let origem = p.cena.id;
        let cel = p.ilha.area(origem).unwrap().celula(p.cena.p.0, p.cena.p.1);
        assert_eq!(campanha::celula_brinquedo(origem, cel, p.cena.p), porta);
        let pv = p.j.f.pv;
        p.campo(OK, DT);
        if p.j.modo == Modo::Conversa {
            assert_eq!(p.j.autor, "Armadilha");
            assert_eq!(p.j.f.pv, (pv - p.j.f.max / 10).max(1));
            p.falas(1);
            if p.j.f.pv < p.j.f.max / 2 {
                recuperar(p);
            }
            return false;
        }
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, origem + 1);
        assert_eq!(p.j.f.pv, pv);
        true
    }

    fn passar148(p: &mut Percurso) {
        let (x, y) = p.cena.p;
        if x < 180. {
            p.andar(&[(ESQ, 12.), (CIMA, 104.), (DIR, 16.)]);
        } else {
            // Na volta, a entrada 3 desemboca ao norte do sentinela
            // central. Afastar-se dele na direção vertical.
            p.andar(&[(CIMA, y - 115.825), (ESQ, x - 157.119)]);
        }
        if tentar(p, 82) {
            return;
        }
        p.andar(&[(ESQ, 20.), (CIMA, 4.)]);
        if tentar(p, 81) {
            return;
        }
        p.andar(&[(BAIXO, 8.), (DIR, 124.)]);
        assert!(tentar(p, 83));
    }

    fn passar150(p: &mut Percurso) {
        p.andar(&[(CIMA, 112.), (ESQ, 24.)]);
        if tentar(p, 82) {
            return;
        }
        p.andar(&[(ESQ, 76.), (BAIXO, 8.), (ESQ, 20.)]);
        if tentar(p, 81) {
            return;
        }
        p.andar(&[(DIR, 116.), (CIMA, 24.)]);
        assert!(tentar(p, 83));
    }

    assert_eq!((p.cena.id, p.j.f.amigo), (146, 14));
    assert_eq!(p.j.f.campanha.prosperidade(), 96);
    assert!(p.j.f.campanha.flag(349) && !p.j.f.campanha.flag(270));
    let saldo = p.j.f.dinheiro;
    let lista = crate::combate::aprendidos(&p.j);
    original::abrir_menu(&mut p.j);
    for b in [DIR, OK, DIR] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.pc.tela, Pagina::Digimon);
    for id in std::iter::once(11).chain(lista.iter().filter_map(|v| (v.0 != 11).then_some(v.0))) {
        if p.j.f.equipados.contains(&id) == (id == 11) {
            continue;
        }
        let pos = lista.iter().position(|g| g.0 == id).unwrap();
        for _ in 0..lista.len() {
            if p.j.escolha == pos {
                break;
            }
            p.atualizar(BAIXO, DT);
        }
        assert_eq!(p.j.escolha, pos);
        p.atualizar(OK, DT);
    }
    assert_eq!(p.j.f.equipados, [11]);
    for b in [VOLTAR, 0, VOLTAR] {
        p.atualizar(b, DT);
    }
    cuidar_monzaemon(p);
    recuperar(p);
    p.andar(&[(ESQ, 64.), (BAIXO, 320.)]);
    p.cruzar(110, 144);
    p.andar(&[(ESQ, 224.), (CIMA, 184.)]);
    p.cruzar(113, 147);
    p.andar(&[(ESQ, 64.), (CIMA, 152.)]);
    porta_monzaemon(p, 148, 0);
    for _ in 0..25 {
        cuidar_monzaemon(p);
        passar148(p);
        // Só há passagem física livre para a porta do meio do biplano.
        // Se houver uma armadilha, voltar andando, sair e entrar de novo.
        p.andar(&[(CIMA, 16.)]);
        if tentar(p, 82) {
            break;
        }
        p.andar(&[(BAIXO, 16.)]);
        porta_monzaemon(p, 148, 3);
    }
    assert_eq!(p.cena.id, 150);
    passar150(p);
    assert_eq!(p.cena.id, 151);
    cuidar_monzaemon(p);
    recuperar(p);
    p.andar(&[(CIMA, 130.)]);
    assert!(bolsa::cabe_uma(&p.j.f, 120));
    p.campo(OK, DT);
    fn pausar_urso(p:&mut Percurso){
        for _ in 0..175{
            if !campanha::pausa_waru(&p.j){return}
            if std::env::var_os("DW_VIDEO_BRINQUEDOS").is_some() {
                let f=p.j.pc.waru.unwrap();
                let q=(f.q/(20.*DT)).round() as usize;
                if f.i==9 && q>=63 {foto_de_cena(p,&format!("video-caixa-{q:04}"));}
                if f.i==27 {foto_de_cena(p,&format!("video-peca-{q:04}"));}
            }
            p.atualizar(0,DT);
        }
        panic!("WaruMonzaemon não liberou a fala")
    }
    for n in 2..6 {
        pausar_urso(p);
        assert_eq!(p.j.pc.waru.unwrap().i,n);
        p.atualizar(OK,DT);
    }
    assert!(matches!(p.j.pc.brinquedo,campanha::EventoBrinquedo::Caixas));
    p.atualizar(BAIXO,DT);
    assert_eq!(p.j.escolha,1);
    foto_de_cena(p,"geracao-caixas");
    p.atualizar(OK,DT);
    assert_eq!(p.j.pc.waru.unwrap().i,9);
    for q in 0..63 {
        if std::env::var_os("DW_VIDEO_BRINQUEDOS").is_some() {
            foto_de_cena(p,&format!("video-caixa-{q:04}"));
        }
        p.atualizar(0,DT);
    }
    foto_de_cena(p,"geracao-saida-urso");
    for n in 9..=19 {
        pausar_urso(p);
        assert_eq!(p.j.pc.waru.unwrap().i,n);
        p.atualizar(OK,DT);
    }
    pausar_urso(p);
    p.campo(0,DT);
    let inimigo =
        p.j.luta
            .as_ref()
            .expect("WaruMonzaemon na caixa pequena")
            .ativo();
    assert_eq!((inimigo.id, inimigo.max), (70, 5200));
    p.foto("geracao-warumonzaemon");
    combate_com_curas(p);
    let l = p.j.luta.as_ref().unwrap();
    println!(
        "WaruMonzaemon fase {}, PV {} x {}, {} curas, {} discos, {} Bits",
        l.fase,
        l.ativo().pv,
        p.j.f.pv,
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4),
        p.j.f.dinheiro
    );
    assert_eq!((l.fase, l.ativo().pv), (3, 0));
    assert_eq!(p.j.f.dinheiro, saldo + 3500);
    p.atualizar(OK, DT);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    for n in (20..=34).chain(std::iter::once(36)) {
        pausar_urso(p);
        assert_eq!(p.j.modo,Modo::Conversa);
        assert_eq!(p.j.pc.waru.unwrap().i,n);
        if n==27 {foto_de_cena(p,"geracao-peca");}
        if n==36 {foto_de_cena(p,"geracao-engrenagem");}
        p.atualizar(OK,DT);
    }
    assert_eq!(p.j.modo,Modo::Atlas);
    assert_eq!(bolsa::quantidade(&p.j.f,120),1);
    assert!(p.j.f.campanha.flag(270)&&!p.j.f.campanha.flag(214));
    p.campo(0,DT);
    let (x,y)=p.cena.p;
    assert!((x-155.625).hypot(y-249.834)<0.25);
    p.andar(&[(DIR,192.-x),(BAIXO,351.-y)]);
    porta_monzaemon(p, 150, 2);
    p.andar(&[(BAIXO, 12.), (DIR, 60.), (BAIXO, 120.)]);
    porta_monzaemon(p, 149, 2);
    p.andar(&[(BAIXO, 16.)]);
    porta_monzaemon(p, 148, 3);
    let y = p.cena.p.1;
    p.andar(&[(DIR, 34.), (BAIXO, 220.513 - y), (ESQ, 8.), (BAIXO, 24.)]);
    porta_monzaemon(p, 147, 1);
    cuidar_monzaemon(p);

    p.andar(&[(BAIXO, 184.)]);
    p.cruzar(110, 144);
    p.andar(&[(BAIXO, 104.), (DIR, 208.)]);
    p.cruzar(112, 146);
    p.andar(&[(CIMA, 280.), (DIR, 40.)]);
    p.campo(OK, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, 120), 0);
    assert!(!p.j.f.campanha.flag(350) && !p.j.f.campanha.flag(214));
    falar_tinmon(p,0..=15);
    assert!(p.j.f.campanha.flag(350) && p.j.f.campanha.flag(214));
    assert!(p.j.f.campanha.recrutou(14));
    assert_eq!(p.j.f.campanha.prosperidade(), 99);
    assert_eq!(p.j.f.campanha.cidade().len(), 49);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.amigo, 14);
    assert!(!p.j.pc.salva());
    println!(
        "Monzaemon, {} moradores e {} de prosperidade, dia {} min {:.2}",
        p.j.f.campanha.cidade().len(),
        p.j.f.campanha.prosperidade(),
        p.j.f.dia,
        p.j.f.minutos
    );
}
