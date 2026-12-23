// Trecho da campanha com Greymon já na cidade e dois peixes na mochila.
// Os três sorteios usam sementes fixas e o placar é produzido pelos lances.
fn curling(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use crate::campanha::curling::{cena, ensaiar};
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.amigo = 9;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Bisco".into();
    j.f.minutos = 580.;
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[205],"sorte":2312153340u32})).unwrap();
    let (tecla, abrir, quadro, foto, fim, _, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);
    let mut q = abrir(134, (160.28, 200.78));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Penguinmon", "{}", j.fala);
    foto("penguinmon", t, &j, &q);
    for _ in 0..7 {
        passo(&mut j, &mut s, OK)
    }
    ensaiar(&mut j, m, a, t, &mut s, dst, 0);
    fim(&mut j, &mut s);
    assert!(!j.f.campanha.recrutou(57));
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    // Recusar o convite encerra a conversa sem abrir o seletor.
    quadro(&mut q, &mut j, t, OK, 0.04);
    passo(&mut j, &mut s, COMPARAR);
    assert!(j.fala.contains("graça"));
    assert!(j.pc.curling.is_none());
    fim(&mut j, &mut s);
    // Sem itens para oferecer, o treinador fala antes da dica de pesca.
    quadro(&mut q, &mut j, t, OK, 0.04);
    passo(&mut j, &mut s, OK);
    assert!(j.fala.contains("Me dê um peixe"));
    passo(&mut j, &mut s, OK);
    assert_eq!(j.autor, "Diego");
    assert!(j.fala.contains("nada"));
    passo(&mut j, &mut s, OK);
    assert!(j.fala.contains("Lago"), "{}", j.fala);
    fim(&mut j, &mut s);
    for id in [62, 67] {
        assert!(bolsa::receber(&mut j.f, id, 1));
    }
    for b in [COMPARAR, OK] {
        quadro(&mut q, &mut j, t, OK, 0.04);
        passo(&mut j, &mut s, OK);
        assert!(j.fala.contains("Me dê um peixe"));
        passo(&mut j, &mut s, OK);
        passo(&mut j, &mut s, BAIXO);
        t.px.copy_from_slice(&q.fundo);
        assert!(cena(t, &j, a, m));
        t.salvar(&dst.join("classico-curling-peixe.png"));
        passo(&mut j, &mut s, b);
        if b == COMPARAR {
            assert_eq!(bolsa::quantidade(&j.f, 67), 1);
            assert_eq!(j.autor, "Penguinmon");
            assert!(j.fala.contains("Lago"));
            assert!(j.pc.curling.is_none());
            fim(&mut j, &mut s);
            assert_eq!(j.modo, Modo::Atlas);
        }
    }
    assert_eq!(bolsa::quantidade(&j.f, 67), 0);
    assert_eq!(bolsa::quantidade(&j.f, 62), 1);
    passo(&mut j, &mut s, OK);
    ensaiar(&mut j, m, a, t, &mut s, dst, 1);
    for _ in 0..5 {
        passo(&mut j, &mut s, OK);
    }
    assert!(crate::campanha::curling::saida_penguinmon(&j));
    for _ in 0..90 {
        passo(&mut j, &mut s, 0);
    }
    assert!(!j.f.campanha.recrutou(57));
    fim(&mut j, &mut s);
    assert!(j.f.campanha.recrutou(57));
    assert_eq!(j.f.campanha.prosperidade(), 3);
    assert!(j.f.campanha.medalhas().any(|(i, _)| i == 8));
    quadro(&mut q, &mut j, t, 0, 0.05);
    original::abrir_menu(&mut j);
    for b in [DIR, DIR, OK, DIR, DIR] {
        passo(&mut j, &mut s, b)
    }
    t.px.copy_from_slice(&q.fundo);
    j.tempo = 0.;
    original::painel(t, &j, a);
    t.salvar(&dst.join("classico-curling-medalha.png"));
    for b in [VOLTAR, VOLTAR] {
        passo(&mut j, &mut s, b)
    }
    assert_eq!(j.modo, Modo::Atlas);
    // Recarregar antes de ir à arena e fixar apenas a semente desta visita.
    let mut f = serde_json::to_value(&j.f).unwrap();
    f["campanha"]["sorte"] = 697882754u32.into();
    j.f = serde_json::from_value(f).unwrap();
    let mut praca = abrir(180, (604.916, 569.69));
    quadro(&mut praca, &mut j, t, 0, 0.30);
    foto("curling-entrada", t, &j, &praca);
    cruzar(&mut praca, &mut j, t, 208);
    let mut recepcao = abrir(208, (151., 208.));
    cruzar(&mut recepcao, &mut j, t, 235);
    let mut pista = abrir(235, (181.25, 192.12));
    quadro(&mut pista, &mut j, t, 0, 0.30);
    quadro(&mut pista, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("Montei"), "{}", j.fala);
    foto("curling-arena", t, &j, &pista);
    for _ in 0..4 {
        passo(&mut j, &mut s, OK)
    }
    assert_eq!(bolsa::quantidade(&j.f, 62), 0);
    ensaiar(&mut j, m, a, t, &mut s, dst, 2);
    passo(&mut j, &mut s, OK);
    assert!(j.fala.contains("recebeu"), "{}", j.fala);
    foto("curling-premio", t, &j, &pista);
    fim(&mut j, &mut s);
    assert_eq!(j.f.campanha.prosperidade(), 3);
    let mut volta = abrir(235, (287., 152.));
    cruzar(&mut volta, &mut j, t, 208);
    let mut sul = abrir(208, (187., 553.));
    cruzar(&mut sul, &mut j, t, 180);
    assert!(sul.p.1 < 420.);
    // Sair da arena e caminhar de volta usando o ponto e a grade reais.
    for _ in 0..12 {
        quadro(&mut sul, &mut j, t, DIR, 0.05)
    }
    for _ in 0..79 {
        quadro(&mut sul, &mut j, t, BAIXO, 0.05)
    }
    let piso = ilha.area(184).unwrap();
    assert_eq!(piso.celula(sul.p.0, sul.p.1), 57, "{:?}", sul.p);
    foto("curling-retorno", t, &j, &sul);
    cruzar(&mut sul, &mut j, t, 208)
}

#[test]
fn percurso_curling() {
    let dir = Path::new("recursos");
    let m = Mundo::novo(dir);
    let a = Atores::carregar(dir);
    let mut t = Tela::nova();
    let ilha = Ilha::nova(dir);
    let dst = std::env::temp_dir().join(format!("dw-curling-{}", std::process::id()));
    fs::create_dir(&dst).expect("Pasta exclusiva para as capturas de curling");
    curling(dir, &m, &a, &mut t, &dst, &ilha);
    for entrada in fs::read_dir(&dst).unwrap() {
        fs::remove_file(entrada.unwrap().path()).unwrap();
    }
    fs::remove_dir(&dst).unwrap();
}
