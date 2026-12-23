// O elenco dos cinco mapas depende de outros eventos. Preparar somente esses
// pré-requisitos. Nenhum chaveiro ou ponto de Nanimon na ficha inicial.
fn nanimon(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.f.original = true;
    j.f.amigo = 3;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Bisco".into();
    j.f.minutos = 480.;
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.f.campanha = serde_json::from_value(serde_json::json!({
        "flags":[248,196,134,135,175,150,313,208,330,211,340,341,270,350], "sorte":4455
    }))
    .unwrap();
    let inicio = j.f.campanha.prosperidade();
    j.pc.tela = Pagina::Fora;
    j.veio = Modo::Campo;
    j.modo = Modo::Atlas;
    j.preparar(true);
    let (tecla, abrir, quadro, foto, _, _, _) = controles_campo!(dir, m, ilha, a, dst);
    for i in 0..10 {
        assert!(bolsa::receber(&mut j.f, i, 1));
    }
    assert!(!bolsa::receber(&mut j.f, 10, 1));
    for (a, p, limite) in [
        (113, (122., 155.), 20),
        (48, (287., 134.), 20),
        (86, (243., 104.), 20),
        (220, (550., 139.), 20),
        (151, (231., 194.), 30),
    ] {
        let mut q = abrir(a, p);
        quadro(&mut q, &mut j, t, 0, 0.30);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert!(
            matches!(j.pc.nanimon, Some(campanha::VisitaNanimon::Pergunta(_))),
            "Nanimon {a}, {:?} {} {}",
            q.p,
            j.autor,
            j.fala
        );
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        assert_eq!(j.autor, "Nanimon");
        foto(&format!("nanimon-{a}"), t, &j, &q);
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        assert!(matches!(
            j.pc.nanimon,
            Some(campanha::VisitaNanimon::Fuga(..))
        ));
        for i in 0..32 {
            j.atualizar(tecla(0), 0.05, &mut s, m);
            if j.modo != Modo::Conversa {
                break;
            }
            if i == 17 {
                quadro(&mut q, &mut j, t, 0, 0.);
                foto(&format!("fuga-{a}"), t, &j, &q);
            }
        }
        assert_eq!(j.f.campanha.espacos_mochila(), limite);
        assert_eq!(j.f.campanha.prosperidade(), inicio + u32::from(a == 151));
        if matches!(a, 113 | 151) {
            assert!(j.fala.contains(&limite.to_string()));
            quadro(&mut q, &mut j, t, 0, 0.);
            foto(&format!("chaveiro-{limite}"), t, &j, &q);
            j.atualizar(tecla(OK), 0.03, &mut s, m);
            for i in limite - 10..limite {
                assert!(bolsa::receber(&mut j.f, i as u8, 1));
            }
            assert!(!bolsa::receber(&mut j.f, limite as u8, 1));
            bolsa::abrir(&mut j, false);
            assert_eq!(j.f.ordem_itens.len(), limite);
            j.atualizar(tecla(CIMA), 0.03, &mut s, m);
            assert_eq!(j.escolha, limite - 2);
            t.px.copy_from_slice(&q.fundo);
            bolsa::desenhar(t, &j);
            t.salvar(&dst.join(format!("classico-bolsa-{limite}.png")));
            j.atualizar(tecla(VOLTAR), 0.03, &mut s, m);
            j.atualizar(tecla(0), 0.03, &mut s, m);
            j.atualizar(tecla(VOLTAR), 0.03, &mut s, m);
        }
        assert_eq!(j.modo, Modo::Atlas);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        let mut ns = j.elenco.em(a, 8);
        j.f.campanha.povoar_hora(a, 8, &mut ns);
        assert!(ns.iter().all(|n| n.id != 171));
    }
    assert!(j.f.campanha.recrutou(53));
}
