// DW_VARIANTES_HORTA aponta para a pasta privada das fotos opcionais.
#[test]
fn horta_variantes_vegiemon() {
    let dir = Path::new("recursos");
    let m = &Mundo::novo(dir);
    let a = &Atores::carregar(dir);
    let ilha = &Ilha::nova(dir);
    let fotos = std::env::var_os("DW_VARIANTES_HORTA").map(PathBuf::from);
    if let Some(pasta) = &fotos {
        fs::create_dir_all(pasta).unwrap();
    }
    let dst = fotos.as_deref().unwrap_or_else(|| Path::new(""));
    let (tecla, abrir, quadro, foto, _, _, _) = controles_campo!(dir, m, ilha, a, dst);
    let t = &mut Tela::nova();
    let mut referencia = Tela::nova();
    let variantes = [170, 173, 176, 179];
    for area in variantes {
        let mapa = ilha.area(area).unwrap();
        let codigo = &mapa.codigo;
        let mut flags = vec![203, 246, 225];
        if matches!(area, 173 | 179) {
            flags.push(221);
        }
        if area >= 176 {
            flags.push(220);
        }
        let mut j = Jogo::novo(dir, Default::default());
        let mut s = Som::silencioso();
        Fluxo::iniciar(&mut j);
        j.pc.tela = Pagina::Fora;
        j.f.original = true;
        j.f.amigo = 5;
        j.f.parceiro = "Greymon".into();
        j.f.minutos = 790.;
        j.modo = Modo::Atlas;
        j.veio = Modo::Campo;
        j.preparar(true);
        j.f.dia = 15;
        j.f.colheu = 14;
        j.f.bolsa = bolsa::vazia();
        j.f.ordem_itens.clear();
        j.f.campanha = serde_json::from_value(serde_json::json!({"flags": flags})).unwrap();
        let etapa = j.f.campanha.variante_vila().unwrap();
        assert_eq!(168 + etapa, area);
        let indice = crate::paisagem::vila(etapa, false);
        assert_eq!(crate::atlas::indice_malha(codigo), Some(indice));

        // O índice do Passeio é privado. Identificar a composição realmente
        // desenhada pelo fundo da câmera onde se vê tanto a casa como o Expresso.
        let mut vila = abrir(204, (465., 385.));
        quadro(&mut vila, &mut j, t, 0, 0.3);
        let pontos = variantes.map(|id| {
            let sup = m.obter(crate::paisagem::vila(id - 168, false)).unwrap();
            crate::paisagem::Camera::nova(sup, vila.p, 2.5).pintar(sup, &mut referencia);
            referencia.px.iter().zip(&vila.fundo).filter(|(x, y)| x == y).count()
        });
        let melhor = pontos[(area - 170) / 3];
        assert!(melhor > vila.fundo.len() / 2, "{codigo} {pontos:?}");
        assert!(variantes.iter().zip(pontos).all(|(&id, n)| id == area || n < melhor),
            "{codigo} não se distinguiu das outras composições {pontos:?}");
        if fotos.is_some() {
            foto(&format!("vila-{codigo}"), t, &j, &vila);
        }

        // O ponto de chegada está fora do raio de 48 px do serviço fixo.
        // A coleta precisa passar pelo ator 147 presente no elenco da visita.
        let leste = (400.546, 143.467);
        assert!(crate::passeio::piso_vila(ilha.area(204).unwrap(), Some(mapa), leste));
        assert!(crate::portas::perto_na_vila(leste, 2).is_none());
        let mut q = abrir(204, leste);
        quadro(&mut q, &mut j, t, 0, 0.30);
        let mut elenco = j.elenco.em(204, 13);
        j.f.campanha.povoar_hora(204, 13, &mut elenco);
        let mut vendedor = elenco.iter().filter(|n| n.id == 147);
        let pos = vendedor.next().expect("Vegiemon na horta").p;
        assert!(vendedor.next().is_none());
        assert_eq!(q.p, leste);
        assert!(q.p.0 > pos.0 && crate::jogo::dist(q.p, pos) < 48.);
        assert_eq!(bolsa::quantidade(&j.f, 40), 0);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(j.modo, Modo::Conversa, "{codigo}");
        assert_eq!(j.autor, "Vegiemon");
        assert_eq!(j.f.colheu, 15);
        let n = bolsa::quantidade(&j.f, 40);
        assert!(matches!(n, 3 | 5), "{codigo} entregou {n}");
        if fotos.is_some() {
            foto(&format!("horta-{codigo}"), t, &j, &q);
        }
        j.atualizar(tecla(COMPARAR), 1. / 30., &mut s, m);
        assert_eq!(j.modo, Modo::Atlas);
        quadro(&mut q, &mut j, t, 0, 0.04);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(j.modo, Modo::Conversa);
        assert_eq!(j.autor, "Vegiemon");
        assert!(j.fala.contains("já recebeu"), "{}", j.fala);
        assert_eq!(bolsa::quantidade(&j.f, 40), n);
        println!("{codigo} malha {indice}, pixels coincidentes {pontos:?}, filés {n}");
    }
}
