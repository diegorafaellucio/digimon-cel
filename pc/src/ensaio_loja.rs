// O percurso e os cartões simulados ficam na memória desta instância.
fn lojas(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela, dst: &Path, ilha: &Ilha) {
    use crate::campanha::comercio::Etapa as E;
    let mut j = Jogo::novo(dir, Default::default());
    let mut som = Som::silencioso();
    Fluxo::iniciar(&mut j);
    j.pc.tela = Pagina::Fora;
    j.f.original = true;
    j.f.jogador = "Diego".into();
    j.f.parceiro = "Agumon".into();
    j.f.amigo = 3;
    j.f.minutos = 810.;
    j.f.dia = 15;
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    j.preparar(true);
    j.f.dinheiro = 10000;
    j.f.comida = 0;
    j.f.bolsa = bolsa::vazia();
    j.f.ordem_itens.clear();
    j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[231,245,233,213,236],"sorte":35216}))
            .unwrap();
    let tecla = |b| Teclas {
        novas: b,
        pressionadas: b,
        ..Default::default()
    };
    let passos = |j: &mut Jogo, s: &mut Som, ks: &[u32]| {
        for &k in ks {
            j.atualizar(tecla(k), 1. / 30., s, m)
        }
    };
    let abrir = |id, p| {
        let q = Passeio::abrir(dir, m, ilha.area(id).unwrap(), Some(p)).unwrap();
        assert_eq!(q.p, p);
        q
    };
    let quadro = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, k, dt| {
        assert!(!q.quadro(dir, m, ilha, t, a, j, tecla(k), dt))
    };
    let usar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela| {
        quadro(q, j, t, 0, 0.3);
        quadro(q, j, t, OK, 0.04);
    };
    let cruzar = |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, dest| {
        usar(q, j, t);
        for _ in 0..11 {
            quadro(q, j, t, 0, 0.05)
        }
        assert_eq!(q.id, dest, "{} {}", j.autor, j.fala);
    };
    let foto = |q: &Passeio, j: &Jogo, t: &mut Tela, nome: &str| {
        if j.modo != Modo::Atlas {
            t.px.copy_from_slice(&q.fundo);
            match j.modo {
                Modo::Conversa => interface::conversa(t, j),
                Modo::Menu => original::painel(t, j, a),
                Modo::Loja => bolsa::desenhar(t, j),
                _ => panic!(),
            }
        }
        t.salvar(&dst.join(format!("classico-{nome}.png")));
    };
    for i in paisagem::PRACA_LOJA..=paisagem::LOJA_CARTAS {
        m.aguardar(i);
        assert!(m.obter(i).is_some());
    }
    let mut q = abrir(180, (216., 181.));
    quadro(&mut q, &mut j, t, 0, 0.3);
    foto(&q, &j, t, "loja-praca");
    cruzar(&mut q, &mut j, t, 216);
    let mut q = abrir(216, (251., 162.));
    for autor in ["Patamon", "Biyomon", "Unimon"] {
        usar(&mut q, &mut j, t);
        assert_eq!(j.modo, Modo::Conversa);
        assert_eq!(j.autor, autor);
        passos(&mut j, &mut som, &[OK]);
        let mut porta = abrir(216, (377., 242.));
        cruzar(&mut porta, &mut j, t, 180);
        let mut porta = abrir(180, (216., 181.));
        cruzar(&mut porta, &mut j, t, 216);
    }
    assert!(j.f.campanha.maquina_cartas());
    usar(&mut q, &mut j, t);
    assert_eq!(j.modo, Modo::Loja);
    foto(&q, &j, t, "compras");
    passos(&mut j, &mut som, &[OK]);
    assert_eq!((j.f.dinheiro, bolsa::quantidade(&j.f, 0)), (9900, 1));
    passos(&mut j, &mut som, &[DIR, OK, VOLTAR]);
    assert_eq!(
        (j.modo, j.f.dinheiro, bolsa::quantidade(&j.f, 0)),
        (Modo::Atlas, 9950, 0)
    );
    let mut q = abrir(216, (127., 168.));
    usar(&mut q, &mut j, t);
    assert_eq!(j.pc.comercio, E::Maquina);
    passos(&mut j, &mut som, &[COMPARAR]);
    assert_eq!(j.f.dinheiro, 9950);
    usar(&mut q, &mut j, t);
    passos(&mut j, &mut som, &[OK]);
    assert!(matches!(j.pc.comercio, E::Resultado(_, true)));
    foto(&q, &j, t, "carta");
    passos(&mut j, &mut som, &[OK, COMPARAR]);
    assert_eq!(j.f.dinheiro, 9750);
    let mut q = abrir(216, (62., 193.));
    cruzar(&mut q, &mut j, t, 217);
    let mut q = abrir(217, (188., 167.));
    usar(&mut q, &mut j, t);
    assert_eq!(j.autor, "Mamemon");
    passos(&mut j, &mut som, &[OK]);
    usar(&mut q, &mut j, t);
    assert_eq!(j.modo, Modo::Loja);
    foto(&q, &j, t, "especiais");
    passos(&mut j, &mut som, &[VOLTAR]);
    let mut q = abrir(217, (360., 196.));
    cruzar(&mut q, &mut j, t, 216);
    let mut q = abrir(216, (377., 242.));
    cruzar(&mut q, &mut j, t, 180);
    let mut q = abrir(70, (16., 145.));
    cruzar(&mut q, &mut j, t, 131);
    let mut q = abrir(131, (187., 234.));
    usar(&mut q, &mut j, t);
    assert!(j.fala.contains("presente"));
    passos(&mut j, &mut som, &[OK]);
    usar(&mut q, &mut j, t);
    assert_eq!(j.pc.comercio, E::Mercado);
    passos(&mut j, &mut som, &[OK, OK]);
    assert!(matches!(j.pc.comercio, E::Abrir(_, 0)));
    assert_eq!(j.f.dinheiro, 9250);
    passos(&mut j, &mut som, &[OK, OK, OK, BAIXO, OK]);
    assert_eq!(j.pc.comercio, E::Negociar(false));
    foto(&q, &j, t, "feira-cartas");
    passos(&mut j, &mut som, &[OK, COMPARAR]);
    assert!(j.f.dinheiro < 9250);
    j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
    original::abrir_menu(&mut j);
    passos(&mut j, &mut som, &[DIR, DIR, OK, ESQ, OK]);
    assert_eq!(j.pc.album, Some(0));
    foto(&q, &j, t, "colecao");
    passos(&mut j, &mut som, &[ESQ, CIMA]);
    assert_eq!(j.pc.album, Some(65));
    passos(&mut j, &mut som, &[COMPARAR, VOLTAR, VOLTAR]);
    assert_eq!(j.modo, Modo::Atlas);
    usar(&mut q, &mut j, t);
    let antes = j.f.dinheiro;
    passos(&mut j, &mut som, &[BAIXO, BAIXO, OK, OK, COMPARAR]);
    assert!(j.f.dinheiro > antes);
    let mut q = abrir(131, (626., 603.));
    cruzar(&mut q, &mut j, t, 70);
    j.f.dia = 16;
    let mut q = abrir(70, (16., 145.));
    cruzar(&mut q, &mut j, t, 75);
    let mut copias = vec![0; 66];
    copias[30] = 1;
    j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[209],"album":{"copias":copias}}))
            .unwrap();
    let mut q = abrir(125, (697., 407.));
    let antes = j.f.dinheiro;
    usar(&mut q, &mut j, t);
    assert_eq!(j.pc.comercio, E::Venda);
    passos(&mut j, &mut som, &[COMPARAR]);
    assert_eq!(j.f.dinheiro, antes);
    usar(&mut q, &mut j, t);
    foto(&q, &j, t, "demimeramon-carta");
    passos(&mut j, &mut som, &[OK, OK]);
    assert_eq!(j.f.dinheiro, antes + 1500);
    usar(&mut q, &mut j, t);
    assert_eq!(j.pc.comercio, E::Fora);
    assert_eq!(j.f.dinheiro, antes + 1500);
}
