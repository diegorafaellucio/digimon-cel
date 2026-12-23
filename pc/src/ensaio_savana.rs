// Pontos de prova da grade física. Não se escreve nos arquivos do jogador.
fn savana_floresta(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use crate::campanha::CenaLeomon::{self, Convite, Mineiro, Monumento, Pedra, Resgate};
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Greymon".into();
    j.f.amigo = 5;
    j.f.minutos = 480.;
    j.f.dinheiro = 0;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    j.f.criacao.atributos = [9999, 6200, 990, 990, 990, 990];
    j.f.pv = 9999;
    j.f.max = 9999;
    j.f.pm = 6200;
    j.f.aprender(3);
    j.f.equipados = vec![3];
    let (_tecla, abrir, quadro, foto, fim, luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let esperar = |j: &mut Jogo, s: &mut Som| {
        for _ in 0..1200 {
            if j.pc.cena_leomon.is_none() {
                return;
            }
            j.atualizar(_tecla(0), 1. / 30., s, m);
        }
        panic!("Movimento de Leomon pendente em {:?}", j.f.campanha.fala_leomon());
    };
    let paginas = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, s: &mut Som,
                   cena: CenaLeomon, sequencia: &[u8]| {
        esperar(j, s);
        for &i in sequencia {
            assert_eq!(j.modo, Modo::Conversa);
            assert_eq!(j.f.campanha.fala_leomon(), Some((cena, i)));
            quadro(q, j, t, 0, 0.);
            match (cena, i) {
                (Resgate, 0) => {
                    assert!(j.fala.contains("que foi"));
                    assert!(j.f.campanha.flag(196));
                    foto("leomon-socorro", t, j, q);
                }
                (Resgate, 3) => assert_eq!(j.autor, "???"),
                (Convite, 0) => {
                    assert_eq!(j.autor, "Leomon");
                    assert!(j.f.campanha.flag(189));
                    foto("leomon-convite", t, j, q);
                }
                (Mineiro, 0) => assert!(j.fala.contains("tabuleta")),
                (Monumento, 0) => foto("leomon-monumento", t, j, q),
                (Pedra, 0) => {
                    assert!(j.fala.contains("tabuleta"));
                    foto("leomon-pedra", t, j, q);
                }
                (Pedra, 5) => {
                    assert_eq!(bolsa::quantidade(&j.f, 118), 1);
                    assert!(!j.f.campanha.flag(135));
                }
                (Convite, 16) => assert_eq!(bolsa::quantidade(&j.f, 118), 1),
                (Convite, 8) => {
                    assert_eq!(bolsa::quantidade(&j.f, 118), 0);
                    assert!(j.fala.contains("isto aqui"));
                    foto("leomon-entrega", t, j, q);
                }
                (Convite, 15) => assert!(!j.f.campanha.recrutou(48)),
                _ => {}
            }
            j.atualizar(_tecla(OK), 1. / 30., s, m);
            esperar(j, s);
        }
        assert!(j.f.campanha.fala_leomon().is_none());
        assert_eq!(j.modo, Modo::Atlas);
        // A retomada pertence à cena atual, antes de abrir outra posição
        // de prova no mesmo mapa. Conferir também o primeiro quadro livre.
        if let Some((area, alvo, _)) = j.pc.retomada_canion {
            assert_eq!(area,q.id);
            quadro(q, j, t, 0, 0.);
            assert_eq!(j.modo, Modo::Atlas);
            assert!((q.p.0-alvo.0).hypot(q.p.1-alvo.1)<0.25);
            assert!(j.pc.retomada_canion.is_none());
        }
    };

    // Antes de Coelamon, a passagem pela margem deve usar a ponte partida.
    let mut q = abrir(1, (525., 19.));
    cruzar(&mut q, &mut j, t, 10);
    let mut q = abrir(10, (166., 756.));
    cruzar(&mut q, &mut j, t, 1);
    let mut q = abrir(10, (12., 165.));
    cruzar(&mut q, &mut j, t, 180);
    // Reserva inicial de 48 pontos. A entrega da pedra abre a luta dos 50.
    j.f.campanha=serde_json::from_value(serde_json::json!({"flags":[203,246,232,217,204,218,231,250,237,239,255,213,227,205,258,222,249,245,225,236,233,209,238,241,211,234,221],"sorte":4345})).unwrap();
    assert_eq!(j.f.campanha.prosperidade(), 48);
    let mut q = abrir(3, (440., 131.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(j.modo, Modo::Atlas);
    let mut q = abrir(3, (422., 88.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("gravadas"));
    fim(&mut j, &mut s);
    let mut q = abrir(76, (320., 335.));
    j.pc.posicao = Some((76, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    paginas(&mut q, &mut j, t, &mut s, Resgate, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    let mut q = abrir(76, (19., 201.));
    cruzar(&mut q, &mut j, t, 78);
    let mut q = abrir(78, (345., 180.));
    j.pc.posicao = Some((78, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    paginas(&mut q, &mut j, t, &mut s, Convite, &[0, 1, 2, 3, 4, 5, 6, 7]);
    assert!(!j.f.campanha.recrutou(48));
    let mut q = abrir(25, (478., 610.));
    cruzar(&mut q, &mut j, t, 126);
    let mut q = abrir(126, (429., 627.));
    cruzar(&mut q, &mut j, t, 114);
    let mut q = abrir(114, (328., 124.));
    j.pc.posicao = Some((114, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    paginas(&mut q, &mut j, t, &mut s, Mineiro, &[0]);
    let mut q = abrir(114, (33., 106.));
    cruzar(&mut q, &mut j, t, 113);
    let mut q = abrir(113, (357., 251.));
    j.pc.posicao = Some((113, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    paginas(&mut q, &mut j, t, &mut s, Monumento, &[0]);
    assert!(j.f.campanha.flag(134));
    // Uma ficha descartável verifica a decisão de adiar. Esta cópia não
    // compartilha o inventário nem os movimentos com o percurso principal.
    {
        let mut cheia=Jogo::novo(dir,Default::default());
        Fluxo::iniciar(&mut cheia);
        cheia.f=j.f.clone();
        cheia.modo=Modo::Atlas;
        cheia.veio=Modo::Campo;
        cheia.pc.tela=Pagina::Fora;
        cheia.f.comida=0;
        cheia.f.bolsa=bolsa::vazia();
        cheia.f.ordem_itens.clear();
        for id in 0..10 {assert!(bolsa::receber(&mut cheia.f,id,2));}
        let mut cena=abrir(113,(319.,148.));
        cheia.pc.posicao=Some((113,cena.p));
        quadro(&mut cena,&mut cheia,t,0,0.30);
        for i in 0..=4 {
            esperar(&mut cheia,&mut s);
            assert_eq!(cheia.f.campanha.fala_leomon(),Some((Pedra,i)));
            cheia.atualizar(_tecla(OK),1./30.,&mut s,m);
        }
        assert_eq!(cheia.modo,Modo::Bolsa);
        for (nome,b) in [("leomon-mochila",0),("leomon-confirmar",OK)] {
            cheia.atualizar(_tecla(b),1./30.,&mut s,m);
            t.px.copy_from_slice(&cena.fundo);
            bolsa::desenhar(t,&cheia);
            foto(nome,t,&cheia,&cena);
        }
        for _ in 0..2 {cheia.atualizar(_tecla(COMPARAR),1./30.,&mut s,m);}
        assert_eq!(cheia.modo,Modo::Atlas);
        for id in 0..10 {assert_eq!(bolsa::quantidade(&cheia.f,id),2);}
        assert!(cheia.f.campanha.tabuleta_visivel());
        assert_eq!(bolsa::quantidade(&cheia.f,118),0);
        quadro(&mut cena,&mut cheia,t,0,0.05);
        assert_eq!(cheia.modo,Modo::Atlas);
        quadro(&mut cena,&mut cheia,t,OK,0.05);
        assert_eq!(cheia.f.campanha.fala_leomon(),Some((Pedra,4)));
    }
    let mut q = abrir(113, (319., 148.));
    j.pc.posicao = Some((113, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    paginas(&mut q, &mut j, t, &mut s, Pedra, &[0, 1, 2, 3, 5]);
    assert!(j.f.campanha.flag(135));
    assert_eq!(bolsa::quantidade(&j.f, 118), 1);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    quadro(&mut q, &mut j, t, 0, 0.05);
    assert_eq!(j.modo, Modo::Atlas);
    let mut q = abrir(78, (337., 166.));
    j.pc.posicao = Some((78, q.p));
    quadro(&mut q, &mut j, t, 0, 0.30);
    quadro(&mut q, &mut j, t, OK, 0.04);
    paginas(&mut q, &mut j, t, &mut s, Convite, &[16, 8, 9, 10, 11, 12, 13, 14, 15]);
    j.pc.posicao = None;
    assert_eq!(bolsa::quantidade(&j.f, 118), 0);
    assert_eq!(j.f.campanha.prosperidade(), 50);
    let mut q = abrir(3, (440., 131.));
    quadro(&mut q, &mut j, t, 0, 0.30);
    assert_eq!(j.f.campanha.fala_etemon(),Some((crate::campanha::CenaEtemon::Arvore,0)));
    assert_eq!(j.autor, "???");
    let antes = j.f.pv;
    fim(&mut j, &mut s);
    assert_eq!(j.f.pv, antes - j.f.max * 30 / 100);
    assert_eq!(j.f.campanha.fala_etemon(),None);
    assert!(!j.f.campanha.flag(242));
    luta(&mut q, &mut j, t, &mut s, 162, 5600, 7777, "etemon-duelo");
    assert_eq!(j.f.campanha.prosperidade(), 53);
    assert!(j.f.campanha.recrutou(42));
    quadro(&mut q, &mut j, t, 0, 0.05);
    assert!(j.luta.is_none() && j.modo == Modo::Atlas);
    let mut q = abrir(11, (154., 185.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, 0, 0.04);
    fim(&mut j, &mut s);
    let mut q = abrir(180, (752., 230.));
    cruzar(&mut q, &mut j, t, 9);
    let mut q = abrir(9, (621., 205.));
    cruzar(&mut q, &mut j, t, 11);
    let mut q = abrir(9, (202., 152.));
    j.f.dinheiro = 50000;
    quadro(&mut q, &mut j, t, 0, 0.3);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Etemon");
    for _ in 0..7 {
        j.atualizar(_tecla(OK), 1. / 30., &mut s, m);
    }
    assert!(j.fala.contains("Pagar"));
    assert_eq!(j.f.campanha.fala_etemon(),Some((crate::campanha::CenaEtemon::Vendedor,7)));
    foto("etemon-banana", t, &j, &q);
    j.atualizar(_tecla(COMPARAR), 1. / 30., &mut s, m);
    fim(&mut j, &mut s);
    assert_eq!(j.f.dinheiro, 50000);
    quadro(&mut q, &mut j, t, OK, 0.04);
    fim(&mut j, &mut s);
    assert_eq!(j.f.dinheiro, 0);
    assert_eq!(bolsa::quantidade(&j.f, 109), 1);
    bolsa::abrir(&mut j, false);
    j.escolha = j.f.ordem_itens.iter().position(|&id| id == 109).unwrap();
    t.px.copy_from_slice(&q.fundo);
    bolsa::desenhar(t, &j);
    t.salvar(&dst.join("classico-banana-dourada.png"));
    for b in [OK, OK] {
        j.atualizar(_tecla(b), 1. / 30., &mut s, m);
    }
    assert_eq!(j.modo, Modo::Evoluir);
    j.atualizar(_tecla(0), 2.5, &mut s, m);
    assert_eq!(j.f.amigo, 42);
    assert_eq!(bolsa::quantidade(&j.f, 109), 0);
    assert_eq!(j.modo, Modo::Atlas);
}

#[test]
fn percurso_savana_etemon() {
    let dir=Path::new("recursos");
    let fotos=std::env::var_os("DW_FOTOS_CAMPANHA");
    let dst=fotos.as_ref().map(PathBuf::from)
        .unwrap_or_else(||std::env::temp_dir().join(format!("dw-savana-{}",std::process::id())));
    if fotos.is_none() {fs::create_dir(&dst).unwrap();}
    savana_floresta(dir,&Mundo::novo(dir),&Atores::carregar(dir),&mut Tela::nova(),&dst,&Ilha::nova(dir));
    if fotos.is_none() {fs::remove_dir_all(&dst).unwrap();}
}
