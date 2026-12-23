// Turno inteiro pelos mesmos comandos da campanha. A semente de teste
// usa a tabela real. Não há injeção de vendas, lucro ou flags de progresso.
fn loja_canion(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let mut j = Jogo::novo(dir, Default::default());
    let mut s = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.f.original = true;
    j.f.amigo = 3;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Bisco".into();
    j.f.minutos = 480.;
    j.f.dinheiro = 1250;
    j.pc.tela = Pagina::Fora;
    j.veio = Modo::Campo;
    j.modo = Modo::Atlas;
    j.preparar(true);
    j.f.campanha = serde_json::from_value(serde_json::json!({"sorte":232})).unwrap();
    let (tecla, abrir, quadro, foto, fim, _luta, cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let passo = |j: &mut Jogo, s: &mut Som, b| j.atualizar(tecla(b), 1. / 30., s, m);
    let mut q = abrir(44, (572., 185.));
    cruzar(&mut q, &mut j, t, 49);
    let mut q = abrir(49, (208., 165.));
    quadro(&mut q, &mut j, t, 0, 0.35);
    foto("balcao", &mut *t, &j, &q);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert_eq!(j.autor, "Monochromon");
    for _ in 0..14 {
        passo(&mut j, &mut s, OK)
    }
    assert!(j.fala.contains("oito horas"), "{}", j.fala);
    foto("trabalho", t, &j, &q);
    passo(&mut j, &mut s, VOLTAR);
    fim(&mut j, &mut s);
    assert_eq!((j.f.minutos, j.f.dinheiro), (480., 1250));
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.fala.contains("oito horas"));
    use crate::campanha::balcao::{Fase as FaseLoja, Turno};
    let ler = |j: &Jogo| -> (FaseLoja, Option<u8>, u32) {
        let b: &Turno = j.pc.balcao.as_ref().expect("turno ativo");
        (b.fase, b.fala, b.lucro)
    };
    let aguardar = |j: &mut Jogo, s: &mut Som| {
        for _ in 0..1800 {
            if !j.pc.balcao.as_ref().is_some_and(|b| b.movimento.is_some()) {
                return;
            }
            passo(j, s, 0);
        }
        panic!("movimento do balcão sem fim");
    };
    let avancar = |j: &mut Jogo, s: &mut Som| {
        passo(j, s, OK);
        aguardar(j, s);
    };
    assert_eq!(ler(&j).1, Some(16));
    passo(&mut j, &mut s, OK);
    assert!(j.pc.balcao.as_ref().unwrap().movimento.is_some());
    for _ in 0..42 {
        passo(&mut j, &mut s, 0);
    }
    foto("troca-balcao", t, &j, &q);
    aguardar(&mut j, &mut s);
    let mut recusas = 0;
    let bolsa = serde_json::to_value(&j.f.bolsa).unwrap();
    for i in 1..=20 {
        assert_eq!(ler(&j).0, FaseLoja::Pedido);
        assert_eq!(j.pc.balcao.as_ref().unwrap().vagas, i);
        if i == 6 {
            foto("encomenda", t, &j, &q)
        }
        avancar(&mut j, &mut s);
        assert_eq!(ler(&j).0, FaseLoja::Atendimento);
        avancar(&mut j, &mut s);
        if i == 1 {
            // Repensar volta à seleção, sem trocar o cliente nem consumir sorteio.
            assert_eq!(ler(&j).0, FaseLoja::Preco);
            passo(&mut j, &mut s, BAIXO);
            avancar(&mut j, &mut s);
            assert_eq!(ler(&j).0, FaseLoja::Oferta);
            passo(&mut j, &mut s, VOLTAR);
            aguardar(&mut j, &mut s);
            assert_eq!(ler(&j), (FaseLoja::Preco, None, 0));
        }
        let lucro = ler(&j).2;
        for _ in 0..10 {
            assert_eq!(ler(&j).0, FaseLoja::Preco);
            passo(&mut j, &mut s, BAIXO);
            avancar(&mut j, &mut s);
            assert_eq!(ler(&j).0, FaseLoja::Oferta);
            if i == 7 {
                foto("oferta", t, &j, &q)
            }
            avancar(&mut j, &mut s);
            assert_eq!(ler(&j).2, lucro);
            if ler(&j).0 == FaseLoja::Venda {
                break;
            }
            assert_eq!(ler(&j).0, FaseLoja::Recusa);
            if recusas == 0 {
                foto("pechincha", t, &j, &q)
            }
            recusas += 1;
            avancar(&mut j, &mut s);
            assert_eq!(ler(&j).0, FaseLoja::Atendimento);
            avancar(&mut j, &mut s);
        }
        assert_eq!(ler(&j).0, FaseLoja::Venda);
        avancar(&mut j, &mut s);
        assert_eq!(ler(&j).0, FaseLoja::Lucro);
        assert!(ler(&j).2 > lucro);
        if i == 16 {
            foto("lucro", t, &j, &q)
        }
        assert_eq!(j.f.dinheiro, 1250);
        avancar(&mut j, &mut s);
        if i == 10 {
            assert_eq!(ler(&j).1, Some(17));
            avancar(&mut j, &mut s);
            assert!(matches!(ler(&j).1, Some(18..=20)));
            foto("meio-turno", t, &j, &q);
            avancar(&mut j, &mut s);
        }
    }
    assert_eq!(recusas, 5);
    assert_eq!(ler(&j), (FaseLoja::Resultado, Some(21), 3105));
    foto("fim-turno", t, &j, &q);
    for i in 24..=34 {
        avancar(&mut j, &mut s);
        assert_eq!(ler(&j).1, Some(i));
        assert_eq!((j.f.dinheiro, j.f.minutos), (1250, 480.));
        assert!(!j.f.campanha.recrutou(47));
        assert!(j.f.campanha.travessia().is_none());
        if i == 33 {
            foto("monochromon", t, &j, &q)
        }
    }
    foto("salario-monochromon", t, &j, &q);
    avancar(&mut j, &mut s);
    assert_eq!(j.modo, Modo::Atlas);
    assert_eq!(j.f.dinheiro, 3250);
    assert_eq!(j.f.minutos, 960.);
    assert_eq!(serde_json::to_value(&j.f.bolsa).unwrap(), bolsa);
    assert_eq!(j.f.campanha.prosperidade(), 2);
    assert!(j.f.campanha.recrutou(47));
    assert!(j.f.campanha.loja());
    assert!(j.pc.balcao.is_none());
    let viagem = j.f.campanha.travessia().unwrap();
    assert_eq!(viagem, (44, 2));
    assert_eq!(j.f.campanha.travessia(), None);
    let a44 = ilha.area(viagem.0).unwrap();
    let mut volta = Passeio::abrir(dir, m, a44, a44.spawn(viagem.1)).unwrap();
    quadro(&mut volta, &mut j, t, 0, 0.3);
    assert_eq!(volta.id, 44);
    // Após a contratação o interior continua acessível, sem novo turno.
    let mut q = abrir(49, (208., 165.));
    quadro(&mut q, &mut j, t, 0, 0.35);
    quadro(&mut q, &mut j, t, OK, 0.04);
    assert!(j.pc.balcao.is_none());
    foto("loja-recrutada", t, &j, &q);
    if j.modo == Modo::Conversa {
        fim(&mut j, &mut s);
    }
    let mut q = abrir(49, (337., 183.));
    cruzar(&mut q, &mut j, t, 44);
}
fn cabines_campo(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    let (_tecla, abrir, quadro, foto, fim, _luta, _cruzar) = controles_campo!(dir, m, ilha, a, dst);
    let mut s = Som::silencioso();
    for (id, p) in [
        (0, (367.3, 316.22)),
        (44, (380.79, 193.24)),
        (57, (226.93, 296.92)),
        (77, (188.03, 409.39)),
        (139, (342.84, 157.71)),
    ] {
        let mut j = Jogo::novo(dir, Default::default());
        Fluxo::iniciar(&mut j);
        j.f.original = true;
        j.f.amigo = 3;
        j.f.minutos = 480.;
        j.pc.tela = Pagina::Fora;
        j.veio = Modo::Campo;
        j.modo = Modo::Atlas;
        j.preparar(true);
        j.relogio(240.);
        assert!(j.f.banheiro());
        let mut q = abrir(id, p);
        quadro(&mut q, &mut j, t, 0, 0.31);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert_eq!(j.autor, "Banheiro", "área {id} / {}", j.fala);
        assert!(!j.f.banheiro());
        if id == 139 {
            foto("cabine-pantano", t, &j, &q)
        }
        fim(&mut j, &mut s);
        quadro(&mut q, &mut j, t, OK, 0.04);
        assert!(j.fala.contains("não precisa"), "área {id} / {}", j.fala);
    }
}
