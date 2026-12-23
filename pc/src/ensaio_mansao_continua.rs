// O ensaio calcula um caminho no piso e depois o percorre apenas por comandos
// do controle. Uma divergência na colisão é erro do teste, nunca teleporte.
fn andar_mansao(
    p: &mut Percurso,
    alvo: (f32, f32),
    aceita: impl Fn(&crate::ilha::Area, f32, f32) -> bool,
) {
    use crate::colisao::{distancia, separacao};
    use std::collections::VecDeque;
    let area = p.cena.id;
    let a = p.ilha.area(area).unwrap();
    let hora = p.j.f.minutos as u32 / 60;
    let mut ns = p.j.elenco.em(area, hora);
    ns.retain(|n| n.disponivel(area, &p.j.f.derrotou));
    let mut c = p.j.f.campanha.clone();
    c.povoar_hora(area, hora, &mut ns);
    let obs: Vec<_> = ns.iter().map(|n| (n.p, separacao(0, n.id))).collect();
    let livre = |u: f32, v: f32| {
        a.livre(u, v)
            && !(area == 67
                && !c.flag(345)
                && a.grade(u, v)
                    .is_some_and(|(x, y)| (62.0..64.0).contains(&x) && (39.0..52.0).contains(&y)))
            && obs.iter().all(|&(q, r)| distancia((u, v), q) >= r + 0.05)
    };
    let inicio = p.cena.p;
    let buscar = |passo: usize| -> Option<Vec<(u32, f32)>> {
        let w = a.largura / passo + 3;
        let h = a.altura / passo + 3;
        let x0 = 1 + inicio.0 as usize / passo;
        let y0 = 1 + inicio.1 as usize / passo;
        let base = y0 * w + x0;
        let coord = |k: usize| {
            (
                inicio.0 + ((k % w) as f32 - x0 as f32) * passo as f32,
                inicio.1 + ((k / w) as f32 - y0 as f32) * passo as f32,
            )
        };
        let mut anterior = vec![usize::MAX; w * h];
        anterior[base] = base;
        let mut fila = VecDeque::from([base]);
        let mut fim = None;
        while let Some(k) = fila.pop_front() {
            let (x, y) = coord(k);
            if aceita(a, x, y) {
                fim = Some(k);
                break;
            }
            let mut vizinhos = [k + 1, k - 1, k + w, k - w];
            vizinhos.sort_unstable_by(|&l, &r| {
                distancia(coord(l), alvo).total_cmp(&distancia(coord(r), alvo))
            });
            for z in vizinhos {
                if anterior[z] != usize::MAX {
                    continue;
                }
                let (u, v) = coord(z);
                if (1..=passo * 2).all(|i| {
                    let f = i as f32 / (2 * passo) as f32;
                    livre(x + (u - x) * f, y + (v - y) * f)
                }) {
                    anterior[z] = k;
                    fila.push_back(z);
                }
            }
        }
        let mut k = fim?;
        let mut trechos: Vec<(u32, f32)> = vec![];
        while k != base {
            let z = anterior[k];
            let dir = if k == z + 1 {
                DIR
            } else if z == k + 1 {
                ESQ
            } else if z < k {
                BAIXO
            } else {
                CIMA
            };
            if let Some(t) = trechos.last_mut().filter(|t| t.0 == dir) {
                t.1 += passo as f32;
            } else {
                trechos.push((dir, passo as f32));
            }
            k = z;
        }
        trechos.reverse();
        Some(trechos)
    };
    let passos = buscar(4).or_else(|| buscar(2)).unwrap_or_else(|| {
        panic!(
            "{} sem acesso de {inicio:?} a {alvo:?}, atores {obs:?}",
            a.codigo
        )
    });
    println!(
        "Mansão {area} {inicio:?} → {alvo:?}, {} trechos",
        passos.len()
    );
    p.andar(&passos);
    assert!(aceita(p.ilha.area(area).unwrap(), p.cena.p.0, p.cena.p.1));
}

#[test]
fn mansao_da_sala_a_chave_pelo_piso() {
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(55).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some((288., 281.))).unwrap();
    p.campo(0, 0.30);
    andar_mansao(&mut p, (159., 290.), |a, x, y| a.celula(x, y) == 81);
    assert_eq!(p.cena.id, 55);
    assert!(!p.j.pc.salva());
}
include!("acesso_mansao.rs");

// A mesma ficha que saiu do iglu. As passagens são feitas por X ou pela
// mudança de mapa que o próprio roteiro deixou na fila.
fn recrutar_skullgreymon(p: &mut Percurso) {
    use campanha::CenaSkullGreymon::{self, *};

    fn aguardar(p: &mut Percurso) {
        for _ in 0..1200 {
            if p.j.pc.cena_skullgreymon.is_none() {
                return;
            }
            if std::env::var_os("DW_VIDEO_SKULLGREYMON").is_some() {
                if let (Some(m), Some((s, i))) = (
                    p.j.pc.cena_skullgreymon.as_ref(),
                    p.j.f.campanha.fala_skullgreymon(),
                ) {
                    if matches!(
                        s,
                        CenaSkullGreymon::Laboratorio
                            | CenaSkullGreymon::Devimon
                            | CenaSkullGreymon::Queda
                    ) {
                        let q = (m.q / (DT * 20.)).round() as usize;
                        let nome = format!("video-mansao-{s:?}-{i}-{}-{q:04}", m.entrada);
                        foto_de_cena(p, &nome);
                    }
                }
            }
            p.atualizar(0, DT);
        }
        panic!("tempo da cena {:?}", p.j.f.campanha.fala_skullgreymon());
    }
    fn cena(p: &mut Percurso, qual: CenaSkullGreymon, primeira: u8, ultima: u8) {
        for pagina in 0..40 {
            aguardar(p);
            let (s, i) = p.j.f.campanha.fala_skullgreymon().unwrap_or_else(|| {
                panic!(
                    "Esperava {qual:?} em {} {:?}, modo {:?} {}",
                    p.cena.id, p.cena.p, p.j.modo, p.j.fala
                )
            });
            assert_eq!(s, qual);
            assert!(i >= primeira && i <= ultima);
            if pagina == 0 {
                assert_eq!(i, primeira);
            }
            assert!(!p.j.f.campanha.flag(226));
            let nome = match (s, i) {
                (Entrada, 1) => Some("mansao-portao"),
                (Chave, 1) => Some("mansao-chave"),
                (Queda, 3) => Some("mansao-queda"),
                (Cripta, 5) => Some("mansao-cripta"),
                (Geladeira, 5) => Some("mansao-geladeira"),
                (Jantar, 6) => Some("mansao-jantar"),
                (Devimon, 4) => Some("mansao-devimon"),
                (Tekkamon, 0) => Some("mansao-tekkamon"),
                (Laboratorio, 5) => Some("mansao-laboratorio"),
                (Resgate, 4) => Some("mansao-cela"),
                (Resgate, 14) => Some("mansao-resgate"),
                _ => None,
            };
            if let Some(n) = nome {
                foto_de_cena(p, n);
            }
            let min = p.j.f.minutos;
            p.atualizar(OK, DT);
            aguardar(p);
            assert_eq!(p.j.f.minutos, min);
            if i == ultima {
                return;
            }
        }
        panic!("não terminou {qual:?}");
    }
    fn entrar(p: &mut Percurso, destino: usize) {
        let (d, k) = p.j.f.campanha.travessia().expect("travessia de roteiro");
        assert_eq!(d, destino);
        let a = p.ilha.area(d).unwrap();
        let pos = a.spawn(k).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
    }
    fn buscar(p: &mut Percurso, k: u8) {
        let a = p.ilha.area(p.cena.id).unwrap();
        let mut alvo = None;
        'busca: for y in 0..100 {
            for x in 0..100 {
                let q = a.projetar(x as f32 + 0.5, y as f32 + 0.5);
                if a.livre(q.0, q.1) && a.celula(q.0, q.1) == k {
                    alvo = Some(q);
                    break 'busca;
                }
            }
        }
        let fim = alvo
            .or_else(|| a.saidas.iter().find(|s| s.gatilho == k).map(|s| (s.x, s.y)))
            .unwrap_or_else(|| panic!("{} sem célula {k}", a.codigo));
        andar_mansao(p, fim, |a, x, y| {
            a.celula(x, y) == k || (alvo.is_none() && a.saida(x, y).is_some_and(|s| s.gatilho == k))
        });
    }
    fn porta(p: &mut Percurso, k: u8, d: usize) {
        // O novo relógio inclui o tempo dos dois duelos. Cuidar
        // de Etemon entre os cômodos, antes de seguir ao laboratório.
        if p.j.modo == Modo::Atlas && p.j.luta.is_none() {
            if p.j.f.banheiro() || p.j.f.pede_comida() {
                println!("Cuidados na mansão, sala {}, minuto {:.2}, fome {}, banheiro {}", p.cena.id,p.j.f.minutos,p.j.f.pede_comida(),p.j.f.banheiro());
            }
            cuidar_etemon(p);
        }
        let origem = p.cena.id;
        println!("Mansão {origem}/{k} para {d}");
        buscar(p, k);
        p.campo(OK, DT);
        if p.j.modo == Modo::Conversa {
            match p.j.f.campanha.fala_skullgreymon() {
                Some((Fechadura, 0)) => cena(p, Fechadura, 0, 0),
                Some((Queda, 0)) => cena(p, Queda, 0, 1),
                Some((Porta, 0)) => cena(p, Porta, 0, 2),
                outro => panic!("porta {origem}/{k} inesperada {outro:?} {}", p.j.fala),
            }
            entrar(p, d);
        } else {
            for _ in 0..2 {
                if p.j.modo != Modo::Atlas {
                    break;
                }
                p.campo(0, 0.26);
            }
        }
        assert_eq!(
            p.cena.id, d,
            "porta {origem}/{k}, {:?}, {}",
            p.cena.p, p.j.fala
        );
        match p.j.f.campanha.fala_skullgreymon() {
            Some((Entrada, 0)) => cena(p, Entrada, 0, 3),
            Some((Devimon, 0)) => cena(p, Devimon, 0, 12),
            Some((BuscaSalao, 0)) => cena(p, BuscaSalao, 0, 0),
            Some((BuscaCripta, 0)) => cena(p, BuscaCripta, 0, 0),
            Some((Queda, 2)) => {
                let vida = p.j.f.pv;
                cena(p, Queda, 2, 4);
                assert_eq!(p.j.f.pv, (vida - p.j.f.max * 30 / 100).max(1));
            }
            Some((Laboratorio | Tekkamon, 0)) => return,
            None => {}
            outro => panic!("entrada em {d} {outro:?}"),
        }
        if p.j.modo == Modo::Atlas {
            p.campo(0, 0.);
        }
    }
    fn portas(p: &mut Percurso, trecho: &[(u8, usize)]) {
        for &(k, d) in trecho {
            porta(p, k, d);
        }
    }
    fn cripta(p: &mut Percurso) {
        portas(p, &[(116, 53), (83, 63), (81, 62), (82, 66)]);
    }
    fn voltar_da_cripta(p: &mut Percurso) {
        portas(p, &[(110, 62), (81, 63), (82, 53), (113, 52)]);
    }
    fn falar(p: &mut Percurso) {
        use crate::colisao::{distancia, separacao};
        let mut ns = vec![];
        p.j.f
            .campanha
            .clone()
            .povoar_hora(p.cena.id, p.j.f.minutos as u32 / 60, &mut ns);
        let q = ns.iter().find(|n| n.id == 177).expect("Myotismon").p;
        // O alvo é a área de diálogo fora da colisão, inclusive na cela compartilhada.
        andar_mansao(p, q, |_, x, y| {
            let d = distancia((x, y), q);
            d < separacao(0, 177) + 19.
                && ns
                    .iter()
                    .all(|n| n.id == 177 || distancia((x, y), n.p) > d + 0.5)
        });
        p.campo(OK, DT);
    }
    fn duelo(p: &mut Percurso, id: u32, pv: i32, premio: i32, foto: &str) {
        let saldo = p.j.f.dinheiro;
        p.campo(0, DT);
        let l = p.j.luta.as_ref().unwrap();
        assert_eq!(
            (l.ativo().id, l.ativo().pv, l.oponentes().len()),
            (id, pv, 1)
        );
        p.foto(foto);
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!("Mansão adversário {id}, fase {}, rival {} PV, parceiro {} PV {} PM, {} curas e {} discos",
            l.fase,l.ativo().pv,p.j.f.pv,p.j.f.pm,bolsa::quantidade(&p.j.f,0),bolsa::quantidade(&p.j.f,4));
        assert_eq!((l.fase, l.ativo().pv), (3, 0));
        assert_eq!(p.j.f.dinheiro, saldo + premio);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
        aguardar(p);
        assert_eq!(p.j.f.campanha.prosperidade(), 80);
    }

    assert_eq!((p.j.f.amigo, p.j.f.campanha.prosperidade()), (42, 80));
    acesso_mansao(p);
    portas(p, &[(51, 52), (83, 57), (82, 56), (81, 54), (82, 55)]);
    buscar(p, 81);
    p.campo(OK, DT);
    cena(p, Chave, 0, 2);
    assert_eq!(bolsa::quantidade(&p.j.f, 119), 1);
    portas(
        p,
        &[
            (82, 52),
            (83, 57),
            (81, 58),
            (111, 51),
            (51, 63),
            (82, 53),
            (83, 63),
            (81, 62),
            (82, 66),
        ],
    );
    falar(p);
    cena(p, Cripta, 1, 17);
    p.campo(0, 0.);
    assert_eq!(bolsa::quantidade(&p.j.f, 123), 1);
    voltar_da_cripta(p);
    portas(p, &[(83, 57), (82, 56)]);
    buscar(p, 83);
    p.campo(OK, DT);
    cena(p, Geladeira, 2, 6);
    assert_eq!(bolsa::quantidade(&p.j.f, 123), 0);
    portas(p, &[(82, 57), (83, 52), (58, 35)]);
    bife_do_cemiterio(p);
    porta(p, 51, 52);
    cripta(p);
    falar(p);
    cena(p, Cripta, 18, 24);
    entrar(p, 224);
    cena(p, Jantar, 0, 28);
    entrar(p, 52);
    assert!(p.j.f.campanha.flag(128));
    jornal_da_mansao(p);
    assert!(p.j.f.campanha.flag(356));
    portas(p, &[(51, 52), (84, 55), (82, 52)]);
    cripta(p);
    voltar_da_cripta(p);
    assert!(p.j.f.campanha.flag(358) && p.j.f.campanha.flag(359));
    if !p.j.f.campanha.flag(360) {
        portas(p, &[(58, 35), (51, 52)]);
    }
    assert!(p.j.f.campanha.flag(360));
    portas(p, &[(81, 60), (82, 68)]);
    if p.j.modo == Modo::Atlas {
        buscar(p, 51);
    }
    cena(p, Tekkamon, 0, 0);
    duelo(p, 90, 4800, 3000, "mansao-duelo-tekkamon");
    assert!(p.j.f.campanha.flag(130));
    buscar(p, 111);
    if p.j.f.no_chao.iter().any(|q| q.item == 20 && q.area == 68) {
        let n = bolsa::quantidade(&p.j.f, 20);
        p.campo(OK, DT);
        assert_eq!(bolsa::quantidade(&p.j.f, 20), n + 1);
    }
    porta(p, 111, 67);
    buscar(p, 81);
    p.campo(OK, DT);
    cena(p, Cela, 0, 0);
    porta(p, 111, 221);
    if p.j.modo == Modo::Atlas {
        buscar(p, 51);
    }
    cena(p, Laboratorio, 0, 6);
    duelo(p, 148, 5800, 3500, "mansao-duelo-skullgreymon");
    cena(p, Laboratorio, 7, 8);
    p.campo(0, 0.);
    assert!(p.j.f.campanha.flag(345));
    porta(p, 110, 67);
    falar(p);
    cena(p, Resgate, 0, 14);
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (43, 83)
    );
    assert!(p.j.f.campanha.flag(226) && p.j.f.campanha.recrutou(26));
    assert!(!p.j.pc.salva());
    println!(
        "SkullGreymon, 43 moradores e 83 de prosperidade. {} Bits e mochila {:?}",
        p.j.f.dinheiro, p.j.f.ordem_itens
    );
    situacao_do_treino(p);
}
