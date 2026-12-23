fn horta(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let (tecla, abrir, quadro, foto, _, _, _) = controles_campo!(dir, m, ilha, a, dst);
    // Centros de células livres nos MAP da horta e também em TWNA01.
    // As três posições ficam a leste do respectivo atendente.
    for (nome, ponto, item, flags) in [
        ("Tanemon", (334.361, 143.467), 38u8, vec![203]),
        ("Palmon", (323.914, 132.031), 39, vec![203, 246]),
        (
            "Vegiemon",
            (400.546, 143.467),
            40,
            vec![203, 246, 225, 220, 221],
        ),
    ] {
        let mut j = Jogo::novo(dir, Default::default());
        let mut s = Som::silencioso();
        Fluxo::iniciar(&mut j);
        j.pc.tela = Pagina::Fora;
        j.f.original = true;
        j.f.amigo = if item == 40 {5} else {3};
        j.f.jogador = "Diego".into();
        j.f.parceiro = if item == 40 {"Greymon"} else {"Agumon"}.into();
        j.f.minutos = 790.;
        j.modo = Modo::Atlas;
        j.veio = Modo::Campo;
        j.preparar(true);
        j.f.dia = 1;
        j.f.colheu = 0;
        j.f.comida = 0;
        j.f.bolsa = bolsa::vazia();
        j.f.ordem_itens.clear();
        j.f.campanha =
            serde_json::from_value(serde_json::json!({"flags": flags, "sorte": 70121})).unwrap();

        let mut q = abrir(204, ponto);
        quadro(&mut q, &mut j, t, 0, 0.30);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(j.modo, Modo::Conversa, "{nome} em {:?}", q.p);
        assert_eq!(j.autor, nome, "{} em {:?}", j.fala, q.p);
        assert_eq!(j.f.colheu, j.f.dia);
        let n = bolsa::quantidade(&j.f, item);
        if item == 38 {
            assert_eq!(n, 3);
        } else {
            assert!(matches!(n, 3 | 5), "{nome} entregou {n} porções");
        }
        for tipo in 38..=40 {
            assert_eq!(
                bolsa::quantidade(&j.f, tipo),
                if tipo == item { n } else { 0 }
            );
        }
        foto(&format!("horta-{}", nome.to_ascii_lowercase()), t, &j, &q);

        // Recusar a compra de extras e confirmar que uma segunda conversa
        // no mesmo dia não repete a entrega gratuita.
        let sair = if item == 38 { OK } else { COMPARAR };
        j.atualizar(tecla(sair), 1. / 30., &mut s, m);
        assert_eq!(j.modo, Modo::Atlas);
        quadro(&mut q, &mut j, t, 0, 0.04);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(j.autor, nome);
        assert!(j.fala.contains("já recebeu"), "{}", j.fala);
        assert_eq!(bolsa::quantidade(&j.f, item), n);
        if item == 40 {
            j.atualizar(tecla(COMPARAR), 1. / 30., &mut s, m);
            let p = ilha.area(204).unwrap().projetar(46.5, 37.5);
            let mut v = abrir(204, p);
            quadro(&mut v, &mut j, t, 0, 0.3);
            assert_eq!(v.p, p);
            quadro(&mut v, &mut j, t, OK, 0.04);
            assert_eq!(j.pc.feira, feira::Etapa::Vender);
            assert_eq!(bolsa::quantidade(&j.f, item), n);
        }
    }
}

#[test]
fn percurso_horta() {
    let dir = Path::new("recursos");
    let dst = std::env::temp_dir().join(format!("dw-horta-{}", std::process::id()));
    fs::create_dir(&dst).unwrap();
    horta(
        dir,
        &Mundo::novo(dir),
        &Atores::carregar(dir),
        &mut Tela::nova(),
        &dst,
        &Ilha::nova(dir),
    );
    if std::env::var_os("DW_PREVIA_HORTA").is_some() {
        println!("Capturas em {}", dst.display());
        return;
    }
    for entrada in fs::read_dir(&dst).unwrap() {
        fs::remove_file(entrada.unwrap().path()).unwrap()
    }
    fs::remove_dir(&dst).unwrap()
}

#[cfg(test)]
include!("ensaio_horta_variantes.rs");
