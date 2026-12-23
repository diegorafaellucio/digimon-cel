// Teste por trechos em uma ficha descartável. O jornal requer Shellmon
// e prosperidade prévia, sem antecipar nenhuma flag da mansão.
fn mansao(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.f.original = true;
    j.f.amigo = 3;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Bisco".into();
    j.f.minutos = 480.;
    j.f.comida = 4;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.f.campanha=serde_json::from_value(serde_json::json!({"flags":[203,246,232,217,204,218,231,250,237,239,255,213,227,205,258,222,249,245,225,236,233,209,238,241,211,234,221,235],"sorte":4345})).unwrap();
    let inicio = j.f.campanha.prosperidade();
    assert!(inicio >= 35 && !j.f.campanha.recrutou(26));
    j.pc.tela = Pagina::Fora;
    j.veio = Modo::Campo;
    j.modo = Modo::Atlas;
    j.preparar(true);
    let (tecla, abrir, quadro, foto, fim, luta, _cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let usar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela| {
        quadro(q, j, t, 0, 0.30);
        if j.modo == Modo::Atlas {
            quadro(q, j, t, OK, 0.04)
        }
    };
    use campanha::CenaSkullGreymon::*;
    let mostrar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, s: &mut Som| {
        for _ in 0..450 {
            if j.pc.cena_skullgreymon.is_none() {
                quadro(q, j, t, 0, 0.);
                return;
            }
            j.atualizar(tecla(0), 1. / 30., s, m);
        }
        panic!("A cena não avançou: {:?}", j.f.campanha.fala_skullgreymon());
    };
    let cruzar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, dest: usize, s: &mut Som| {
        usar(q, j, t);
        if j.modo == Modo::Conversa {
            fim(j, s);
            let (alvo, k) = j.f.campanha.travessia().expect("porta de roteiro");
            assert_eq!(alvo, dest);
            *q = abrir(alvo, ilha.area(alvo).unwrap().spawn(k).unwrap());
            quadro(q, j, t, 0, 0.3);
        } else {
            for _ in 0..11 {
                quadro(q, j, t, 0, 0.05);
            }
        }
        assert_eq!(q.id, dest);
        if j.f.campanha.fala_skullgreymon().is_some() {
            let pv = j.f.pv;
            let queda = j.f.campanha.fala_skullgreymon() == Some((Queda, 2));
            fim(j, s);
            if queda {
                assert_eq!(j.f.pv, (pv - j.f.max * 30 / 100).max(1));
            }
            quadro(q, j, t, 0, 0.);
        }
    };
    let mut q = abrir(35, (325., 97.));
    usar(&mut q, &mut j, t);
    assert!(j.fala.contains("Vírus"), "{}", j.fala);
    foto("forca-negra", t, &j, &q);
    fim(&mut j, &mut s);
    j.f.amigo = 11;
    let mut q = abrir(52, (185.56, 308.4));
    usar(&mut q, &mut j, t);
    assert!(j.fala.contains("trancada"));
    fim(&mut j, &mut s);
    for (id, p, d) in [
        (35, (325., 97.), 52),
        (52, (480., 253.), 57),
        (57, (262., 416.), 56),
        (56, (204., 489.), 54),
        (54, (309., 481.), 55),
    ] {
        let mut q = abrir(id, p);
        cruzar(&mut q, &mut j, t, d, &mut s);
    }
    let mut q = abrir(55, (159., 290.));
    usar(&mut q, &mut j, t);
    assert_eq!(j.f.campanha.fala_skullgreymon(), Some((Chave, 0)));
    j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    mostrar(&mut q, &mut j, t, &mut s);
    assert_eq!(bolsa::quantidade(&j.f, 119), 1);
    foto("chave-mansao", t, &j, &q);
    fim(&mut j, &mut s);
    for (id, p, d) in [
        (55, (288., 281.), 52),
        (52, (480., 253.), 57),
        (57, (322., 284.), 58),
        (58, (287., 413.), 51),
        (51, (576.71, 614.91), 63),
        (63, (566., 462.), 53),
        (53, (130., 200.), 63),
        (63, (564., 329.), 62),
        (62, (424., 394.), 66),
    ] {
        let mut q = abrir(id, p);
        cruzar(&mut q, &mut j, t, d, &mut s);
    }
    // Conferir as duas escolhas da biblioteca antes de descer à cripta.
    let mut q = abrir(53, (571., 137.));
    cruzar(&mut q, &mut j, t, 64, &mut s);
    let mut q = abrir(64, (329., 289.));
    usar(&mut q, &mut j, t);
    j.atualizar(tecla(COMPARAR), 1. / 30., &mut s, m);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.travessia(), None);
    usar(&mut q, &mut j, t);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.travessia(), Some((57, 4)));
    let mut q = abrir(66, (265., 318.));
    usar(&mut q, &mut j, t);
    assert_eq!(j.f.campanha.fala_skullgreymon(), Some((Cripta, 1)));
    mostrar(&mut q, &mut j, t, &mut s);
    foto("cripta", t, &j, &q);
    fim(&mut j, &mut s);
    assert_eq!(bolsa::quantidade(&j.f, 123), 1);
    quadro(&mut q, &mut j, t, 0, 0.);
    let mut q = abrir(66, (204., 426.));
    cruzar(&mut q, &mut j, t, 62, &mut s);
    let mut q = abrir(56, (344., 346.));
    usar(&mut q, &mut j, t);
    mostrar(&mut q, &mut j, t, &mut s);
    j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    mostrar(&mut q, &mut j, t, &mut s);
    assert_eq!(bolsa::quantidade(&j.f, 123), 0);
    foto("geladeira", t, &j, &q);
    fim(&mut j, &mut s);
    let mut q = abrir(35, (328., 207.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    foto("bife", t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(bolsa::quantidade(&j.f, 122), 1);
    quadro(&mut q, &mut j, t, 0, 0.04);
    assert!(!j.f.no_chao.iter().any(|q| q.item == 122));
    let mut q = abrir(66, (265., 318.));
    usar(&mut q, &mut j, t);
    assert_eq!(bolsa::quantidade(&j.f, 122), 0);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.travessia(), Some((224, 0)));
    let mut q = abrir(224, ilha.area(224).unwrap().spawn(0).unwrap());
    quadro(&mut q, &mut j, t, 0, 0.3);
    mostrar(&mut q, &mut j, t, &mut s);
    foto("jantar", t, &j, &q);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.travessia(), Some((52, 4)));
    let mut q = abrir(180, (656., 332.));
    usar(&mut q, &mut j, t);
    assert!(matches!(j.pc.bosque, campanha::EventoBosque::Jornal(6)));
    j.atualizar(tecla(0), 0.30, &mut s, m);
    foto("jornal-6", t, &j, &q);
    fim(&mut j, &mut s);
    for (id, k) in [(55, 1), (66, 0), (52, 0)] {
        let mut q = abrir(id, ilha.area(id).unwrap().spawn(k).unwrap());
        quadro(&mut q, &mut j, t, 0, 0.3);
        if id == 52 {
            mostrar(&mut q, &mut j, t, &mut s);
            j.atualizar(tecla(OK), 1. / 30., &mut s, m);
            mostrar(&mut q, &mut j, t, &mut s);
            foto("devimon", t, &j, &q);
        }
        assert_eq!(j.modo, Modo::Conversa, "Busca em {id} {:?}", q.p);
        fim(&mut j, &mut s);
        quadro(&mut q, &mut j, t, 0, 0.);
    }
    for (id, p, d) in [(52, (677., 474.), 60), (60, (329., 382.), 68)] {
        let mut q = abrir(id, p);
        cruzar(&mut q, &mut j, t, d, &mut s);
    }
    j.f.criacao.atributos = [9999, 9000, 990, 990, 990, 990];
    j.f.pv = 9999;
    j.f.max = 9999;
    j.f.pm = 9000;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    for (id, p, ator, pv, bits, nome) in [
        (68, (158., 163.), 90, 4800, 3000, "tekkamon"),
        (221, (559., 216.), 148, 5800, 3500, "skullgreymon"),
    ] {
        let mut q = abrir(id, p);
        quadro(&mut q, &mut j, t, 0, 0.3);
        assert_eq!(j.modo, Modo::Conversa, "Chefe {id} {:?}", q.p);
        for _ in 0..360 {
            if j.luta.is_some() {
                break;
            }
            let k = if j.pc.cena_skullgreymon.is_some() {
                0
            } else {
                OK
            };
            j.atualizar(tecla(k), 1. / 30., &mut s, m);
        }
        quadro(&mut q, &mut j, t, 0, 0.);
        foto(&format!("{nome}-inicio"), t, &j, &q);
        luta(&mut q, &mut j, t, &mut s, ator, pv, bits, nome);
        quadro(&mut q, &mut j, t, 0, 0.);
        assert_eq!(j.f.campanha.prosperidade(), inicio);
        if id == 68 {
            let mut q = abrir(68, (158.53, 143.05));
            // O prêmio garantido de Tekkamon cai bem à frente da saída.
            usar(&mut q, &mut j, t);
            assert_eq!(bolsa::quantidade(&j.f, 20), 1);
            cruzar(&mut q, &mut j, t, 67, &mut s);
            let mut q = abrir(67, (532.73, 344.03));
            usar(&mut q, &mut j, t);
            assert_eq!(j.f.campanha.fala_skullgreymon(), Some((Cela, 0)));
            assert!(j.fala.contains("Myotismon"));
            fim(&mut j, &mut s);
            let mut q = abrir(67, (605., 16.));
            cruzar(&mut q, &mut j, t, 221, &mut s);
        }
    }
    let mut q = abrir(221, (13., 333.));
    cruzar(&mut q, &mut j, t, 67, &mut s);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    let mut q = abrir(67, (585., 378.));
    usar(&mut q, &mut j, t);
    assert_eq!(j.f.campanha.fala_skullgreymon(), Some((Resgate, 0)));
    j.atualizar(tecla(OK), 1. / 30., &mut s, m);
    mostrar(&mut q, &mut j, t, &mut s);
    assert!(!j.f.campanha.flag(226));
    foto("resgate-myotismon", t, &j, &q);
    fim(&mut j, &mut s);
    assert!(j.f.campanha.recrutou(26));
    assert_eq!(j.f.campanha.prosperidade(), inicio + 3);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    let mut npcs = Vec::new();
    j.f.campanha.povoar_hora(67, 8, &mut npcs);
    assert!(npcs.is_empty());
    assert_eq!(j.f.campanha.prosperidade(), inicio + 3);
}
