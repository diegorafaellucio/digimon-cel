#[test]
fn percurso_casa_reformada_e_monte() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-monte-casa-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    monte(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_MONTE").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for foto in fs::read_dir(&dst).unwrap() {
        fs::remove_file(foto.unwrap().path()).unwrap()
    }
    fs::remove_dir(&dst).unwrap()
}

// A ficha descartável começa com Greymon e 50 pontos, sem os quatro chefes.
fn monte(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Bisco".into();
    j.f.minutos = 480.;
    j.f.amigo = 9;
    j.f.campanha=serde_json::from_value(serde_json::json!({
        "flags":[203,246,232,217,204,218,231,250,237,239,255,213,227,205,258,222,249,245,225,236,233,209,238,240,241,211,234,253],
        "sorte": 784
    })).unwrap();
    assert_eq!(j.f.campanha.prosperidade(), 50);
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    let (tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let entrada = |id, k| ilha.area(id).unwrap().spawn(k).expect("entrada");
    let mut porta = abrir(204, (226., 415.));
    cruzar(&mut porta, &mut j, t, 211);
    let mut banco = abrir(211, (275., 263.));
    quadro(&mut banco, &mut j, t, 0, 0.3);
    let mut ns = j.elenco.em(211, 8);
    j.f.campanha.povoar_hora(211, 8, &mut ns);
    assert!(ns.iter().any(|n| n.id == 3), "Agumon no guichê");
    foto("agumon-banco", t, &j, &banco);
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.f.comida = 0;
    assert!(bolsa::receber(&mut j.f, 3, 1));
    quadro(&mut banco, &mut j, t, OK, 0.03);
    assert_eq!(j.modo, Modo::Banco);
    j.atualizar(tecla(OK), 0.03, &mut s, m);
    assert_eq!(bolsa::guardado(&j.f, 3), 1);
    for b in [DIR, OK, VOLTAR] {
        j.atualizar(tecla(b), 0.03, &mut s, m);
    }
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(bolsa::guardado(&j.f, 3), 0);
    assert_eq!(bolsa::quantidade(&j.f, 3), 1);
    let mut sair = abrir(211, (74., 319.));
    cruzar(&mut sair, &mut j, t, 204);
    let mut q = abrir(204, (391., 362.));
    cruzar(&mut q, &mut j, t, 205);
    assert_eq!(q.p, ilha.area(205).unwrap().spawn(0).unwrap());
    let mut q = abrir(205, (212.92, 194.05));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Jijimon");
    assert!(j.fala.contains("esperando"), "{}", j.fala);
    for _ in 0..4 {
        j.atualizar(tecla(OK), 0.03, &mut s, m);
    }
    assert!(j.fala.contains("cachoeira"), "{}", j.fala);
    foto("entrada-monte", t, &j, &q);
    fim(&mut j, &mut s);
    j.f.criacao.atributos = [9999, 9000, 990, 990, 990, 990];
    j.f.max = 9999;
    j.f.pv = 9999;
    j.f.pm = 9000;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    for (id, p, ator, pv, bits, nome) in [
        (204, entrada(204, 2), 131, 4400, 2600, "airdramon"),
        (247, (254., 86.), 130, 6800, 4800, "devimon-monte"),
        (254, (394., 191.), 172, 7500, 5500, "megadramon"),
        (222, (256., 166.), 136, 8600, 6200, "metalgreymon"),
    ] {
        // Cada luta começa com os atributos da ficha de ensaio restaurados.
        j.f.pv = j.f.max;
        j.f.pm = 9000;
        let mut q = abrir(id, p);
        quadro(&mut q, &mut j, t, 0, 0.3);
        assert_eq!(j.modo, Modo::Conversa, "chefe {id}, {:?}", q.p);
        for _ in 0..400 {
            if j.pc.cena_monte.is_none() {
                break;
            }
            j.atualizar(tecla(0), 1. / 30., &mut s, m);
        }
        quadro(&mut q, &mut j, t, 0, 0.);
        if id == 204 {
            assert_eq!(
                j.f.pv, 9000,
                "Airdramon deve retirar 10% de 9999 antes da fala"
            );
        }
        foto(&format!("{nome}-encontro"), t, &j, &q);
        if id == 254 {
            // Recusar não concede nada. Na visita seguinte C aceita o duelo.
            fim(&mut j, &mut s);
            quadro(&mut q, &mut j, t, 0, 0.);
            assert!(!j.f.campanha.recrutou(54) && j.luta.is_none());
            assert!(crate::colisao::distancia(q.p, campanha::recuo_monte()) < 1.);
            let mut voltar = abrir(253, entrada(253, 0));
            quadro(&mut voltar, &mut j, t, 0, 0.3);
            q = abrir(id, p);
            quadro(&mut q, &mut j, t, 0, 0.3);
        }
        for _ in 0..600 {
            if j.luta.is_some() {
                break;
            }
            if j.pc.cena_monte.is_some() {
                j.atualizar(tecla(0), 1. / 30., &mut s, m);
                continue;
            }
            let escolha = j.fala.contains("[C]");
            if escolha {
                quadro(&mut q, &mut j, t, 0, 0.);
                foto("escolha-megadramon", t, &j, &q);
            }
            j.atualizar(tecla(if escolha { COMPARAR } else { OK }), 0.035, &mut s, m);
        }
        assert!(j.luta.is_some(), "sem duelo {id} {}", j.fala);
        quadro(&mut q, &mut j, t, 0, 0.);
        foto(&format!("{nome}-inicio"), t, &j, &q);
        luta(&mut q, &mut j, t, &mut s, ator, pv, bits, nome);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        assert_eq!(
            j.f.campanha.prosperidade(),
            if id == 254 || id == 222 { 53 } else { 50 }
        );
        assert!(![6, 7, 12].into_iter().any(|n| j.f.campanha.recrutou(n)));
        if id == 204 {
            assert_eq!(j.f.campanha.travessia(), Some((206, 1)));
            let mut sala = abrir(206, entrada(206, 1));
            quadro(&mut sala, &mut j, t, 0, 0.3);
            assert_eq!(j.autor, "Jijimon");
            for _ in 0..50 {
                if j.pc.cena_monte.is_none() {
                    break;
                }
                j.atualizar(tecla(0), 1. / 30., &mut s, m);
            }
            quadro(&mut sala, &mut j, t, 0, 0.);
            foto("recuperacao", t, &j, &sala);
            fim(&mut j, &mut s);
            assert_eq!(j.f.campanha.travessia(), Some((204, 2)));
            let mut porta = abrir(204, (606.46, 76.98));
            quadro(&mut porta, &mut j, t, 0, 0.3);
            foto("cachoeira-monte", t, &j, &porta);
            cruzar(&mut porta, &mut j, t, 166);
            let volta = ilha
                .area(166)
                .unwrap()
                .saidas
                .iter()
                .find(|s| s.gatilho == 52)
                .unwrap();
            let mut retorno = abrir(166, (volta.x, volta.y));
            cruzar(&mut retorno, &mut j, t, 204);
        }
    }
    assert!(j.f.campanha.recrutou(54));

    // A vitória no corredor permite chegar à última sala pelo portal real.
    let mut ponte = abrir(222, (252., 24.));
    cruzar(&mut ponte, &mut j, t, 225);
    use crate::campanha::CenaDesfecho::{Despedida, Digitamamon, Machinedramon, Volta};
    let esperar_final = |j: &mut Jogo, s: &mut Som| {
        for _ in 0..1000 {
            if j.pc.cena_desfecho.is_none() {
                return;
            }
            j.atualizar(tecla(0), 1. / 30., s, m);
        }
        panic!("movimento final não terminou");
    };
    for (id, pv, nome) in [(115, 9400, "machinedramon"), (174, 9999, "digitamamon")] {
        j.f.pv = j.f.max;
        j.f.pm = 9000;
        j.f.bolsa = bolsa::vazia();
        j.f.ordem_itens.clear();
        assert!(bolsa::receber(&mut j.f, 3, 10));
        let mut q = abrir(225, (378., 254.));
        quadro(&mut q, &mut j, t, 0, 0.3);
        assert_eq!(j.modo, Modo::Conversa, "encontro {id}");
        let (cena, ultima) = if id == 115 {
            (Machinedramon, 12)
        } else {
            (Digitamamon, 3)
        };
        for i in 0..=ultima {
            esperar_final(&mut j, &mut s);
            assert_eq!(j.f.campanha.fala_desfecho(), Some((cena, i)));
            quadro(&mut q, &mut j, t, 0, 0.);
            if id == 115 && i == 3 {
                assert_eq!(j.autor, "Analogman");
                foto("analogman", t, &j, &q);
            }
            if i == ultima {
                foto(&format!("{nome}-chamado"), t, &j, &q);
            }
            j.atualizar(tecla(OK), 0.03, &mut s, m);
        }
        esperar_final(&mut j, &mut s);
        let l = j.luta.as_ref().expect("duelo do cume");
        assert_eq!((l.ativo().id, l.ativo().max), (id, pv));
        quadro(&mut q, &mut j, t, 0, 0.);
        foto(&format!("{nome}-inicio"), t, &j, &q);
        let saldo = j.f.dinheiro;
        if id == 115 {
            j.atualizar(tecla(VOLTAR), 0.03, &mut s, m);
            assert!(j.luta.is_some());
            assert_eq!(j.f.campanha.travessia(), None);
            assert_eq!(j.f.campanha.prosperidade(), 53);
            // A última vida ainda segue a regra simplificada da edição de PC.
            j.f.pv = 1;
            for _ in 0..1600 {
                j.atualizar(tecla(0), 1. / 30., &mut s, m);
                if j.luta.as_ref().unwrap().fase >= 3 {
                    break;
                }
            }
            assert_eq!(j.luta.as_ref().unwrap().fase, 4);
            j.atualizar(tecla(OK), 0.03, &mut s, m);
            fim(&mut j, &mut s);
            assert_eq!(j.f.campanha.travessia(), Some((204, 2)));
            assert_eq!(j.f.campanha.prosperidade(), 53);
            let mut volta = abrir(204, entrada(204, 2));
            quadro(&mut volta, &mut j, t, 0, 0.3);
            j.f.pm = 9000;
            quadro(&mut q, &mut j, t, 0, 0.04);
            fim(&mut j, &mut s);
            assert!(j.luta.is_some());
        }
        for _ in 0..10000 {
            let cura = j.f.pv > 0 && j.f.pv < 4900 && bolsa::quantidade(&j.f, 3) > 0;
            j.atualizar(tecla(if cura { MENU | OK } else { 0 }), 1. / 30., &mut s, m);
            let l = j.luta.as_ref().unwrap();
            if l.fase >= 3 {
                break;
            }
        }
        assert_eq!(
            j.luta.as_ref().unwrap().fase,
            3,
            "duelo {id}, {} supercuras restantes",
            bolsa::quantidade(&j.f, 3)
        );
        assert_eq!(j.f.dinheiro - saldo, 9999);
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        assert!(j.luta.is_none());
        quadro(&mut q, &mut j, t, 0, 0.04);
        assert_eq!(j.modo, Modo::Conversa);
        esperar_final(&mut j, &mut s);
        if id == 174 {
            assert_eq!(j.f.campanha.fala_desfecho(), Some((Digitamamon, 4)));
            assert!(!j.f.campanha.flag(256));
            quadro(&mut q, &mut j, t, 0, 0.);
            foto("digitamamon-cidade", t, &j, &q);
            fim(&mut j, &mut s);
            assert!(j.f.campanha.recrutou(56));
            assert_eq!(j.f.campanha.prosperidade(), 63);
            assert!(j.f.campanha.vitoria(225, 174).is_none());
            let mut repetida = abrir(225, (378., 254.));
            quadro(&mut repetida, &mut j, t, 0, 0.3);
            assert_eq!(j.modo, Modo::Atlas);
            assert!(j.luta.is_none());
            break;
        }
        assert!(j.f.campanha.vitoria(225, 115).is_none());
        for i in 13..=41 {
            esperar_final(&mut j, &mut s);
            assert_eq!(j.f.campanha.fala_desfecho(), Some((Machinedramon, i)));
            assert_eq!(j.f.campanha.prosperidade(), 53);
            assert!(!j.f.campanha.finalizou());
            if matches!(i, 21 | 38) {
                quadro(&mut q, &mut j, t, 0, 0.);
                foto(if i == 21 { "notebook" } else { "socorro" }, t, &j, &q);
            }
            j.atualizar(tecla(OK), 0.03, &mut s, m);
        }
        esperar_final(&mut j, &mut s);
        assert_eq!(j.f.campanha.prosperidade(), 60);
        assert!([6, 7, 12].into_iter().all(|n| j.f.campanha.recrutou(n)));
        assert_eq!(j.f.campanha.travessia(), Some((237, 0)));
        let mut festa = abrir(237, entrada(237, 0));
        quadro(&mut festa, &mut j, t, 0, 0.3);
        esperar_final(&mut j, &mut s);
        quadro(&mut festa, &mut j, t, 0, 0.);
        assert_eq!(j.autor, "Jijimon");
        foto("despedida", t, &j, &festa);
        for i in 0..7 {
            assert_eq!(j.f.campanha.fala_desfecho(), Some((Despedida, i)));
            j.atualizar(tecla(OK), 0.03, &mut s, m);
            esperar_final(&mut j, &mut s);
        }
        assert!(j.fala.contains("Salvar"));
        let arquivo = dst.join(format!("ensaio-final-{}.json", std::process::id()));
        assert!(!arquivo.exists());
        j.arquivo = arquivo.clone();
        j.f.pv = 237;
        j.f.pm = 119;
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        esperar_final(&mut j, &mut s);
        assert!(j.fala.contains("aventura"));
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        esperar_final(&mut j, &mut s);
        assert_eq!(j.f.campanha.fala_desfecho(), Some((Despedida, 9)));
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        assert_eq!(j.modo, Modo::Titulo);
        assert!(j.pc.final_temporario.is_none());
        j.iniciar(true);
        fs::remove_file(arquivo).unwrap();
        j.arquivo = Default::default();
        j.pc.tela = Pagina::Fora;
        j.viagem = None;
        j.modo = Modo::Atlas;
        assert_eq!((j.f.pv, j.f.pm), (237, 119));
        let (area, p) = j.f.exploracao.take().unwrap();
        assert_eq!(area, 204);
        let mut volta = abrir(area, p);
        quadro(&mut volta, &mut j, t, 0, 0.3);
        assert_eq!(j.f.campanha.fala_desfecho(), Some((Volta, 5)));
        j.atualizar(tecla(OK), 0.03, &mut s, m);
        esperar_final(&mut j, &mut s);
        assert_eq!(j.fala, "Voltei!");
        assert_eq!(j.f.campanha.nivel_treinador(), 0);
        assert!(!j.f.campanha.medalha_final());
        fim(&mut j, &mut s);
        assert_eq!((j.f.pv, j.f.pm), (237, 119));
        assert!(j.f.campanha.medalha_final());
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        quadro(&mut volta, &mut j, t, 0, 0.03);
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.f.campanha.nivel_treinador(), 1);
        foto("pos-jogo", t, &j, &volta);
        original::abrir_menu(&mut j);
        for b in [DIR, DIR, OK, DIR, DIR] {
            j.atualizar(tecla(b), 0.03, &mut s, m);
        }
        assert_eq!(j.pc.tela, Pagina::Jogador);
        assert_eq!(j.pc.aba, 2);
        t.px.copy_from_slice(&volta.fundo);
        j.tempo = 0.; // Face da medalha em vez da borda durante a rotação.
        original::painel(t, &j, a);
        t.salvar(&dst.join("classico-medalha-final.png"));
        for b in [VOLTAR, VOLTAR] {
            j.atualizar(tecla(b), 0.03, &mut s, m);
        }
        assert_eq!(j.modo, Modo::Atlas);
        let mut casa = abrir(204, (391., 362.));
        cruzar(&mut casa, &mut j, t, 205);
        let mut saida = abrir(205, (334., 309.));
        cruzar(&mut saida, &mut j, t, 204);
    }
}
