// Trechos isolados com teclas reais, sem abrir os cartões do jogador.
fn brinquedos(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.f.original = true;
    j.f.amigo = 11;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Bisco".into();
    j.f.minutos = 480.;
    j.f.dinheiro = 1250;
    j.f.comida = 4;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.pc.tela = Pagina::Fora;
    j.veio = Modo::Campo;
    j.modo = Modo::Atlas;
    j.preparar(true);
    let (tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);

    j.f.campanha = serde_json::from_value(serde_json::json!({"sorte":193})).unwrap();
    let usar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela| {
        quadro(q, j, t, 0, 0.3);
        quadro(q, j, t, OK, 0.04)
    };
    let mut q = abrir(147, (231., 132.));
    usar(&mut q, &mut j, t);
    assert_eq!(j.fala, "Não abre.");
    foto("porta-selada", t, &j, &q);
    fim(&mut j, &mut s);
    let mut q = abrir(145, (433., 273.));
    usar(&mut q, &mut j, t);
    for _ in 0..24 { passo(&mut j,&mut s,0); }
    quadro(&mut q, &mut j, t, 0, 0.);
    foto("fantasia", t, &j, &q);
    for _ in 0..480 {
        if j.modo != Modo::Conversa {
            break;
        }
        passo(&mut j, &mut s, OK)
    }
    assert_eq!(j.modo, Modo::Evoluir);
    for _ in 0..80 {
        passo(&mut j, &mut s, 0)
    }
    assert_eq!(j.f.amigo, 14);
    for _ in 0..16 { passo(&mut j,&mut s,0); }
    assert_eq!(j.modo, Modo::Conversa);
    assert!(j.fala.contains("Ficou ótimo!"));
    quadro(&mut q, &mut j, t, 0, 0.04);
    foto("monzaemon", t, &j, &q);
    fim(&mut j, &mut s);
    let mut q = abrir(146, (439., 304.));
    usar(&mut q, &mut j, t);
    foto("tinmon", t, &j, &q);
    for _ in 0..200 {
        if j.pc.tinmon.is_none(){break;}
        passo(&mut j,&mut s,OK);
    }
    assert!(j.pc.tinmon.is_none() && j.f.campanha.flag(349));
    let mut q = abrir(147, (231., 132.));
    cruzar(&mut q, &mut j, t, 148);
    j.f.criacao.atributos = [9999, 9000, 990, 990, 990, 990];
    j.f.pv = 9999;
    j.f.max = 9999;
    j.f.pm = 9000;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    let mut testou = false;
    for (id, portas) in [
        (148, [(108., 105.), (197., 116.), (295., 126.)]),
        (149, [(144., 229.), (256., 229.), (366., 229.)]),
        (150, [(76., 127.), (172., 112.), (260., 96.)]),
    ] {
        let mut q = abrir(id, ilha.area(id).unwrap().spawn(0).unwrap());
        quadro(&mut q, &mut j, t, 0, 0.30);
        let certa = (0..3)
            .find(|&k| j.f.campanha.porta_brinquedo(id, 81 + k).is_some())
            .unwrap() as usize;
        let mut e = abrir(id, portas[(certa + 1) % 3]);
        let pv = j.f.pv;
        usar(&mut e, &mut j, t);
        assert_eq!(j.f.pv, pv - j.f.max / 10, "{id} {}", j.fala);
        if id == 148 {
            foto("armadilha", t, &j, &e);
            testou = true
        }
        fim(&mut j, &mut s);
        let mut q = abrir(id, portas[certa]);
        cruzar(&mut q, &mut j, t, id + 1);
    }
    assert!(testou);
    let mut q = abrir(151, (192., 219.));
    usar(&mut q, &mut j, t);
    for _ in 0..320 {
        if j.pc.waru.is_some_and(|w|w.i==6) {break;}
        passo(&mut j,&mut s,OK)
    }
    assert_eq!(j.pc.waru.unwrap().i,6);
    quadro(&mut q,&mut j,t,0,0.);
    passo(&mut j, &mut s, BAIXO);
    foto("duas-caixas", t, &j, &q);
    passo(&mut j, &mut s, OK);
    quadro(&mut q, &mut j, t, 0, 0.04);
    fim(&mut j, &mut s);
    luta(&mut q, &mut j, t, &mut s, 70, 5200, 3500, "warumonzaemon");
    quadro(&mut q,&mut j,t,0,0.04);
    assert!((q.p.0-155.625).hypot(q.p.1-249.834)<0.25, "{:?}",q.p);
    assert_eq!(bolsa::quantidade(&j.f, 120), 1);
    assert!(!j.f.campanha.recrutou(14));
    for (area, pos, d) in [
        (151, (192., 351.), 150),
        (150, (262., 243.), 149),
        (149, (256., 247.), 148),
        (148, (115., 238.), 147),
        (147, (292., 340.), 144),
    ] {
        let mut q = abrir(area, pos);
        cruzar(&mut q, &mut j, t, d);
    }
    let mut q = abrir(146, (439., 304.));
    usar(&mut q, &mut j, t);
    assert_eq!(bolsa::quantidade(&j.f, 120), 0);
    assert!(!j.f.campanha.recrutou(14));
    for i in 0..=15{
        for _ in 0..700 {
            if !campanha::pausa_tinmon(&j){break;}
            passo(&mut j,&mut s,0);
        }
        assert_eq!(j.pc.tinmon.unwrap().i,i);
        assert_eq!(j.f.campanha.flag(350),i>=10);
        assert_eq!(j.f.campanha.recrutou(14),i==15);
        if matches!(i,1|4|15) {
            quadro(&mut q,&mut j,t,0,0.04);
            if i!=15 {foto(if i==1 {"hagurumon"} else {"coral-tinmon"},t,&j,&q);}
        }
        if i!=15 {passo(&mut j,&mut s,OK);}
    }
    assert_eq!(j.f.campanha.prosperidade(), 3);
    assert!(j.fala.contains("Monzaemon"));
    foto("fantasia-cidade", t, &j, &q);
    passo(&mut j,&mut s,OK);
    for _ in 0..30 {if j.pc.tinmon.is_none(){break;} passo(&mut j,&mut s,0);}
    assert!(j.pc.tinmon.is_none());
}
