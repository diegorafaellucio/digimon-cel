// Trechos isolados com teclas reais, sem abrir os cartões do jogador.
fn lago(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.f.original = true;
    j.f.amigo = 3;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Agumon".into();
    j.f.minutos = 480.;
    j.f.dinheiro = 1250;
    j.f.comida = 4;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.pc.tela = Pagina::Fora;
    j.veio = Modo::Campo;
    j.modo = Modo::Atlas;
    j.preparar(true);
    let (tecla, abrir, quadro, foto, fim, _luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);

    let ate_opcao = |j: &mut Jogo, s: &mut Som| {
        for _ in 0..32 {
            if !j.f.campanha.mais_falas() {
                return;
            }
            passo(j, s, OK)
        }
        panic!("diálogo sem opção")
    };
    j.f.coleta = serde_json::from_value(serde_json::json!({"sorte":473})).unwrap();
    for (p, id, nome) in [
        ((526.491, 571.415), 69, "cogumelo-feliz"),
        ((424.809, 678.92), 44, "digicogumelo"),
    ] {
        let mut q = abrir(109, p);
        quadro(&mut q, &mut j, t, 0, 0.3);
        foto(nome, t, &j, &q);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(bolsa::quantidade(&j.f, id), 1, "{}", j.fala);
        if j.modo == Modo::Conversa {
            fim(&mut j, &mut s)
        }
    }
    let mut q = abrir(165, (272.94, 546.61));
    quadro(&mut q, &mut j, t, 0, 0.3);
    assert!(j.f.campanha.tem_vara_velha());
    foto("vara-antiga", t, &j, &q);
    fim(&mut j, &mut s);
    let mut q = abrir(8, (314.53, 117.74));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    foto("maquina-lago", t, &j, &q);
    passo(&mut j, &mut s, BAIXO);
    passo(&mut j, &mut s, OK);
    assert_eq!(j.f.dinheiro, 650, "{}", j.fala);
    assert_eq!(bolsa::quantidade(&j.f, 44), 2);
    fim(&mut j, &mut s);
    j.pc.posicao = Some((8, (387., 237.)));
    let mut q = abrir(8, (387., 237.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    original::abrir_menu(&mut j);
    passo(&mut j, &mut s, ESQ);
    assert_eq!(j.escolha, 6);
    t.px.copy_from_slice(&q.fundo);
    original::painel(t, &j, a);
    t.salvar(&dst.join("classico-menu-pesca.png"));
    passo(&mut j, &mut s, OK);
    passo(&mut j, &mut s, OK);
    j.pc.pesca.as_ref().unwrap().cena(t, &j, a, m);
    t.salvar(&dst.join("classico-praia-pesca.png"));
    passo(&mut j, &mut s, COMPARAR);
    assert_eq!(j.f.comida, 4);
    j.pc.posicao = Some((6, (730., 142.)));
    let mut q = abrir(6, (730., 142.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    j.f.minutos = 600.;
    for tipo in [0, 3] {
        crate::pesca::ensaiar(&mut j, m, a, t, &mut s, dst, tipo);
        foto(if tipo == 0 { "anchova" } else { "truta" }, t, &j, &q);
        fim(&mut j, &mut s);
    }
    j.f.minutos = 480.;
    crate::pesca::ensaiar(&mut j, m, a, t, &mut s, dst, 6);
    ate_opcao(&mut j, &mut s);
    foto("guardiao", t, &j, &q);
    passo(&mut j, &mut s, OK);
    assert!(j.f.campanha.recrutou(10));
    assert_eq!(bolsa::quantidade(&j.f, 115), 1);
    ate_opcao(&mut j, &mut s);
    foto("flauta", t, &j, &q);
    passo(&mut j, &mut s, OK);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.travessia(), Some((105, 0)));
    j.pc.posicao = None;
    let mut q = abrir(105, (357.28, 53.68));
    cruzar(&mut q, &mut j, t, 106);
    let mut q = abrir(106, (776.58, 359.37));
    cruzar(&mut q, &mut j, t, 107);
    // Pré-requisito isolado deste trecho da campanha. Greymon já veio para a cidade.
    let mut c = serde_json::to_value(&j.f.campanha).unwrap();
    c["flags"].as_array_mut().unwrap().push(205.into());
    j.f.campanha = serde_json::from_value(c).unwrap();
    for (mapa, p, id, nome, saida) in [
        (107, (109.16, 258.8), 19, "kabuterimon", (63.98, 486.31)),
        (108, (280., 154.), 51, "kuwagamon", (617.832, 368.594)),
    ] {
        if mapa == 108 {
            let mut q = abrir(106, (95.99, 364.74));
            cruzar(&mut q, &mut j, t, 108);
        }
        let mut q = abrir(mapa, p);
        quadro(&mut q, &mut j, t, 0, 0.3);
        quadro(&mut q, &mut j, t, OK, 0.04);
        ate_opcao(&mut j, &mut s);
        passo(&mut j, &mut s, BAIXO);
        foto(nome, t, &j, &q);
        passo(&mut j, &mut s, OK);
        if mapa == 108 { assert!(!j.f.campanha.recrutou(id)); }
        fim(&mut j, &mut s);
        assert!(j.f.campanha.recrutou(id), "{nome} {}", j.fala);
        let mut q = abrir(mapa, saida);
        cruzar(&mut q, &mut j, t, 106);
    }
    let mut q = abrir(106, (435.5, 493.194));
    cruzar(&mut q, &mut j, t, 105);
    let mut q = abrir(105, (559.59, 453.29));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    passo(&mut j, &mut s, OK);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.travessia(), Some((6, 0)));
    // Três cartas de 100 pontos para verificar a baixa e a retirada da outra vara.
    let mut c = serde_json::to_value(&j.f.campanha).unwrap();
    c["album"] = serde_json::json!({"copias":[1,3]});
    c["flags"].as_array_mut().unwrap().push(122.into());
    j.f.campanha = serde_json::from_value(c).unwrap();
    let mut q = abrir(141, (353.50, 252.07));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.pc.lago, crate::campanha::EventoLago::Merito);
    foto("merito", t, &j, &q);
    for k in [OK, OK, OK, OK, COMPARAR, BAIXO, OK, CIMA, CIMA] {
        passo(&mut j, &mut s, k);
    }
    foto("vara-incrivel", t, &j, &q);
    passo(&mut j, &mut s, OK);
    assert_eq!(j.f.campanha.vara(), Some(1), "{}", j.fala);
    passo(&mut j, &mut s, COMPARAR);
    passo(&mut j, &mut s, COMPARAR);
    assert_eq!(j.modo, Modo::Atlas);
}
