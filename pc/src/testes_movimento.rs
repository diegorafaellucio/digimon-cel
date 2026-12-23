use super::*;
use crate::som::Som;

fn partida(g: usize, n: usize, extra: f32) -> (Jogo, Duelo) {
    let mut j = super::super::testes::batalha(100);
    j.f.original = true;
    j.f.amigo = match g { 20 => 23, 49 => 53, 11 => 5, 17 => 22, 37 | 38 => 19, 44 => 5, 46 => 6, 48 => 33, _ => 3 };
    j.f.pm = 3000;
    let (alvo, mapa) = if n == 1 { (3, 109) } else { (94, 102) };
    let mut l = Duelo::novo(&j, alvo, (288., 211.), 0, Some(mapa));
    for i in 1..n {
        let (r, c) = super::super::Rival::novo(&j, mapa, 72, (80. * i as f32, 220.), Some(mapa));
        l.rivais.push(r);
        l.lados.push(c);
        l.proximidade.push(i + 1);
    }
    l.abrir_pista(&j);
    let soma = l.pista.soma(0, 1) as f32;
    // Sala de medição sem paredes. As posições são relativas ao centro do ensaio.
    l.pista.min = (-1300., -750.);
    l.pista.max = (1300., 750.);
    let x = -(soma + extra) * 0.5;
    for (k, p) in [(x, 0.), (-x, 0.), (480., -400.), (500., 425.)]
        .into_iter()
        .enumerate()
        .take(n + 1)
    {
        l.pista.corpos[k].p = p;
    }
    l.pista.separar([true; 4]);
    l.lados[0].golpes = [g, 255, 255, 255];
    l.lados[0].ritmo = 100;
    for i in 1..=n {
        l.lados[i].espera = 9000;
        l.rivais[i - 1].pv = 9999;
        l.rivais[i - 1].max = 9999;
    }
    l.ordem = super::Ordem::Alvo; // Mira manual no primeiro rival, sem troca por proximidade.
    l.quadro = 30;
    (j, l)
}

#[test]
fn dezoito_situacoes_pc() {
    let mut s = Som::silencioso();
    let mut log=String::from("Caso\tDistância inicial\tDistância ao atacar\tCiclos até contato geométrico\tAlvos em contato\tPM debitados\tExecuções\tCiclos por rival (0 indica sem contato)\n");
    for g in [37, 2, 3] {
        for (k, extra) in [0., 200., 650.].into_iter().enumerate() {
            for n in [1, 3] {
                let caso = format!("{g:02}-{}-{n}", k + 1);
                let (mut j, mut l) = partida(g, n, extra);
                let d0 = (l.pista.distancia(0, 1) as f32).sqrt();
                let pm = j.f.pm;
                let mut inicio = None;
                let mut tempos = [0; 4];
                for _ in 0..300 {
                    l.tick(&mut j, &mut s);
                    if l.fase == 1 && inicio.is_none() {
                        assert_eq!(l.atual, g);
                        let d = l.pista.distancia(0, 1);
                        let ideal = l.pista.soma(0, 1).pow(2) + j.regras.golpes[g].distancia2;
                        if g == 37 {
                            assert!(d <= ideal, "{caso} d2={d} T={ideal}")
                        } else {
                            assert!(
                                (ideal - ideal * 3 / 10..=ideal + ideal * 3 / 10).contains(&d),
                                "{caso} d2={d} T={ideal}"
                            )
                        }
                        inicio = Some((d as f32).sqrt());
                    }
                    for k in 1..=n {
                        if tempos[k] == 0 && l.pista.efeito.atingidos & (1 << k) != 0 {
                            tempos[k] = l.pista.efeito.idade - 1;
                        }
                    }
                    if l.pista.efeito.encerrado {
                        break;
                    }
                }
                assert!(l.pista.efeito.encerrado, "{caso} sem término");
                let atingidos = l.pista.efeito.atingidos;
                let contato = l
                    .pista
                    .efeito
                    .primeiro
                    .unwrap_or_else(|| panic!("{caso} sem contato"));
                assert!(atingidos & 2 != 0, "{caso} fora da mira");
                if g != 3 {
                    assert_eq!(atingidos, 2, "{caso}");
                }
                if g == 3 && n == 3 {
                    assert_eq!(
                        atingidos, 0b1110,
                        "Abertura do leque deve atingir o trio em um disparo"
                    );
                }
                let intervalo = match g {
                    37 => 5..=8,
                    2 => 10..=50,
                    _ => 20..=81,
                };
                assert!(intervalo.contains(&contato), "{caso}");
                assert_eq!(l.ganhos.ataques, 1);
                assert_eq!(pm - j.f.pm, j.regras.golpes[g].pm, "{caso}");
                let indices = (1..=n)
                    .filter(|z| atingidos & (1 << z) != 0)
                    .map(|z| z.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                log.push_str(&format!(
                    "{caso}\t{d0:.1}\t{:.1}\t{contato}\t{indices}\t{}\t1\t{}\n",
                    inicio.unwrap(),
                    pm - j.f.pm,
                    tempos[1..=n]
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            }
        }
    }
    assert_eq!(log.lines().count(), 19);
    if let Some(caminho) = std::env::var_os("DW_TABELA_LUTA") {
        std::fs::write(caminho, log).unwrap();
    }
}

#[test]
fn caixas_limite_e_garra() {
    let c = Corpo {
        raio: 120,
        altura: 250,
        ..Default::default()
    };
    let mut q = Chama {
        p: (160., 160.),
        y: -950.,
        altura_inicial: 0.,
        rumo: 0.,
        passo: None,
        idade: 1,
    };
    let v = perfil(2).volume;
    assert!(contato(&q, c, v));
    q.p.0 += 1.;
    assert!(!contato(&q, c, v));
    q.p.0 = 0.;
    q.y -= 1.;
    assert!(!contato(&q, c, v));
    assert!(segmento((-200., 0.), (200., 10.), (0., 0.), 120.));
    assert!(!segmento((-200., 121.), (200., 121.), (0., 0.), 120.));
}
#[test]
fn disparo_nao_persegue_alvo_em_fuga() {
    let (mut j, mut l) = partida(2, 1, 200.);
    let mut s = Som::silencioso();
    l.tick(&mut j, &mut s);
    assert_eq!(l.fase, 1);
    let ponto = l.mira_luta().unwrap();
    l.pista.corpos[1].p.1 = 230.;
    for _ in 0..120 {
        l.tick(&mut j, &mut s);
        if l.pista.efeito.encerrado {
            break;
        }
        assert_eq!(l.mira_luta(), Some(ponto));
    }
    assert_eq!(l.pista.efeito.atingidos, 0);
    assert_eq!(l.danos, [0; 4]);
    assert_eq!(l.ganhos.ataques, 1);
    assert_eq!(j.f.pm, 2970);
}
#[test]
fn comando_distancia_move_sem_teleporte() {
    let (mut j, mut l) = partida(37, 1, 0.);
    let mut s = Som::silencioso();
    l.ordem = Ordem::Afastar;
    let d = l.pista.distancia(0, 1);
    for _ in 0..24 {
        let p = l.pista.corpos[0].p;
        l.tick(&mut j, &mut s);
        assert!(norma(delta(p, l.pista.corpos[0].p)) <= 67.51);
    }
    assert!(d < l.pista.distancia(0, 1));
    assert_eq!(l.fase, 0);
    assert_eq!(j.f.pm, 3000);
}

#[test]
fn avancos_simultaneos_nao_travam_o_duelo() {
    let mut s = Som::silencioso();
    for g in [37, 2, 3] {
        let (mut j, mut l) = partida(g, 1, 650.);
        j.f.pv = 9999;
        j.f.max = 9999;
        l.lados[1].espera = 0;
        l.lados[1].ritmo = 100;
        l.lados[1].golpes = [37, 255, 255, 255];
        l.lados[1].pesos = [100, 0, 0, 0];
        l.rivais[0].pm = 3000;
        let pos = l.pista.corpos[1].p;
        let mut iniciou = [false; 2];
        for _ in 0..900 {
            l.tick(&mut j, &mut s);
            assert!(l.pista.distancia(0, 1) >= l.pista.soma(0, 1).pow(2) - 1);
            if l.fase == 1 || l.fase == 2 {
                iniciou[l.atacante()] = true
            }
            if iniciou == [true, true] {
                break;
            }
        }
        assert_ne!(pos, l.pista.corpos[1].p);
        assert_eq!(iniciou, [true, true], "golpe {g}");
    }
}

#[test]
fn tempo_de_contato_com_distancia_de_disparo_medida() {
    // Tempo relativo, 20 ciclos por segundo. Não conta o ciclo do início.
    let mut s = Som::silencioso();
    for (g, dist, esperado) in [(37, 360., 5), (2, 435., 14), (2, 440., 15), (2, 505., 16)] {
        let (mut j, mut l) = partida(g, 1, dist - if g == 37 { 360. } else { 240. });
        let inicio = l.quadro + 1;
        for _ in 0..60 {
            l.tick(&mut j, &mut s);
            if l.pista.efeito.encerrado {
                break;
            }
        }
        let ciclos = (inicio + 1..=l.quadro).filter(|q| q % 3 != 0).count();
        assert_eq!(ciclos, esperado, "técnica {g}, distância {dist}");
        assert_eq!(l.pista.efeito.primeiro, Some(esperado as i32));
    }
}

#[test]
fn leque_nao_acerta_adversarios_fora_da_trajetoria() {
    let (mut j, mut l) = partida(3, 3, 200.);
    l.pista.corpos[2].p = (-1120., -710.);
    l.pista.corpos[3].p = (-1120., 710.);
    let mut s = Som::silencioso();
    for _ in 0..220 {
        l.tick(&mut j, &mut s);
        if l.pista.efeito.encerrado {
            break;
        }
    }
    assert!(l.pista.efeito.encerrado);
    assert_eq!(l.pista.efeito.atingidos, 2);
    assert_eq!(j.f.pm, 2829);
    assert_eq!(l.danos[2..], [0, 0]);
}

// Os tempos de entrada do segundo lutador vêm da amostra. Este ensaio
// isola a resolução do choque, não o sorteio nem a locomoção da IA.
fn cruzar(g: usize, atraso: usize, distancia: f32, recuo: f32) -> (usize, usize, usize) {
    let (mut j, mut l) = partida(2, 1, if g == 2 { 200. } else { 0. });
    let mut som = Som::silencioso();
    j.f.max = 800;
    j.f.pv = 800;
    l.rivais[0].pv = 400;
    l.rivais[0].max = 400;
    l.rivais[0].pm = 300;
    l.lados[1].golpes = [43, 255, 255, 255];
    l.lados[1].pesos = [100, 0, 0, 0];
    l.lados[1].ritmo = 100;
    let primeiro = if g == 2 { 0 } else { 1 };
    l.vez = primeiro;
    l.lados[primeiro].espera = 0;
    l.lados[1 - primeiro].espera = 9000;
    // Retirar variação de defesa. Mantêm-se custo, colisão e dano do motor.
    j.regras.golpes[2].acerto = 100;
    j.regras.golpes[43].acerto = 100;
    l.lados[0].vel = 0;
    l.lados[1].vel = 0;
    let mut saiu = 0;
    let mut ferido = [0; 2];
    let outro = 1 - primeiro;
    for t in 1..=22 {
        if t == atraso + 1 {
            l.lados[outro].espera = 0;
            l.pista.corpos[outro].p.0 =
                l.pista.corpos[primeiro].p.0 + if outro == 0 { -distancia } else { distancia };
        }
        if t == atraso + 2 && recuo > 0. {
            l.pista.corpos[1].p.0 = l.pista.corpos[0].p.0 + recuo;
        }
        loop {
            l.tick(&mut j, &mut som);
            if l.quadro % 3 != 0 {
                break;
            }
        }
        if t == 1 {
            assert_eq!(l.atual, g);
        }
        if t == atraso + 1 {
            let a = l.ataque_paralelo().expect("segundo lutador respondeu");
            assert_eq!((a.0, a.1), (outro, if g == 2 { 43 } else { 2 }));
        }
        if t > atraso + 1 && saiu == 0 && l.ataque_paralelo().is_none() {
            saiu = t;
        }
        if j.f.pv < 800 && ferido[0] == 0 {
            ferido[0] = t;
        }
        if l.rivais[0].pv < 400 && ferido[1] == 0 {
            ferido[1] = t;
        }
    }
    assert_eq!(j.f.pm, 2970);
    assert_eq!(l.rivais[0].pm, 300);
    assert_eq!(l.ganhos.ataques, 1);
    (saiu, ferido[0], ferido[1])
}
#[test]
fn tres_interrupcoes_da_abertura() {
    assert_eq!(cruzar(2, 7, 240., 0.), (12, 0, 12));
    assert_eq!(cruzar(43, 5, 410.761, 0.), (10, 10, 0));
    assert_eq!(cruzar(43, 8, 427.376, 0.), (10, 10, 0));
}
#[test]
fn chama_em_voo_sobrevive_ao_soco() {
    let (_, p, r) = cruzar(2, 2, 240., 400.);
    assert_eq!((p, r), (12, 15));
}
#[test]
fn dois_contatos_no_mesmo_ciclo_resolvem_juntos() {
    let (_, p, r) = cruzar(2, 2, 240., 0.);
    assert_eq!((p, r), (12, 12));
}

#[test]
fn interrupcao_antes_do_lancamento_nao_cria_chama() {
    let (_, p, r) = cruzar(2, 1, 240., 400.);
    assert_eq!((p, r), (11, 0));
}
#[test]
fn dois_disparos_simultaneos_com_miras_independentes() {
    let (mut j, mut l) = partida(2, 1, 200.);
    l.lados[1].espera = 0;
    l.lados[1].ritmo = 100;
    l.lados[1].golpes = [2, 255, 255, 255];
    l.lados[1].pesos = [100, 0, 0, 0];
    l.rivais[0].pm = 300;
    l.rivais[0].max = 400;
    l.rivais[0].pv = 400;
    j.f.pv = 800;
    j.f.max = 800;
    j.f.pm = 600;
    j.f.criacao.atributos[1] = 600;
    let mut som = Som::silencioso();
    for _ in 0..18 {
        l.tick(&mut j, &mut som);
    }
    assert!(l.mira_luta().is_some());
    assert!(l.mira_paralela().is_some());
    assert_ne!(l.mira_luta(), l.mira_paralela());
    assert_eq!(j.f.pm, 570);
    assert_eq!(l.rivais[0].pm, 300);
    foto_de_ensaio(j, l, "DW_FOTO_DUELO");
}

fn foto_de_ensaio(mut j: Jogo, l: Duelo, variavel: &str) {
    if let Some(dst) = std::env::var_os(variavel) {
        let dir = std::path::Path::new("recursos");
        let m = crate::paisagem::Mundo::novo(dir);
        let i = crate::atlas::indice_malha("MAYO00").unwrap();
        m.aguardar(i);
        let a = crate::atores::Atores::carregar(dir);
        let mut t = crate::tela::Tela::nova();
        j.luta = Some(l);
        super::super::desenhar(&mut t, &j, &a, m.obter(i).unwrap());
        t.salvar(std::path::Path::new(&dst));
    }
}

fn abertura_com_soco() -> (Jogo, Duelo) {
    let (mut j, mut l) = partida(2, 1, 195.);
    j.f.max = 800;
    j.f.pv = 800;
    j.f.pm = 600;
    j.f.criacao.atributos[1] = 600;
    l.rivais[0].max = 400;
    l.rivais[0].pv = 400;
    l.lados[1].espera = 0;
    l.lados[1].golpes = [43, 255, 255, 255];
    l.lados[1].pesos = [100, 0, 0, 0];
    l.pista.corpos[0].p = (217., 15.);
    l.pista.corpos[1].p = (-217., -15.);
    l.entrada_praca();
    (j, l)
}

#[test]
fn impacto_da_abertura_no_ciclo_doze() {
    let (mut j, mut l) = abertura_com_soco();
    let mut som = Som::silencioso();
    for ciclo in 1..=20 {
        loop {
            l.tick(&mut j, &mut som);
            if l.quadro % 3 != 0 {
                break;
            }
        }
        let r = l.pista.corpos[1].recuo;
        if ciclo <= 11 {
            assert!(r.is_none());
        }
        if ciclo == 8 {
            let (_, tempo) = l.fogo_agumon(0, (0., 0.)).unwrap();
            assert!(tempo > 0. && tempo < 0.17);
        }
        if ciclo == 11 {
            let (p, tempo) = l.fogo_agumon(0, (0., 0.)).unwrap();
            assert_eq!(tempo, 0.4);
            let (x, z) = l.pista.apresentar((77., 2.));
            assert_eq!(p, (x, z - 180. * S * 0.8));
            assert!(l.pista.efeito.reagir);
            let [x, z] = Pista::mundo_praca(l.pista.efeito.impacto[1].unwrap());
            assert!([x, z] == [1882, 1678], "contato {x},{z}");
        }
        if ciclo >= 12 {
            assert!(l.rivais[0].pv < 400, "ciclo {ciclo}, PV {}", l.rivais[0].pv);
            assert_eq!(r.map(|q| (q.clipe, q.indice)), Some((40, ciclo - 12)));
            assert_eq!(
                Pista::mundo_praca(l.pista.corpos[1].p),
                [1857, 1679],
                "recuo no ciclo {ciclo}"
            );
        }
    }
    foto_de_ensaio(j, l, "DW_FOTO_REACAO");
}

#[test]
fn ultima_passada_antes_do_soco_da_abertura() {
    let (mut j, mut l) = abertura_com_soco();
    let mut som = Som::silencioso();
    // Comparar a marcha livre antes do primeiro soco com a tomada de
    // controle. O disco arredonda X e Z para inteiros a cada passo.
    for ciclo in 1..=8 {
        loop {
            l.tick(&mut j, &mut som);
            if l.quadro % 3 != 0 {
                break;
            }
        }
        if ciclo < 8 {
            assert!(l.ataque_paralelo().is_none());
        }
        let [x, z] = Pista::mundo_praca(l.pista.corpos[1].p);
        let ponto = match ciclo {
            2 => Some([1617, 1663]),
            6 => Some([1782, 1674]),
            7 | 8 => Some([1857, 1679]),
            _ => None,
        };
        if let Some([a, b]) = ponto {
            assert!([x, z] == [a, b], "ciclo {ciclo}: {x} {z}");
        }
    }
    assert!(matches!(l.ataque_paralelo(), Some((1, 43, _))));
    let d = (l.pista.distancia(0, 1) as f32).sqrt();
    assert!((d - 165.436).abs() < 1., "Posição no início do soco {d}");
    let a = l.apoio_luta(0).unwrap().0;
    let b = l.apoio_luta(1).unwrap().0;
    assert!(norma(delta(a, b)) > 112.);
    foto_de_ensaio(j, l, "DW_FOTO_PASSADA");
}

#[test]
fn defesa_anula_chama_mas_recebe_parte_do_soco() {
    for g in [2, 43] {
        let (mut j, mut l) = partida(2, 1, if g == 2 { 200. } else { 0. });
        j.f.pv = 800;
        j.f.max = 800;
        l.vez = 1;
        l.lados[1].golpes = [g, 255, 255, 255];
        l.lados[1].pesos = [100, 0, 0, 0];
        l.lados[1].espera = 0;
        l.lados[1].ritmo = 100;
        l.lados[0].ritmo = 100;
        l.ordem = Ordem::Defender;
        let mut s = Som::silencioso();
        for _ in 0..40 {
            l.tick(&mut j, &mut s);
            if l.pista.efeito.atingidos != 0 && !l.pista.efeito.reagir {
                break;
            }
        }
        assert_eq!(l.pista.efeito.atingidos, 1);
        assert!(!l.acertou);
        if g == 2 {
            assert_eq!(j.f.pv, 800)
        } else {
            assert!(l.dano(0) > 0);
            assert_eq!(800 - j.f.pv, l.dano(0));
            assert_eq!(l.pista.corpos[0].invulneravel, 3);
        }
        assert_eq!(l.ganhos.bloqueios, 1);
        assert_eq!(l.pista.corpos[0].invulneravel, 3);
        assert_eq!(l.pista.corpos[0].bloqueio, 12);
    }
}

#[test]
fn aproximacao_sem_reposicionar_inicia_resposta() {
    let (mut j, mut l) = partida(2, 1, 200.);
    let mut s = Som::silencioso();
    j.f.max = 800;
    j.f.pv = 800;
    l.lados[1].golpes = [43, 255, 255, 255];
    l.lados[1].pesos = [100, 0, 0, 0];
    l.lados[1].espera = 0;
    l.lados[1].ritmo = 100;
    l.rivais[0].pm = 300;
    l.rivais[0].pv = 400;
    l.rivais[0].max = 400;
    let mut comecou = false;
    for _ in 0..32 {
        l.tick(&mut j, &mut s);
        if l.ataque_paralelo()
            .is_some_and(|(i, g, _)| i == 1 && g == 43)
        {
            let d = (l.pista.distancia(0, 1) as f32).sqrt();
            assert!(d >= 120. && d < 240., "Distância do soco {d}");
            comecou = true;
        }
        if l.rivais[0].pv < 400 {
            break;
        }
    }
    assert!(comecou);
    assert!(l.rivais[0].pv < 400);
    assert_eq!(j.f.pv, 800);
    assert_eq!(j.f.pm, 2970);
    assert_eq!(l.rivais[0].pm, 300);
}

#[test]
fn carga_guarda_a_tecnica_sem_resortear() {
    let (j, mut l) = partida(2, 1, 200.);
    l.lados[1].espera = 0;
    l.lados[1].ritmo = 0;
    l.lados[1].pesos = [100, 0, 0, 0];
    assert_eq!(l.preparar_golpe(&j, 1, 0), None);
    let p = l.pista.corpos[1].preparo.unwrap();
    assert_eq!(p.golpe, 2);
    assert!([1, 66].contains(&p.ritmo_minimo));
    let rng = l.semente;
    for carga in 0..p.ritmo_minimo {
        l.lados[1].ritmo = carga;
        assert_eq!(l.preparar_golpe(&j, 1, 0), None);
        assert_eq!(l.semente, rng);
    }
    l.lados[1].ritmo = p.ritmo_minimo;
    assert_eq!(l.preparar_golpe(&j, 1, 0), Some(2));
    assert_eq!(l.semente, rng);
}
#[test]
fn opcao_vazia_do_mapa_cria_pausa_sem_gastar_pm() {
    let (j, mut l) = partida(2, 1, 200.);
    l.lados[1].espera = 0;
    l.lados[1].pesos = [0, 0, 20, 0];
    let pm = l.rivais[0].pm;
    assert_eq!(l.preparar_golpe(&j, 1, 0), None);
    assert_eq!(l.lados[1].espera, 80);
    assert!(l.pista.corpos[1].preparo.is_none());
    assert_eq!(l.rivais[0].pm, pm);
}

#[test]
fn voce_decide_pode_pausar_sem_gastar_pm() {
    let (j, mut l) = abertura_com_soco();
    l.ordem = Ordem::Livre;
    let pm = j.f.pm;
    // A primeira seleção tem 65 possibilidades. Exercitar cada valor
    // na mesma ordem de slots do disco sem trocar o RNG global do PC.
    let mut sementes = [None; 65];
    for n in 0..10000 {
        l.semente = n;
        sementes[l.aleatorio(65) as usize].get_or_insert(n);
    }
    for (sorteio, semente) in sementes.iter().enumerate() {
        l.semente = semente.unwrap();
        l.lados[0].espera = 0;
        assert_eq!(
            l.tecnica(&j, 0),
            (sorteio < 55).then_some(2),
            "escolha {sorteio}"
        );
        assert_eq!(l.lados[0].espera, if sorteio < 55 { 0 } else { 80 });
    }
    let mut amostras = 0;
    for linha in include_str!("../testes/pausa-parceiro.tsv").lines().skip(1) {
        let v: Vec<u32> = linha.split('\t').map(|x| x.parse().unwrap()).collect();
        l.semente = sementes[v[3] as usize].unwrap();
        l.lados[0].espera = 0;
        assert_eq!(l.tecnica(&j, 0).is_none(), v[4] == 1);
        assert_eq!(l.lados[0].espera, v[5] as i32);
        amostras += 1;
    }
    assert_eq!(amostras, 89);
    l.lados[0].espera = 0;
    l.semente = sementes[64].unwrap();
    assert_eq!(l.preparar_golpe(&j, 0, 1), None);
    assert_eq!(j.f.pm, pm);
    assert_eq!(l.lados[0].espera, 80);
    assert!(l.pista.corpos[0].preparo.is_none());
    l.lados[0].espera = 0;
    l.ordem = Ordem::Atacar;
    l.semente = sementes[64].unwrap();
    assert_eq!(l.tecnica(&j, 0), Some(2));
}

#[test]
fn pausa_livre_termina_apos_reacao() {
    let (mut j, mut l) = abertura_com_soco();
    let mut som = Som::silencioso();
    let semente = (0..10000)
        .find(|&s| {
            l.semente = s;
            l.aleatorio(65) == 64
        })
        .unwrap();
    l.ordem = Ordem::Livre;
    let mut casos = 0;
    let mut prorrogadas = 0;
    for linha in include_str!("../testes/duracao-pausa.tsv").lines().skip(1) {
        let v: Vec<_> = linha.split('\t').collect();
        let n = |i: usize| v[i].parse::<u32>().unwrap();
        let (inicio, ultimo, fim, proxima) = (n(1), n(2), n(3), n(4));
        let contatos: Vec<_> = v[5]
            .split(',')
            .zip(v[6].split(','))
            .filter_map(|(a, g)| {
                let (t, clipe) = a.split_once(':')?;
                Some((
                    t.parse::<u32>().unwrap(),
                    clipe,
                    g.parse::<usize>().unwrap(),
                ))
            })
            .collect();
        // Injetar o contato gravado no ciclo de origem. O relógio,
        // o movimento e a próxima escolha correm pelo tick do jogo.
        l.quadro = 30;
        l.fase = 0;
        l.vez = 0;
        l.lados[0].espera = 0;
        l.lados[0].carga = 0;
        l.lados[1].espera = 9000;
        l.lados[1].carga = 0;
        l.pista.corpos[0].preparo = None;
        l.semente = semente;
        let mut ultimo_pc = 0;
        for t in inicio..=proxima {
            let anterior = l.semente;
            loop {
                l.tick(&mut j, &mut som);
                if l.quadro % 3 != 0 {
                    break;
                }
            }
            for &(ciclo, clipe, g) in &contatos {
                if ciclo == t {
                    l.reacao_de_campo(0, 1, g, clipe != "37");
                }
            }
            if l.pista.corpos[0].retido {
                ultimo_pc = t;
            }
            let decisao = t == inicio || t == proxima;
            assert_eq!(anterior != l.semente, decisao, "decisão {linha}, ciclo {t}");
            if t < proxima {
                let espera = if t == fim {
                    0
                } else {
                    (80i32 - (t - inicio) as i32).max(1)
                };
                assert_eq!(l.lados[0].espera, espera, "espera {linha}, ciclo {t}");
                assert_eq!(
                    l.pista.corpos[0].mover_na_pausa,
                    t < fim,
                    "{linha}, ciclo {t}"
                );
            }
        }
        assert_eq!(ultimo_pc, ultimo, "reação {linha}");
        prorrogadas += usize::from(proxima > inicio + 80);
        casos += 1;
    }
    assert_eq!((casos, prorrogadas), (62, 5));
}

#[test]
fn ritmo_e_pausa_do_campo_independem_da_taxa_de_video() {
    let (mut j, mut l) = partida(2, 1, 200.);
    let mut s = Som::silencioso();
    l.lados[0].espera = 80;
    l.lados[0].vel = 70;
    l.lados[0].ritmo = 0;
    for _ in 0..30 {
        l.tick(&mut j, &mut s);
    }
    assert_eq!(l.lados[0].espera, 60);
    assert_eq!(l.lados[0].ritmo, 10);
    assert_eq!(l.lados[0].carga, 20);
}
#[test]
fn recuperacao_comeca_ao_terminar_o_disparo() {
    let (mut j, mut l) = partida(2, 1, 200.);
    let mut s = Som::silencioso();
    l.tick(&mut j, &mut s);
    assert_eq!(l.fase, 1);
    assert_eq!(l.lados[0].espera, 0);
    for _ in 0..80 {
        l.tick(&mut j, &mut s);
        if l.fase == 0 {
            break;
        }
    }
    assert_eq!(l.fase, 0);
    assert_eq!(l.lados[0].espera, 40);
    assert!(l.pista.corpos[0].mover_na_pausa);
    for _ in 0..30 {
        l.tick(&mut j, &mut s);
    }
    assert_eq!(l.lados[0].espera, 20);
    assert_eq!(j.f.pm, 2970);
}

#[test]
fn distracao_suspende_marcha_e_ritmo_sem_apagar_o_preparo() {
    let (mut j, mut l) = partida(2, 1, 630.);
    let mut s = Som::silencioso();
    l.lados[0].ritmo = 18;
    l.lados[0].vel = 70;
    l.lados[0].int = 70;
    l.preparar_golpe(&j, 0, 1);
    let pos = l.pista.corpos[0].p;
    let preparo = l.pista.corpos[0].preparo.unwrap();
    l.lados[0].distracao.iniciar();
    l.lados[0].espera = 4;
    for ciclo in 1..=100 {
        loop {
            l.tick(&mut j, &mut s);
            if l.quadro % 3 != 0 {
                break;
            }
        }
        assert_eq!(l.quadro_distracao(0), Some(ciclo + 1));
        assert_eq!(l.pista.corpos[0].p, pos);
        assert_eq!(l.lados[0].ritmo, 18);
        assert_eq!(l.pista.corpos[0].preparo.unwrap().golpe, preparo.golpe);
        assert_eq!(l.fase, 0);
    }
    assert_eq!(l.lados[0].espera, 1);
    assert_eq!(l.lados[0].carga, 100);
    for _ in 0..3 {
        l.tick(&mut j, &mut s);
    }
    assert_eq!(l.quadro_distracao(0), None);
    assert_eq!(l.lados[0].ritmo, 19);
    assert_ne!(l.pista.corpos[0].p, pos);
}
#[test]
fn distracao_ignora_defesa_ate_a_primeira_reacao() {
    let (mut j, mut l) = partida(2, 1, 200.);
    j.f.pv = 800;
    j.f.max = 800;
    l.vez = 1;
    l.ordem = Ordem::Defender;
    l.lados[1].golpes = [2, 255, 255, 255];
    l.lados[1].pesos = [100, 0, 0, 0];
    l.lados[1].espera = 0;
    l.lados[0].distracao.iniciar();
    let mut s = Som::silencioso();
    for _ in 0..60 {
        l.tick(&mut j, &mut s);
        if j.f.pv < 800 {
            break;
        }
    }
    assert!(j.f.pv < 800);
    assert_eq!(l.ganhos.bloqueios, 0);
    assert_eq!(l.quadro_distracao(0), None);
    assert!(!l.lados[0].distracao.ativa());
}
#[test]
fn agumon_exige_carga_maxima_fora_do_centro_e_mantem_a_decisao() {
    let (j, mut l) = partida(2, 1, 200.);
    l.entrada_praca();
    assert_eq!(l.pista.corpos[1].p, (-217., -15.));
    // Decisão 55. O rival está a 71, acima do custo do soco mas abaixo
    // da carga máxima exigida pela posição na tela.
    l.pista.corpos[1].p = (56., 2.);
    l.lados[1].espera = 0;
    l.lados[1].golpes = [43, 255, 255, 255];
    l.lados[1].pesos = [100, 0, 0, 0];
    l.lados[1].ritmo = 71;
    let rng = l.semente;
    assert_eq!(l.modo_rival(1), 2);
    assert_eq!(rng, l.semente);
    assert_eq!(l.preparar_golpe(&j, 1, 0), None);
    assert_eq!(l.pista.corpos[1].preparo.unwrap().ritmo_minimo, 100);
    // Após voltar à faixa central não pode trocar o modo nem o golpe.
    let rng = l.semente;
    l.pista.corpos[1].p = (-217., -15.);
    l.pista.corpos[0].p = (0., 0.);
    l.lados[1].ritmo = 99;
    assert_eq!(l.preparar_golpe(&j, 1, 0), None);
    l.lados[1].ritmo = 100;
    assert_eq!(l.preparar_golpe(&j, 1, 0), Some(43));
    assert_eq!(rng, l.semente);
}
#[test]
fn recuo_da_chama_usa_contato_e_continua_quando_liberado() {
    let (j, mut l) = partida(2, 1, 195.);
    l.entrada_praca();
    // Fogo lançado no ciclo 600. O ponto de contato de 616 e os pés
    // do autor ficam em direções diferentes em relação ao atingido.
    l.pista.corpos[0].p = (1641. - 1805., 1829. - 1676.);
    l.pista.corpos[1].p = (1430. - 1805., 2286. - 1676.);
    l.pista.efeito.impacto[1] = Some((1492. - 1805., 2137. - 1676.));
    l.pista.iniciar_recuo(1, 0);
    l.pista.corpos[1].reacao = 42;
    let r = l.pista.corpos[1].recuo.unwrap();
    assert_eq!((r.clipe, r.rumo), (40, 3839));
    for i in 1..=42 {
        l.quadro = 31;
        l.mover_combatentes(&j);
        let c = l.pista.corpos[1];
        assert!(c.retido);
        if i == 1 {
            assert_eq!(Pista::mundo_praca(c.p), [1430, 2286]);
        }
        if i == 9 {
            assert_eq!(Pista::mundo_praca(c.p), [1360, 2452]);
        }
        assert!(l.selecionar_disparo(&j, 1, 0, false).is_none());
    }
    l.mover_combatentes(&j);
    assert!(!l.pista.corpos[1].retido);
    assert!(l.pista.corpos[1].recuo.is_none());
    // Na abertura o soco levou os dois a menos de 240 unidades.
    // A reação não pode avançar sobre o outro ator nem guardar frações.
    l.pista.corpos[0].p = (217., 15.);
    l.pista.corpos[1].p = (52., 3.);
    l.pista.efeito.impacto[1] = Some((77., 2.));
    l.pista.iniciar_recuo(1, 0);
    let mut c = l.pista.corpos[1];
    for _ in 0..9 {
        l.pista.reagir(1, &mut c);
    }
    assert_eq!(c.p, (52., 3.));
    let r = c.recuo.unwrap();
    assert_eq!(r.resto, [0, 0]);
    assert_eq!(r.indice, 9);
    // O treinador ainda está atrás do Agumon mesmo quando o parceiro se afasta.
    l.pista.corpos[0].p = (480., 25.);
    assert!(!l.pista.recuo_livre(1, (47., 3.)));
    // Deslocar o par de teste para longe do treinador.
    c.p.1 = 280.;
    l.pista.corpos[1].p = c.p;
    l.pista.reagir(1, &mut c);
    assert!(c.p.0 < 15.);
}

#[test]
fn trajetoria_de_cada_chama_de_agumon_ate_o_contato() {
    let mut linhas = include_str!("../testes/chama-mayo00.tsv").lines();
    let campos: Vec<_> = linhas.next().unwrap().split('\t').collect();
    let mut n = 0;
    let mut erros = Vec::new();
    let mut imediatas = 0;
    for linha in linhas {
        let c: Vec<_> = linha.split('\t').collect();
        let ler = |nome: &str| -> i32 {
            c[campos.iter().position(|&s| s == nome).unwrap()]
                .parse()
                .unwrap()
        };
        let (x, z) = (ler("x"), ler("z"));
        let angulo = reacao::angulo((ler("alvo_x") - x) as f32, (ler("alvo_z") - z) as f32);
        assert_eq!(angulo, ler("angulo"));
        let mut chama = Chama::agumon((x as f32, z as f32), angulo);
        let passos = ler("contato") - ler("inicio") - 10;
        assert!(passos >= 0);
        imediatas += usize::from(passos == 0);
        let mut sorte = 1;
        for _ in 0..passos {
            chama.andar(&mut sorte, false);
        }
        let medido = [chama.p.0 as i32, chama.y as i32, chama.p.1 as i32];
        let real = [ler("impacto_x"), ler("impacto_y"), ler("impacto_z")];
        if medido != real {
            erros.push((n, medido, real));
        }
        n += 1;
    }
    assert_eq!((n, imediatas), (354, 52));
    assert!(
        erros.is_empty(),
        "{} divergências, primeira {:?}",
        erros.len(),
        erros.first()
    );
}

#[test]
fn colisao_nos_cinco_recuos_sem_fornecer_bloqueios() {
    let (_, mut l) = partida(2, 1, 195.);
    l.entrada_praca();
    let p = |x: i32, z: i32| ((x - 1805) as f32, (z - 1676) as f32);
    let golpes = include_str!("../testes/duelo-ps1-mayo00.tsv")
        .lines()
        .filter_map(|linha| {
            let c: Vec<_> = linha.split('\t').collect();
            if c[0] != "parceiro" || c[12] != "dano" {
                return None;
            }
            Some((
                c[20].parse::<i32>().unwrap(),
                p(c[16].parse().unwrap(), c[18].parse().unwrap()),
            ))
        })
        .collect::<Vec<_>>();
    assert_eq!(golpes.len(), 5);
    let mut n = 0;
    let mut impedidos = 0;
    for linha in include_str!("../testes/recuo-mayo00.tsv").lines().skip(1) {
        let v: Vec<i32> = linha.split('\t').map(|s| s.parse().unwrap()).collect();
        let (inicio, contato) = golpes[n / 41];
        let ciclo = v[0];
        assert_eq!(ciclo, inicio + 1 + (n % 41) as i32);
        l.pista.corpos[0].p = p(v[3], v[4]);
        if n % 41 == 0 {
            l.pista.corpos[1].p = p(v[1], v[2]);
            l.pista.efeito.impacto[1] = Some(contato);
            l.pista.iniciar_recuo(1, 0);
        }
        let mut c = l.pista.corpos[1];
        assert_eq!(c.p, p(v[1], v[2]), "antes do ciclo {ciclo}");
        let candidato = p(v[5], v[6]);
        let livre = l.pista.recuo_livre(1, candidato);
        assert_eq!(livre, v[7] == 0, "bloqueio no ciclo {ciclo}");
        impedidos += usize::from(!livre);
        l.pista.reagir(1, &mut c);
        assert_eq!(
            c.p,
            if livre {
                candidato
            } else {
                l.pista.corpos[1].p
            },
            "ciclo {ciclo}"
        );
        l.pista.corpos[1] = c;
        n += 1;
    }
    assert_eq!((n, impedidos), (205, 137));
}

#[test]
fn bloquear_segura_doze_ciclos_inteiros() {
    let (j, mut l) = partida(2, 1, 195.);
    l.entrada_praca();
    l.pista.corpos[1].bloqueio = 12;
    for i in 1..=13 {
        l.quadro = 31;
        l.mover_combatentes(&j);
        assert_eq!(l.pista.corpos[1].retido, i <= 12);
    }
}

#[test]
fn entrada_da_praca_nao_reposiciona_outras_lutas() {
    let (_, mut l) = partida(2, 3, 200.);
    let antes = l.pista.corpos[1].p;
    l.entrada_praca();
    assert_eq!(l.pista.corpos[1].p, antes);
    assert!(l.pista.camera_praca.is_none());
    let (_, mut l) = partida(2, 1, 200.);
    l.quadro = 31;
    l.entrada_praca();
    assert!(l.pista.camera_praca.is_none());
}
#[test]
fn distracao_do_rival_no_ciclo_520() {
    let (mut j, mut l) = partida(2, 1, 200.);
    j.f.pv = 800;
    j.f.max = 800;
    j.f.pm = 600;
    j.f.criacao.atributos[1] = 600;
    l.rivais[0].pv = 400;
    l.rivais[0].max = 400;
    l.lados[0].espera = 9000;
    l.lados[0].int = 70;
    l.lados[1].int = 50;
    l.lados[1].ritmo = -200;
    l.lados[1].vel = 30;
    // Isolar o sorteio do gatilho de outras ações.
    l.semente = (0..1000u32)
        .find(|a| ((a.wrapping_mul(1664525).wrapping_add(1013904223) >> 6) % 100) < 62)
        .unwrap();
    let mut s = Som::silencioso();
    for _ in 0..778 {
        l.tick(&mut j, &mut s);
    }
    assert_eq!(l.quadro_distracao(1), None);
    let ritmo = l.lados[1].ritmo;
    l.tick(&mut j, &mut s);
    assert_eq!(l.lados[1].ritmo, ritmo);
    assert_eq!(l.quadro_distracao(1), Some(2));
    for _ in 0..15 {
        l.tick(&mut j, &mut s);
    }
    assert_eq!(l.quadro_distracao(1), Some(12));
    foto_de_ensaio(j, l, "DW_FOTO_DISTRACAO");
}

// Comparação independente dos ensaios que marcam a hora de iniciar o golpe.
// O jogador não dá comandos, os dois lados escolhem as ações normalmente.
// Só as fichas iniciais e a posição relativa do encontro vêm da referência.
#[test]
fn abertura_mayo00_sem_comandos() {
    use std::fmt::Write;
    let mut resumo =
        String::from("semente\tciclos\tparceiro\trival\tsocos_rival\tp_pv\tr_pv\tp_pm\n");
    let mut acoes = String::from("caso\tsemente\tciclo\tautor\ttecnica\tx\tz\talvo_x\talvo_z\n");
    let mut pausas = String::from("caso\tsemente\tciclo\tator\tativa\tquadro\tritmo\tespera\n");
    for amostra in 0..32u32 {
        let mut j = super::super::testes::batalha(70);
        j.f.original = true;
        j.f.amigo = 3;
        j.f.criacao.atributos = [800, 600, 80, 60, 70, 70];
        j.f.minutos = 480.;
        j.f.pv = 800;
        j.f.max = 800;
        j.f.pm = 600;
        j.f.aprender(2);
        j.f.equipados = vec![2];
        let mut l = Duelo::novo(&j, 3, (288., 211.), 0, Some(109));
        l.semente = l.semente.wrapping_add(amostra.wrapping_mul(0x9e3779b9));
        let rng = l.semente;
        let mut socos = 0;
        assert_eq!((l.rivais[0].pv, l.rivais[0].pm), (400, 300));
        assert_eq!(l.lados[0].golpes[0], 2);
        l.entrada_praca();
        assert!(l.pista.camera_praca.is_some());
        assert_eq!(l.pista.distancia(0, 1), 189256);
        l.quadro = 30;
        let mut som = Som::silencioso();
        let mut ciclo = 0;
        let mut ataques = [0; 2];
        let mut planilha = String::from(
            "ciclo\tdistancia\tp_inicio\tr_inicio\tp_pv\tr_pv\tp_pm\tr_pm\tp_perda\tr_perda\n",
        );
        for _ in 0..10800 {
            let abriu_quadro_sem_ataque = l.fase == 0;
            let vida = [j.f.pv, l.rivais[0].pv];
            let pm = j.f.pm;
            l.tick(&mut j, &mut som);
            let passou = l.quadro % 3 != 0;
            ciclo += usize::from(passou);
            if passou {
                for i in 0..2 {
                    let c = &l.lados[i];
                    let q = l.quadro_distracao(i).unwrap_or(0);
                    if c.distracao.ativa() || q > 0 {
                        writeln!(
                            pausas,
                            "{}\t{rng}\t{ciclo}\t{i}\t{}\t{q}\t{}\t{}",
                            amostra + 1,
                            u8::from(c.distracao.ativa()),
                            c.ritmo,
                            c.espera
                        )
                        .unwrap();
                    }
                }
            }
            let mut inicio = [String::new(), String::new()];
            let mut registrar = |i: usize, g: usize| {
                let autor = if i == 0 { "parceiro" } else { "rival" };
                let (x, z) = l.pista.corpos[i].p;
                let (ax, az) = l.pista.corpos[1 - i].p;
                writeln!(
                    acoes,
                    "{}\t{rng}\t{ciclo}\t{autor}\t{g}\t{x:.4}\t{z:.4}\t{ax:.4}\t{az:.4}",
                    amostra + 1
                )
                .unwrap();
                inicio[i] = g.to_string();
                ataques[i] += 1;
                if i == 1 && g == 43 {
                    socos += 1;
                }
            };
            if matches!(l.fase, 1 | 2) {
                if l.tempo == 0. && abriu_quadro_sem_ataque {
                    registrar(l.atacante(), l.atual);
                }
                if let Some((i, g, t)) = l.ataque_paralelo() {
                    if t == 0. && passou {
                        registrar(i, g);
                    }
                }
            }
            let perdas = [vida[0] - j.f.pv, vida[1] - l.rivais[0].pv];
            if inicio.iter().any(|i| !i.is_empty())
                || perdas != [0, 0]
                || pm != j.f.pm
                || l.fase >= 3
            {
                writeln!(
                    planilha,
                    "{ciclo}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    (l.pista.distancia(0, 1) as f32).sqrt(),
                    inicio[0],
                    inicio[1],
                    j.f.pv,
                    l.rivais[0].pv,
                    j.f.pm,
                    l.rivais[0].pm,
                    perdas[0],
                    perdas[1]
                )
                .unwrap();
            }
            if l.fase >= 3 {
                break;
            }
        }
        assert_eq!(l.rivais[0].pm, 300);
        assert!(
            j.f.pv == 0 || l.rivais[0].pv == 0,
            "A luta não terminou em seis minutos"
        );
        assert!(ataques.iter().all(|&n| n > 0));
        assert_eq!(ataques[0], l.ganhos.ataques);
        assert_eq!(j.f.pm, 600 - 30 * l.ganhos.ataques);
        writeln!(
            resumo,
            "{rng}\t{ciclo}\t{}\t{}\t{socos}\t{}\t{}\t{}",
            ataques[0], ataques[1], j.f.pv, l.rivais[0].pv, j.f.pm
        )
        .unwrap();
        if amostra != 0 {
            continue;
        }
        if let Some(p) = std::env::var_os("DW_MEDIR_MAYO00") {
            std::fs::write(p, planilha).unwrap();
            println!(
                "MAYO00: {ciclo} ciclos, inícios {ataques:?}, PV {} e {}, PM {} e {}",
                j.f.pv, l.rivais[0].pv, j.f.pm, l.rivais[0].pm
            );
        }
    }
    if let Some(p) = std::env::var_os("DW_PAUSAS_MAYO00") {
        std::fs::write(p, pausas).unwrap();
    }
    if let Some(p) = std::env::var_os("DW_ACOES_MAYO00") {
        std::fs::write(p, acoes).unwrap();
    }
    if let Some(p) = std::env::var_os("DW_SEMENTES_MAYO00") {
        std::fs::write(p, resumo).unwrap();
    }
}

#[test]
fn chute_quarenta_clipes_e_centossessenta_pontos() {
    let (j, _) = partida(44, 1, 0.);
    let mut n = 0;
    for (i, ficha) in j.regras.especies.iter().enumerate() {
        let id = i as u32;
        let apto = ficha.golpes.contains(&44);
        let tardio = ficha.golpes.contains(&48);
        assert!(!(apto && tardio));
        assert_eq!(amostras_chute(id).is_some(), apto || tardio, "ficha {id}");
        assert_eq!(paralelizavel(44, id), apto);
        assert_eq!(paralelizavel(48, id), tardio);
        if apto {
            assert!(paralelizavel(44, id));
            for t in 10..=15 {
                assert_eq!(deslocamento(id, 44, t).is_some(), (11..=14).contains(&t));
            }
            n += 1;
        }
    }
    assert_eq!(n, 40);
    assert_eq!(deslocamento(5, 44, 11), Some((0., -110., -470.)));
    assert_eq!(deslocamento(175, 44, 11), Some((0., -100., -405.)));
}

pub(super) fn ciclo_de_luta(j: &mut Jogo, l: &mut Duelo, s: &mut Som) {
    loop {
        l.tick(j, s);
        if l.quadro % 3 != 0 { return; }
    }
}
#[test]
fn chute_greymon_mayo00() {
    let (mut j, mut l) = partida(44, 1, 0.);
    let mut s = Som::silencioso();
    j.f.pm = 600;
    j.regras.golpes[44].acerto = 100;
    l.lados[1].vel = 0;
    for t in 1..=23 {
        ciclo_de_luta(&mut j, &mut l, &mut s);
        assert_eq!(j.f.pm, 501, "ciclo {t}");
        assert_eq!(l.pista.efeito.primeiro, (t >= 11).then_some(10));
        assert_eq!(l.rivais[0].pv < 9999, t >= 12);
        assert_eq!(l.fase == 1, t < 23);
    }
    assert_eq!(l.ganhos.ataques, 1);
}

#[test]
fn chute_tangencia_e_entrada_no_ultimo_ciclo() {
    // Controles de MAYO00. A posição só muda depois do disparo, como no ensaio.
    for (dist, ingresso, esperado) in [
        (590., 11, Some(10)), (591., 11, None),
        (350., 14, Some(13)), (350., 15, None),
    ] {
        let (mut j, mut l) = partida(44, 1, 0.);
        let mut s = Som::silencioso();
        assert_eq!(l.pista.corpos[1].raio, 120);
        ciclo_de_luta(&mut j, &mut l, &mut s);
        let (x, z) = l.pista.corpos[0].p;
        for t in 2..=23 {
            if t >= 11 {
                l.pista.corpos[1].p = (x + if t >= ingresso { dist } else { 650. }, z);
            }
            ciclo_de_luta(&mut j, &mut l, &mut s);
        }
        assert_eq!(l.pista.efeito.primeiro, esperado, "d={dist}, ciclo {ingresso}");
        assert_eq!(l.rivais[0].pv < 9999, esperado.is_some());
        assert_eq!(j.f.pm, 2901);
        assert_eq!(l.ganhos.ataques, 1);
    }
    assert!(dentro_da_altura(-1000., 280, 720));
    assert!(!dentro_da_altura(-1001., 280, 720));
    assert!(segmento((0.,0.), (470.,0.), (590.,120.), 120.));
    assert!(!segmento((0.,0.), (470.,0.), (590.,121.), 120.));
}

#[test]
fn chute_grupo_um_alvo_por_ciclo_e_sem_repetir_dano() {
    let (mut j, mut l) = partida(44, 3, 0.);
    let mut s = Som::silencioso();
    j.regras.golpes[44].acerto = 100;
    for k in 1..=3 { l.lados[k].vel = 0; }
    // Posições controladas depois da escolha. Isolar a operação 59
    // da separação dos corpos e da correção de marcha.
    ciclo_de_luta(&mut j, &mut l, &mut s);
    assert_eq!(l.atual, 44);
    let (x,z) = l.pista.corpos[0].p;
    for i in 1..=3 { l.pista.corpos[i].p = (x + 450. - 70. * i as f32, z); }
    l.pista.corpos[1].invulneravel = 1;
    for t in 2..=16 {
        if t == 12 { l.pista.corpos[1].invulneravel = 0; }
        l.quadro = 3 * t + 1;
        assert!(l.animar_efeito(&mut j, &mut s));
        let mask = match t { 2..=10 => 0, 11 => 4, 12 => 6, _ => 14 };
        assert_eq!(l.pista.efeito.atingidos, mask);
        for (k, reacao) in [(1,13), (2,12), (3,14)] {
            assert_eq!(l.rivais[k-1].pv < 9999, t >= reacao, "t={t}, alvo={k}");
            assert_eq!(9999 - l.rivais[k-1].pv, l.danos[k]);
        }
    }
    assert_eq!(l.pista.efeito.primeiro, Some(10));
    assert_eq!(j.f.pm, 2901);
}

#[test]
fn chute_voz_e_passo_no_duelo_mesmo_sem_contato() {
    for (id, mapa, sons) in [(175,9,[113,26]),(168,117,[143,144]),(162,3,[152,26])] {
        for fora in [true,false] {
            let mut j = super::super::testes::batalha(400);
            j.f.original = true;
            j.f.amigo = 5;
            j.f.max = 9999; j.f.pv = 9999;
            let mut l = Duelo::novo(&j,id,(288.,211.),1,Some(mapa));
            l.abrir_pista(&j);
            l.pista.corpos[0].p = (0.,0.);
            l.pista.corpos[1].p = (l.pista.soma(0,1) as f32,0.);
            l.pista.min = (-1600.,-700.); l.pista.max = (1600.,700.);
            l.vez = 1;
            l.quadro = 30;
            l.lados[0].espera = 9000;
            l.lados[1].espera = 0;
            l.lados[1].golpes = [44,255,255,255];
            l.lados[1].pesos = [100,0,0,0];
            l.lados[1].ritmo = 100;
            l.rivais[0].pm = 600;
            let mut s = Som::silencioso();
            s.eventos_teste = Some(Vec::new());
            ciclo_de_luta(&mut j, &mut l, &mut s);
            assert_eq!((l.atual,l.fase),(44,2), "id={id}");
            if fora { l.pista.corpos[0].p = (-1200.,0.); }
            for _ in 0..40 {
                ciclo_de_luta(&mut j, &mut l, &mut s);
                if l.fase == 0 { break; }
            }
            assert_eq!(l.fase, 0);
            assert_eq!(l.rivais[0].pm, 501);
            let eventos = s.eventos_teste.unwrap();
            assert_eq!(eventos.iter().copied().filter(|v|sons.contains(v)).collect::<Vec<_>>(),
                       sons, "id={id}, longe={fora}, sons={eventos:?}");
            assert!(eventos.iter().filter(|&&v| v == 3).count() <= usize::from(!fora));
            if fora { assert_eq!(j.f.pv, 9999); }
        }
    }
}

#[test]
fn chute_cancelado_pelo_sonic_jab_no_decimo_ciclo() {
    for vez in [0,1] {
        let (mut j, mut l) = partida(44, 1, 0.);
        j.f.max = 800; j.f.pv = 800; j.f.pm = 600;
        l.entrada_praca();
        l.pista.corpos[0].p = (175.,0.);
        l.pista.corpos[1].p = (-175.,0.);
        l.lados[1].espera = 0;
        l.lados[1].golpes = [43,255,255,255];
        l.lados[1].pesos = [100,0,0,0];
        l.lados[1].ritmo = 100;
        l.rivais[0].pm = 600;
        l.vez = vez;
        let mut s = Som::silencioso();
        for t in 1..=14 {
            ciclo_de_luta(&mut j, &mut l, &mut s);
            if t == 1 {
                assert_eq!(l.atual, if vez==0 {44} else {43});
                assert_eq!(l.ataque_paralelo().map(|a|a.1), Some(if vez==0 {43} else {44}));
            }
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(), t < 10, "vez={vez}, ciclo={t}");
            assert_eq!(j.f.pv < 800, t >= 10);
            assert_eq!((j.f.pm,l.ganhos.ataques),(501,1));
            assert_eq!(l.rivais[0].pv,9999);
        }
    }
}

#[test]
fn previa_greymon_44() {
    let Some(dst) = std::env::var_os("DW_CHUTE") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(44, 1, 0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Greymon".into();
    j.f.minutos=600.;
    j.regras.golpes[44].acerto = 100;
    l.rivais[0].max=400; l.rivais[0].pv=400;
    l.lados[1].vel=0;
    for n in 0..=33 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,44);}
        println!("q {n}, fase {}, PV {}, PM {}",l.fase,l.rivais[0].pv,j.f.pm);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("chute-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn chute_troca_simultanea_mantem_o_dano_sem_repetir_a_pose() {
    let (mut j, mut l) = partida(44, 1, 0.);
    let mut s = Som::silencioso();
    j.f.max = 9999;
    j.f.pv = 9999;
    l.rivais[0].id = 5;
    l.rivais[0].pm = 600;
    l.abrir_pista(&j);
    l.pista.min = (-1400.,-600.);
    l.pista.max = (1400.,600.);
    let dx = l.pista.soma(0, 1) as f32 * 0.5;
    l.pista.corpos[0].p = (-dx,0.);
    l.pista.corpos[1].p = (dx,0.);
    l.lados[1].golpes = [44,255,255,255];
    l.lados[1].pesos = [100,0,0,0];
    l.lados[1].ritmo = 100;
    ciclo_de_luta(&mut j, &mut l, &mut s);
    assert!(!l.camera_da_praca());
    l.lados[1].espera = 0;
    l.tentar_resposta(&mut j,&mut Som::silencioso());
    assert_eq!(l.ataque_paralelo().map(|a| a.1), Some(44));
    for ciclo in 2..=14 {
        ciclo_de_luta(&mut j, &mut l, &mut s);
        for i in 0..2 {
            assert_eq!(l.tempo_clipe_tecnica(i).is_some(), ciclo < 12);
            assert_eq!(l.clipe_interrompido(i), ciclo >= 12);
            assert_eq!(l.danos[i] > 0, ciclo >= 12);
        }
        assert_eq!((j.f.pm,l.rivais[0].pm),(2901,501));
    }
    assert_eq!(9999 - j.f.pv, l.danos[0]);
    assert_eq!(9999 - l.rivais[0].pv, l.danos[1]);
}

#[test]
fn previa_centarumon_48() {
    let Some(dst) = std::env::var_os("DW_CHUTE_48") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(48, 1, 0.);
    j.f.amigo=36;
    l.abrir_pista(&j);
    let x = l.pista.soma(0,1) as f32 * 0.5;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Centarumon".into();
    j.f.minutos=600.;
    j.regras.golpes[48].acerto = 100;
    l.rivais[0].max=400; l.rivais[0].pv=400;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=68 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,48); l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}",l.fase,l.rivais[0].pv,j.f.pm);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("chute-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}
#[test]
fn chute_unimon_48_janela_e_fim_da_acao() {
    for entrada in [23,24,25,26,27] {
        let (mut j, mut l) = partida(48, 1, 0.);
        let mut s = Som::silencioso();
        j.f.pm = 600;
        j.regras.golpes[48].acerto = 100;
        l.lados[1].vel = 0;
        for t in 1..=61 {
            if (2..=27).contains(&t) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p = (x + if t >= entrada {350.} else {900.}, z);
            }
            ciclo_de_luta(&mut j, &mut l, &mut s);
            assert_eq!(j.f.pm, 501, "ciclo {t}");
            let acertou = entrada < 27;
            assert_eq!(l.pista.efeito.primeiro, (acertou && t >= entrada).then_some(entrada-1),
                       "entrada {entrada}, ciclo {t}");
            assert_eq!(l.rivais[0].pv < 9999, acertou && t > entrada);
            assert_eq!(l.fase == 1, t < 61, "ciclo {t}");
        }
        assert_eq!(l.ganhos.ataques, 1);
    }
}
#[test]
fn chute_48_cinco_fichas_vinte_pontos() {
    for (id, n, z) in [(26,35,-1060.), (33,59,-442.), (36,45,-500.), (75,59,-442.), (148,35,-1060.)] {
        assert_eq!(amostras_chute(id), Some(n));
        for t in 22..=27 {
            assert_eq!(deslocamento(id, 48, t).is_some(), (23..=26).contains(&t));
            assert!(deslocamento(id, 44, t-12).is_none());
        }
        assert_eq!(deslocamento(id, 48, 23).unwrap().2, z);
    }
}

#[test]
fn chute_unimon_bloqueio_e_tangencia_no_disco() {
    // MAYO00. Coordenadas relativas a (1200,1300), Agumon à esquerda.
    for (afastar, x23, x24, primeiro) in [
        (false,900,900,Some(23)), (false,673,673,Some(23)), (false,672,672,Some(24)),
        (false,200,616,Some(24)), (false,200,615,None),
        (true,646,646,Some(23)), (true,645,645,Some(24)),
        (true,200,589,Some(24)), (true,200,588,None),
    ] {
        let (mut j, mut l) = partida(48, 1, 0.);
        let mut s = Som::silencioso();
        j.f.pm=600;
        j.regras.golpes[48].acerto=100;
        l.lados[1].vel=0;
        l.pista.corpos[0].p=(0.,0.);
        l.pista.corpos[1].p=(-300.,0.);
        for t in 1..=27 {
            if afastar && t==3 { l.pista.corpos[1].p=(-1000.,0.); }
            if t==23 || t==24 {
                l.pista.corpos[1].p=((if t==23 {x23}else{x24}) as f32-1200.,0.);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            if t==23 || t==24 {
                let x = if t==23 { if afastar {1196} else {1223} }
                        else if x24==900 {1223} else if afastar {1139} else {1166};
                assert_eq!(l.pista.corpos[0].p.0+1200., x as f32, "{t}, alvo {x23}/{x24}");
            }
            assert_eq!(l.pista.efeito.primeiro, primeiro.filter(|&q|q<=t).map(|q|q-1));
            assert_eq!(l.rivais[0].pv<9999, primeiro.is_some_and(|q|q<t));
        }
        assert_eq!(j.f.pm,501);
    }
}

#[test]
fn chute_48_tres_alvos_e_imunidade() {
    let (mut j, mut l) = partida(48, 3, 0.);
    let mut s = Som::silencioso();
    j.regras.golpes[48].acerto=100;
    for k in 1..=3 { l.lados[k].vel=0; }
    ciclo_de_luta(&mut j,&mut l,&mut s);
    assert_eq!(l.atual,48);
    for t in 2..=28 {
        let (x,z) = l.pista.corpos[0].p;
        for i in 1..=3 {l.pista.corpos[i].p=(x+375.-40.*i as f32,z);}
        l.pista.corpos[1].invulneravel=i32::from(t<24);
        l.quadro=3*t+1;
        assert!(l.animar_efeito(&mut j,&mut s));
        let mask=match t {2..=22=>0,23=>4,24=>6,_=>14};
        assert_eq!(l.pista.efeito.atingidos,mask);
        for (k,primeiro) in [(1,25),(2,24),(3,26)] {
            assert_eq!(l.rivais[k-1].pv<9999,t>=primeiro,"ciclo {t}, alvo {k}");
            assert_eq!(9999-l.rivais[k-1].pv,l.danos[k]);
        }
    }
    assert_eq!(j.f.pm,2901);
}

#[test]
fn chute_guardiao_48_voz_antes_do_contato() {
    conferir_voz_tecnica(148,221,48,187,21,501);
}
fn conferir_voz_tecnica(id:u32, mapa:usize, g:usize, voz_esperada:u8, ciclo:i32, saldo:i32) {
    verificar_marca_sonora(id,mapa,g,voz_esperada,Some(ciclo),saldo);
}
fn verificar_marca_sonora(id:u32, mapa:usize, g:usize, voz_esperada:u8, ciclo:Option<i32>, saldo:i32) {
    for fora in [true,false] {
        let mut j = super::super::testes::batalha(400);
        j.f.original = true;
        j.f.amigo = 5;
        j.f.max = 9999; j.f.pv = 9999;
        let mut l = Duelo::novo(&j,id,(288.,211.),1,Some(mapa));
        l.abrir_pista(&j);
        l.pista.corpos[0].p = (0.,0.);
        let distancia=if g==11 {540.} else if g==17 {700.} else {l.pista.soma(0,1) as f32};
        l.pista.corpos[1].p = (distancia,0.);
        l.pista.min = (-1600.,-700.); l.pista.max = (1600.,700.);
        l.vez = 1;
        l.quadro = 30;
        l.lados[0].espera = 9000;
        l.lados[1].espera = 0;
        l.lados[1].golpes = [g,255,255,255];
        l.lados[1].pesos = [100,0,0,0];
        l.lados[1].ritmo = 100;
        l.rivais[0].pm = 600;
        let mut s = Som::silencioso();
        s.eventos_teste = Some(Vec::new());
        ciclo_de_luta(&mut j, &mut l, &mut s);
        assert_eq!((l.atual,l.fase),(g,2), "id={id}");
        if fora {
            // O projétil ainda alcança -1200 no eixo original. Sair pela lateral.
            l.pista.corpos[0].p = if matches!(g,11|17) {(-1200.,600.)} else {(-1200.,0.)};
        }
        for t in 2..=60 {
            ciclo_de_luta(&mut j, &mut l, &mut s);
            let voz = s.eventos_teste.as_ref().unwrap().iter().filter(|&&v|v==voz_esperada).count();
            assert_eq!(voz, usize::from(ciclo.is_some_and(|q|t>=q)), "id={id}, idade {t}");
            if l.fase == 0 { break; }
        }
        assert_eq!(l.fase, 0);
        assert_eq!(l.rivais[0].pm, saldo);
        let eventos = s.eventos_teste.unwrap();
        assert_eq!(eventos.iter().copied().filter(|v|*v == voz_esperada).collect::<Vec<_>>(),
                   ciclo.map(|_|voz_esperada).into_iter().collect::<Vec<_>>(), "id={id}, longe={fora}, sons={eventos:?}");
        assert!(eventos.iter().filter(|&&v| v == 3).count() <= usize::from(!fora));
        if fora { assert_eq!(j.f.pv, 9999); }
    }
}

#[test]
fn chute_cancelado_pelo_sonic_jab_unimon_48() {
    conferir_interrupcao(48,150.,501);
}
fn conferir_interrupcao(g:usize,x:f32,saldo:i32) {
    for vez in [0,1] {
        let (mut j, mut l) = if g==38 {partida_ferrao(58)} else {partida(g, 1, 0.)};
        j.f.max = 800; j.f.pv = 800; j.f.pm = 600;
        l.entrada_praca();
        l.pista.corpos[0].p = (x,0.);
        l.pista.corpos[1].p = (-x,0.);
        l.lados[1].espera = 0;
        l.lados[1].golpes = [43,255,255,255];
        l.lados[1].pesos = [100,0,0,0];
        l.lados[1].ritmo = 100;
        l.rivais[0].pm = 600;
        l.vez = vez;
        let mut s = Som::silencioso();
        for t in 1..=14 {
            ciclo_de_luta(&mut j, &mut l, &mut s);
            if t == 1 {
                assert_eq!(l.atual, if vez==0 {g} else {43});
                assert_eq!(l.ataque_paralelo().map(|a|a.1), Some(if vez==0 {43} else {g}));
            }
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(), t < 10, "vez={vez}, ciclo={t}");
            assert_eq!(j.f.pv < 800, t >= 10);
            assert_eq!((j.f.pm,l.ganhos.ataques),(saldo,1));
            assert_eq!(l.rivais[0].pv,9999);
        }
    }
}


#[test]
fn previa_kabuterimon_38() {
    let Some(dst) = std::env::var_os("DW_FERRAO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(38, 1, 0.);
    j.f.amigo=19;
    l.abrir_pista(&j);
    let x = l.pista.soma(0,1) as f32 * 0.5;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Kabuterimon".into();
    j.f.minutos=600.;
    j.regras.golpes[38].acerto = 100;
    l.rivais[0].max=400; l.rivais[0].pv=400;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=45 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,38); l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}",l.fase,l.rivais[0].pv,j.f.pm);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("ferrao-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn ferrao_38_dezesseis_clipes_e_sessenta_quatro_contatos() {
    let (j, _) = partida(38, 1, 0.);
    let mut total=0;
    let mut poses=0;
    for (i, ficha) in j.regras.especies.iter().enumerate() {
        let id = i as u32;
        let pode = ficha.golpes.contains(&38);
        assert_eq!(paralelizavel(38,id), pode, "ficha {id}");
        for t in 9..=14 {
            assert_eq!(deslocamento(id,38,t).is_some(), pode && (10..=13).contains(&t));
        }
        if pode {
            total+=1;
            poses+=amostras_tecnica(38,id).unwrap();
        }
    }
    assert_eq!((total,poses),(16,429));
    assert_eq!(amostras_tecnica(38,58),Some(51));
    assert_eq!(amostras_tecnica(44,58),Some(31));
    assert_eq!(amostras_tecnica(38,175),None);
    assert_eq!(deslocamento(19,38,10),Some((0.,-110.,-615.)));
    let g=&j.regras.golpes[38];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance),(102,70,4,26));
}

fn partida_ferrao(id: u32) -> (Jogo,Duelo) {
    let (mut j, mut l) = partida(38, 1, 0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    let x=l.pista.soma(0,1) as f32 * 0.5;
    l.pista.min=(-1300.,-750.);
    l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(x,0.);
    l.pista.corpos[1].p=(-x,0.);
    j.f.pm=600;
    j.regras.golpes[38].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn ferrao_seis_campeoes_custo_duracao_e_reacao() {
    for (id,duracao) in [(10,24),(19,30),(25,22),(49,31),(51,30),(58,52)] {
        let (mut j,mut l)=partida_ferrao(id);
        let mut som=Som::silencioso();
        let mut dano=0;
        for t in 1..=duracao+1 {
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(j.f.pm,498,"id {id} t {t}");
            assert_eq!(l.pista.efeito.primeiro,(t>=10).then_some(9),"id {id} t {t}");
            assert_eq!(l.fase==1,t<=duracao,"id {id} t {t}");
            if t==11 {
                dano=9999-l.rivais[0].pv;
                assert!(dano>0, "id {id}");
            }
            assert_eq!(l.rivais[0].pv,9999-dano);
        }
        assert_eq!(l.ganhos.ataques,1);
    }
}

#[test]
fn ferrao_kabuterimon_alcance_e_ultimo_ciclo() {
    for (entrada,x,primeiro) in [(10,495,Some(10)),(10,494,Some(11)),
        (11,705,Some(11)),(12,705,Some(12)),(13,705,Some(13)),(14,705,None)] {
        let (mut j,mut l)=partida_ferrao(19);
        let mut som=Som::silencioso();
        assert_eq!(l.pista.corpos[0].p.0,180.);
        for t in 1..=16 {
            if t==2 {l.pista.corpos[1].p=(-850.,0.);}
            if t==entrada {l.pista.corpos[1].p=((x-1050) as f32,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==10 {assert_eq!(l.pista.corpos[0].p.0+1050.,1080.);}
            assert_eq!(l.pista.efeito.primeiro,primeiro.filter(|&q|q<=t).map(|q|q-1),"x {x} t {t}");
            assert_eq!(l.rivais[0].pv<9999,primeiro.is_some_and(|q|q<t));
        }
        assert_eq!((j.f.pm,l.ganhos.ataques),(498,1));
    }
}

#[test]
fn ferrao_ninjamon_passada_tardia_nao_reabre_o_contato() {
    for perto in [true,false] {
        let (mut j,mut l)=partida_ferrao(58);
        let mut som=Som::silencioso();
        for t in 1..=52 {
            if !perto && t==2 {l.pista.corpos[1].p=(-900.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if perto && (26..=29).contains(&t) {assert_eq!(l.pista.corpos[0].p.0,110.);}
            if perto && t==52 {assert_eq!(l.pista.corpos[0].p.0,410.);}
            assert_eq!(l.pista.efeito.primeiro,(perto && t>=10).then_some(9));
            assert_eq!(l.rivais[0].pv<9999,perto && t>=11);
        }
        assert_eq!(j.f.pm,498);
    }
}

#[test]
fn ferrao_grupo_e_imunidade() {
    let (mut j, mut l) = partida(38, 3, 0.);
    let mut s = Som::silencioso();
    j.regras.golpes[38].acerto=100;
    for k in 1..=3 { l.lados[k].vel=0; }
    ciclo_de_luta(&mut j,&mut l,&mut s);
    assert_eq!(l.atual,38);
    for t in 2..=15 {
        let (x,z) = l.pista.corpos[0].p;
        for i in 1..=3 {l.pista.corpos[i].p=(x+375.-40.*i as f32,z);}
        l.pista.corpos[1].invulneravel=i32::from(t<11);
        l.quadro=3*t+1;
        assert!(l.animar_efeito(&mut j,&mut s));
        let mask=match t {2..=9=>0,10=>4,11=>6,_=>14};
        assert_eq!(l.pista.efeito.atingidos,mask);
        for (k,primeiro) in [(1,12),(2,11),(3,13)] {
            assert_eq!(l.rivais[k-1].pv<9999,t>=primeiro,"ciclo {t}, alvo {k}");
            assert_eq!(9999-l.rivais[k-1].pv,l.danos[k]);
        }
    }
    assert_eq!(j.f.pm,2898);
}

#[test]
fn ferrao_piximon_voz_uma_vez() {
    conferir_voz_tecnica(173,12,38,171,11,498);
}

#[test]
fn ferrao_ninjamon_interrompido_pelo_soco() {
    conferir_interrupcao(38,110.,498);
}

#[test]
fn ferrao_ninjamon_limite_exato_do_avanco() {
    for (alvo, esperado) in [(743,964.),(744,1160.)] {
        let (mut j,mut l)=partida_ferrao(58);
        let mut som=Som::silencioso();
        for t in 1..=26 {
            if t==26 {l.pista.corpos[1].p=((alvo-1050) as f32,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
        }
        assert_eq!(l.pista.corpos[0].p.0+1050.,esperado);
        assert_eq!(l.pista.efeito.primeiro, Some(9));
    }
}

#[test]
fn ferrao_achatamento_requer_contato() {
    for perto in [true,false] {
        let (mut j,mut l)=partida_ferrao(19);
        let mut som=Som::silencioso();
        // Forçar o sorteio apenas nesta verificação do efeito secundário.
        j.regras.golpes[38].chance=100;
        for t in 1..=15 {
            if !perto && t==2 {l.pista.corpos[1].p=(-1100.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(l.condicao(1), if perto && t>=11 {4} else {0}, "ciclo {t}");
        }
        assert_eq!(j.f.pm,498);
    }
}


#[test]
fn megaton_todas_as_fichas_juntas_e_janela() {
    let (j, _) = partida(46, 1, 0.);
    let mut total=0;
    let mut poses=0;
    for (i, ficha) in j.regras.especies.iter().enumerate() {
        let id = i as u32;
        let pode = ficha.golpes.contains(&46);
        assert_eq!(paralelizavel(46,id), pode, "ficha {id}");
        for t in 10..=15 {
            assert_eq!(deslocamento(id,46,t).is_some(), pode && (11..=14).contains(&t));
        }
        if pode {
            total+=1;
            poses+=amostras_tecnica(46,id).unwrap();
        }
    }
    assert_eq!((total,poses),(49,1151));
    assert_eq!(deslocamento(40,46,11),Some((-12.,-237.,-439.)));
    for id in [80,97,103] {
        let pontos=[11,12,13,14].map(|t| deslocamento(id,46,t).unwrap());
        assert_eq!(pontos,[(7.,-50.,-276.),(6.,-52.,-278.),(4.,-53.,-281.),(4.,-53.,-281.)]);
    }
    let g=&j.regras.golpes[46];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance),(186,70,3,9));
}

fn partida_megaton(id: u32) -> (Jogo,Duelo) {
    let (mut j, mut l) = partida(46, 1, 0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    let x=l.pista.soma(0,1) as f32 * 0.5;
    l.pista.min=(-1300.,-750.);
    l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(x,0.);
    l.pista.corpos[1].p=(-x,0.);
    j.f.pm=600;
    j.regras.golpes[46].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn megaton_seis_lutadores_custo_duracao_e_reacao() {
    for (id,duracao) in [(6,24),(22,32),(34,18),(38,22),(40,26),(48,18)] {
        let (mut j,mut l)=partida_megaton(id);
        let mut som=Som::silencioso();
        let mut dano=0;
        for t in 1..=duracao+1 {
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(j.f.pm,414,"id {id} t {t}");
            assert_eq!(l.pista.efeito.primeiro,(t>=11).then_some(10),"id {id} t {t}");
            assert_eq!(l.fase==1,t<=duracao,"id {id} t {t}");
            if t==12 {
                dano=9999-l.rivais[0].pv;
                assert!(dano>0, "id {id}");
            }
            assert_eq!(l.rivais[0].pv,9999-dano);
        }
        assert_eq!(l.ganhos.ataques,1);
    }
}

#[test]
fn megaton_devimon_borda_axial_e_paralisia_exigem_contato() {
    for (entrada,x,primeiro) in [(11,700,Some(11)),(11,699,None),
        (12,910,Some(12)),(13,910,Some(13)),(14,910,Some(14)),(15,910,None)] {
        let (mut j,mut l)=partida_megaton(6);
        let mut som=Som::silencioso();
        j.regras.golpes[46].chance=100;
        assert_eq!(l.pista.corpos[0].p.0,140.);
        for t in 1..=16 {
            if t==2 {l.pista.corpos[1].p=(-900.,0.);}
            if t==entrada {l.pista.corpos[1].p=((x-1050) as f32,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(l.pista.efeito.primeiro,primeiro.filter(|&q|q<=t).map(|q|q-1),"x {x} t {t}");
            let acertou=primeiro.is_some_and(|q|q<t);
            assert_eq!(l.rivais[0].pv<9999,acertou);
            assert_eq!(l.condicao(1),if acertou {3} else {0});
        }
        assert_eq!((j.f.pm,l.ganhos.ataques),(414,1));
    }
}

#[test]
fn megaton_vozes_de_encontro_no_ciclo_do_clipe() {
    // A marca 26 de WaruMonzaemon pertence à espera e à marcha.
    verificar_marca_sonora(70,151,46,26,None,414);
    for (id,mapa,voz,t) in [(90,68,141,11),(115,225,191,11),(130,247,193,11),
                            (130,247,10,22),(137,19,164,11),(172,254,191,11)] {
        conferir_voz_tecnica(id,mapa,46,voz,t,414);
    }
}


#[test]
fn megaton_devimon_contra_sonic_jab_um_ciclo_muda_a_troca() {
    for inicio in [2,3,4] {
        let (mut j,mut l)=partida_megaton(6);
        j.f.max=800; j.f.pv=800;
        l.entrada_praca();
        l.pista.corpos[0].p=(140.,0.);
        l.pista.corpos[1].p=(-140.,0.);
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        // Acerto inevitável entre dois ataques que já começaram.
        j.regras.golpes[46].acerto=0;
        j.regras.golpes[43].acerto=0;
        let mut som=Som::silencioso();
        for t in 1..=14 {
            if t==inicio {l.lados[1].espera=0;}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<800,inicio<=3 && t>=inicio+9,"início {inicio}, ciclo {t}");
            assert_eq!(l.rivais[0].pv<9999,inicio>=3 && t>=12,"início {inicio}, ciclo {t}");
            assert_eq!((j.f.pm,l.ganhos.ataques),(414,1));
        }
    }
}

#[test]
fn megaton_interrompido_pelo_soco() {
    conferir_interrupcao(46,140.,414);
}

#[test]
fn megaton_grupo_e_imunidade() {
    let (mut j, mut l) = partida(46, 3, 0.);
    let mut s = Som::silencioso();
    j.regras.golpes[46].acerto=100;
    for k in 1..=3 { l.lados[k].vel=0; }
    ciclo_de_luta(&mut j,&mut l,&mut s);
    assert_eq!(l.atual,46);
    for t in 2..=15 {
        let (x,z) = l.pista.corpos[0].p;
        for i in 1..=3 {l.pista.corpos[i].p=(x+375.-40.*i as f32,z);}
        l.pista.corpos[1].invulneravel=i32::from(t<12);
        l.quadro=3*t+1;
        assert!(l.animar_efeito(&mut j,&mut s));
        let mask=match t {2..=10=>0,11=>4,12=>6,_=>14};
        assert_eq!(l.pista.efeito.atingidos,mask);
        for (k,primeiro) in [(1,13),(2,12),(3,14)] {
            assert_eq!(l.rivais[k-1].pv<9999,t>=primeiro,"ciclo {t}, alvo {k}");
            assert_eq!(9999-l.rivais[k-1].pv,l.danos[k]);
        }
    }
    assert_eq!(j.f.pm,2814);
}

#[test]
fn previa_devimon_46() {
    let Some(dst) = std::env::var_os("DW_MEGATON") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(46, 1, 0.);
    j.f.amigo=6;
    l.abrir_pista(&j);
    let x = l.pista.soma(0,1) as f32 * 0.5;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Devimon".into();
    j.f.minutos=600.;
    j.regras.golpes[46].acerto = 100;
    l.rivais[0].max=600; l.rivais[0].pv=600;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=36 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,46); l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}",l.fase,l.rivais[0].pv,j.f.pm);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("megaton-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn previa_garurumon_17() {
    let Some(dst) = std::env::var_os("DW_ESTATUA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(17, 1, 0.);
    j.f.amigo=22;
    l.abrir_pista(&j);
    let x = 350.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Garurumon".into();
    j.f.minutos=600.;
    j.regras.golpes[17].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=46 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,17); l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, gelo {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("estatua-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_estatua(id: u32) -> (Jogo,Duelo) {
    let (mut j,mut l)=partida(17,1,0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    l.pista.min=(-3500.,-1300.);
    l.pista.max=(3500.,1300.);
    // Translação de MAYO00 por (-1050,-1300).
    l.pista.corpos[0].p=(350.,0.);
    l.pista.corpos[1].p=(-350.,0.);
    j.f.pm=600;
    j.regras.golpes[17].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn estatua_todas_as_fichas_e_pontos_de_lancamento() {
    let (j,_)=partida(17,1,0.);
    let mut total=0;
    let mut poses=0;
    for (i,ficha) in j.regras.especies.iter().enumerate() {
        let id=i as u32;
        let pode=ficha.golpes.contains(&17);
        assert_eq!(paralelizavel(17,id),pode);
        for t in 15..=17 {
            assert_eq!(deslocamento(id,17,t).is_some(),pode && t==16);
        }
        if pode {total+=1;poses+=amostras_tecnica(17,id).unwrap();}
    }
    assert_eq!((total,poses),(18,621));
    let g=&j.regras.golpes[17];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance,g.invulnerabilidade),(186,79,3,38,17));
    for id in [6,130] {assert_eq!(deslocamento(id,17,16),Some((1.,-168.,-251.)));}
    assert_eq!(deslocamento(100,17,16),Some((0.,-167.,-251.)));
}

#[test]
fn estatua_garurumon_frigimon_devimon_emissao_contato_reacao() {
    for (id,contato,duracao,x,z) in [(22,17,30,717,1299),(23,16,32,830,1300),(6,17,42,648,1299)] {
        let (mut j,mut l)=partida_estatua(id);
        let mut som=Som::silencioso();
        let mut dano=0;
        for t in 1..=duracao+1 {
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(l.fase==1,t<=duracao,"id {id} t {t}");
            assert_eq!(j.f.pm,414);
            let f=&l.pista.efeito;
            assert_eq!(f.primeiro,(t>=contato).then_some(contato-1),"id {id} t {t}");
            if t==contato {
                assert_eq!(f.centro_chama,Some((((x-1050) as f32,(z-1300) as f32),0.)),"id {id}");
            }
            if t==contato+1 {dano=9999-l.rivais[0].pv; assert!(dano>0);}
            assert_eq!(l.rivais[0].pv,9999-dano);
        }
        assert_eq!(l.ganhos.ataques,1);
    }
}

#[test]
fn estatua_diagonal_e_mira_fixa_apos_lancar() {
    let (mut j,mut l)=partida_estatua(22);
    let mut som=Som::silencioso();
    l.pista.corpos[0].p=(250.,250.);
    l.pista.corpos[1].p=(-250.,-250.);
    for t in 1..=18 {
        ciclo_de_luta(&mut j,&mut l,&mut som);
        if t==16 {
            assert_eq!(l.pista.corpos[0].p,(262.,262.));
            assert_eq!(l.pista.efeito.centro_chama,Some(((-57.,-58.),0.)));
        }
        if t==17 {assert_eq!(l.pista.efeito.centro_chama,Some(((-234.,-236.),0.)));}
        assert_eq!(l.rivais[0].pv<9999,t==18);
    }
}

#[test]
fn estatua_decimo_passo_borda_e_paralisia() {
    for (x,acerto) in [(-1283,true),(-1423,true),(-1424,false),(-1533,false)] {
        let (mut j,mut l)=partida_estatua(22);
        let mut som=Som::silencioso();
        j.regras.golpes[17].chance=100;
        for t in 1..=30 {
            if t==16 {l.pista.corpos[1].p=((x-1050) as f32,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            let f=&l.pista.efeito;
            if t==16 {assert_eq!(f.centro_chama,Some(((-83.,-1.),0.)));}
            if t==25 {assert!(f.particulas.is_empty());}
            assert_eq!(f.primeiro,(t>=25 && acerto).then_some(24),"x={x}, t={t}");
            assert_eq!(l.rivais[0].pv<9999,t>=26 && acerto);
            assert_eq!(l.condicao(1),if t>=26 && acerto {3} else {0});
            assert_eq!(j.f.pm,414);
        }
    }
}

#[test]
fn estatua_garurumon_vozes_na_area_95() {
    conferir_voz_tecnica(144,95,17,158,3,414);
    conferir_voz_tecnica(144,95,17,159,17,414);
}

#[test]
fn estatua_interrupcao_antes_e_depois_da_emissao() {
    // Agumon em X1240 evita o primeiro passo do tiro, em X1160 os
    // dois impactos entram juntos na fila no ciclo 16 (MAYO00).
    for (inicio,x,duplo) in [(6,1240,false),(8,1240,false),(8,1160,true)] {
        let (mut j,mut l)=partida_estatua(22);
        j.f.max=800; j.f.pv=800;
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut som=Som::silencioso();
        for t in 1..=20 {
            if t==inicio {
                l.lados[1].espera=0;
            }
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=((x-1050) as f32,0.);}
            if t==inicio+9 && !duplo {l.pista.corpos[1].p=(-768.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            if t==16 && inicio==8 {assert!(l.pista.efeito.centro_chama.is_some());}
            if t>=inicio+9 {assert!(l.gelo_em_luta(0).is_none());}
            assert_eq!(j.f.pv<800,t>=inicio+9,"início {inicio}, ciclo {t}");
            assert_eq!(l.rivais[0].pv<9999,duplo && t>=17, "início {inicio} X{x} ciclo {t}");
            assert_eq!(j.f.pm,414);
        }
    }
}

#[test]
fn estatua_caixa_diagonal_usa_os_dois_eixos() {
    for (x,toca) in [(956,true),(957,false)] {
        let (mut j,mut l)=partida_estatua(22);
        let mut som=Som::silencioso();
        l.pista.corpos[0].p=(250.,250.);
        l.pista.corpos[1].p=(-250.,-250.);
        for t in 1..=18 {
            if t==17 {l.pista.corpos[1].p=((x-1050) as f32,-376.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(l.rivais[0].pv<9999,t==18 && toca);
        }
        assert_eq!(l.pista.efeito.primeiro,toca.then_some(16));
    }
}

#[test]
fn estatua_grupo_um_disparo_nao_acerta_duas_vezes() {
    let (mut j,mut l)=partida(17,3,0.);
    let mut som=Som::silencioso();
    j.regras.golpes[17].acerto=100;
    for k in 1..=3 {l.lados[k].vel=0;}
    l.pista.corpos[0].p=(350.,0.);
    l.pista.corpos[1].p=(-350.,0.);
    ciclo_de_luta(&mut j,&mut l,&mut som);
    assert_eq!(l.atual,17);
    for t in 2..=30 {
        if t==16 {
            l.pista.corpos[1].p=(-350.,0.);
            l.pista.corpos[2].p=(-85.,0.);
            l.pista.corpos[3].p=(-635.,0.);
        }
        l.quadro=3*t+1;
        assert!(l.animar_efeito(&mut j,&mut som));
        assert_eq!(l.pista.efeito.atingidos,if t>=16 {4} else {0});
        assert_eq!(l.rivais[1].pv<9999,t>=17);
        assert_eq!(l.rivais[0].pv,9999);
        assert_eq!(l.rivais[2].pv,9999);
    }
    assert_eq!(j.f.pm,2814);
}

#[test]
fn previa_greymon_11() {
    let Some(dst) = std::env::var_os("DW_MEGALO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(11, 1, 0.);
    j.f.amigo=5;
    l.abrir_pista(&j);
    let x = 276.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Greymon".into();
    j.f.minutos=600.;
    j.regras.golpes[11].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=57 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,11); l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("megalo-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_megalo(id: u32) -> (Jogo,Duelo) {
    let (mut j,mut l)=partida(11,1,0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    l.pista.min=(-3500.,-1300.);
    l.pista.max=(3500.,1300.);
    // Translação de MAYO00 por (-976,-1300).
    l.pista.corpos[0].p=(276.,0.);
    l.pista.corpos[1].p=(-276.,0.);
    j.f.pm=600;
    j.regras.golpes[11].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn megalo_todas_as_fichas_e_pontos_de_lancamento() {
    let (j,_)=partida(11,1,0.);
    let mut total=0;
    let mut poses=0;
    for (i,ficha) in j.regras.especies.iter().enumerate() {
        let id=i as u32;
        let pode=ficha.golpes.contains(&11);
        assert_eq!(paralelizavel(11,id),pode);
        for t in 15..=17 {
            assert_eq!(deslocamento(id,11,t).is_some(),pode && t==16);
        }
        if pode {total+=1;poses+=amostras_tecnica(11,id).unwrap();}
    }
    assert_eq!((total,poses),(26,858));
    let g=&j.regras.golpes[11];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance,g.invulnerabilidade),(174,68,3,23,1));
}

#[test]
fn megalo_tres_lancamentos_e_um_unico_desconto() {
    for (id,x,contato,duracao) in [(5,276.,19,38),(5,300.,20,38),(168,230.,17,28)] {
        let (mut j,mut l)=partida_megalo(id);
        l.pista.corpos[0].p=(x,0.);
        l.pista.corpos[1].p=(-x,0.);
        let mut som=Som::silencioso();
        let mut dano=0;
        for t in 1..=duracao+1 {
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(l.fase==1,t<=duracao,"id {id} t {t} x {x}");
            assert_eq!(j.f.pm,426);
            let f=&l.pista.efeito;
            assert_eq!(f.primeiro,(t>=contato).then_some(contato-1),"id {id} t {t}, centro {:?}",f.centro_chama);
            if t==contato+1 {dano=9999-l.rivais[0].pv; assert!(dano>0);}
            assert_eq!(l.rivais[0].pv,9999-dano);
        }
        assert_eq!(l.ganhos.ataques,1);
    }
}

#[test]
fn megalo_vozes_monte_e_kokatorimon() {
    for (id,mapa,voz,t) in [(168,117,143,3),(168,117,144,17),(130,247,193,17),(131,204,195,10),(131,204,9,11)] {
        conferir_voz_tecnica(id,mapa,11,voz,t,426);
    }
}

#[test]
fn megalo_contato_apos_o_fim_do_clipe() {
    for (volta,x) in [(42,-448.),(49,-890.),(50,-890.)] {
        let (mut j,mut l)=partida_megalo(5);
        let mut som=Som::silencioso();
        for t in 1..=50 {
            if t==16 { l.pista.corpos[1].p=(-3000.,0.); }
            if t==volta { l.pista.corpos[1].p=(x-976.,0.); }
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==39 {assert!(l.tempo_clipe_tecnica(0).is_none());}
            assert_eq!(j.f.pm,426);
            assert_eq!(l.rivais[0].pv<9999,t>volta,"volta {volta} t {t}");
        }
    }
}

#[test]
fn megalo_diagonal_borda_da_caixa() {
    for (x,toca) in [(1304,true),(1305,false)] {
        let (mut j,mut l)=partida_megalo(5);
        l.pista.corpos[0].p=(200.,200.);
        l.pista.corpos[1].p=(-200.,-200.);
        let mut som=Som::silencioso();
        for t in 1..=19 {
            if t==18 {l.pista.corpos[1].p=((x-1050) as f32,-226.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==18 {assert_eq!(l.pista.efeito.centro_chama,Some(((14.,14.),-464.)));}
            assert_eq!(l.rivais[0].pv<9999,t==19 && toca);
        }
        assert_eq!(l.pista.efeito.primeiro,toca.then_some(17));
    }
}

#[test]
fn megalo_soco_antes_e_depois_da_soltura() {
    for inicio in [6,7,8] {
        let (mut j,mut l)=partida_megalo(5);
        j.f.max=800; j.f.pv=800;
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut som=Som::silencioso();
        for t in 1..=30 {
            if t==inicio { l.lados[1].espera=0; }
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(-6.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-866.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<800,t>=inicio+9,"início {inicio}, ciclo {t}");
            assert_eq!(l.rivais[0].pv<9999,inicio==8 && t>=30, "início {inicio}, ciclo {t}");
            assert_eq!(j.f.pm,426);
        }
    }
}

#[test]
fn previa_nanimon_49() {
    let Some(dst) = std::env::var_os("DW_ODOR") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(49, 1, 0.);
    j.f.amigo=53;
    l.abrir_pista(&j);
    let x = 120.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Nanimon".into();
    j.f.minutos=600.;
    j.regras.golpes[49].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=89 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,49);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("odor-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

// Vetores iniciais lidos nas três execuções da cópia USA. Os próximos
// centros são recalculados pelo motor e não lidos das capturas.
#[test]
fn odor_reproduz_as_nuvens_e_a_ultima_caixa() {
    let padrao = [[-27,61,-149],[18,84,-158],[-12,87,-159],[-21,62,-126],[-13,81,-121],
        [2,86,-145],[27,91,-124],[-26,81,-149],[-3,75,-136],[11,91,-140],[-26,61,-155]];
    let tarde = [[-27,61,-149],[18,84,-158],[-12,87,-159],[-26,88,-152],[2,83,-140],
        [-23,69,-144],[-21,62,-126],[12,70,-123],[-9,99,-136],[25,72,-134],[25,95,-147]];
    for volta in [0,53,54] {
        let mut corpos=[Corpo::default();4];
        corpos[0].especie=53; corpos[0].p=(1175.,1300.);
        corpos[1].raio=120; corpos[1].altura=250;
        let mut f=EfeitoFisico::default();
        let mut registros=0;
        for q in 1..=59 {
            f.idade=q;
            if (15..=35).contains(&q) && q%2!=0 {
                let velocidades=if volta==0 {padrao} else {tarde};
                f.nuvens.push(Nuvem::nova(corpos[0],1025,q,velocidades[((q-15)/2) as usize]));
            }
            corpos[1].p=(if volta==0 {890.} else if q>=volta {770.} else {-500.},1300.);
            let (novos,fim)=f.passo_odor(perfil(49),&corpos,2);
            f.atingidos |= novos;
            f.defesas |= novos; // os três controles terminaram em defesa ou fora do alcance
            if f.cobertura!=0 {registros+=1;}
            assert_eq!(fim,q>=57);
            assert_eq!(novos!=0,if volta==0 {q==20} else {q==53 && volta==53});
            if q==15 {assert_eq!(f.nuvens[0].pos,[1168,-30,1305]);}
            if q==20 && volta==0 {assert_eq!(f.impacto[1],Some((1002.,1335.)));}
            if q==53 && volta==53 {assert_eq!(f.impacto[1],Some((740.,1165.)));}
        }
        assert_eq!(registros,match volta {0=>32,53=>1,_=>0});
    }
}

#[test]
fn odor_todas_as_fichas_e_ancoras() {
    let (j,_)=partida(49,1,0.);
    let mut total=0;
    let mut poses=0;
    for (i,ficha) in j.regras.especies.iter().enumerate() {
        let id=i as u32;
        let pode=ficha.golpes.contains(&49);
        assert_eq!(paralelizavel(49,id),pode);
        for t in 14..=36 {
            assert_eq!(deslocamento(id,49,t).is_some(),pode && t%2==1);
        }
        if pode {total+=1;poses+=amostras_tecnica(49,id).unwrap();}
    }
    assert_eq!((total,poses),(6,269));
    let g=&j.regras.golpes[49];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance,g.invulnerabilidade),(75,37,3,10,1));
    let p=perfil(49);
    assert_eq!((p.janela,p.intervalo,p.contato,p.vida),([15,35],2,[1,19],22));
}

#[test]
fn odor_nanimon_termina_a_pose_antes_da_ultima_nuvem() {
    let (mut j,mut l)=partida(49,1,0.);
    let mut som=Som::silencioso();
    j.regras.golpes[49].acerto=100;
    l.lados[1].vel=0;
    let mut contato=None;
    let mut pv=9999;
    for t in 1..=57 {
        ciclo_de_luta(&mut j,&mut l,&mut som);
        assert_eq!(j.f.pm,2925);
        assert_eq!(l.tempo_clipe_tecnica(0).is_some(),t<=50,"ciclo {t}");
        assert_eq!(l.fase==0,t==57,"ciclo {t}");
        let f=&l.pista.efeito;
        let n=(15..=35).step_by(2).filter(|&q| t>=q && t<q+22).count();
        assert_eq!(f.nuvens.len(),n,"ciclo {t}");
        if contato.is_none() {contato=f.primeiro.map(|q|q+1);}
        if contato==Some(t-1) {pv=l.rivais[0].pv;assert!(pv<9999);}
        assert_eq!(l.rivais[0].pv,pv);
    }
    assert!(contato.is_some());
}

#[test]
fn odor_soco_no_limite_da_primeira_nuvem() {
    for inicio in [6,7,11] {
        let (mut j,mut l)=partida(49,1,0.);
        j.f.max=800; j.f.pv=800;
        j.regras.golpes[49].acerto=100;
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        l.pista.corpos[0].p=(120.,0.);
        l.pista.corpos[1].p=(-120.,0.);
        let mut som=Som::silencioso();
        for t in 1..=30 {
            if t==inicio { l.lados[1].espera=0; }
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(-120.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-295.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<800,t>=inicio+9,"início {inicio}, ciclo {t}");
            let esperado=(15..=35).step_by(2).filter(|&q|q<inicio+9 && q<=t).count();
            assert_eq!(l.nuvens_em_luta(0).count(),esperado,"início {inicio}, ciclo {t}");
            assert_eq!(j.f.pm,2925);
        }
        assert_eq!(l.rivais[0].pv<9999,inicio>6,"início {inicio}");
    }
}

#[test]
fn odor_um_desconto_e_uma_reacao_por_rival() {
    let (mut j,mut l)=partida(49,3,0.);
    let mut som=Som::silencioso();
    j.regras.golpes[49].acerto=100;
    for k in 1..=3 {l.lados[k].vel=0;}
    l.pista.corpos[0].p=(20.,0.);
    l.pista.corpos[1].p=(280.,0.);
    ciclo_de_luta(&mut j,&mut l,&mut som);
    assert_eq!(l.atual,49);
    let mut pv=[9999;3];
    for t in 2..=56 {
        if t==15 {
            l.pista.corpos[1].p=(280.,0.);
            l.pista.corpos[2].p=(423.,70.);
            l.pista.corpos[3].p=(529.,-5.);
        }
        let anteriores=l.pista.efeito.atingidos;
        l.quadro=3*t+1;
        assert!(l.animar_efeito(&mut j,&mut som));
        for (k,r) in l.rivais.iter().enumerate() {
            if anteriores & (2<<k)!=0 && pv[k]==9999 {pv[k]=r.pv;assert!(pv[k]<9999);}
            assert_eq!(r.pv,pv[k]);
        }
    }
    assert_eq!(l.pista.efeito.atingidos,14);
    assert_eq!(j.f.pm,2925);
}

#[test]
fn odor_defesa_continua_nao_repete_dano() {
    let (mut j,mut l)=partida(49,1,0.);
    let mut som=Som::silencioso();
    j.regras.golpes[49].acerto=0;
    l.lados[1].vel=0;
    let mut guarda=false;
    let mut renovacoes=0;
    for t in 1..=56 {
        ciclo_de_luta(&mut j,&mut l,&mut som);
        let f=&l.pista.efeito;
        if guarda {assert!(l.pista.corpos[1].bloqueio>=11,"ciclo {t}");renovacoes+=1;}
        guarda=f.cobertura & f.defesas & 2 !=0;
        assert_eq!(l.rivais[0].pv,9999);
        assert_eq!(j.f.pm,2925);
    }
    assert!(renovacoes>=12);
}

#[test]
fn odor_marcado_nao_esconde_o_segundo_alvo() {
    let mut corpos=[Corpo::default();4];
    corpos[0].especie=53;
    let mut f=EfeitoFisico::default();
    f.nuvens.push(Nuvem::nova(corpos[0],1025,15,[-27,61,-149]));
    for c in &mut corpos[1..=2] {c.raio=120;c.altura=250;}
    f.atingidos=2;
    let (novos,_)=f.passo_odor(perfil(49),&corpos,6);
    assert_eq!(novos,4);
    assert_eq!(f.cobertura,4);
}

#[test]
fn odor_defesa_em_grupo_so_renova_a_guarda_de_quem_bloqueou() {
    let (mut j,mut l)=partida(49,3,0.);
    let mut som=Som::silencioso();
    j.regras.golpes[49].acerto=0;
    for k in 1..=3 {l.lados[k].vel=0;l.lados[k].ritmo=if k==2 {100} else {0};}
    l.pista.corpos[0].p=(20.,0.);
    l.pista.corpos[1].p=(280.,0.);
    ciclo_de_luta(&mut j,&mut l,&mut som);
    assert_eq!(l.atual,49);
    let mut renovacoes=0;
    for t in 2..=56 {
        if t==15 {
            l.pista.corpos[1].p=(280.,0.);
            l.pista.corpos[2].p=(423.,70.);
            l.pista.corpos[3].p=(529.,-5.);
        }
        let f=&l.pista.efeito;
        let guarda=f.defesas & f.cobertura & 4 != 0;
        l.pista.corpos[2].bloqueio=l.pista.corpos[2].bloqueio.saturating_sub(1);
        l.quadro=3*t+1;
        assert!(l.animar_efeito(&mut j,&mut som));
        if guarda {assert_eq!(l.pista.corpos[2].bloqueio,12);renovacoes+=1;}
        assert_eq!((l.pista.corpos[1].bloqueio,l.pista.corpos[3].bloqueio),(0,0));
    }
    assert_eq!(l.pista.efeito.atingidos,14);
    assert_eq!(l.pista.efeito.defesas,4);
    assert!(renovacoes>=2);
    assert_eq!(l.rivais[1].pv,9999);
    assert!(l.rivais[0].pv<9999 && l.rivais[2].pv<9999);
    assert_eq!(j.f.pm,2925);
}

#[test]
fn previa_frigimon_20() {
    let Some(dst) = std::env::var_os("DW_AGUA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(20, 1, 0.);
    j.f.amigo=23;
    l.abrir_pista(&j);
    let x = 350.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Frigimon".into();
    j.f.minutos=600.;
    j.regras.golpes[20].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=71 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,20);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("agua-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn agua_vinte_fichas_uma_emissao_por_clipe() {
    let (j,_)=partida(20,1,0.);
    let mut total=0;
    let mut poses=0;
    for (k,ficha) in j.regras.especies.iter().enumerate() {
        let id=k as u32;
        let pode=ficha.golpes.contains(&20);
        assert_eq!(paralelizavel(20,id),pode);
        for t in 19..=21 {
            assert_eq!(deslocamento(id,20,t).is_some(),pode && t==20);
        }
        if pode {
            total+=1;
            poses+=amostras_tecnica(20,id).unwrap();
            let (x,y,z)=origem_agua::origem(k,0).unwrap();
            assert_eq!(deslocamento(id,20,20),Some((x as f32,y as f32,z as f32)));
        }
    }
    assert_eq!((total,poses),(20,650));
    let g=&j.regras.golpes[20];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance,g.invulnerabilidade),(102,74,0,0,1));
    let p=perfil(20);
    assert_eq!((p.janela,p.contato,p.volume),([20,20],[1,29],[91,691,91]));
}

fn partida_agua(id:u32)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(20,1,0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    l.pista.min=(-3500.,-1500.);
    l.pista.max=(3500.,1500.);
    // Origem transladada por (-1050,-1300) em relação ao ensaio na praça.
    l.pista.corpos[0].p=(350.,0.);
    l.pista.corpos[1].p=(-350.,0.);
    j.f.pm=600;
    j.regras.golpes[20].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn agua_ultimo_passo_e_limite_lateral() {
    for (x,z,volta,q) in [(-1716.,-8.,20,48),(-1717.,-8.,20,0),
        (-1565.,-8.,49,0),(-350.,143.,20,26),(-350.,144.,20,0)] {
        let (mut j,mut l)=partida_agua(23);
        let mut som=Som::silencioso();
        let mut contato=None;
        for t in 1..=49 {
            if t==20 || t==volta {l.pista.corpos[1].p=if t==volta {(x,z)} else {(-2500.,0.)};}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(j.f.pm,498);
            if contato.is_none(){contato=l.pista.efeito.primeiro.map(|r|r+1);}
            assert_eq!(l.rivais[0].pv<9999,q>0 && t>q,"{x} {z} ciclo {t}");
            if t==48 && q==48 {assert_eq!(l.pista.efeito.centro_chama,Some(((-1565.,-8.),-255.)));}
            if t==33 && volta==49 {assert!(l.projetil_liberado(0) && l.tempo_clipe_tecnica(0).is_none());}
        }
        assert_eq!(contato.unwrap_or(0),q);
    }
}

#[test]
fn agua_antes_do_tiro_no_lancamento_e_depois() {
    for (inicio,tardio,toca) in [(11,false,0),(12,false,20),(12,true,26)] {
        let (mut j,mut l)=partida_agua(23);
        j.f.max=800;j.f.pv=800;
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut som=Som::silencioso();
        for t in 1..=30 {
            if t==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(120.,0.);}
            if t==20 && tardio {l.pista.corpos[1].p=(-90.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-350.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<800,t>=inicio+9,"início {inicio}, tarde {tardio}, ciclo {t}");
            assert_eq!(l.rivais[0].pv<9999,toca!=0 && t>toca,"início {inicio}, tarde {tardio}, ciclo {t}");
            assert_eq!(j.f.pm,498);
        }
    }
}

#[test]
fn agua_mesma_posicao_e_desempate_de_tres_caixas() {
    for (x,alvo) in [(720.,2),(690.,1)] {
        let (mut j,mut l)=partida(20,3,0.);
        let mut som=Som::silencioso();
        j.regras.golpes[20].acerto=100;
        for k in 1..=3 {l.lados[k].vel=0;}
        l.pista.corpos[0].p=(20.,0.);
        l.pista.corpos[1].p=(x,0.);
        ciclo_de_luta(&mut j,&mut l,&mut som);
        assert_eq!(l.atual,20);
        for t in 2..=32 {
            if t==20 {
                // Como no ensaio do disco, colocar as caixas na mesma
                // posição só para a resolução. O movimento normal as separa.
                l.pista.corpos[1].p=(x,0.);
                l.pista.corpos[2].p=(x,0.);
                l.pista.corpos[3].p=(if alvo==2 {820.} else {x},0.);
            }
            l.quadro=3*t+1;
            assert!(l.animar_efeito(&mut j,&mut som));
            assert_eq!(l.pista.efeito.atingidos,if t>=25 {1<<alvo} else {0},"{x} ciclo {t}");
            if t==25 {assert_eq!(l.pista.efeito.impacto[alvo],Some((553.,5.)));}
            for k in 1..=3 {
                assert_eq!(l.rivais[k-1].pv<9999,t>25 && k==alvo);
            }
        }
        assert_eq!(j.f.pm,2898);
    }
}

#[test]
fn agua_diagonal_e_limites_da_altura() {
    let mut c=Corpo::default();c.especie=23;c.p=(1300.,1550.);
    let mut alvo=Corpo::default();alvo.raio=120;alvo.altura=250;
    let mut tiro=Chama::projetil(c,(-500.,-500.),20,20);
    assert_eq!(tiro.passo,Some((-43.,-43.)));
    assert_eq!((tiro.p,tiro.y),((1137.,1378.),-255.));
    let mut sorte=0;
    for _ in 1..6 {tiro.andar(&mut sorte,false);}
    assert_eq!(tiro.p,(922.,1163.));
    alvo.p=tiro.p;
    for (y,toca) in [(-942.,false),(-941.,true),(691.,true),(692.,false)] {
        tiro.y=y;assert_eq!(contato(&tiro,alvo,perfil(20).volume),toca);
    }
}

#[test]
fn agua_bloqueio_tambem_consumiu_o_unico_tiro() {
    let (mut j,mut l)=partida_agua(10);
    j.regras.golpes[20].acerto=0;
    let mut som=Som::silencioso();
    for t in 1..=32 {
        ciclo_de_luta(&mut j,&mut l,&mut som);
        assert_eq!(l.rivais[0].pv,9999);
        assert_eq!(j.f.pm,498);
        assert_eq!(l.pista.efeito.particulas.len(),usize::from((20..27).contains(&t)),"ciclo {t}");
        assert_eq!(l.pista.corpos[1].bloqueio>0,t>=28);
    }
}

#[test]
fn agua_tres_clipes_tempos_e_coordenadas_do_disco() {
    for (id,pe,centro,q,n) in [
        (23,(1400,1300),(805,-255,1292),26,32),
        (10,(1387,1300),(801,-227,1344),27,32),
        (49,(1430,1299),(838,-266,1298),27,34),
    ] {
        let (mut j,mut l)=partida_agua(id);
        let mut som=Som::silencioso();
        for t in 1..=n+1 {
            ciclo_de_luta(&mut j,&mut l,&mut som);
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(),t<=n,"{id} ciclo {t}");
            if t==20 {
                let p=l.pista.corpos[0].p;
                assert_eq!((p.0+1050.,p.1+1300.),(pe.0 as f32,pe.1 as f32),"raiz {id}");
            }
            if t==q {
                let ((x,z),y)=l.pista.efeito.centro_chama.unwrap();
                assert_eq!((x+1050.,y,z+1300.),(centro.0 as f32,centro.1 as f32,centro.2 as f32));
            }
            assert_eq!(l.rivais[0].pv<9999,t>q,"{id} ciclo {t}");
            assert_eq!(j.f.pm,498);
        }
    }
}

#[test]
fn agua_frigimon_recua_ate_a_faixa_na_praca() {
    let (mut j,mut l)=partida_agua(23);
    l.entrada_praca();
    assert!(l.camera_da_praca());
    // MAYO00 usa a origem (1805,1676) para converter o campo em posições do mapa.
    l.pista.corpos[0].p=(1210.-1805.,1300.-1676.);
    l.pista.corpos[1].p=(890.-1805.,1300.-1676.);
    let mut som=Som::silencioso();
    for t in 1..=39 {
        ciclo_de_luta(&mut j,&mut l,&mut som);
        assert_eq!(l.fase==1,t>=8,"ciclo {t}");
        if t==8 || t==27 {
            assert_eq!(Pista::mundo_praca(l.pista.corpos[0].p),[1483,1299]);
        }
        if t==31 {
            let (p,y)=l.pista.efeito.centro_chama.unwrap();
            assert_eq!((Pista::mundo_praca(p),y),([1008,1291],-255.));
        }
        assert_eq!(l.rivais[0].pv<9999,t>=32);
    }
    assert_eq!(j.f.pm,498);
}

#[test]
fn previa_agumon_04() {
    let Some(dst) = std::env::var_os("DW_MAGMA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(4, 1, 0.);
    j.f.amigo=3;
    l.abrir_pista(&j);
    let x = 450.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Agumon".into();
    j.f.minutos=600.;
    j.regras.golpes[4].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,4);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, bomba {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.bomba.as_ref().map(|b|b.pos));
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("magma-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn magma_vinte_e_tres_fichas_uma_emissao_por_clipe() {
    let (j,_)=partida(4,1,0.);
    let mut total=0;
    let mut poses=0;
    for (k,ficha) in j.regras.especies.iter().enumerate() {
        let id=k as u32;
        let pode=ficha.golpes.contains(&4);
        assert_eq!(paralelizavel(4,id),pode);
        for t in 26..=28 {
            assert_eq!(deslocamento(id,4,t).is_some(),pode && t==27);
        }
        if pode {
            total+=1;
            poses+=amostras_tecnica(4,id).unwrap();
            let (x,y,z)=origem_magma::origem(k,0).unwrap();
            assert_eq!(deslocamento(id,4,27),Some((x as f32,y as f32,z as f32)));
        }
    }
    assert_eq!((total,poses),(23,973));
    let g=&j.regras.golpes[4];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance,g.invulnerabilidade),(132,50,2,4,1));
    let p=perfil(4);
    assert_eq!((p.janela,p.contato,p.volume),([27,27],[20,20],[0,0,0]));
}

fn partida_magma(id:u32)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(4,1,0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    l.pista.min=(-3500.,-1500.);
    l.pista.max=(3500.,1500.);
    // Origem transladada por (-1050,-1300) em relação ao ensaio na praça.
    l.pista.corpos[0].p=(450.,0.);
    l.pista.corpos[1].p=(-450.,0.);
    j.f.pm=600;
    j.regras.golpes[4].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}


#[test]
fn magma_quatro_lancadores_origem_do_ciclo_anterior_e_dano_posterior() {
    for (id,pe,origem,final_xz,n) in [
        (3,(1500,1300),[1390,-172,1299],(607,1299),42),
        (5,(1459,1300),[1214,-149,1292],(606,1299),42),
        (9,(1450,1299),[1432,-513,1296],(608,1299),46),
        (10,(1385,1300),[1200,-435,1300],(606,1300),50),
    ] {
        let (mut j,mut l)=partida_magma(id);
        let mut s=Som::silencioso();
        for t in 1..=64 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(),t<=n,"{id} ciclo {t}");
            assert_eq!(l.magma_em_luta(0).is_some(),(27..=45).contains(&t),"{id} {t}");
            if t==26 {
                let p=l.pista.corpos[0].p;
                assert_eq!((p.0+1050.,p.1+1300.),(pe.0 as f32,pe.1 as f32),"raiz {id}");
            }
            if t==27 {
                let [x,y,z]=l.pista.efeito.bomba.as_ref().unwrap().anterior;
                assert_eq!([x+1050,y,z+1300],origem,"origem {id}");
            }
            if t==46 {
                let (x,z)=l.pista.efeito.impacto[1].unwrap();
                assert_eq!((x+1050.,z+1300.),(final_xz.0 as f32,final_xz.1 as f32));
            }
            assert_eq!(l.explosoes_magma().count(),usize::from((46..64).contains(&t)));
            assert_eq!(l.rivais[0].pv<9999,t>=47,"{id} ciclo {t}");
            assert_eq!(j.f.pm,468);
        }
    }
}

#[test]
fn magma_ultimo_desvio_matriz_e_divisoes_negativas() {
    let c=Corpo {especie:3,p:(1500.,1300.),..Default::default()};
    for (q,x,z) in [(27,-3061,2588),(44,-2864,2519),(45,-2681,2455),(46,607,1299)] {
        let mut b=Bomba::preparar(c,(600.,1300.));
        assert_eq!(b.pos,[1390,-172,1299]);
        for t in 27..=45 {
            b.avancar(t-26,if t>=q {(-3100.,2600.)} else {(600.,1300.)});
            if t==35 && q>35 {assert_eq!(b.pos,[1051,-586,1299]);}
        }
        assert_eq!(b.pos,[x,-96,z]);
    }
}

#[test]
fn magma_nao_muda_de_alvo_no_grupo_e_nao_repete_a_tentativa() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida(4,3,0.);
        let mut s=Som::silencioso();
        j.regras.golpes[4].acerto=100;
        for k in 1..=3 {l.lados[k].vel=0;}
        l.pista.corpos[0].p=(450.,0.);
        l.pista.corpos[1].p=(-450.,0.);
        ciclo_de_luta(&mut j,&mut l,&mut s);
        assert_eq!(l.atual,4);
        for t in 2..=47 {
            if t==46 {
                l.pista.corpos[2].p=(-443.,-1.);
                l.pista.corpos[1].p=(1050.,-700.);
                l.pista.corpos[1].invulneravel=i32::from(protegido);
            }
            if t==47 {l.pista.corpos[1].invulneravel=0;}
            l.quadro=3*t+1;
            if !l.pista.efeito.encerrado {assert!(l.animar_efeito(&mut j,&mut s));}
            for k in 1..=3 {assert_eq!(l.rivais[k-1].pv<9999,t==47 && k==1 && !protegido);}
        }
        assert_eq!(l.pista.efeito.atingidos,if protegido {0} else {2});
        assert_eq!(j.f.pm,2868);
    }
}

#[test]
fn magma_interrupcao_antes_depois_e_empate_com_soco() {
    for inicio in [18,19,37,38,39] {
        let (mut j,mut l)=partida_magma(3);
        j.f.max=800;j.f.pv=800;
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for t in 1..=49 {
            if t==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(240.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-450.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43),"{inicio}");}
            assert_eq!(j.f.pv<800,inicio<=38 && t>=inicio+9,"soco {inicio} ciclo {t}");
            assert_eq!(l.rivais[0].pv<9999,inicio>=19 && t>=47,"bomba {inicio} ciclo {t}");
            assert_eq!(j.f.pm,468);
        }
    }
}

#[test]
fn magma_defesa_unica_mantem_explosao() {
    let (mut j,mut l)=partida_magma(3);
    j.regras.golpes[4].acerto=0;
    let mut s=Som::silencioso();
    for t in 1..=51 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        assert_eq!(j.f.pm,468);
        assert_eq!(l.rivais[0].pv,9999);
        assert_eq!(l.pista.corpos[1].bloqueio>0,t>=47);
        assert_eq!(l.explosoes_magma().count(),usize::from(t>=46));
    }
}

#[test]
fn previa_drimogemon_36() {
    let Some(dst) = std::env::var_os("DW_PERFUME") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(36, 1, 0.);
    j.f.amigo=38;
    l.abrir_pista(&j);
    let x = 350.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Drimogemon".into();
    j.f.minutos=600.;
    j.regras.golpes[36].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=83 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,36);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("perfume-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn perfume_vinte_fichas_com_janela_de_dezesseis_emissoes() {
    let (j,_)=partida(36,1,0.);
    let mut total=0;
    let mut quadros=0;
    for (k,ficha) in j.regras.especies.iter().enumerate() {
        let id=k as u32;
        let pode=ficha.golpes.contains(&36);
        assert_eq!(paralelizavel(36,id),pode);
        if pode {
            total+=1;
            quadros+=amostras_tecnica(36,id).unwrap();
        }
        for q in 5..=22 {
            let p=deslocamento(id,36,q);
            assert_eq!(p.is_some(),pode && (6..=21).contains(&q),"{k}, ciclo {q}");
            if let Some(p)=p {
                let (x,y,z)=origem_perfume::origem(k,q,0).unwrap();
                assert_eq!(p,(x as f32,y as f32,z as f32),"{k} q{q}");
            }
        }
    }
    assert_eq!((total,quadros),(20,591));
    let g=&j.regras.golpes[36];
    assert_eq!((g.pm,g.acerto,g.efeito,g.chance,g.invulnerabilidade),(210,75,2,57,1));
    let p=perfil(36);
    assert_eq!((p.janela,p.disparo,p.contato,p.volume),([6,21],21,[16,16],[0,0,0]));
}

fn partida_perfume(id:u32)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(36,1,0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    l.pista.min=(-5500.,-4000.);
    l.pista.max=(5500.,4000.);
    l.pista.corpos[0].p=(350.,0.);
    l.pista.corpos[1].p=(-350.,0.);
    j.f.pm=600;
    j.regras.golpes[36].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn perfume_cinco_duelos_onda_persiste_apos_o_gesto() {
    for (id,n) in [(10,34),(19,34),(24,30),(25,28),(38,32)] {
        let (mut j,mut l)=partida_perfume(id);
        let mut s=Som::silencioso();
        for q in 1..=45 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(),q<=n,"{id} q{q}");
            assert_eq!(j.f.pm,390);
            assert_eq!(l.pista.perfumes[0].nevoa.len(),(q-5i32).clamp(0,16) as usize);
            let (particulas,onda,brilhos)=l.perfume_em_luta(0);
            assert_eq!(particulas.count(),(6..=21).filter(|&t|q>=t && q<t+15).count());
            assert_eq!(onda.is_some(),(21..=40).contains(&q));
            assert_eq!(brilhos.count(),usize::from((36..=44).contains(&q)));
            assert_eq!(l.rivais[0].pv<9999,q>=37,"{id} q{q}");
            if q==21 {
                let [x,y,z]=l.pista.perfumes[0].onda.unwrap().1;
                if id==25 {assert_eq!([x+1050,y,z+1300],[1419,-568,1297]);}
                if id==10 {assert_eq!([x+1050,y,z+1300],[1427,-849,1253]);}
            }
        }
    }
}

#[test]
fn perfume_protecao_confusao_defesa_e_distancia() {
    for (disco,acerto) in [(false,100),(true,100),(false,0)] {
        let (mut j,mut l)=partida_perfume(10);
        let mut s=Som::silencioso();
        // Trocar os papéis para ensaiar o uso do disco no parceiro.
        j.f.amigo=3;j.f.max=2000;j.f.pv=2000;
        l.rivais[0].id=10;
        l.abrir_pista(&j);
        l.pista.min=(-5500.,-4500.);l.pista.max=(5500.,4500.);
        l.pista.corpos[0].p=(-350.,0.);l.pista.corpos[1].p=(350.,0.);
        l.lados[0].vel=0;l.lados[0].espera=9000;
        l.lados[1].golpes=[36,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.vez=1;l.lados[1].espera=0;l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        j.regras.golpes[36].acerto=acerto;
        j.regras.golpes[36].chance=100;
        if disco {l.disco(&mut j.f,10).unwrap();}
        for t in 1..=40 {
            if t==25 {l.pista.corpos[0].p=(-4250.,2100.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(l.rivais[0].pm,390);
            assert_eq!(j.f.pv<2000,t>=37 && acerto==100,"{disco}, {acerto}, {t}");
            assert_eq!(l.lados[0].estado.confuso(),t>=37 && acerto==100 && !disco);
            assert_eq!(l.pista.corpos[0].bloqueio>0,t>=37 && acerto==0);
        }
    }
}

#[test]
fn perfume_um_ataque_tres_alvos_e_um_bloqueio_individual() {
    for excluir in [false,true] {
        let (mut j,mut l)=partida(36,3,0.);
        j.f.amigo=19;
        l.abrir_pista(&j);
        let mut s=Som::silencioso();
        for k in 1..=3 {l.lados[k].vel=0;}
        j.regras.golpes[36].acerto=100;
        j.regras.golpes[36].chance=100;
        l.pista.corpos[0].p=(350.,0.);
        l.pista.corpos[1].p=(-350.,0.);
        l.pista.corpos[2].p=(-250.,500.);
        l.pista.corpos[3].p=(-200.,-500.);
        for q in 1..=37 {
            if q==36 && excluir {l.pista.corpos[2].invulneravel=3;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(j.f.pm,2790,"q{q}");
            for k in 1..=3 {
                let elegivel=k!=2 || !excluir;
                assert_eq!(l.rivais[k-1].pv<9999,elegivel && q>=37,"alvo {k} q{q}");
                assert_eq!(l.lados[k].estado.confuso(),elegivel && q>=37);
                assert_eq!(l.pista.efeito.impacto[k].is_some(),elegivel && q>=36);
            }
        }
    }
}

#[test]
fn perfume_redvegiemon_atinge_aliado_sem_transferir_dano_ao_parceiro() {
    for protegido in [true,false] {
        let mut j=super::super::testes::batalha(400);
        j.f.original=true;j.f.amigo=3;j.f.pv=3000;j.f.max=3000;
        let mut l=Duelo::novo(&j,77,(288.,211.),0,Some(14));
        let (r,c)=super::super::Rival::novo(&j,14,77,(90.,220.),Some(14));
        l.rivais.push(r);l.lados.push(c);l.proximidade.push(2);
        l.abrir_pista(&j);
        l.pista.min=(-4500.,-3500.);l.pista.max=(4500.,3500.);
        l.pista.corpos[0].p=(-350.,0.);l.pista.corpos[1].p=(350.,0.);
        l.pista.corpos[2].p=(2380.,-2710.);
        j.regras.golpes[36].acerto=100;
        j.regras.golpes[36].chance=100;
        l.vez=1;l.quadro=30;
        for k in [0,2] {l.lados[k].vel=0;l.lados[k].espera=9000;}
        l.lados[1].golpes=[36,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        for rival in &mut l.rivais {rival.max=3000;rival.pv=3000;}
        let mut s=Som::silencioso();
        for q in 1..=37 {
            if q==36 && protegido {l.pista.corpos[0].invulneravel=3;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(l.rivais[0].pm,390,"q{q}");
            assert_eq!(l.rivais[0].pv,3000);
            assert_eq!(j.f.pv<3000,!protegido && q>=37);
            assert_eq!(l.rivais[1].pv<3000,q>=37);
            assert_eq!(l.lados[2].estado.confuso(),q>=37);
            if q==37 {
                assert_eq!(l.dano(2),3000-l.rivais[1].pv);
                assert_eq!(l.dano(0),3000-j.f.pv);
                assert_eq!(l.pista.efeito.atingidos,if protegido {4} else {5});
            }
        }
    }
}

#[test]
fn perfume_soco_antes_e_depois_da_liberacao() {
    for inicio in [12,13] {
        let (mut j,mut l)=partida_perfume(25);
        j.f.pv=800;j.f.max=800;
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for t in 1..=38 {
            if t==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(180.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-350.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<800,t>=inicio+9,"soco {inicio} q{t}");
            assert_eq!(l.perfume_em_luta(0).1.is_some(),inicio==13 && t>=21);
            assert_eq!(l.rivais[0].pv<9999,inicio==13 && t>=37,"onda {inicio} q{t}");
            assert_eq!(j.f.pm,390);
        }
    }
}

#[test]
fn perfume_usa_a_matriz_e_o_rumo_do_alvo_em_512_posicoes() {
    // Amostras independentes de 10padrao, 25padrao e 25osso. Os
    // instantes de publicação do osso e do rumo podem ser diferentes.
    for (osso,esperado) in [
        ([700,-99,1300],[724,-99,1303]),
        ([701,-98,1300],[725,-98,1303]),
        ([823,-176,1420],[847,-176,1423]),
    ] {
        assert_eq!(Perfume::ponto(osso,2986),esperado);
        assert_eq!(Perfume::ponto(osso,2984),esperado);
    }
    let eixo=|a|Perfume::ponto([0;3],a);
    assert_eq!(eixo(0),[0,0,-25]);
    assert_eq!(eixo(1024),[-25,0,0]);
    assert_eq!(eixo(2048),[0,0,25]);
    assert_eq!(eixo(3072),[25,0,0]);
    for a in (0..4096).step_by(8) {assert_eq!(eixo(a),eixo(a+7));}
}
#[test]
fn perfume_emissoes_na_praca_com_o_rumo_inicial() {
    {
        let (mut j,mut l)=partida_perfume(25);
        let mut s=Som::silencioso();
        l.entrada_praca();
        l.pista.corpos[0].p=(-405.,-376.);
        l.pista.corpos[1].p=(-1105.,-376.);
        let referencia=[
            [1486, 1299, 1586, -171, 1296],
            [1482, 1299, 1576, -177, 1296],
            [1478, 1299, 1566, -182, 1297],
            [1474, 1299, 1557, -188, 1297],
            [1470, 1299, 1547, -193, 1297],
            [1466, 1299, 1536, -197, 1297],
            [1462, 1299, 1525, -202, 1297],
            [1458, 1299, 1513, -206, 1297],
            [1454, 1299, 1502, -208, 1297],
            [1450, 1299, 1490, -211, 1297],
            [1446, 1299, 1479, -213, 1297],
            [1442, 1299, 1467, -215, 1297],
            [1438, 1299, 1455, -217, 1297],
            [1434, 1299, 1444, -217, 1297],
            [1430, 1299, 1432, -218, 1297],
            [1425, 1299, 1419, -218, 1297],
        ];
        for q in 1..=21 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            if q<6 {continue;}
            let [x,y,z]=l.pista.perfumes[0].nevoa.last().unwrap().1;
            let [px,pz]=Pista::mundo_praca(l.pista.corpos[0].p);
            assert_eq!([px,pz,x+1805,y,z+1676],referencia[q-6],"ciclo {q}");
        }
    }
    {
        let (mut j,mut l)=partida_perfume(10);
        let mut s=Som::silencioso();
        l.entrada_praca();
        l.pista.corpos[0].p=(-405.,-376.);
        l.pista.corpos[1].p=(-1105.,-376.);
        let referencia=[
            [1474, 1305, 1462, -373, 1350],
            [1472, 1311, 1460, -383, 1351],
            [1470, 1317, 1460, -392, 1352],
            [1468, 1324, 1459, -403, 1353],
            [1467, 1325, 1454, -411, 1343],
            [1465, 1326, 1447, -421, 1332],
            [1464, 1327, 1445, -430, 1319],
            [1462, 1329, 1444, -436, 1305],
            [1461, 1327, 1440, -444, 1299],
            [1459, 1324, 1436, -452, 1292],
            [1458, 1322, 1433, -460, 1285],
            [1456, 1319, 1430, -467, 1276],
            [1455, 1314, 1430, -474, 1271],
            [1453, 1309, 1428, -483, 1265],
            [1452, 1304, 1429, -491, 1260],
            [1450, 1299, 1427, -499, 1253],
        ];
        for q in 1..=21 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            if q<6 {continue;}
            let [x,y,z]=l.pista.perfumes[0].nevoa.last().unwrap().1;
            let [px,pz]=Pista::mundo_praca(l.pista.corpos[0].p);
            assert_eq!([px,pz,x+1805,y,z+1676],referencia[q-6],"ciclo {q}");
        }
    }
}

#[test]
fn previa_nanimon_54() {
    let Some(dst) = std::env::var_os("DW_TOSS") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(54, 1, 0.);
    j.f.amigo=53;
    l.abrir_pista(&j);
    let x = 260.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Nanimon".into();
    j.f.minutos=600.;
    j.regras.golpes[54].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,54);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("toss-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

// EFE 310. Uma rodada em 20 Hz começa no instante da troca de clipe.
fn partida_toss(id:u32)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(54,1,0.);
    j.f.amigo=id;
    l.abrir_pista(&j);
    l.pista.min=(-4000.,-3600.); l.pista.max=(4000.,3600.);
    l.pista.corpos[0].p=(260.,0.);l.pista.corpos[1].p=(-260.,0.);
    j.f.pm=600;j.f.pv=800;j.f.max=800;
    j.regras.golpes[54].acerto=100;
    l.lados[1].vel=0;
    (j,l)
}

#[test]
fn toss_cinco_fichas_custo_clipe_e_uma_rajada() {
    for (id,tempo) in [(11,48),(39,46),(53,48),(73,46),(87,48)] {
        let (mut j,mut l)=partida_toss(id);
        let mut s=Som::silencioso();
        for q in 1i32..=56 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,384,"{id} q{q}");
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(),q<=tempo,"{id} q{q}");
            let r=&l.pista.arremessos[0];
            if q<36 {
                assert!(r.bolas.is_empty());
                assert_eq!(l.toss_em_luta(0).count(),((q-7)/5).clamp(0,5) as usize);
            } else {
                assert_eq!(r.bolas.len(),5);
                if q==36 {assert_eq!(r.idade,1);}
                if q==55 {assert!(r.bolas.iter().all(|b| b.fim.is_some()));}
            }
        }
    }
}

#[test]
fn toss_nanimon_cinco_vetores_e_semente_do_disco() {
    let mut rajada=toss::Rajada::default();
    let mut sorte=2331381705;
    for q in 1..=35 {rajada.preparar(q,[0;3],&mut sorte);}
    assert_eq!(sorte,0x20ce6d3f);
    let o=toss::Rajada::origem(53,(1330.,1300.),36,1025);
    assert_eq!(o,[1298,-261,1298]);
    let mut corpos=[Corpo::default();4];
    corpos[1].anterior=Some((700.,1300.));
    corpos[1].p=(2900.,280.);
    rajada.lancar(o,&[1],&corpos,&mut sorte);
    assert_eq!(sorte,0x8f2833c5);
    for (k,v) in [[-130,13,0],[124,17,39],[19,22,-129],[-77,26,-106],[-113,30,65]].into_iter().enumerate(){
        let b=rajada.bolas[k];
        assert_eq!(b.passo,v);
        assert_eq!(b.pos,[1298,-261-80*k as i32,1298]);
    }
    corpos[1].raio=120;corpos[1].altura=250;
    corpos[1].p=(1330.,456.);
    for q in 36..=41 {
        let (m,_)=rajada.avancar(q,&[1],&corpos,perfil(54));
        assert_eq!(m,if q==41{2}else{0});
    }
    assert_eq!(rajada.bolas[2].vitima,Some(1));
    assert_eq!(rajada.bolas[0].pos,[518,-183,1298]);
}

#[test]
fn toss_fronteira_no_ultimo_passo_e_pouso_sem_dano() {
    for x in [-1332.,-1333.] {
        let mut rajada=toss::Rajada::default();
        let mut corpos=[Corpo::default();4];
        corpos[1]=Corpo{p:(x,1298.),raio:120,altura:250,..Default::default()};
        let mut s=0x20ce6d3f;
        rajada.lancar([1298,-261,1298],&[1],&corpos,&mut s);
        for q in 36..=55 {
            if q==55 { corpos[1].p=(-1172.,1298.); }
            let (mask,fim)=rajada.avancar(q,&[1],&corpos,perfil(54));
            assert_eq!(mask,if q==54 && x== -1332. {2}else{0},"{x} q{q}");
            assert_eq!(fim,q==55);
        }
        let b=rajada.bolas[0];
        assert_eq!(b.pos,[-1172,if x== -1332. {-14}else{0},1298]);
        assert_eq!(b.fim,Some(if x== -1332. {54}else{55}));
    }
}

#[test]
fn toss_soco_antes_e_depois_do_disparo() {
    for inicio in [27,28] {
        let (mut j,mut l)=partida_toss(53);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for t in 1..=45 {
            if t==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(30.,0.);}
            if t==36 {l.pista.corpos[1].invulneravel=2;}
            if t==inicio+9 {l.pista.corpos[1].p=(-260.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<800,t>=inicio+9,"soco {inicio} q{t}");
            assert_eq!(l.pista.arremessos[0].bolas.len(),if inicio==28 && t>=36 {5}else{0});
            if t>=inicio+9 {assert!(l.pista.arremessos[0].carga.is_none());}
            assert_eq!(j.f.pm,384);
        }
        assert_eq!(l.rivais[0].pv<9999,inicio==28);
    }
}

#[test]
fn toss_duas_guardas_seguidas_e_dois_contatos_no_mesmo_ciclo() {
    let mut r=toss::Rajada::default();
    let mut corpos=[Corpo::default();4];
    for (k,x,z,raio,altura) in [(1,720.,-970.,105,310),(2,520.,-1000.,180,390),(3,880.,-970.,180,390)] {
        corpos[k]=Corpo{p:(x,z),raio,altura,..Default::default()};
    }
    let mut sorte=4038628702;
    r.lancar([51,-261,-973],&[1,2,3],&corpos,&mut sorte);
    let mut contatos=vec![];
    for t in 36..=55 {
        r.avancar(t,&[1,2,3],&corpos,perfil(54));
        for b in &r.bolas {
            if b.fim==Some(t) {
                if let Some(k)=b.vitima {contatos.push((t,k));}
            }
        }
    }
    assert_eq!(contatos,vec![(38,2),(39,2),(39,1)]);
}

#[test]
fn toss_a_marca_de_dano_impede_acerto_durante_reacao() {
    for id in [39,53,73] {
        let (mut j,mut l)=partida_toss(id);
        l.pista.corpos[0].p=(0.,-260.); l.pista.corpos[1].p=(0.,260.);
        j.regras.golpes[54].chance=100;
        l.rivais[0].pv=900;l.rivais[0].max=900;
        let mut s=Som::silencioso();
        for _ in 1..=55 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
        }
        let r=&l.pista.arremessos[0];
        assert_eq!(r.bolas.iter().filter(|b|b.vitima==Some(1)).count(),1,"{id}");
        assert_eq!(l.condicao(1),1);
        assert!(l.pista.corpos[1].reacao>0);
        assert_eq!(j.f.pm,384);
    }
}

#[test]
fn toss_platinum_sukamon_em_fact03_pode_acertar_o_proprio_lado() {
    let mut j=super::super::testes::batalha(400);
    j.f.original=true;j.f.amigo=3;j.f.pv=3000;j.f.max=3000;
    let mut l=Duelo::novo(&j,73,(573.201,372.593),0,Some(154));
    for (id,pos) in [(92,(267.526,241.509)),(73,(189.871,176.568))] {
        let (r,c)=super::super::Rival::novo(&j,154,id,pos,Some(154));
        l.rivais.push(r);l.lados.push(c);l.proximidade.push(l.rivais.len());
    }
    l.abrir_pista(&j);
    let c=&l.pista.corpos;
    assert!(c[0].indice_mapa<c[2].indice_mapa && c[2].indice_mapa<c[3].indice_mapa && c[3].indice_mapa<c[1].indice_mapa);
    l.pista.min=(-4500.,-3500.);l.pista.max=(4500.,3500.);
    l.vez=1;l.quadro=30;
    for k in [0,2,3] {l.lados[k].vel=0;l.lados[k].espera=9000;}
    l.lados[1].golpes=[54,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=4500;
    j.regras.golpes[54].acerto=100;
    for rival in &mut l.rivais {rival.max=3000;rival.pv=3000;}
    let mut s=Som::silencioso();
    for q in 1..=42 {
        for (k,p) in [(780.,-1080.),(240.,-1080.),(265.,-465.),(-360.,-1090.)].into_iter().enumerate() {
            l.pista.corpos[k].p=p;
        }
        if q==36 {l.pista.efeito.sorte=286626393;}
        ciclo_de_luta(&mut j,&mut l,&mut s);
        assert_eq!(l.rivais[0].pm,4284,"q{q}");
        assert_eq!(l.rivais[0].pv,3000);
        if q==36 {
            let bolas=&l.pista.arremessos[1].bolas;
            assert_eq!(bolas[1].passo,[-44,20,122]);
            assert_eq!(bolas[2].passo,[-130,24,10]);
        }
        assert_eq!(l.rivais[1].pv<3000,q>=41,"q{q}");
        assert_eq!(l.rivais[2].pv<3000,q>=42,"q{q}");
    }
    assert_eq!(l.dano(2),3000-l.rivais[1].pv);
    assert_eq!(l.dano(0),3000-j.f.pv);
}

#[test]
fn previa_monzaemon_10() {
    let Some(dst) = std::env::var_os("DW_NUVEM") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(10, 1, 0.);
    j.f.amigo=14;
    l.abrir_pista(&j);
    let x = 400.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Monzaemon".into();
    j.f.minutos=600.;
    j.regras.golpes[10].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,10);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("nuvem-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_nuvem(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(10,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=800;j.f.max=800;
    l.abrir_pista(&j);
    l.pista.min=(-4500.,-3500.);l.pista.max=(4500.,3500.);
    l.pista.corpos[0].p=(450.,0.);l.pista.corpos[1].p=(-450.,0.);
    j.regras.golpes[10].acerto=100;l.lados[1].vel=0;
    (j,l)
}

#[test]
fn nuvem_origem_fixa_e_voo_mesmo_depois_do_gesto() {
    // A junta inicial é lida uma vez. Monzaemon já largou o gesto
    // quando a esfera parte. Unimon continua a andar durante a carga.
    for (id,n,x,o,fim) in [
        (6,32,1500.,[1337,-491,1348],[706,-73,1301]),
        (14,20,1504.,[1434,-422,1298],[707,-61,1299]),
        (20,32,1492.,[1436,-537,1348],[707,-62,1301]),
        (33,41,1537.,[1687,-650,1298],[709,-61,1299]),
    ] {
        let (mut j,mut l)=partida_nuvem(id,1);
        l.pista.corpos[0].p=(x,1299.);l.pista.corpos[1].p=(700.,1300.);
        let mut s=Som::silencioso();
        for q in 1..=49 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,531);
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(),q<=n,"{id} q{q}");
            let e=l.pista.eletricas[0].as_ref().unwrap();
            assert_eq!(e.origem,o,"{id} q{q}");
            if q<21 {assert_eq!(e.voo.pos,o);}
            if q==21 && id==6 {assert_eq!(e.voo.pos,[1308,-532,1346]);}
            if (39..=40).contains(&q) {assert_eq!(e.voo.pos,fim,"{id} q{q}");}
            assert_eq!(e.fim.is_some(),q>=40);
            let cena=l.nuvem_eletrica(0);
            assert_eq!(cena.is_some(),(2..=48).contains(&q),"{id} q{q}");
            if let Some((_,_,_,idade,contagens))=cena {
                assert_eq!(q,idade);
                assert_eq!(contagens[3],if (21..=39).contains(&q) {15} else {0});
            }
            assert_eq!(l.rivais[0].pv<9999,q>=41,"{id} q{q}");
        }
        assert_eq!(l.ganhos.ataques,1);
    }
}

#[test]
fn nuvem_soco_antes_e_depois_da_saida() {
    for inicio in [12,13] {
        let (mut j,mut l)=partida_nuvem(6,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for t in 1..=46 {
            if t==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&t) {l.pista.corpos[1].p=(280.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-450.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pv<800,t>=inicio+9,"soco {inicio} q{t}");
            if t>=24 {assert_eq!(l.nuvem_eletrica(0).is_some(),inicio==13,"{inicio} q{t}");}
            assert_eq!(l.rivais[0].pv<9999,inicio==13 && t>=41,"esfera {inicio} q{t}");
            assert_eq!(j.f.pm,531);
        }
    }
}

#[test]
fn nuvem_defesa_disco_e_paralisia() {
    for (disco,acerto) in [(false,100),(true,100),(false,0)] {
        let (mut j,mut l)=partida_nuvem(6,1);
        let mut s=Som::silencioso();
        j.f.amigo=3;j.f.max=2000;j.f.pv=2000;l.rivais[0].id=107;
        l.abrir_pista(&j);
        l.pista.min=(-4500.,-3500.);l.pista.max=(4500.,3500.);
        l.pista.corpos[0].p=(-450.,0.);l.pista.corpos[1].p=(450.,0.);
        l.lados[0].vel=0;l.lados[0].espera=9000;
        l.lados[1].golpes=[10,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.vez=1;l.lados[1].espera=0;l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        j.regras.golpes[10].acerto=acerto;j.regras.golpes[10].chance=100;
        if disco {l.disco(&mut j.f,10).unwrap();}
        for t in 1..=44 {
            if t==25 {l.pista.corpos[0].p=(-3000.,2100.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(l.rivais[0].pm,531);
            assert_eq!(j.f.pv<2000,t>=41 && acerto==100,"{disco}, {acerto}, {t}");
            assert_eq!(l.condicao(0)==3,t>=41 && acerto==100 && !disco);
            assert_eq!(l.pista.corpos[0].bloqueio>0,t>=41 && acerto==0);
        }
    }
}

#[test]
fn nuvem_mantem_alvo_e_respeita_marca_no_contato() {
    for marcado in [false,true] {
        let (mut j,mut l)=partida_nuvem(6,2);
        let mut s=Som::silencioso();
        l.pista.corpos[2].p=(500.,500.);
        for t in 1..=44 {
            if t==40 {
                l.pista.corpos[1].p=(-3100.,2100.);
                l.pista.corpos[2].p=(-450.,0.);
                if marcado {l.pista.corpos[1].invulneravel=2;}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if t==40 {assert_eq!(l.nuvem_eletrica(0).unwrap().4,[0,0,0,0,4,7]);}
            assert_eq!(l.rivais[1].pv,9999);
            assert_eq!(l.rivais[0].pv<9999,!marcado && t>=41);
        }
    }
}

#[test]
fn previa_devimon_16() {
    let Some(dst) = std::env::var_os("DW_GIGA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(16, 1, 0.);
    j.f.amigo=6;
    l.abrir_pista(&j);
    let x = 175.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Devimon".into();
    j.f.minutos=600.;
    j.regras.golpes[16].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,16);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("giga-{n:02}.png")));
        l=j.luta.take().unwrap();
    }
}

#[test]
fn giga_origem_e_contato_no_duelo_do_devimon() {
    let mut f=EfeitoFisico {sorte:2005340768,..Default::default()};
    let mut c=[Corpo::default();4];
    c[1]=Corpo{p:(850.,1300.),raio:120,altura:250,..Default::default()};
    for q in 27..=29 {
        f.idade=q;
        f.emitir_gelo(6,(1131.,1300.),1025);
        assert_eq!(f.sorte,[1407362495,2459536823,3288514114][(q-27) as usize]);
        if q==28 {
            assert_eq!(f.gelo[2].pos,[1000,-225,1299]);
            assert_eq!(f.gelo[2].velocidade,[-4,86,-159]);
            assert_eq!(f.gelo[1].escala,2149);
        }
        let (alvos,fim)=f.passo_gelo(perfil(16),&c,2);
        assert!(!fim);
        assert_eq!(alvos,if q==29 {2} else {0});
    }
    assert_eq!(f.gelo[2].pos,[921,-185,1301]);
    assert_eq!(f.impacto[1],Some((921.,1301.)));
}

#[test]
fn giga_borda_da_ultima_caixa_e_tres_passos_visuais() {
    for (q,x,acerto) in [(59,457.,true),(59,456.,false),(60,634.,false)] {
        let mut f=EfeitoFisico {sorte:3438562977,idade:41,..Default::default()};
        f.emitir_gelo(6,(1201.,1300.),1025);
        assert_eq!(f.gelo[0].velocidade,[-26,99,-150]);
        let mut corpos=[Corpo::default();4];
        corpos[1]=Corpo{p:(-2900.,1300.),raio:120,altura:250,..Default::default()};
        for t in 41..=63 {
            if t==q {corpos[1].p=(x,1413.);}
            f.idade=t;
            let (mask,fim)=f.passo_gelo(perfil(16),&corpos,2);
            assert_eq!(mask,if t==59 && acerto {2} else {0});
            if t==59 {assert_eq!(f.gelo[0].pos,[634,-154,1413]);}
            assert_eq!(fim,t==63);
            assert_eq!(f.gelo.is_empty(),t==63);
        }
    }
}

#[test]
fn giga_quarta_pedra_sem_vaga_preserva_sorteio_e_rumo() {
    let mut f=EfeitoFisico {sorte:2147483647,..Default::default()};
    let mut sorte=f.sorte;
    for t in 27..=41 {
        f.idade=t;
        f.emitir_gelo(6,(1131.,1300.),if t<30 {1025} else {2437});
        for _ in 0..if [28,32,36].contains(&t) {8} else {3} {
            sorte=sorte.wrapping_mul(1103515245).wrapping_add(12345);
        }
        assert_eq!(f.sorte,sorte,"ciclo {t}");
        f.passo_gelo(perfil(16),&[Corpo::default();4],0);
    }
    assert_eq!(f.gelo.len(),18);
    assert!(f.gelo[..4].iter().all(|g|g.rumo==1025));
    assert!(f.gelo[4..].iter().all(|g|g.rumo==2437));
    assert_eq!(f.gelo.iter().filter(|g|g.tipo==1).map(|g|g.u).collect::<Vec<_>>(),vec![64,96,64]);
    assert_eq!(f.gelo.iter().filter(|g|g.tipo==0).count(),10);
}

fn partida_giga(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(16,n,0.);
    j.f.amigo=id;j.f.max=800;j.f.pv=800;j.f.pm=600;
    l.abrir_pista(&j);
    l.pista.min=(-2500.,-1500.);l.pista.max=(2500.,1500.);
    let soma=l.pista.soma(0,1) as f32;
    let distancia=(soma*soma+40000.).sqrt().round();
    l.pista.corpos[0].p=(0.,0.);l.pista.corpos[1].p=(-distancia,0.);
    j.regras.golpes[16].acerto=100;
    for k in 1..=n {l.lados[k].vel=0;}
    (j,l)
}

#[test]
fn giga_reacao_depois_do_soco_e_custo_unico() {
    for inicio in [18,19,20] {
        let (mut j,mut l)=partida_giga(6,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut som=Som::silencioso();
        for t in 1..=39 {
            if t==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&t) {
                let pe=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(pe.0-180.,pe.1);
            }
            if t==inicio+9 {
                let pe=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(pe.0-290.,pe.1);
            }
            ciclo_de_luta(&mut j,&mut l,&mut som);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,480,"soco {inicio}, ciclo {t}");
            assert_eq!(j.f.pv<800,t>=inicio+9,"soco {inicio}, ciclo {t}");
            if t>=29 {
                let visiveis=l.gelo_giga(0).count();
                assert_eq!(visiveis,[0,1,3][(inicio-18) as usize],"soco {inicio} ciclo {t}");
            }
        }
        assert_eq!(l.rivais[0].pv<9999,inicio==20);
    }
}

#[test]
fn giga_rajada_persiste_no_retorno_e_defesa() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_giga(23,1);
        let mut s=Som::silencioso();
        j.regras.golpes[16].acerto=acerto;
        j.regras.golpes[16].chance=100;
        let mut guarda=0;
        let mut perda=None;
        for q in 1..=63 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,480);
            assert_eq!(l.tempo_clipe_tecnica(0).is_some(),q<=42,"q{q}");
            assert_eq!(l.gelo_giga(0).count()>0,(27..=62).contains(&q),"q{q}");
            if l.pista.corpos[1].bloqueio>0 {guarda+=1;}
            if l.rivais[0].pv<9999 {
                assert_eq!(l.rivais[0].pv,*perda.get_or_insert(l.rivais[0].pv));
                assert_eq!(l.condicao(1),3);
            }
        }
        assert_eq!(perda.is_some(),acerto==100);
        assert_eq!(guarda>=12,acerto==0);
        assert_eq!(l.ganhos.ataques,1);
    }
}

#[test]
fn giga_ordem_do_mapa_e_passagem_por_dois_aliados() {
    // YAKA14. Dois aliados de Soulmon sobre o mesmo ponto em um
    // controle da API 5B. Na lista do duelo a ordem está invertida.
    let mut c=[Corpo::default();4];
    c[0]=Corpo{p:(130.,350.),raio:120,altura:250,..Default::default()};
    for k in [2,3] {c[k]=Corpo{p:(293.,325.),raio:150,altura:370,indice_mapa:5-k,..Default::default()};}
    let mut f=EfeitoFisico::default();
    for (q,semente,contato) in [(27,1940304194,0),(28,1665528713,8),(29,1869325873,4),(30,2599499444,1)] {
        f.idade=q;f.sorte=semente;
        f.emitir_gelo(107,(413.,320.),1094);
        let (novos,_)=f.passo_gelo(perfil(16),&c,13);
        assert_eq!(novos,contato,"q{q}");
        f.atingidos|=novos;
    }
}

#[test]
fn giga_um_dano_em_cada_rival_mesmo_com_particulas_sobrepostas() {
    let (mut j,mut l)=partida_giga(6,3);
    let mut s=Som::silencioso();
    ciclo_de_luta(&mut j,&mut l,&mut s);
    assert_eq!(l.atual,16);
    let mut pv=[9999;3];
    for q in 2..=62 {
        // Manter os alvos na linha de tiro para forçar o cruzamento.
        for (k,x) in [(1,-340.),(2,-455.),(3,-570.)] {l.pista.corpos[k].p=(x,0.);}
        l.quadro=3*q+1;
        assert!(l.animar_efeito(&mut j,&mut s));
        assert_eq!(j.f.pm,480);
        for (k,r) in l.rivais.iter().enumerate() {
            if r.pv<9999 && pv[k]==9999 {pv[k]=r.pv;}
            assert_eq!(r.pv,pv[k]);
        }
    }
    assert!(pv.iter().all(|&v|v<9999),"{pv:?}");
    assert_eq!(l.ganhos.ataques,1);
}

#[test]
fn previa_frigimon_18() {
    let Some(dst) = std::env::var_os("DW_INVERNO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(18, 1, 0.);
    j.f.amigo=23;
    l.abrir_pista(&j);
    let x = 350.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Frigimon".into();
    j.f.minutos=600.;
    j.regras.golpes[18].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=119 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,18);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("inverno-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_inverno(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(18,n,0.);
    j.f.amigo=id;
    j.f.pm=600;
    l.abrir_pista(&j);
    l.pista.min=(-5500.,-4500.);
    l.pista.max=(5500.,4500.);
    for (k,p) in [(350.,0.),(-350.,0.),(-250.,500.),(2400.,-2600.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[18].acerto=100;
    j.regras.golpes[18].chance=100;
    (j,l)
}

#[test]
fn inverno_nevasca_independe_do_fim_de_cada_gesto() {
    for [id,_,n] in crate::atores::CLIPES_INVERNO {
        let (mut j,mut l)=partida_inverno(id,1);
        let mut s=Som::silencioso();
        assert_eq!(fim_clipe(18,id),n as i32+2);
        let mut pv=9999;
        for q in 1..=75 {
            if q==29 {l.pista.corpos[1].p=(-4250.,2100.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,435,"ficha {id}, q{q}");
            assert_eq!(l.idade_nevasca(0),(10..=74).contains(&q).then_some(q-9),"{id} q{q}");
            if q==56 {assert_eq!(l.pista.efeito.atingidos,2);}
            if q==57 {pv=l.rivais[0].pv;assert!(pv<9999);}
            if id==23 {assert_eq!(l.placa_inverno(1).is_some(),(57..69).contains(&q),"q{q}");}
            assert_eq!(l.rivais[0].pv,pv,"ficha {id}, q{q}");
            assert_eq!(l.condicao(1)==3,q>=57,"ficha {id}, q{q}");
        }
    }
}

#[test]
fn inverno_uma_marca_nao_protege_os_outros_dois() {
    for marcar in [false,true] {
        let (mut j,mut l)=partida_inverno(23,3);
        let mut s=Som::silencioso();
        for q in 1..=57 {
            if q==56 && marcar {l.pista.corpos[2].invulneravel=2;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(j.f.pm,435);
            for k in 1..=3 {
                let elegivel=k!=2 || !marcar;
                assert_eq!(l.rivais[k-1].pv<9999,elegivel && q==57,"alvo {k} q{q}");
                assert_eq!(l.condicao(k)==3,elegivel && q==57);
                assert_eq!(l.pista.efeito.impacto[k].is_some(),elegivel && q>=56);
            }
        }
    }
}

#[test]
fn inverno_aliado_distante_defesa_e_disco_do_parceiro() {
    for (disco,acerto) in [(true,100),(false,100),(false,0)] {
        let (mut j,mut l)=partida_inverno(71,2);
        j.f.amigo=3;j.f.pv=3000;j.f.max=3000;
        l.rivais[0].id=71;
        l.abrir_pista(&j);
        l.pista.min=(-4500.,-3500.);l.pista.max=(4500.,3500.);
        l.pista.corpos[0].p=(-350.,0.);l.pista.corpos[1].p=(350.,0.);
        l.pista.corpos[2].p=(2380.,-2710.);
        j.regras.golpes[18].acerto=acerto;
        l.vez=1;l.lados[0].espera=9000;
        l.lados[1].golpes=[18,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        if disco {l.disco(&mut j.f,10).unwrap();}
        let mut s=Som::silencioso();
        for q in 1..=57 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(l.rivais[0].pm,435,"q{q}");
            assert_eq!(l.rivais[0].pv,9999);
            assert_eq!(j.f.pv<3000,acerto==100 && q==57,"q{q}");
            assert_eq!(l.rivais[1].pv<9999,acerto==100 && q==57);
            assert_eq!(l.condicao(0)==3,acerto==100 && !disco && q==57);
            assert_eq!(l.condicao(2)==3,acerto==100 && q==57);
            assert_eq!(l.pista.corpos[0].bloqueio>0,acerto==0 && q==57);
            if q==56 { assert_eq!(l.pista.efeito.atingidos,5); }
        }
    }
}

#[test]
fn inverno_soco_no_limite_de_liberacao() {
    for inicio in [1,2] {
        let (mut j,mut l)=partida_inverno(71,1);
        j.f.pv=800;j.f.max=800;
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for t in 1..=58 {
            // Na sala de teste a escolha inicial só abre o primeiro slot.
            // Abrir o segundo no mesmo ciclo ou no início do seguinte.
            if t>inicio && t<inicio+9 {l.pista.corpos[1].p=(180.,0.);}
            if t==inicio+9 {l.pista.corpos[1].p=(-350.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if t==inicio {
                assert_eq!((l.atual,l.pista.efeito.idade),(18,t));
                l.pista.corpos[1].p=(180.,0.);
                l.lados[1].espera=0;
                l.tentar_resposta(&mut j,&mut s);
            }
            if t==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43),"q{t}");}
            assert_eq!(j.f.pv<800,t>=inicio+9,"soco {inicio} q{t}");
            assert_eq!(l.idade_nevasca(0).is_some(),inicio==2 && t>=10,"neve {inicio} q{t}");
            assert_eq!(l.rivais[0].pv<9999,inicio==2 && t>=57,"contato {inicio} q{t}");
            assert_eq!(j.f.pm,435);
        }
    }
}

#[test]
fn previa_birdramon_13() {
    let Some(dst) = std::env::var_os("DW_VENTO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(13, 1, 0.);
    j.f.amigo=21;
    l.abrir_pista(&j);
    let x = 450.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Birdramon".into();
    j.f.minutos=600.;
    j.regras.golpes[13].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=71 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,13);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("vento-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_vento(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(13,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-18000.,-6000.);l.pista.max=(18000.,6000.);
    for (k,p) in [(450.,0.),(-450.,0.),(-3000.,2500.),(-3100.,-2500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[13].acerto=100;
    (j,l)
}

#[test]
fn vento_birdramon_emite_uma_vez_e_o_freio_nao_fere() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_vento(21,1);
        let mut s=Som::silencioso();
        j.regras.golpes[13].acerto=acerto;
        let mut pv=9999;
        let mut contato=None;
        for q in 1..=36 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,507,"q{q}");
            assert_eq!(l.carga_vento(0).is_some(),q<=27);
            if l.pista.efeito.atingidos!=0 && contato.is_none() {contato=Some(q);}
            let t=contato.unwrap_or(99);
            let lamina=l.lamina_vento(0);
            assert_eq!(lamina.is_some(),(14..t+10).contains(&q),"q{q}");
            if let Some((p,a,n,_,g,f))=lamina {
                assert_eq!(n,q-13);
                assert_eq!(a==p,q==14);
                assert!((-64..=64).contains(&g));
                assert_eq!(f,(t+10-q).min(10));
            }
            if q==t+1 {
                pv=l.rivais[0].pv;
                assert_eq!(pv<9999,acerto==100);
                assert_eq!(l.pista.corpos[1].bloqueio>0,acerto==0);
            }
            assert_eq!(l.rivais[0].pv,pv);
        }
        assert!(matches!(contato,Some(18..=20)),"{contato:?}");
    }
}

#[test]
fn vento_gesto_termina_mas_lamina_segue_o_alvo_ou_expira() {
    for (distancia,acerta) in [(-3500.,true),(-15000.,false)] {
        let (mut j,mut l)=partida_vento(21,1);
        let mut s=Som::silencioso();
        let mut q_contato=0;
        for q in 1..=84 {
            if q==10 {l.pista.corpos[1].p=(distancia,0.);}
            if q==18 {l.pista.corpos[1].p=(distancia,900.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==25 {
                assert!(l.tempo_clipe_tecnica(0).is_none());
                let v=l.pista.ventos[0].as_ref().unwrap().disco.unwrap();
                assert!(v.velocidade[2]>0);
            }
            if q_contato==0 && l.rivais[0].pv<9999 {
                q_contato=q;
                assert!(l.placa_vento(1).is_some());
            }
            if !acerta && q>=73 {
                assert_eq!(l.lamina_vento(0).is_some(),q<=82);
                assert_eq!(l.rivais[0].pv,9999);
            }
            assert_eq!(j.f.pm,507);
        }
        assert_eq!(q_contato>25,acerta);
    }
}

#[test]
fn vento_interceptacao_pela_ordem_do_mapa_e_alvo_marcado() {
    for (marcas,atingido) in [(0,3),(8,2),(12,0)] {
        let (mut j,mut l)=partida_vento(21,3);
        let mut s=Som::silencioso();
        l.pista.corpos[2].indice_mapa=6;
        l.pista.corpos[3].indice_mapa=3;
        for q in 1..=32 {
            if q==16 {
                for k in 2..=3 {
                    l.pista.corpos[k].p=(90.,if k==2 {165.} else {-165.});
                    if marcas & (1<<k)!=0 {l.pista.corpos[k].invulneravel=5;}
                }
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==16 {
                assert_eq!(l.pista.efeito.atingidos,if atingido==0 {0} else {1<<atingido});
            }
            for k in 1..=3 {assert_eq!(l.rivais[k-1].pv<9999,q>=17 && k==atingido,"q{q} k{k}");}
        }
    }
}

#[test]
fn vento_soco_antes_e_depois_da_emissao() {
    for inicio in [5,6] {
        let (mut j,mut l)=partida_vento(21,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=34 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {l.pista.corpos[1].p=(265.,0.);}
            if q==inicio+9 {l.pista.corpos[1].p=(-450.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            if q==15 {assert_eq!(l.lamina_vento(0).is_some(),inicio==6);}
            assert_eq!(j.f.pm,507);
        }
        assert_eq!(l.rivais[0].pv<9999,inicio==6);
    }
}

#[test]
fn vento_saberdramon_pode_acertar_o_proprio_aliado() {
    let (mut j,mut l)=partida_vento(21,2);
    j.f.amigo=3;
    l.rivais[0].id=106;
    l.abrir_pista(&j);
    l.pista.min=(-2500.,-2100.);l.pista.max=(2500.,2100.);
    l.pista.corpos[0].p=(-450.,0.);l.pista.corpos[1].p=(450.,0.);
    l.pista.corpos[2].p=(-60.,0.);
    l.vez=1;l.lados[0].espera=9000;
    l.lados[1].golpes=[13,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
    let mut s=Som::silencioso();
    for q in 1..=30 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!((l.rivais[0].pm,l.rivais[0].pv,j.f.pv),(507,9999,2400),"q{q}");
    }
    assert!(l.rivais[1].pv<9999);
}

#[test]
fn previa_greymon_09() {
    let Some(dst) = std::env::var_os("DW_GIRO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(9, 1, 0.);
    j.f.amigo=5;
    l.abrir_pista(&j);
    let x = 450.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Greymon".into();
    j.f.minutos=600.;
    j.regras.golpes[9].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,9);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("giro-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_giro(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(9,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-18000.,-6000.);l.pista.max=(18000.,6000.);
    for (k,p) in [(450.,0.),(-450.,0.),(-3000.,2500.),(-3100.,-2500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[9].acerto=100;
    (j,l)
}


#[test]
fn giro_carga_duas_laterais_e_reta_com_um_so_custo() {
    let (mut j,mut l)=partida_giro(5,1);
    let mut s=Som::silencioso();
    let mut contato=None;
    for q in 1i32..=55 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        assert_eq!(j.f.pm,450,"q{q}");
        let g=l.pista.giros[0].as_ref().unwrap();
        if q<=31 {
            assert_eq!(g.rajada.bolas.map(|b|b.idade),[(q-23).max(0),(q-23).max(0),(q-26).max(0)],"q{q}");
        }
        if let Some(t)=g.rajada.bolas.iter().filter(|b|b.vitima!=0).filter_map(|b|b.fim).min() {
            contato.get_or_insert(t);
        }
        assert_eq!(l.rivais[0].pv<9999,contato.is_some_and(|t|q>t),"q{q}");
        if contato.is_some_and(|t|q>t) {assert_eq!(l.rivais[0].pv,9408);}
    }
    assert!(matches!(contato,Some(32..=40)),"{contato:?}");
}

#[test]
fn giro_rastros_duram_cinco_ciclos_mesmo_sem_alvo_na_rota() {
    let (mut j,mut l)=partida_giro(5,1);
    let mut s=Som::silencioso();
    for q in 1..=55 {
        if q==12 {l.pista.corpos[1].p=(-13000.,0.);}
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        let n=|a:i32| (a..47).filter(|&t|t<=q && t+5>q).count();
        assert_eq!(l.rastros_giro(0).count(),2*n(24)+n(27),"q{q}");
        assert_eq!(l.carga_giro(0).is_some(),q<=38,"q{q}");
        assert_eq!(l.rivais[0].pv,9999);
    }
    assert_eq!(l.pista.giros[0].as_ref().unwrap().rajada.bolas.map(|b|b.fim),[Some(47);3]);
}

#[test]
fn giro_interromper_antes_entre_e_depois_das_emissoes() {
    for (inicio,protegido) in [(15,false),(16,false),(18,false),(19,false),(18,true),(19,true)] {
        let (mut j,mut l)=partida_giro(5,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=32 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {l.pista.corpos[1].p=(265.,0.);}
            // Sem proteção, a lateral atinge Agumon antes de concluir o soco.
            if q==23 && protegido {l.pista.corpos[1].invulneravel=8;}
            if q==inicio+9 {l.pista.corpos[1].p=(-450.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pv<2400,q>=inicio+9 && (inicio<=16 || protegido),"soco {inicio} q{q} protegido={protegido}");
            assert_eq!(j.f.pm,450);
        }
        let disparou=l.pista.giros[0].as_ref().unwrap().rajada.bolas.map(|b|b.idade>0);
        assert_eq!(disparou,[inicio>=16,inicio>=16,inicio>=19 || (inicio==18 && !protegido)],"soco {inicio} protegido={protegido}");
    }
}

#[test]
fn giro_duas_defesas_consecutivas_do_mesmo_adversario() {
    let (mut j,mut l)=partida_giro(5,1);
    let mut s=Som::silencioso();
    j.regras.golpes[9].acerto=0;
    for q in 1..=26 {
        if q==24 {l.pista.corpos[1].p=(310.,165.);}
        if q==25 {l.pista.corpos[1].p=(300.,-165.);}
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        let b=l.pista.giros[0].as_ref().unwrap().rajada.bolas;
        if q==24 || q==25 {assert!(b.iter().any(|t|t.fim==Some(q) && t.vitima!=0),"q{q} {b:?}");}
        if q>=25 {assert_eq!(l.pista.corpos[1].bloqueio,12);}
        assert_eq!(l.rivais[0].pv,9999);
    }
}

#[test]
fn giro_laterais_em_dois_adversarios_no_mesmo_ciclo() {
    let (mut j,mut l)=partida_giro(5,3);
    let mut s=Som::silencioso();
    for q in 1..=31 {
        if q==30 {
            // Interceptar só após as laterais se afastarem do autor,
            // sem empurrar ninguém para fora da rota na separação.
            let [x0,z0]=Pista::mundo_praca((0.,0.));
            let b=l.pista.giros[0].as_ref().unwrap().rajada.bolas;
            for i in 0..2 {
                let [x,_,z]=b[i].pos;
                l.pista.corpos[i+2].p=((x-x0) as f32,(z-z0) as f32);
            }
        }
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        if q==30 {assert_eq!(l.pista.efeito.contato_pendente,12,"{:?}",l.pista.giros[0].as_ref().unwrap().rajada.bolas);}
        for k in 1..=3 {assert_eq!(l.rivais[k-1].pv<9999,q==31 && k>=2,"q{q} k{k}");}
    }
}

#[test]
fn previa_frigimon_19() {
    let Some(dst) = std::env::var_os("DW_AGULHA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(19, 1, 0.);
    j.f.amigo=23;
    l.abrir_pista(&j);
    let x = 450.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Frigimon".into();
    j.f.minutos=600.;
    j.regras.golpes[19].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=71 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,19);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("agulha-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_agulha(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(19,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-18000.,-6000.);l.pista.max=(18000.,6000.);
    for (k,p) in [(450.,0.),(-450.,0.),(-3000.,2500.),(-3100.,-2500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[19].acerto=100;
    (j,l)
}


fn contar_flocos(l:&Duelo)->usize {
    // O ensaio verifica a vida de cada par, independente da paleta e da câmera.
    l.flocos_agulha(0,|_|[[0;3];2]).count()
}

#[test]
fn agulha_frigimon_carga_custo_impacto_e_defesa() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_agulha(23,1);
        let mut s=Som::silencioso();
        j.regras.golpes[19].acerto=acerto;
        let mut contato=None;
        for q in 1i32..=36 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,522,"q{q}");
            assert_eq!(l.carga_agulha(0).count(),if q<=12 {q.min(8) as usize} else {0},"q{q}");
            let a=l.pista.agulhas[0].as_ref().unwrap().tiro;
            if a.vitima!=0 {contato=a.fim;}
            let t=contato.unwrap_or(99);
            assert_eq!(l.cristal_agulha(0).is_some(),(13..t).contains(&q),"q{q}");
            assert_eq!(contar_flocos(&l),2*(13..t).filter(|&p|p<=q && q-p<7).count(),"q{q}");
            if q==t+1 {assert_eq!(l.pista.corpos[1].bloqueio>0,acerto==0);}
            assert_eq!(l.rivais[0].pv,9999-if q>t && acerto==100 {215} else {0},"q{q}");
        }
        assert!(matches!(contato,Some(16..=18)),"{contato:?}");
    }
}

#[test]
fn agulha_garurumon_dispara_da_junta_anterior_sem_perseguir() {
    let (mut j,mut l)=partida_agulha(22,1);
    let mut s=Som::silencioso();
    let mut origem=[0;3];
    for q in 1..=39 {
        if q==13 {l.pista.corpos[1].p=(-3500.,2100.);}
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        if q==12 {
            let c=l.pista.corpos[0];
            let [a,b]=Pista::mundo_praca(c.p);
            let d=delta(c.p,l.pista.corpos[1].p);
            let (x,y,z)=origem_agulha::origem(22,12,reacao::angulo(d.0,d.1)).unwrap();
            origem=[a+x,y,b+z];
        }
        let tiro=l.pista.agulhas[0].as_ref().unwrap().tiro;
        if q>=13 {
            assert_eq!(tiro.pos,[origem[0]-115*(q-12).min(20),origem[1],origem[2]],"q{q}");
            assert_eq!(tiro.fim,(q>=33).then_some(33));
            if q==30 {assert!(l.tempo_clipe_tecnica(0).is_none());}
        }
        assert_eq!(l.cristal_agulha(0).is_some(),(13..=32).contains(&q));
        assert_eq!(contar_flocos(&l),2*(13..=32).filter(|&p|p<=q && q-p<7).count());
        assert_eq!((j.f.pm,l.rivais[0].pv),(522,9999));
    }
}

#[test]
fn agulha_soco_antes_e_depois_da_emissao() {
    for (inicio,protegido) in [(4,false),(5,false),(5,true),(6,false)] {
        let (mut j,mut l)=partida_agulha(23,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=30 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {l.pista.corpos[1].p=(265.,0.);}
            if q==12 && protegido {l.pista.corpos[1].invulneravel=4;}
            if q==inicio+9 {l.pista.corpos[1].p=(-450.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,inicio<=5 && q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,522);
        }
        let a=l.pista.agulhas[0].as_ref().unwrap().tiro;
        assert_eq!(a.idade>0,inicio>=5,"soco {inicio}");
        // O soco já reagiu em q14 e a agulha continua até o oponente.
        if protegido {assert!(a.fim.is_some_and(|q|q>14) && a.vitima!=0,"{a:?}");}
        assert_eq!(l.rivais[0].pv<9999,inicio>=5,"soco {inicio}");
    }
}
#[test]
fn agulha_interceptacao_pela_ordem_do_mapa_e_alvo_marcado() {
    for (marcas,atingido) in [(0,3),(8,2),(12,0)] {
        let (mut j,mut l)=partida_agulha(23,3);
        let mut s=Som::silencioso();
        l.pista.corpos[2].indice_mapa=6;
        l.pista.corpos[3].indice_mapa=3;
        for q in 1..=32 {
            if q==14 {
                for k in 2..=3 {
                    l.pista.corpos[k].p=(-30.,if k==2 {165.} else {-165.});
                    if marcas & (1<<k)!=0 {l.pista.corpos[k].invulneravel=5;}
                }
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==14 {
                assert_eq!(l.pista.efeito.atingidos,if atingido==0 {0} else {1<<atingido});
            }
            for k in 1..=3 {assert_eq!(l.rivais[k-1].pv<9999,if marcas==12 {q>=18 && k==1} else {q>=15 && k==atingido},"q{q} k{k} {marcas}");}
        }
    }
}

#[test]
fn agulha_hyogamon_pode_acertar_o_proprio_aliado() {
    let (mut j,mut l)=partida_agulha(23,2);
    j.f.amigo=3;
    l.rivais[0].id=72;
    l.abrir_pista(&j);
    l.pista.min=(-2500.,-2100.);l.pista.max=(2500.,2100.);
    l.pista.corpos[0].p=(-450.,0.);l.pista.corpos[1].p=(450.,0.);
    l.pista.corpos[2].p=(-60.,0.);
    l.vez=1;l.lados[0].espera=9000;
    l.lados[1].golpes=[19,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
    let mut s=Som::silencioso();
    for q in 1..=30 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!((l.rivais[0].pm,l.rivais[0].pv,j.f.pv),(522,9999,2400),"q{q}");
    }
    assert!(l.rivais[1].pv<9999);
}

#[test]
fn previa_garurumon_47() {
    let Some(dst) = std::env::var_os("DW_MERGULHO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(47, 1, 0.);
    j.f.amigo=22;
    l.abrir_pista(&j);
    let x = 290.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Garurumon".into();
    j.f.minutos=600.;
    j.regras.golpes[47].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,47);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("mergulho-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_mergulho(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(47,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-18000.,-6000.);l.pista.max=(18000.,6000.);
    for (k,p) in [(290.,0.),(-290.,0.),(-3000.,2500.),(-3100.,-2500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[47].acerto=100;
    (j,l)
}


#[test]
fn mergulho_garurumon_cobra_uma_vez_e_libera_dez_defesas() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_mergulho(22,1);
        let mut s=Som::silencioso();
        j.regras.golpes[47].acerto=acerto;
        for q in 1..=53 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,342,"q{q}");
            assert_eq!(l.aro_mergulho(0).is_some(),(23..=32).contains(&q),"q{q}");
            assert_eq!(l.poeira_mergulho(0).count(),(23..=26).filter(|&t|t<=q && q<t+14).count(),"q{q}");
            if q==24 {
                assert!(l.pista.efeito.reagir,"{:?}",l.pista.corpos[0].p);
                assert_eq!(l.rivais[0].pv,9999);
            }
            if acerto==0 {
                let n=(24..=33).filter(|&t|t<=q && q<t+10).count();
                assert_eq!(l.impactos_mergulho(0).count(),n,"q{q}");
                if (25..=34).contains(&q) {assert_eq!(l.pista.corpos[1].bloqueio,12,"q{q}");}
            }
            let esperado=if acerto==100 && q>=25 {9427} else {9999};
            assert_eq!(l.rivais[0].pv,esperado,"q{q}");
        }
    }
}

#[test]
fn mergulho_bloqueio_quadrado_inclusivo_e_fracao_preservada() {
    for (dx,dz,bloqueio) in [(340,0,true),(340,340,true),(341,0,false),(340,341,false)] {
        let (mut j,mut l)=partida_mergulho(22,1);
        let mut s=Som::silencioso();
        for _ in 1..=23 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
        }
        let p=l.pista.corpos[0].p;
        let resto=l.pista.efeito.resto_gelo;
        let [a,b]=reacao::girar(0,-175,1025);
        let dest=(p.0+((a+resto[0])>>12) as f32,p.1+((b+resto[1])>>12) as f32);
        let alvo=(dest.0-dx as f32,dest.1+dz as f32);
        l.pista.corpos[1].p=alvo;
        l.pista.corpos[1].anterior=Some(alvo);
        assert_eq!(l.pista.soma(0,1),340);
        l.avancar_raiz_tecnica();
        assert_eq!(l.pista.corpos[0].p,if bloqueio {p} else {dest},"{dx},{dz}");
        if bloqueio {assert_eq!(l.pista.efeito.resto_gelo,resto);}
    }
}

#[test]
fn mergulho_soco_cancela_ou_preserva_contato_simultaneo() {
    for inicio in [14,15] {
        let (mut j,mut l)=partida_mergulho(22,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=35 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {
                // O soco só começa a uma distância de até a soma dos raios.
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x-l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,inicio==15 && q>=24,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,342);
        }
    }
}

#[test]
fn mergulho_encontra_aliado_antes_do_alvo_e_respeita_protecao() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida_mergulho(22,2);
        j.f.amigo=3;
        l.rivais[0].id=22;
        l.abrir_pista(&j);
        l.pista.min=(-2500.,-2100.);l.pista.max=(2500.,2100.);
        l.pista.corpos[0].p=(-290.,0.);l.pista.corpos[1].p=(290.,0.);
        l.pista.corpos[2].p=(-1300.,900.);
        l.vez=1;l.lados[0].espera=9000;
        l.lados[1].golpes=[47,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=25 {
            if q==22 {
                l.pista.corpos[0].p=(-1100.,0.);
                l.pista.corpos[2].p=(-135.,0.);
                if protegido {l.pista.corpos[2].invulneravel=8;}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            assert_eq!((l.rivais[0].pm,l.rivais[0].pv,j.f.pv),(342,9999,2400),"q{q}");
        }
        assert_eq!(l.rivais[1].pv<9999,!protegido);
    }
}

#[test]
fn previa_greymon_01() {
    let Some(dst) = std::env::var_os("DW_FEIXE") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(1, 1, 0.);
    j.f.amigo=5;
    l.abrir_pista(&j);
    let x = 450.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Greymon".into();
    j.f.minutos=600.;
    j.regras.golpes[1].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,1);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("feixe-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_feixe(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(1,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-18000.,-6000.);l.pista.max=(18000.,6000.);
    for (k,p) in [(-450.,0.),(450.,0.),(3000.,2500.),(3100.,-2500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[1].acerto=100;
    (j,l)
}

#[test]
fn feixe_greymon_custo_ponta_impacto_e_cauda() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_feixe(5,1);
        let mut s=Som::silencioso();
        j.regras.golpes[1].acerto=acerto;
        for q in 1i32..=47 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,417,"q{q}");
            assert_eq!(l.carga_feixe(0).count(),if q<=27 {q.min(8) as usize} else {0},"q{q}");
            let a=l.pista.feixes[0].as_ref().unwrap().tiro;
            assert_eq!(a.parada,(q>=34).then_some(34),"q{q} {a:?}");
            assert_eq!(a.fim,(q>=39).then_some(39),"q{q} {a:?}");
            assert_eq!(l.ponta_feixe(0).is_some(),(28..39).contains(&q),"q{q}");
            assert_eq!(l.aros_feixe(0).count(),[29,31,33].into_iter().filter(|&p|p<=q && q-p<8).count(),"q{q}");
            assert_eq!(l.explosao_feixe(0).is_some(),(34..47).contains(&q),"q{q}");
            if q==35 {assert_eq!(l.pista.corpos[1].bloqueio>0,acerto==0);}
            assert_eq!(l.rivais[0].pv,9999-if q>34 && acerto==100 {591} else {0},"q{q}");
        }
    }
}

#[test]
fn feixe_desvio_no_disparo_e_retracao_no_vazio() {
    let (mut j,mut l)=partida_feixe(5,1);
    let mut s=Som::silencioso();
    let mut origem=[0;3];
    for q in 1..=72 {
        if q==28 {l.pista.corpos[1].p=(3500.,2100.);}
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        let tiro=l.pista.feixes[0].as_ref().unwrap().tiro;
        if q==28 {
            let c=l.pista.corpos[0];
            let [a,b]=Pista::mundo_praca(c.p);
            let (x,y,z)=origem_feixe::origem(5,28,reacao::angulo(1.,0.)).unwrap();
            origem=[a+x,y,b+z];
        }
        if q>=28 {
            assert_eq!(tiro.pos,[origem[0]+86*(q-27).min(30),origem[1],origem[2]],"q{q}");
            assert_eq!(tiro.parada,(q>=58).then_some(58));
            assert_eq!(tiro.fim,(q>=69).then_some(69));
            if q>=69 {assert_eq!(tiro.comprimento,-32);}
        }
        assert_eq!(l.ponta_feixe(0).is_some(),(28..=68).contains(&q),"q{q}");
        assert_eq!(l.aros_feixe(0).count(),(29..=57).step_by(2).filter(|&p|p<=q && q-p<8).count());
        assert_eq!((j.f.pm,l.rivais[0].pv),(417,9999));
    }
}

#[test]
fn feixe_os_dezessete_autores_em_oito_direcoes() {
    let mut tabela="ID\tRumo\tCiclo\tFim\tX\tY\tZ\tPV\tPM\n".to_string();
    for [id,_,_] in crate::atores::CLIPES_FEIXE {
        for (dx,dz) in [(900,0),(636,636),(0,900),(-636,636),(-900,0),(-636,-636),(0,-900),(636,-636)] {
            let (mut j,mut l)=partida_feixe(id,1);
            let mut s=Som::silencioso();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=(dx as f32,dz as f32);
            for _ in 1..=72 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
            }
            let t=l.pista.feixes[0].as_ref().unwrap().tiro;
            assert_eq!(j.f.pm,417,"id {id} {dx} {dz}");
            assert!(l.rivais[0].pv<9999 && t.vitima!=0,"id {id} {dx} {dz} {t:?}");
            let [x,y,z]=t.pos;
            tabela.push_str(&format!("{id}\t{}\t{}\t{}\t{x}\t{y}\t{z}\t{}\t{}\n",t.rumo,t.parada.unwrap(),t.fim.unwrap(),l.rivais[0].pv,j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_FEIXE") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),tabela).unwrap();
    }
}

#[test]
fn feixe_protecao_e_intercepcao_por_indice_do_mapa() {
    for (protegidos,atingido) in [(0,3),(8,2),(12,1)] {
        let (mut j,mut l)=partida_feixe(5,3);
        let mut s=Som::silencioso();
        l.pista.corpos[2].indice_mapa=6;
        l.pista.corpos[3].indice_mapa=3;
        for q in 1..=42 {
            if q==29 {
                for k in 2..=3 {
                    l.pista.corpos[k].p=(0.,if k==2 {150.} else {-150.});
                    if protegidos & (1<<k)!=0 {l.pista.corpos[k].invulneravel=12;}
                }
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==29 {
                assert_eq!(l.pista.efeito.atingidos,if atingido==1 {0} else {1<<atingido});
            }
            for k in 1..=3 {
                assert_eq!(l.rivais[k-1].pv<9999,k==atingido && q>=if k==1 {35} else {30},"q{q} k{k} {protegidos}");
            }
        }
    }
}

#[test]
fn feixe_guardromon_nao_atravessa_aliado() {
    let (mut j,mut l)=partida_feixe(5,2);
    j.f.amigo=3;
    l.rivais[0].id=92;
    l.abrir_pista(&j);
    l.pista.min=(-2500.,-2100.);l.pista.max=(2500.,2100.);
    l.pista.corpos[0].p=(-450.,0.); l.pista.corpos[1].p=(450.,0.);
    l.pista.corpos[2].p=(-150.,1300.);
    l.vez=1;l.lados[0].espera=9000;
    l.lados[1].golpes=[1,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
    let mut s=Som::silencioso();
    for q in 1..=45 {
        if q==28 {l.pista.corpos[2].p=(-50.,0.);}
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!((l.rivais[0].pm,l.rivais[0].pv,j.f.pv),(417,9999,2400),"q{q}");
    }
    assert!(l.rivais[1].pv<9999);
}

#[test]
fn feixe_soco_antes_e_depois_do_disparo() {
    // 05gol19+ interrompe em q28. Em 05gol20+ os dois entram na fila
    // em q28. Com proteção temporária o feixe deve continuar voando.
    for (inicio,protegido) in [(19,false),(20,false),(20,true)] {
        let (mut j,mut l)=partida_feixe(5,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=44 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            if q==28 && protegido {l.pista.corpos[1].invulneravel=4;}
            if q==inicio+9 {l.pista.corpos[1].p=(450.,0.);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,417);
        }
        let tiro=l.pista.feixes[0].as_ref().unwrap().tiro;
        if inicio==20 {assert_eq!(tiro.parada==Some(28),!protegido,"{tiro:?}");}
        assert_eq!(tiro.idade>0,inicio==20,"soco {inicio}");
        assert_eq!(l.rivais[0].pv<9999,inicio==20,"soco {inicio} {tiro:?}");
    }
}

#[test]
fn previa_airdramon_15() {
    let Some(dst) = std::env::var_os("DW_FURACAO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(15, 1, 0.);
    j.f.amigo=7;
    l.abrir_pista(&j);
    let x = 250.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Airdramon".into();
    j.f.minutos=600.;
    j.regras.golpes[15].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=125 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,15);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("furacao-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_furacao(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(15,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-18000.,-6000.);l.pista.max=(18000.,6000.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+160000.).sqrt().round()*0.5;
    for (k,p) in [(-x,0.),(x,0.),(3000.,2500.),(3100.,-2500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[15].acerto=100;
    (j,l)
}

#[test]
fn furacao_airdramon_cinco_guardas_ou_um_dano() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_furacao(7,1);
        let mut s=Som::silencioso();
        j.regras.golpes[15].acerto=acerto;
        for q in 1..=84 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,345,"q{q}");
            assert_eq!(l.centro_furacao(0).is_some(),(24..62).contains(&q),"q{q}");
            assert_eq!(l.rajadas_furacao(0).count(),(3..=30).step_by(3).filter(|&t|t<=q && q<t+30).count(),"q{q}");
            assert_eq!(l.poeira_furacao(0).count(),(16..=64).step_by(4).filter(|&t|t<=q && q<t+20).count(),"q{q}");
            let a=l.pista.furacoes[0].as_ref().unwrap().golpe;
            if (54..=58).contains(&q) {
                assert_eq!(a.impactos[1]!=[0;3],acerto==0 || q==54,"q{q} acerto {acerto}");
            }
            if (55..=59).contains(&q) && acerto==0 {assert_eq!(l.pista.corpos[1].bloqueio,12,"q{q}");}
            assert_eq!(l.rivais[0].pv,9999-if q>54 && acerto==100 {557} else {0},"q{q}");
        }
    }
}

#[test]
fn furacao_raio_movel_do_alvo_e_centro_fixo() {
    for (dz,entrada,atinge) in [(120,54,true),(121,54,false),(120,58,true),(120,59,false)] {
        let (mut j,mut l)=partida_furacao(7,1);
        let mut s=Som::silencioso();
        let mut origem=(0.,0.);
        for q in 1..=63 {
            if q==25 {
                origem=l.pista.corpos[0].p;
                l.pista.corpos[0].p=(origem.0+450.,origem.1+550.);
                l.pista.corpos[1].p=(origem.0+2450.,origem.1+100.);
            }
            if q==entrada {l.pista.corpos[1].p=(origem.0+1000.,origem.1+dz as f32);}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(l.rivais[0].pv<9999,atinge && q>entrada,"{dz} q{q} entrada {entrada}");
        }
    }
}

#[test]
fn furacao_tres_alvos_no_mesmo_ciclo() {
    let (mut j,mut l)=partida_furacao(7,3);
    let mut s=Som::silencioso();
    for q in 1..=63 {
        if q==53 {
            let (x,z)=l.pista.corpos[0].p;
            l.pista.corpos[2].p=(x,z-750.);
            l.pista.corpos[3].p=(x,z+750.);
        }
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        if q==54 {assert_eq!(l.pista.efeito.contato_pendente,14);}
        for r in &l.rivais {assert_eq!(r.pv<9999,q>54,"q{q}");}
    }
}

#[test]
fn furacao_interrompido_antes_e_no_primeiro_contato() {
    for inicio in [45,46] {
        let (mut j,mut l)=partida_furacao(7,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=64 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,inicio==46 && q>=55,"soco {inicio} q{q}");
            assert_eq!(l.centro_furacao(0).is_some(),(24..inicio+9).contains(&q),"soco {inicio} q{q}");
        }
    }
}

#[test]
fn furacao_dezenove_clipes_em_oito_direcoes() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tZ\tPV\tPM\n".to_string();
    for [id,_,_] in crate::atores::CLIPES_FURACAO {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_furacao(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            let mut inicio=None;
            for q in 1..=84 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,345,"{id} {eixo} q{q}");
                if l.rivais[0].pv<9999 {inicio.get_or_insert(q-1);}
            }
            let f=l.pista.furacoes[0].as_ref().unwrap().golpe;
            let [x,_,z]=f.centro;
            assert_eq!(f.fim,Some(62),"{id} {eixo}");
            assert!(inicio.is_some_and(|q| (54..=58).contains(&q)),"{id} {eixo} {f:?}");
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{}\t{x}\t{z}\t{}\t{}\n",inicio.unwrap(),l.rivais[0].pv,j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_FURACAO") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

fn furacao_pelo_rival(id:u32,n:usize)->(Jogo,Duelo) {
    let (j,mut l)=partida_furacao(3,n);
    if id==131 {l.ilha=Some(204);}
    l.rivais[0].id=id;
    l.abrir_pista(&j);
    l.pista.min=(-2500.,-2100.); l.pista.max=(2500.,2100.);
    l.pista.corpos[0].p=(-250.,0.);
    l.pista.corpos[1].p=(250.,0.);
    if n>1 {l.pista.corpos[2].p=(250.,-1500.);}
    l.vez=1;l.lados[0].espera=9000;
    l.lados[1].golpes=[15,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
    (j,l)
}

#[test]
fn furacao_airdramon_do_monte_sem_duplicar_voz() {
    for n in 1..=2 {
        let (mut j,mut l)=furacao_pelo_rival(131,n);
        let mut s=Som::silencioso();
        s.eventos_teste=Some(vec![]);
        let mut ouvidos=vec![];
        for q in 1..=82 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            for e in s.eventos_teste.as_mut().unwrap().drain(..) {
                if matches!(e,9|194) {ouvidos.push((q,e));}
            }
            assert_eq!((l.rivais[0].pm,l.rivais[0].pv),(345,9999),"q{q}");
            assert_eq!(j.f.pv<2400,q>54,"q{q}");
        }
        let esperado=crate::atores::golpe_monte(131,15).unwrap().sons.iter().map(|&(q,s)|(q+1,s)).collect::<Vec<_>>();
        assert_eq!(esperado.len(),8);
        assert_eq!(ouvidos,esperado,"{n} rivais");
    }
}

#[test]
fn furacao_atinge_aliado_e_respeita_protecao() {
    for proteger in [true,false] {
        let (mut j,mut l)=furacao_pelo_rival(131,2);
        let mut s=Som::silencioso();
        for q in 1..=65 {
            if q==53 {
                l.pista.corpos[2].p=(250.,-700.);
                if proteger {l.pista.corpos[0].invulneravel=16;}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            assert_eq!(l.rivais[0].pv,9999);
            assert_eq!(l.rivais[1].pv<9999,q>54,"aliado, q{q}");
            assert_eq!(j.f.pv<2400,!proteger && q>54,"parceiro, q{q}");
        }
    }
}

#[test]
fn furacao_clipe_curto_de_fugamon_rival() {
    let (mut j,mut l)=furacao_pelo_rival(89,1);
    let mut s=Som::silencioso();
    for q in 1..=84 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!((l.rivais[0].pm,l.rivais[0].pv),(345,9999));
        assert_eq!(l.centro_furacao(1).is_some(),(24..62).contains(&q),"q{q}");
        assert_eq!(j.f.pv<2400,q>54,"q{q}");
    }
}

#[test]
fn previa_greymon_05() {
    let Some(dst) = std::env::var_os("DW_LASER") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(5, 1, 0.);
    j.f.amigo=5;
    l.abrir_pista(&j);
    let x = 350.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Greymon".into();
    j.f.minutos=600.;
    j.regras.golpes[5].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=95 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,5);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("laser-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_laser(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(5,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7000.,-5600.);l.pista.max=(7000.,5600.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+360000.).sqrt().round()*0.5;
    for (k,p) in [(-x,0.),(x,0.),(100.,-1600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[5].acerto=100;
    j.regras.golpes[5].chance=0;
    (j,l)
}

#[test]
fn laser_dezessete_clipes_em_oito_direcoes() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\n".to_string();
    for [id,_,n] in crate::atores::CLIPES_LASER {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_laser(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            let mut origem=None;
            let mut pv=9999;
            assert_eq!(fim_clipe(5,id),n as i32+2);
            for q in 1..=65 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,495,"{id} {eixo} q{q}");
                if q==21 {origem=l.pista.flashes[0];assert!(origem.is_some());}
                assert_eq!(l.pista.flashes[0],origem);
                assert_eq!(l.calor_laser(0).map(|r|r.1),(21..=57).contains(&q).then_some(q),"{id} q{q}");
                if q==35 {assert_eq!(l.pista.efeito.atingidos,2);}
                if q==36 {pv=l.rivais[0].pv;assert!(pv<9999);}
                assert_eq!(l.rivais[0].pv,pv,"{id} {eixo} q{q}");
            }
            let (_,[x,y,z])=origem.unwrap();
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t35\t{x}\t{y}\t{z}\t{pv}\t{}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_LASER") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

#[test]
fn laser_protecao_individual_e_alvo_distante() {
    for marcar in [false,true] {
        let (mut j,mut l)=partida_laser(5,3);
        let mut s=Som::silencioso();
        for q in 1..=36 {
            if q==35 && marcar {l.pista.corpos[2].invulneravel=2;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(j.f.pm,495);
            for k in 1..=3 {
                let elegivel=k!=2 || !marcar;
                assert_eq!(l.rivais[k-1].pv<9999,elegivel && q==36,"alvo {k} q{q}");
                assert_eq!(l.pista.efeito.impacto[k].is_some(),elegivel && q>=35);
            }
        }
    }
}

#[test]
fn laser_atinge_aliado_distante_e_permite_defesa() {
    for acerto in [0,100] {
        let (mut j,mut l)=partida_laser(3,2);
        l.rivais[0].id=88;
        l.abrir_pista(&j);
        l.pista.min=(-5500.,-5000.);l.pista.max=(5500.,5000.);
        l.pista.corpos[0].p=(-350.,0.);l.pista.corpos[1].p=(350.,0.);
        l.pista.corpos[2].p=(4200.,-2710.);
        j.regras.golpes[5].acerto=acerto;
        l.vez=1;l.lados[0].espera=9000;
        l.lados[1].golpes=[5,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=36 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            assert_eq!(l.rivais[0].pm,495,"q{q}");
            assert_eq!(l.rivais[0].pv,9999);
            assert_eq!(j.f.pv<2400,acerto==100 && q==36,"q{q}");
            assert_eq!(l.rivais[1].pv<9999,acerto==100 && q==36);
            if q==35 {assert_eq!(l.pista.efeito.atingidos,5);}
            if q==36 && acerto==0 {assert!(l.pista.corpos[0].bloqueio>0);}
        }
    }
}

#[test]
fn laser_soco_antes_depois_ou_no_contato() {
    for inicio in [12,13,27] {
        let (mut j,mut l)=partida_laser(5,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=58 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,inicio>12 && q>=36,"soco {inicio} q{q}");
            assert_eq!(l.calor_laser(0).is_some(),inicio>12 && (21..=57).contains(&q),"soco {inicio} q{q}");
        }
    }
}
#[test]
fn laser_airdramon_mantem_rumo_mesmo_se_o_alvo_sair() {
    // 07diag+ desloca Agumon em q5. A raiz e a emissão de Airdramon
    // são as mesmas de 07base+, e a área ainda alcança Agumon.
    let ensaio=|mover:bool|{
        let (mut j,mut l)=partida_laser(7,1);
        let mut som=Som::silencioso();
        let mut trilha=vec![];
        for q in 1..=36 {
            if mover && q==5 {l.pista.corpos[1].p=(1400.,-900.);}
            ciclo_de_luta(&mut j,&mut l,&mut som);
            l.lados[0].espera=9000;
            trilha.push((l.pista.corpos[0].p,l.pista.flashes[0]));
            assert_eq!(l.rivais[0].pv<9999,q==36,"q{q}");
        }
        trilha
    };
    assert_eq!(ensaio(true),ensaio(false));
}

#[test]
fn laser_meramon_preserva_os_pm_do_chefe_em_tunn08() {
    let (mut j,_)=partida_laser(5,1);
    for g in [4,5,44,61] {
        let mut l=Duelo::novo(&j,133,(628.,120.),0,Some(31));
        assert_eq!((l.rivais[0].pv,l.rivais[0].pm),(2600,2800));
        assert!(!l.ordens.contains(&super::Ordem::Fugir));
        l.fase=2;
        l.atual=g;
        l.iniciar_gasto(&mut j);
        assert_eq!(l.rivais[0].pm,2800,"técnica {g}");
    }
    let mut l=Duelo::novo(&j,133,(628.,120.),0,Some(31));
    l.fase=1;
    l.atual=5;
    l.iniciar_gasto(&mut j);
    assert_eq!((j.f.pm,l.rivais[0].pm),(495,2800));
    let mut campo=Duelo::novo(&j,88,(256.,160.),0,Some(80));
    assert!(campo.ordens.contains(&super::Ordem::Fugir));
    campo.fase=2;
    campo.atual=5;
    campo.rivais[0].pm=600;
    campo.iniciar_gasto(&mut j);
    assert_eq!(campo.rivais[0].pm,495);
}


#[test]
fn previa_betamon_12() {
    let Some(dst) = std::env::var_os("DW_ESTATICA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(12, 1, 0.);
    j.f.amigo=4;
    l.abrir_pista(&j);
    let x = l.pista.soma(0,1) as f32 * 0.5;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Betamon".into();
    j.f.minutos=600.;
    j.regras.golpes[12].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=68 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,12);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("estatica-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

fn partida_estatica(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(12,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-2900.,-2100.);l.pista.max=(2900.,2100.);
    let x=l.pista.soma(0,1) as f32;
    for (k,p) in [(0.,0.),(-x,0.),(500.,-1600.),(1500.,1500.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[12].acerto=100;
    j.regras.golpes[12].chance=0;
    (j,l)
}

#[test]
fn estatica_vinte_e_uma_fichas_e_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\n".to_string();
    for [id,_,n] in crate::atores::CLIPES_ESTATICA {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_estatica(id,1);
            let mut s=Som::silencioso();
            let d=l.pista.soma(0,1) as f32;
            l.pista.corpos[1].p=((d*a).trunc(),(d*b).trunc());
            let mut pv=9999;
            assert_eq!(fim_clipe(12,id),n as i32+2);
            for q in 1..=42 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,555,"{id} {eixo} q{q}");
                if q==12 {assert_eq!(l.pista.efeito.atingidos,2,"{id} {eixo}");}
                if q==13 {pv=l.rivais[0].pv;assert!(pv<9999);}
                assert_eq!(l.rivais[0].pv,pv,"{id} {eixo} q{q}");
                assert_eq!(l.impacto_estatica(0).map(|r|r.1),(12..=22).contains(&q).then_some(q-11),"{id} q{q}");
                assert_eq!(l.faiscas_estatica(0).count(),(1..=11).filter(|&t|t<=q && q<t+12).count(),"{id} q{q}");
            }
            let [x,y,z]=l.pista.estaticas[0].as_ref().unwrap().golpe.centro;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t12\t{x}\t{y}\t{z}\t{pv}\t{}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_ESTATICA") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

#[test]
fn estatica_mira_ate_dez_entrada_tardia_e_defesa_unica() {
    for primeiro in 12..=15 {
        for acerto in [0,100] {
            let (mut j,mut l)=partida_estatica(7,1);
            let mut s=Som::silencioso();
            j.regras.golpes[12].acerto=acerto;
            let mut guarda=0;
            let mut perda=None;
            for q in 1..=32 {
                if q==5 {l.pista.corpos[1].p=(-165.,-500.);}
                if q==11 {l.pista.corpos[1].p=(600.,150.);}
                if q==primeiro {l.pista.corpos[1].p=(-115.,-351.);}
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                let r=l.pista.estaticas[0].as_ref().unwrap();
                assert_eq!(r.rumo,if q<5 {1025} else {reacao::angulo(-165.,-500.)},"q{q}");
                assert_eq!(r.golpe.fim,(q>=primeiro).then_some(primeiro),"q{q}");
                if l.pista.corpos[1].bloqueio==12 {guarda+=1;}
                // A guarda pode tomar dano parcial, mas não gera outro contato.
                if primeiro<15 && q>primeiro {
                    let dano=9999-l.rivais[0].pv;
                    assert!(dano>0);
                    assert_eq!(*perda.get_or_insert(dano),dano);
                    if q==primeiro+1 {assert_eq!(l.acertou,acerto==100);}
                } else {assert_eq!(l.rivais[0].pv,9999);}
                let n=(1..primeiro).filter(|&t|t<=q && q<t+12).count();
                assert_eq!(l.faiscas_estatica(0).count(),n,"q{q}");
            }
            assert_eq!(guarda,i32::from(acerto==0 && primeiro<15));
        }
    }
}

#[test]
fn estatica_interrompida_antes_ou_depois_do_contato() {
    for inicio in [3,4] {
        let (mut j,mut l)=partida_estatica(7,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=28 {
            if q==inicio {l.lados[1].espera=0;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,inicio==4 && q>=13,"soco {inicio} q{q}");
            assert_eq!(l.impacto_estatica(0).is_some(),inicio==4 && (12..=22).contains(&q));
            assert_eq!(j.f.pm,555);
        }
    }
}

#[test]
fn estatica_atinge_aliado_sem_atravessar_protecao() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida_estatica(83,2);
        j.f.amigo=3;
        l.rivais[0].id=83;
        l.rivais[1].id=83;
        l.abrir_pista(&j);
        l.pista.min=(-2500.,-2100.);l.pista.max=(2500.,2100.);
        l.pista.corpos[0].p=(-(l.pista.soma(0,1) as f32),0.);l.pista.corpos[1].p=(0.,0.);
        l.pista.corpos[2].p=(-1300.,900.);
        l.vez=1;l.lados[0].espera=9000;
        l.lados[1].golpes=[12,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=20 {
            if q==11 {
                l.pista.corpos[0].p=(-1100.,0.);
                l.pista.corpos[2].p=(-270.,0.);
                if protegido {l.pista.corpos[2].invulneravel=8;}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            assert_eq!((l.rivais[0].pm,l.rivais[0].pv,j.f.pv),(555,9999,2400),"q{q}");
            assert_eq!(l.rivais[1].pv<9999,!protegido && q>=13,"q{q}");
        }
    }
}

#[test]
fn estatica_unimon_bloqueio_no_canto_da_soma_dos_raios() {
    for (x,z,livre) in [(800,1299,false),(800,1599,false),(799,1599,true),(800,1600,true)] {
        let (mut j,mut l)=partida_estatica(33,1);
        let mut s=Som::silencioso();
        let campo=|x:i32,z:i32|((x-1805) as f32,(z-1676) as f32);
        l.pista.corpos[0].p=campo(1079,1300);
        l.pista.corpos[1].p=campo(800,1300);
        for _ in 1..=12 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
        }
        assert_eq!(l.pista.soma(0,1),300);
        assert_eq!(l.pista.corpos[0].p,campo(1105,1299));
        let resto=l.pista.efeito.resto_gelo;
        l.pista.corpos[1].p=campo(x,z);
        l.pista.corpos[1].anterior=Some(campo(x,z));
        l.avancar_raiz_tecnica();
        assert_eq!(l.pista.corpos[0].p,campo(if livre {1100} else {1105},1299),"{x} {z}");
        if !livre {assert_eq!(l.pista.efeito.resto_gelo,resto);}
    }
}

#[test]
fn estatica_paralisia_forcada_exige_acerto_e_respeita_disco() {
    for (disco,acerto) in [(false,100),(true,100),(false,0)] {
        let (mut j,mut l)=partida_estatica(7,1);
        let mut s=Som::silencioso();
        j.f.amigo=3;l.rivais[0].id=7;
        l.abrir_pista(&j);
        l.pista.min=(-2400.,-1800.);l.pista.max=(2400.,1800.);
        l.pista.corpos[0].p=(-300.,0.);l.pista.corpos[1].p=(0.,0.);
        l.lados[0].espera=9000;
        l.lados[1].golpes=[12,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.vez=1;l.lados[1].espera=0;l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        j.regras.golpes[12].acerto=acerto;j.regras.golpes[12].chance=100;
        if disco {l.disco(&mut j.f,10).unwrap();}
        for q in 1..=18 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            assert_eq!(l.rivais[0].pm,555);
            assert_eq!(j.f.pv<2400,q>=13,"{disco}, {acerto}, {q}");
            assert_eq!(l.condicao(0)==3,q>=13 && acerto==100 && !disco);
            assert_eq!(l.pista.corpos[0].bloqueio>0,q>=13 && acerto==0);
        }
    }
}

#[test]
fn estatica_grupo_apenas_a_primeira_entidade_livre() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida_estatica(7,3);
        let mut s=Som::silencioso();
        for q in 1..=23 {
            if q==11 {
                l.pista.corpos[1].p=(-1350.,0.);
                // Tangentes, sem deslocamento pela separação automática.
                l.pista.corpos[2].p=(-350.,-180.);
                l.pista.corpos[3].p=(-350.,180.);
                l.pista.corpos[2].indice_mapa=4;
                l.pista.corpos[3].indice_mapa=2;
                if protegido {l.pista.corpos[3].invulneravel=8;}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(l.rivais[0].pv,9999);
            if q==12 {
                assert_eq!(l.pista.efeito.atingidos,if protegido {4} else {8},"proteção {protegido}");
            }
            assert_eq!(l.rivais[1].pv<9999,protegido && q>=13,"2 q{q}");
            assert_eq!(l.rivais[2].pv<9999,!protegido && q>=13,"3 q{q}");
        }
    }
}


#[test]
fn previa_kunemon_32() {
    let Some(dst) = std::env::var_os("DW_VENENO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(32, 1, 0.);
    j.f.amigo=32;
    l.abrir_pista(&j);
    let x = 350.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Kunemon".into();
    j.f.minutos=600.;
    j.regras.golpes[32].acerto = 100;
    j.regras.golpes[32].chance = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=183 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,32);}
        if n>=1 {l.lados[0].espera=9000;}
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("veneno-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_veneno(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(32,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+360000.).sqrt().round()*0.5;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[32].acerto=100;
    j.regras.golpes[32].chance=0;
    (j,l)
}

#[test]
fn veneno_dezoito_fichas_tres_nuvens_um_contato() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\n".to_string();
    for [id,_,n] in crate::atores::CLIPES_VENENO {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_veneno(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            let mut pv=9999;
            let mut impacto=None;
            assert_eq!(fim_clipe(32,id),n as i32+2);
            for q in 1..=130 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,429,"{id} {eixo} q{q}");
                let lote=l.pista.po[0].iter().filter(|e|e.idade==1).count();
                assert_eq!(lote,if matches!(q,11|21|31){11}else{0},"{id} {eixo} q{q}");
                assert_eq!(l.nuvem_veneno(0).count(),l.pista.po[0].len());
                if q==60 {
                    assert_eq!(l.pista.efeito.atingidos,2);
                    impacto=Some(l.pista.efeito.veneno.impactos[1]);
                }
                if q==61 {pv=l.rivais[0].pv;assert!(pv<9999);}
                assert_eq!(l.rivais[0].pv,pv,"{id} {eixo} q{q}");
            }
            assert!(l.pista.po[0].iter().all(|p|p.luz==0));
            let [x,y,z]=impacto.unwrap();
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t60\t{x}\t{y}\t{z}\t{pv}\t{}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_VENENO") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

#[test]
fn veneno_interrupcao_antes_e_depois_da_primeira_emissao() {
    for (inicio,esperado) in [(2,0),(3,1),(12,1),(13,2),(22,2),(23,3)] {
        let (mut j,mut l)=partida_veneno(25,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        let mut total=0;
        for q in 1..=65 {
            if q==inicio {l.lados[1].espera=0;}
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            total+=l.pista.po[0].iter().filter(|e|e.idade==1).count();
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,esperado>0 && q>=61,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,429);
        }
        assert_eq!(total,esperado*11,"soco {inicio}");
    }
}

#[test]
fn veneno_dano_no_ciclo_160_e_protecao() {
    for (disco,acerto) in [(false,100),(true,100),(false,0)] {
        let (mut j,mut l)=partida_veneno(32,1);
        j.f.amigo=3;
        l.rivais[0].id=74;
        l.abrir_pista(&j);
        l.pista.min=(-5500.,-5000.);l.pista.max=(5500.,5000.);
        l.pista.corpos[0].p=(-350.,0.);l.pista.corpos[1].p=(350.,0.);
        l.vez=1;l.lados[0].espera=9000;
        l.lados[1].golpes=[32,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        j.regras.golpes[32].acerto=acerto;j.regras.golpes[32].chance=100;
        if disco {l.disco(&mut j.f,10).unwrap();}
        let mut s=Som::silencioso();
        let mut pv=j.f.pv;
        for q in 1..=161 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            let tox=acerto==100 && !disco;
            assert_eq!(l.rivais[0].pm,429,"q{q}");
            assert_eq!(l.condicao(0)==1,q>=61 && tox,"q{q}, disco {disco} acerto {acerto}");
            if q==61 {assert_eq!(j.f.pv<pv,acerto==100);pv=j.f.pv;}
            if q==160 && tox {assert!([24,48,72].contains(&(pv-j.f.pv)));pv=j.f.pv;}
            assert_eq!(j.f.pv,pv,"q{q}");
        }
    }
}

#[test]
fn veneno_grupo_respeita_marcas_e_atinge_um_aliado() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida_veneno(19,3);
        let mut s=Som::silencioso();
        for q in 1..=62 {
            if q==60 && protegido {l.pista.corpos[2].invulneravel=2;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            for k in 1..=3 {
                assert_eq!(l.rivais[k-1].pv<9999,(k!=2 || !protegido) && q>=61,"{k} q{q}");
            }
        }
    }
    let (mut j,mut l)=partida_veneno(46,2);
    l.rivais[0].id=77;
    l.abrir_pista(&j);
    l.pista.min=(-5500.,-5000.);l.pista.max=(5500.,5000.);
    l.pista.corpos[0].p=(-350.,0.);l.pista.corpos[1].p=(350.,0.);
    l.pista.corpos[2].p=(4200.,-2710.);
    l.vez=1;l.lados[0].espera=9000;
    l.lados[1].golpes=[32,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
    let mut s=Som::silencioso();
    for q in 1..=62 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!(l.rivais[0].pm,429,"q{q}");
        assert_eq!(l.rivais[0].pv,9999);
        assert_eq!(j.f.pv<2400,q>=61);
        assert_eq!(l.rivais[1].pv<9999,q>=61);
        if q==60 {assert_eq!(l.pista.efeito.atingidos,5);}
    }
}


#[test]
fn previa_patamon_14() {
    let Some(dst) = std::env::var_os("DW_TEMPESTADE") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(14, 1, 0.);
    j.f.amigo=31;
    l.abrir_pista(&j);
    let x = 220.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Patamon".into();
    j.f.minutos=600.;
    j.regras.golpes[14].acerto = 100;
    j.regras.golpes[14].chance = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,14);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, confuso {}, centro {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.lados[1].estado.confuso(),l.pista.efeito.centro_chama);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("tempestade-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_tempestade(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(14,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+160000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[14].acerto=100;
    j.regras.golpes[14].chance=0;
    (j,l)
}

#[test]
fn tempestade_dezoito_fichas_e_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\n".to_string();
    for [id,_,n] in crate::atores::CLIPES_TEMPESTADE {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_tempestade(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            let mut pv=9999;
            let mut impacto=None;
            assert_eq!(fim_clipe(14,id),n as i32+2);
            for q in 1..=130 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,384,"{id} {eixo} q{q}");
                if q<=87 {
                    let efeito=l.temporais(0).next().expect("sem efeito na tela");
                    assert_eq!(efeito.abertura,if q<=32 {q}else{0});
                    assert_eq!(efeito.anel.is_some(),(10..=24).contains(&q));
                    assert_eq!(efeito.principal.is_some(),(25..=87).contains(&q));
                    if q==62 {assert_eq!(efeito.claroes.len(),3);}
                }
                if q==25 {assert!(l.pista.efeito.tempestade.liberado,"{id} {eixo}");}
                if q==47 {assert_eq!(l.pista.efeito.atingidos,0);}
                if q==48 {
                    assert_eq!(l.pista.efeito.atingidos,2);
                    impacto=Some(l.pista.efeito.tempestade.impactos[1]);
                }
                if q==49 {pv=l.rivais[0].pv;assert!(pv<9999);}
                assert_eq!(l.rivais[0].pv,pv,"{id} {eixo} q{q}");
            }
            assert_eq!(l.temporais(0).count(),0);
            let [x,y,z]=impacto.unwrap();
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t48\t{x}\t{y}\t{z}\t{pv}\t{}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_TEMPESTADE") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

#[test]
fn tempestade_interrupcao_antes_e_depois_do_ciclo_25() {
    for inicio in [16,17,32,40] {
        let (mut j,mut l)=partida_tempestade(7,1);
        l.lados[1].golpes=[43,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=110 {
            if q==inicio {
                l.lados[1].espera=0;
                l.lados[1].ritmo=100;
            }
            // Em 07jab40+ Airdramon já saiu da animação e pode recuar.
            // A bancada mantém os dois pés à distância de contato.
            if (inicio..inicio+9).contains(&q) {
                l.pista.corpos[0].mover_na_pausa=false;
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43),"q{q} inicio {inicio}, espera {} faixa {:?}, ritmo {}, pausa {}, retido {}, preparou {:?} fase {} autor {}",l.lados[1].espera,l.pista.corpos[1].pronto_antes,l.lados[1].ritmo,l.lados[1].pausa_livre,l.pista.corpos[1].retido,l.pista.corpos[1].preparo.map(|p|p.golpe),l.fase,l.atacante());}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,inicio>=17 && q>=49,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,384);
        }
        assert_eq!(l.temporais(0).count(),0);
    }
}

#[test]
fn tempestade_piddomon_confusao_protecao_e_defesa() {
    for (disco,acerto) in [(false,100),(true,100),(false,0)] {
        let (mut j,mut l)=partida_tempestade(85,1);
        j.f.amigo=3;
        l.rivais[0].id=85;
        l.abrir_pista(&j);
        l.pista.min=(-5500.,-5000.);l.pista.max=(5500.,5000.);
        l.pista.corpos[0].p=(-220.,0.);l.pista.corpos[1].p=(220.,0.);
        l.vez=1;l.lados[0].espera=9000;
        l.lados[1].golpes=[14,255,255,255];l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
        j.regras.golpes[14].acerto=acerto;j.regras.golpes[14].chance=100;
        if disco {l.disco(&mut j.f,10).unwrap();}
        let mut s=Som::silencioso();
        let mut pv=j.f.pv;
        for q in 1..=110 {
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[1].espera=9000;
            assert_eq!(l.rivais[0].pm,384,"q{q}");
            assert_eq!(l.condicao(0)==2,q>=49 && acerto==100 && !disco,"q{q}, disco {disco} acerto {acerto}");
            if q==49 {assert_eq!(j.f.pv<pv,acerto==100);pv=j.f.pv;}
            assert_eq!(j.f.pv,pv,"q{q}");
        }
    }
}

#[test]
fn tempestade_grupo_respeita_marcas_e_atinge_um_aliado() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida_tempestade(33,3);
        let mut s=Som::silencioso();
        for q in 1..=62 {
            if q==48 && protegido {l.pista.corpos[2].invulneravel=2;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            for k in 1..=3 {
                assert_eq!(l.rivais[k-1].pv<9999,(k!=2 || !protegido) && q>=49,"{k} q{q}");
            }
        }
    }
    let (mut j,mut l)=partida_tempestade(20,2);
    l.rivais[0].id=85;
    l.abrir_pista(&j);
    l.pista.min=(-5500.,-5000.);l.pista.max=(5500.,5000.);
    l.pista.corpos[0].p=(-220.,0.);l.pista.corpos[1].p=(220.,0.);
    l.pista.corpos[2].p=(4200.,-2710.);
    l.vez=1;l.lados[0].espera=9000;
    l.lados[1].golpes=[14,255,255,255];l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;l.lados[1].espera=0;l.rivais[0].pm=600;
    let mut s=Som::silencioso();
    for q in 1..=62 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!(l.rivais[0].pm,384,"q{q}");
        assert_eq!(l.rivais[0].pv,9999);
        assert_eq!(j.f.pv<2400,q>=49);
        assert_eq!(l.rivais[1].pv<9999,q>=49);
        if q==48 {assert_eq!(l.pista.efeito.atingidos,5);}
    }
}


fn partida_tremar(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(40,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+360000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[40].acerto=100;
    j.regras.golpes[40].chance=0;
    (j,l)
}

#[test]
fn tremar_vinte_e_cinco_fichas_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\tAcertos\n".to_owned();
    for [id,_,n] in crate::atores::CLIPES_TREMAR {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_tremar(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            assert_eq!(fim_clipe(40,id),n as i32+2);
            let mut antes=9999;
            let mut total=0;
            let mut primeiro=0;
            let mut p=[0;3];
            let mut pendente=false;
            let mut ponto=[0;3];
            for q in 1..=90 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,432,"{id} {eixo} q{q}");
                if q<=42 {assert_eq!(l.anel_tremar(0).is_some(),(23..=42).contains(&q),"{id} q{q}");}
                if q<25 {assert!(l.pista.efeito.tremar.pedras.blocos.is_empty());}
                let pv=l.rivais[0].pv;
                assert_eq!(pv<antes,pendente,"{id} {eixo} q{q}");
                if pv<antes {
                    if total==0 {
                        primeiro=q-1;
                        p=ponto;
                    }
                    total+=1;
                    assert!((26..=63).contains(&q));
                }
                pendente=l.pista.efeito.reagir;
                if pendente {
                    ponto = l.pista.efeito.tremar.impactos[l.pista.efeito.tremar.ordem[0]];
                }
                antes=pv;
            }
            let [x,y,z]=p;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{primeiro}\t{x}\t{y}\t{z}\t{antes}\t{}\t{total}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_TREMAR") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}


#[test]
fn tremar_interrupcao_antes_e_depois_de_liberar() {
    for inicio in [14,15,16] {
        let (mut j,mut l)=partida_tremar(8,1);
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        let mut lancou=false;
        for q in 1..=95 {
            if q==inicio {
                l.lados[1].espera=0;
                l.lados[1].ritmo=100;
            }
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,432);
            if l.pedras_tremar(0).is_some_and(|p| !p.blocos.is_empty()) {
                assert!(q>=25);
                lancou=true;
            }
            if inicio==14 {assert_eq!(l.rivais[0].pv,9999);}
        }
        assert_eq!(lancou,inicio>=15,"soco {inicio}");
    }
}

#[test]
fn tremar_atinge_grupo_e_preserva_marcas_de_reacao() {
    for protegido in [false,true] {
        let (mut j,mut l)=partida_tremar(8,3);
        let mut s=Som::silencioso();
        l.pista.corpos[2].p=(-320.,-610.);
        l.pista.corpos[3].p=(-320.,610.);
        let mut ataques=[0usize;4];
        let mut danos=[9999;3];
        let mut fila=0;
        for q in 1..=87 {
            if protegido && q==20 {l.pista.corpos[2].invulneravel=85;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,432);
            for k in 1..=3 {
                let pv=l.rivais[k-1].pv;
                if pv<danos[k-1] {
                    assert!((26..=63).contains(&q));
                    ataques[k]+=1;
                    assert_ne!(fila & (1<<k),0,"q{q} alvo {k}");
                }
                danos[k-1]=pv;
            }
            fila=l.pista.efeito.contato_pendente;
        }
        println!("Tremar proteção {protegido}, baixas de PV {ataques:?}, saldo {danos:?}");
        assert_eq!(ataques[2]==0,protegido);
        assert!(ataques[1..].iter().all(|&n| n<=1));
        assert!(ataques.iter().sum::<usize>()>=2);
    }
}

#[test]
fn tremar_vermilimon_pode_atingir_aliado() {
    let (mut j,mut l)=partida_tremar(38,2);
    j.f.amigo=3;
    l.rivais[0].id=88;
    l.rivais[1].id=105;
    l.abrir_pista(&j);
    l.pista.min=(-5500.,-5000.);l.pista.max=(5500.,5000.);
    l.pista.corpos[0].p=(-320.,0.);
    l.pista.corpos[1].p=(320.,0.);
    l.pista.corpos[2].p=(320.,640.);
    l.vez=1;
    l.lados[0].espera=9000;
    l.lados[1].golpes=[40,255,255,255];
    l.lados[1].pesos=[100,0,0,0];
    l.lados[1].ritmo=100;
    l.lados[1].espera=0;
    l.rivais[0].pm=600;
    let mut s=Som::silencioso();
    for q in 1..=85 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[1].espera=9000;
        assert_eq!(l.rivais[0].pm,432,"q{q}");
        assert_eq!(l.rivais[0].pv,9999);
        if q<=25 {assert_eq!((j.f.pv,l.rivais[1].pv),(2400,9999));}
    }
    println!("Vermilimon, parceiro {} PV, aliado {} PV",j.f.pv,l.rivais[1].pv);
    assert!(j.f.pv<2400 && l.rivais[1].pv<9999);
}

#[test]
fn previa_drimogemon_40() {
    let Some(dst) = std::env::var_os("DW_TREMAR") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(40, 1, 0.);
    j.f.amigo=38;
    l.abrir_pista(&j);
    let x = 320.;
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Drimogemon".into();
    j.f.minutos=600.;
    j.regras.golpes[40].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,40);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, inimigo em {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.pista.corpos[1].p);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("tremar-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_lagrima(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(23,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+160000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[23].acerto=100;
    j.regras.golpes[23].chance=0;
    (j,l)
}

#[test]
fn lagrima_treze_fichas_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\tAcertos\n".to_owned();
    for [id,_,n] in crate::atores::CLIPES_LAGRIMA {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_lagrima(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            assert_eq!(fim_clipe(23,id),n as i32+2);
            let mut antes=9999;
            let mut total=0;
            let mut primeiro=0;
            let mut p=[0;3];
            let mut pendente=false;
            let mut ponto=[0;3];
            for q in 1..=90 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                assert_eq!(j.f.pm,558,"{id} {eixo} q{q}");
                if q<=25 {
                    let g=l.gotas(0).unwrap();
                    assert_eq!(g.fonte.is_some(),q<=14);
                    assert_eq!(g.anel.is_some(),q>=5);
                    assert_eq!(g.gota.is_some(),q>=5);
                }
                let pv=l.rivais[0].pv;
                assert_eq!(pv<antes,pendente,"{id} {eixo} q{q}");
                if pv<antes {
                    if total==0 {
                        primeiro=q-1;
                        p=ponto;
                    }
                    total+=1;
                    assert_eq!(q,24);
                }
                pendente=l.pista.efeito.reagir;
                if pendente {
                    ponto = l.pista.efeito.lagrima.impacto.unwrap();
                }
                antes=pv;
            }
            assert_eq!(total,1,"{id} {eixo}");
            let [x,y,z]=p;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{primeiro}\t{x}\t{y}\t{z}\t{antes}\t{}\t{total}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_LAGRIMA") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

#[test]
fn lagrima_solta_no_doze_e_preserva_respingo_ao_cortar() {
    for inicio in [2,3,4] {
        let (mut j,mut l)=partida_lagrima(49,1);
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=74 {
            if q==inicio {l.lados[1].espera=0;l.lados[1].ritmo=100;}
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,558);
            if q==inicio+9 {
                let g=l.desenhos_lagrima(0).next().unwrap();
                assert!(g.fonte.is_none() && !g.respingos.is_empty());
                assert_eq!(g.gota.is_some(),inicio>=4);
                assert_eq!(g.anel.is_some(),inicio>=3);
            }
            assert_eq!(l.rivais[0].pv<9999,inicio>=4 && q>=24,"soco {inicio} q{q}");
        }
    }
}

#[test]
fn lagrima_alvo_movel_sai_da_gota_e_nao_perde_pv() {
    for quando in [12,13] {
        let (mut j,mut l)=partida_lagrima(46,1);
        let mut s=Som::silencioso();
        let mut choque=0;
        for q in 1..=65 {
            if q==quando {l.pista.corpos[1].p.1+=650.;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            if let Some(p)=l.pista.efeito.lagrima.impacto {
                assert_eq!(choque,0);
                choque=q;
                assert_eq!(p[1]<0,quando==12);
                // Em q26 o centro já cruzou o chão (Y=50). Seis das 30
                // gotas nascem abaixo do plano mesmo após o impulso inicial.
                assert_eq!(p[1],if quando==12 {-262} else {50});
                assert_eq!(l.gotas(0).unwrap().respingos.iter().filter(|p|p.idade==1).count(),if quando==12 {30} else {24});
            }
        }
        assert_eq!(choque,if quando==12 {23} else {26});
        assert_eq!(l.rivais[0].pv<9999,quando==12);
        assert_eq!(j.f.pm,558);
    }
}

#[test]
fn lagrima_achatamento_respeita_a_reacao() {
    let (mut j,mut l)=partida_lagrima(49,1);
    j.regras.golpes[23].chance=100;
    let mut s=Som::silencioso();
    for q in 1..=131 {
        ciclo_de_luta(&mut j,&mut l,&mut s);
        l.lados[0].espera=9000;
        l.lados[1].espera=9000;
        assert_eq!(l.condicao(1)==4,q>=24,"estado q{q}");
        let t=l.achatamento(1);
        assert_eq!(t>0.,q>=66,"início q{q}");
        assert_eq!(t==1.,q>=130,"plano q{q}");
    }
}

#[test]
fn lagrima_grupo_respeita_guarda_e_marca() {
    for caso in 0..3 {
        let (mut j,mut l)=partida_lagrima(46,3);
        j.regras.golpes[23].chance=100;
        if caso==1 {
            l.lados[1].ritmo=100;
            j.regras.golpes[23].acerto=0;
        }
        let mut s=Som::silencioso();
        for q in 1..=70 {
            if q==15 && caso==2 {l.pista.corpos[1].invulneravel=25;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
            assert_eq!(j.f.pm,558);
            assert_eq!(l.rivais[0].pv<9999,caso==0 && q>=24,"caso {caso} q{q}");
            assert_eq!(l.condicao(1)==4,caso==0 && q>=24);
            assert!(l.rivais[1..].iter().all(|r| r.pv==9999));
            if q==24 {assert_eq!(l.pista.corpos[1].bloqueio>0,caso==1);}
        }
    }
}

#[test]
fn previa_palmon_23() {
    let Some(dst) = std::env::var_os("DW_LAGRIMA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(23, 1, 0.);
    j.f.amigo=46;
    l.abrir_pista(&j);
    let r = l.pista.soma(0,1) as f32;
    let x = ((r*r+160000.).sqrt()*0.5).round();
    println!("Distância {}", x*2.);
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Palmon".into();
    j.f.minutos=600.;
    // Fixar o acerto e o estado para comparar os tempos nas duas versões.
    j.regras.golpes[23].acerto = 100;
    j.regras.golpes[23].chance = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,23);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, estado {}, forma {:.3}, inimigo em {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.condicao(1),l.achatamento(1),l.pista.corpos[1].p);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("lagrima-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_arremesso(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(50,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+490000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[50].acerto=100;
    j.regras.golpes[50].chance=0;
    (j,l)
}

#[test]
fn arremesso_quatro_fichas_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\tAcertos\n".to_owned();
    for [id,_,n] in crate::atores::CLIPES_ARREMESSO {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_arremesso(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            assert_eq!(fim_clipe(50,id),n as i32+2);
            let mut antes=9999;
            let mut total=0;
            let mut primeiro=0;
            let mut p=[0;3];
            let mut pendente=false;
            let mut ponto=[0;3];
            for q in 1..=90 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                l.lados[1].espera=9000; // Uma única ação. O recuo pode substituir a pausa do adversário.
                assert_eq!(j.f.pm,504,"{id} {eixo} q{q}");
                let g = l.rastro_arremesso(0);
                if q<21 {assert_eq!(g.corpo.unwrap().2,q);}
                if q<=20 {assert_eq!(g.fumaca.iter().any(|f|f.idade==1),matches!(q,6|12|18));}
                if primeiro>0 {
                    assert!(g.corpo.is_none());
                    assert_eq!(g.impacto.is_some(),q<primeiro+8);
                    assert_eq!(g.fumaca.is_empty(),q>=primeiro+12);
                }
                let pv=l.rivais[0].pv;
                assert_eq!(pv<antes,pendente,"{id} {eixo} q{q}");
                if pv<antes {
                    if total==0 {
                        primeiro=q-1;
                        p=ponto;
                    }
                    total+=1;
                    assert!((22..=40).contains(&q));
                }
                pendente=l.pista.efeito.reagir;
                if pendente {
                    assert_eq!(l.atual,50,"{id} {eixo} q{q}");
                    assert_eq!(g.impacto.map(|(_,n)|n),Some(1),"{id} {eixo} q{q}, atacante {}",l.atacante());
                    assert!(g.corpo.is_none());
                    ponto = l.pista.efeito.arremesso.impacto.unwrap();
                }
                antes=pv;
            }
            assert_eq!(total,1,"{id} {eixo}");
            let [x,y,z]=p;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{primeiro}\t{x}\t{y}\t{z}\t{antes}\t{}\t{total}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_ARREMESSO") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}


#[test]
fn arremesso_nanimon_interrupcao_e_emissao() {
    for inicio in [11,12,13] {
        let (mut j,mut l)=partida_arremesso(53,1);
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        for q in 1..=64 {
            if q==inicio {l.lados[1].espera=0;l.lados[1].ritmo=100;}
            if (inicio..inicio+9).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=inicio+9,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,504);
            if q==inicio+9 {
                let r=l.rastro_arremesso(0);
                assert!(r.corpo.is_none() && !r.fumaca.is_empty());
                assert_eq!(r.impacto.is_some(),inicio==13);
            }
            assert_eq!(l.rivais[0].pv<9999,inicio==13 && q>=22,"soco {inicio} q{q}");
        }
    }
}

#[test]
fn arremesso_caminho_livre_ou_bloqueado() {
    // Contato com o primeiro corpo no caminho. Dano só no tique seguinte.
    for caso in 0..4 {
        let (mut j,mut l)=partida_arremesso(11,3);
        j.regras.golpes[50].chance=100;
        let mut s=Som::silencioso();
        let mut contato=0;
        for q in 1..=70 {
            if q==18 {
                let (x,z)=l.pista.corpos[1].p;
                if caso==1 || caso==2 {l.pista.corpos[2].p=(x-340.,z);}
                if caso==2 {l.pista.corpos[2].invulneravel=34;}
            }
            if caso==3 && q==22 {l.pista.corpos[1].p.1+=1600.;}
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            assert_eq!(j.f.pm,504);
            let r=l.rastro_arremesso(0);
            if r.impacto.is_some_and(|(_,n)|n==1) {
                assert_eq!(contato,0);
                assert!(l.rivais.iter().all(|a|a.pv==9999));
                contato=q;
            }
            if caso==3 && q>=21 {
                if (32..=34).contains(&q) {assert_eq!(r.fumaca.iter().any(|b|b.idade==1),q!=33);}

                assert_eq!(r.corpo.is_some(),q<=39,"último passo q{q}");
                assert!(r.impacto.is_none());
            }
        }
        println!("Arremesso caso {caso} contato {contato} PV {:?}",l.rivais.iter().map(|r|r.pv).collect::<Vec<_>>());
        for k in 1..=3 {
            let atingido=(matches!(caso,0|2) && k==1)||(caso==1 && k==2);
            assert_eq!(l.rivais[k-1].pv<9999,atingido,"caso {caso}, alvo {k}");
            assert_eq!(l.condicao(k)==1,atingido);
        }
    }
}

#[test]
fn previa_numemon_50() {
    let Some(dst) = std::env::var_os("DW_ARREMESSO") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(50, 1, 0.);
    j.f.amigo=11;
    l.abrir_pista(&j);
    let r = l.pista.soma(0,1) as f32;
    let x = ((r*r+490000.).sqrt()*0.5).round();
    println!("Distância {}", x*2.);
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Numemon".into();
    j.f.minutos=600.;
    // Fixar o acerto e o estado para comparar os tempos nas duas versões.
    j.regras.golpes[50].acerto = 100;
    j.regras.golpes[50].chance = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,50);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, estado {}, inimigo em {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.condicao(1),l.pista.corpos[1].p);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("arremesso-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


fn partida_aurora(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(22,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+250000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[22].acerto=100;
    j.regras.golpes[22].chance=0;
    (j,l)
}

#[test]
fn aurora_nove_fichas_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\tAcertos\n".to_owned();
    for [id,_,n] in crate::atores::CLIPES_AURORA {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_aurora(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            assert_eq!(fim_clipe(22,id),n as i32+2);
            let mut antes=9999;
            let mut total=0;
            let mut centro=[0;3];
            let mut contato=0;
            for q in 1..=94 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                l.lados[1].espera=9000;
                assert_eq!(j.f.pm,342,"{id} {eixo} q{q}");
                let g=l.quadro_aurora(0);
                assert_eq!(g.is_some(),q<93,"{id} {eixo} q{q}");
                if let Some((p,idade,fim,geada))=g {
                    assert_eq!((idade,fim),(q,56));
                    if q==56 {centro=p;}
                    if q>56 {assert_eq!(p,centro);}
                    assert_eq!(geada[1].is_some(),q>=64,"{id} {eixo} q{q}");
                    if q==64 {contato=q;}
                }
                let pv=l.rivais[0].pv;
                assert_eq!(pv<antes,q==65,"{id} {eixo} q{q}");
                total+=i32::from(pv<antes);
                antes=pv;
            }
            assert_eq!(total,1,"{id} {eixo}");
            let [x,y,z]=centro;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{contato}\t{x}\t{y}\t{z}\t{antes}\t{}\t{total}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_AURORA") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}
#[test]
fn aurora_grupo_exclui_marca_e_distancia() {
    for caso in 0..=3 {
        let (mut j,mut l)=partida_aurora(23,3);
        j.regras.golpes[22].chance=100;
        let mut s=Som::silencioso();
        for q in 1..=98 {
            if q==62 {
                let (x,z)=l.pista.corpos[0].p;
                for (k,(dx,dz)) in [(650.,0.),(-400.,450.),(0.,-1450.)].into_iter().enumerate(){
                    l.pista.corpos[k+1].p=(x+dx,z+dz);
                }
                if caso&1!=0 {l.pista.corpos[1].invulneravel=25;}
                if caso&2!=0 {l.pista.corpos[2].p=(x+2450.,z);}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            for lado in &mut l.lados {lado.espera=9000;}
            assert_eq!(j.f.pm,342);
            for k in 1..=3 {
                let atingido=q>=65 && (caso & (1<<(k-1)))==0;
                assert_eq!(l.rivais[k-1].pv<9999,atingido,"caso {caso} q{q} alvo {k}");
                assert_eq!(l.condicao(k)==4,atingido,"caso {caso} q{q} alvo {k}");
            }
        }
    }
}

#[test]
fn aurora_soco_corta_ate_trinta_e_seis() {
    for inicio in [20,27,28,34,44] {
        let (mut j,mut l)=partida_aurora(23,1);
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        let mut s=Som::silencioso();
        let corte=inicio+9;
        let mut marco=[0;3];
        for q in 1..=96 {
            if q==inicio {l.lados[1].espera=0;l.lados[1].ritmo=100;}
            if (inicio..corte).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pv<2400,q>=corte,"soco {inicio} q{q}");
            assert_eq!(j.f.pm,342);
            if q==corte-1 {marco=l.quadro_aurora(0).unwrap().0;}
            if (corte..93).contains(&q) {
                let g=l.quadro_aurora(0);
                if corte<=36 {assert!(g.is_none());}
                else {let (c,t,f,_)=g.unwrap();assert_eq!((c,t,f),(marco,q,corte));}
            }
            assert_eq!(l.rivais[0].pv<9999,corte>36 && q>=65,"soco {inicio} q{q}");
        }
    }
}

#[test]
fn previa_frigimon_22() {
    let Some(dst) = std::env::var_os("DW_AURORA") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(22, 1, 0.);
    j.f.amigo=23;
    l.abrir_pista(&j);
    let r = l.pista.soma(0,1) as f32;
    let x = ((r*r+250000.).sqrt()*0.5).round();
    println!("Distância {}", x*2.);
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Frigimon".into();
    j.f.minutos=600.;
    // Fixar o acerto e o estado para comparar os tempos nas duas versões.
    j.regras.golpes[22].acerto = 100;
    j.regras.golpes[22].chance = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,22);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, estado {}, forma {:.3}, inimigo em {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.condicao(1),l.achatamento(1),l.pista.corpos[1].p);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("aurora-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}


pub(super) fn partida_meltdown(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(7,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+360000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[7].acerto=100;
    j.regras.golpes[7].chance=0;
    (j,l)
}

#[test]
fn meltdown_onze_fichas_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\tAcertos\n".to_owned();
    for [id,_,n] in crate::atores::CLIPES_MELTDOWN {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_meltdown(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            assert_eq!(fim_clipe(7,id),n as i32+2);
            let mut antes=9999;
            let mut total=0;
            let mut centro=[0;3];
            let mut contato=0;
            for q in 1..=94 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                l.lados[0].espera=9000;
                l.lados[1].espera=9000;
                assert_eq!(j.f.pm,282,"{id} {eixo} q{q}");
                let g=l.quadro_meltdown(0);
                assert_eq!(g.is_some(),(7..=54).contains(&q),"{id} {eixo} q{q}");
                if let Some((p,idade))=g {
                    assert_eq!(idade,q);
                    if q==7 {centro=p;}
                    assert_eq!(p,centro);
                    if q==47 {
                        assert_eq!(l.pista.efeito.contatos_area,2);
                        contato=q;
                    }
                }
                let pv=l.rivais[0].pv;
                assert_eq!(pv<antes,q==48,"{id} {eixo} q{q}");
                total+=i32::from(pv<antes);
                antes=pv;
            }
            assert_eq!(total,1,"{id} {eixo}");
            let [x,y,z]=centro;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{contato}\t{x}\t{y}\t{z}\t{antes}\t{}\t{total}\n",j.f.pm));
        }
    }
    if let Some(dst)=std::env::var_os("DW_MELTDOWN") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}
#[test]
fn meltdown_grupo_exclui_marca_e_distancia() {
    for caso in 0..=3 {
        let (mut j,mut l)=partida_meltdown(5,3);
        j.regras.golpes[7].chance=100;
        let mut s=Som::silencioso();
        for q in 1..=98 {
            if q==45 {
                let (x,z)=l.pista.corpos[0].p;
                for (k,(dx,dz)) in [(650.,0.),(-400.,450.),(0.,-1450.)].into_iter().enumerate(){
                    l.pista.corpos[k+1].p=(x+dx,z+dz);
                }
                if caso&1!=0 {l.pista.corpos[1].invulneravel=25;}
                if caso&2!=0 {l.pista.corpos[2].p=(x+2450.,z);}
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            for lado in &mut l.lados {lado.espera=9000;}
            assert_eq!(j.f.pm,282);
            for k in 1..=3 {
                let atingido=q>=48 && (caso & (1<<(k-1)))==0;
                assert_eq!(l.rivais[k-1].pv<9999,atingido,"caso {caso} q{q} alvo {k}");
                assert_eq!(l.condicao(k)==3,atingido,"caso {caso} q{q} alvo {k}");
            }
        }
    }
}


#[test]
fn previa_greymon_07() {
    let Some(dst) = std::env::var_os("DW_MELTDOWN") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(7, 1, 0.);
    j.f.amigo=5;
    l.abrir_pista(&j);
    let r = l.pista.soma(0,1) as f32;
    let x = ((r*r+250000.).sqrt()*0.5).round();
    println!("Distância {}", x*2.);
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Greymon".into();
    j.f.minutos=600.;
    // Fixar o acerto e o estado para comparar os tempos nas duas versões.
    j.regras.golpes[7].acerto = 100;
    j.regras.golpes[7].chance = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,7);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, estado {}, inimigo em {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.condicao(1),l.pista.corpos[1].p);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("meltdown-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

pub(super) fn partida_guindaste(id:u32,n:usize)->(Jogo,Duelo) {
    let (mut j,mut l)=partida(24,n,0.);
    j.f.amigo=id;j.f.pm=600;j.f.pv=2400;j.f.max=2400;
    l.abrir_pista(&j);
    l.pista.min=(-7500.,-6200.);l.pista.max=(7500.,6200.);
    let r=l.pista.soma(0,1) as f32;
    let x=(r*r+490000.).sqrt().floor()*0.5-1.;
    for (k,p) in [(-x,0.),(x,0.),(150.,-2600.),(4300.,3000.)].into_iter().enumerate().take(n+1) {
        l.pista.corpos[k].p=p;
        l.lados[k].vel=0;
    }
    j.regras.golpes[24].acerto=100;
    j.regras.golpes[24].chance=0;
    (j,l)
}

#[test]
fn guindaste_nove_fichas_oito_rumos() {
    let mut linhas="ID\tRumo\tDistancia\tCiclo\tX\tY\tZ\tPV\tPM\tAcertos\tCaixa\tElos\tFim\n".to_owned();
    for [id,_,n] in crate::atores::CLIPES_GUINDASTE {
        for (eixo,(a,b)) in [(1.,0.),(0.,1.),(-1.,0.),(0.,-1.),(0.6,0.8),(-0.6,0.8),(0.6,-0.8),(-0.6,-0.8)].into_iter().enumerate() {
            let (mut j,mut l)=partida_guindaste(id,1);
            let mut s=Som::silencioso();
            let d=(l.pista.corpos[1].p.0*2.).round();
            l.pista.corpos[0].p=(0.,0.);
            l.pista.corpos[1].p=((d*a).round(),(d*b).round());
            assert_eq!(fim_clipe(24,id),n as i32+2);
            let mut antes=9999;
            let mut total=0;
            let mut centro=[0;3];
            let (mut contato,mut caixa,mut elos)=(0,0,0);
            for q in 1..=74 {
                ciclo_de_luta(&mut j,&mut l,&mut s);
                for lado in &mut l.lados {lado.espera=9000;}
                assert_eq!(j.f.pm,474,"{id} {eixo} q{q}");
                let g=l.quadro_guindaste(0);
                let fim=if contato==0 {55} else {contato+14};
                assert_eq!(g.is_some(),(21..fim).contains(&q),"{id} {eixo} q{q}");
                if let Some(g)=g {
                    assert_eq!(g.idade,q-20);
                    if let Some((mask,p))=g.impacto {
                        if contato==0 {
                            assert_eq!(mask,2);
                            contato=q; centro=p; elos=g.total;
                            caixa=if g.ponta==Some(p) {2} else {1};
                        }
                        assert_eq!(p,centro);
                    }
                }
                let pv=l.rivais[0].pv;
                assert_eq!(pv<antes,contato>0 && q==contato+1,"{id} {eixo} q{q}");
                total+=i32::from(pv<antes);
                antes=pv;
            }
            assert_eq!(total,1,"{id} {eixo}");
            let [x,y,z]=centro;
            linhas.push_str(&format!("{id}\t{eixo}\t{d}\t{contato}\t{x}\t{y}\t{z}\t{antes}\t{}\t{total}\t{caixa}\t{elos}\t{}\n",j.f.pm,contato+14));
        }
    }
    if let Some(dst)=std::env::var_os("DW_GUINDASTE") {
        std::fs::write(std::path::Path::new(&dst).join("rumos.tsv"),linhas).unwrap();
    }
}

#[test]
fn guindaste_soco_corta_em_vinte_e_um_mas_preserva_no_seguinte() {
    for inicio in [10,11,12,13,14] {
        let (mut j,mut l)=partida_guindaste(40,1);
        let mut s=Som::silencioso();
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        j.regras.golpes[43].acerto=100;
        let corte=inicio+9;
        for q in 1..=68 {
            if q==inicio {l.lados[1].espera=0;l.lados[1].ritmo=100;}
            if (inicio..corte).contains(&q) {
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            for lado in &mut l.lados {lado.espera=9000;}
            if q==inicio {assert_eq!(l.ataque_paralelo().map(|a|a.1),Some(43));}
            assert_eq!(j.f.pm,474);
            assert_eq!(j.f.pv<2400,corte<=22 && q>=corte,"soco {inicio} q{q}");
            assert_eq!(l.rivais[0].pv<9999,corte>21 && q>=22,"soco {inicio} q{q}");
            if corte<=21 {assert!(l.quadro_guindaste(0).is_none());}
        }
    }
}

#[test]
fn previa_andromon_24() {
    let Some(dst) = std::env::var_os("DW_GUINDASTE") else { return; };
    let dir = std::path::Path::new("recursos");
    let m = crate::paisagem::Mundo::novo(dir);
    let i = crate::atlas::indice_malha("MAYO00").unwrap();
    m.aguardar(i);
    let a = crate::atores::Atores::carregar(dir);
    let mut t = crate::tela::Tela::nova();
    let (mut j, mut l) = partida(24, 1, 0.);
    j.f.amigo=40;
    l.abrir_pista(&j);
    let r = l.pista.soma(0,1) as f32;
    let x = ((r*r+487200.).sqrt()*0.5).round();
    println!("Distância {}", x*2.);
    l.pista.min=(-1300.,-750.); l.pista.max=(1300.,750.);
    l.pista.corpos[0].p=(-x,0.); l.pista.corpos[1].p=(x,0.);
    let mut s = Som::silencioso();
    j.f.max=800; j.f.pv=800; j.f.pm=600;
    j.f.criacao.atributos[1]=600;
    j.f.parceiro="Andromon".into();
    j.f.minutos=600.;
    // Fixar o acerto para comparar os tempos nas duas versões.
    j.regras.golpes[24].acerto = 100;
    l.rivais[0].max=900; l.rivais[0].pv=900;
    l.lados[1].vel=0;
    // Impedir um segundo golpe no ensaio mais curto.
    l.lados[0].espera=0;
    for n in 0..=191 {
        if n>0 {l.tick(&mut j, &mut s);}
        if n==1 {assert_eq!(l.atual,24);}
        if n>=1 {
            l.lados[0].espera=9000;
            l.lados[1].espera=9000;
        }
        println!("q {n}, fase {}, PV {}, PM {}, idade {}, estado {}, inimigo em {:?}",l.fase,l.rivais[0].pv,j.f.pm,l.pista.efeito.idade,l.condicao(1),l.pista.corpos[1].p);
        j.luta = Some(l);
        super::super::desenhar(&mut t,&j,&a,m.obter(i).unwrap());
        t.salvar(&std::path::Path::new(&dst).join(format!("guindaste-{n:03}.png")));
        l=j.luta.take().unwrap();
    }
}

