// Três sorteios independentes em memória. O seletor inicial é fixado para
// exercitar cada rota sem alterar o calendário ou um cartão do jogador.
fn copias(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let (tecla, abrir, quadro, foto, fim, _, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let mut s = Som::silencioso();
    for (valor, origem, p, arena) in [
        (1, 92, (210., 226.), 104),
        (2, 35, (325., 97.), 66),
        (3, 40, (351., 322.), 47),
    ] {
        let mut j = Jogo::novo(dir, Default::default());
        Fluxo::iniciar(&mut j);
        j.pc.tela = Pagina::Fora;
        j.f.original = true;
        j.f.jogador = "Diego".into();
        j.f.parceiro = "Bisco".into();
        j.f.amigo = 9;
        j.f.minutos = 480.;
        j.f.campanha = serde_json::from_value(serde_json::json!({
            "flags":[203,205,206,207,212,50,43,374,88,321,326,354],
            "sorte":784,"copias":{"rota":valor}
        }))
        .unwrap();
        j.modo = Modo::Atlas;
        j.veio = Modo::Campo;
        j.preparar(true);
        let antes = j.f.campanha.prosperidade();
        let casa = |j: &mut Jogo, t: &mut Tela| {
            let mut q = abrir(205, (192.515, 196.45));
            quadro(&mut q, j, t, 0, 0.3);
            let mut ns = j.elenco.em(205, 8);
            j.f.campanha.povoar_hora(205, 8, &mut ns);
            q.abordar(j, *ns.iter().find(|n| n.id == 117).unwrap(), false);
            assert_eq!(j.autor, "Jijimon");
            q
        };
        let q = casa(&mut j, t);
        assert!(j.fala.contains("voltou"), "{}", j.fala);
        if valor == 1 {
            foto("copias-pedido", t, &j, &q)
        }
        fim(&mut j, &mut s);
        j.f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
        j.f.max = 9999;
        j.f.pv = 9999;
        j.f.pm = 9999;
        // Prominence Beam, técnica legítima de Greymon. A cópia tem
        // defesa 800 e pode esgotar os PM de golpes de dano baixo.
        j.f.aprender(1);
        j.f.equipados = vec![1];
        j.f.bolsa = bolsa::vazia();
        j.f.ordem_itens.clear();
        assert!(bolsa::receber(&mut j.f, 3, 50));
        let mut q = abrir(origem, p);
        cruzar(&mut q, &mut j, t, 226);
        assert_eq!(j.modo, Modo::Conversa);
        if valor == 1 {
            foto("copias-labirinto", t, &j, &q)
        }
        fim(&mut j, &mut s);
        for (mapa, p, prox) in [
            (226, (122., 184.), 227),
            (227, (578., 406.), 228),
            (228, (219., 522.), arena),
        ] {
            q = abrir(mapa, p);
            cruzar(&mut q, &mut j, t, prox);
        }
        assert_eq!(j.modo, Modo::Conversa, "arena {arena}");
        foto(&format!("copias-aparicao-{arena}"), t, &j, &q);
        fim(&mut j, &mut s);
        let l = j.luta.as_ref().expect("Duelo da cópia");
        assert_eq!((l.ativo().id, l.ativo().max), (115, 9999));
        if valor == 1 {
            j.atualizar(tecla(VOLTAR), 0.03, &mut s, m);
            j.atualizar(tecla(OK), 0.03, &mut s, m);
            assert!(j.luta.is_none());
            fim(&mut j, &mut s);
            assert_eq!(j.f.campanha.travessia(), Some((228, 1)));
            assert_eq!(j.f.campanha.porta_copias(92, 51), Some((226, 0)));
            continue;
        }
        if valor == 2 {
            j.f.pv = 1;
        }
        let saldo = j.f.dinheiro;
        for i in 0..12000 {
            let cura = valor == 3 && j.f.pv > 0 && j.f.pv < 5100 && bolsa::quantidade(&j.f, 3) > 0;
            let comando = if cura {
                MENU | OK
            } else if valor == 3 {
                if i % 2 == 0 {
                    crate::janela::ESPECIAL
                } else {
                    crate::janela::EXTRA
                }
            } else {
                0
            };
            j.atualizar(tecla(comando), 1. / 30., &mut s, m);
            if j.luta.as_ref().unwrap().fase >= 3 {
                break;
            }
        }
        assert_eq!(
            j.luta.as_ref().unwrap().fase,
            if valor == 2 { 4 } else { 3 }
        );
        quadro(&mut q, &mut j, t, 0, 0.);
        foto(
            if valor == 2 {
                "copias-derrota"
            } else {
                "copias-vitoria"
            },
            t,
            &j,
            &q,
        );
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        assert!(j.luta.is_none());
        quadro(&mut q, &mut j, t, 0, 0.04);
        assert_eq!(j.f.campanha.prosperidade(), antes);
        if valor == 2 {
            fim(&mut j, &mut s);
            assert_eq!(j.f.campanha.travessia(), Some((204, 2)));
            assert_eq!(j.f.campanha.porta_copias(35, 51), Some((226, 0)));
            continue;
        }
        assert_eq!(j.f.dinheiro - saldo, 9999);
        for _ in 0..2 {
            j.atualizar(tecla(OK), 0.03, &mut s, m)
        }
        assert_eq!(j.autor, j.nome(93));
        quadro(&mut q, &mut j, t, 0, 0.);
        foto("copias-resgate", t, &j, &q);
        fim(&mut j, &mut s);
        assert_eq!(j.f.campanha.travessia(), Some((204, 0)));
        assert!(j.f.campanha.porta_copias(40, 51).is_none());
        // O brinde fica pendente com a mochila cheia, inclusive após recarregar.
        for id in 0..35 {
            let _ = bolsa::receber(&mut j.f, id, 1);
        }
        let _ = casa(&mut j, t);
        fim(&mut j, &mut s);
        assert_eq!(bolsa::quantidade(&j.f, 70), 0);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        assert!(bolsa::mudar(&mut j.f, 0, -1));
        let q = casa(&mut j, t);
        for _ in 0..6 {
            j.atualizar(tecla(OK), 0.03, &mut s, m)
        }
        assert!(j.fala.contains("Melão corrente"), "{}", j.fala);
        assert_eq!(bolsa::quantidade(&j.f, 70), 1);
        foto("copias-melao", t, &j, &q);
        fim(&mut j, &mut s);
        assert!(!campanha::jijimon_copias(&mut j, 205));
        assert_eq!(bolsa::quantidade(&j.f, 70), 1);
    }
}
