// Ensaio do executável. Só varia a semente inicial da ficha descartável.
// Não se muda a posição de peixe, o lançamento, a chance de morder ou o prêmio.
pub fn ensaiar(
    j: &mut Jogo,
    m: &Mundo,
    a: &Atores,
    t: &mut Tela,
    s: &mut Som,
    dst: &std::path::Path,
    tipo: usize,
) {
    let passo = |j: &mut Jogo, s: &mut Som, b| {
        j.atualizar(
            Teclas {
                novas: b,
                pressionadas: b,
                ..Default::default()
            },
            1. / 30.,
            s,
            m,
        )
    };
    let foto = |j: &Jogo, t: &mut Tela, nome: &str| {
        j.pc.pesca.as_ref().unwrap().cena(t, j, a, m);
        t.salvar(&dst.join(format!("classico-{nome}.png")))
    };
    let antes = j.f.comida;
    let capturas = j.f.campanha.peixes_pescados;
    let item = dados().peixes[tipo].item;
    let saldo = bolsa::quantidade(&j.f, item);
    let seed = match tipo {
        0 => 5u32,
        3 => 1,
        6 => 8,
        _ => unreachable!(),
    };
    let mut c = serde_json::to_value(&j.f.campanha).unwrap();
    c["sorte"] = seed.into();
    j.f.campanha = serde_json::from_value(c).unwrap();
    crate::original::abrir_menu(j);
    passo(j, s, ESQ);
    assert_eq!(j.escolha, 6);
    passo(j, s, OK);
    assert!(j.pc.pesca.is_some());
    if tipo == 6 {
        foto(j, t, "escolha-isca")
    }
    passo(j, s, OK);
    passo(j, s, OK);
    for _ in 0..14 {
        passo(j, s, 0)
    }
    if tipo == 6 {
        foto(j, t, "lancamento")
    }
    passo(j, s, OK);
    let mut pronto = false;
    for _ in 0..1200 {
        passo(j, s, 0);
        let p = j.pc.pesca.as_ref().unwrap();
        if p.fase == Fisgar {
            pronto = p.cardume[p.indice].tipo == tipo;
            break;
        }
    }
    assert!(pronto, "Sem peixe {tipo} com semente {seed}");
    assert_eq!(j.f.comida, antes - 1);
    if tipo == 6 {
        foto(j, t, "fisgada")
    }
    passo(j, s, OK);
    for i in 0..1200 {
        let Some(p) = &j.pc.pesca else { break };
        assert_eq!(p.fase, Recolher);
        if i == 20 && tipo == 6 {
            foto(j, t, "tensao")
        }
        let b = if p.tensao < p.limite / 4 && !p.puxando {
            OK
        } else {
            0
        };
        passo(j, s, b);
    }
    assert!(j.pc.pesca.is_none(), "linha presa {tipo}");
    assert_eq!(
        j.f.campanha.peixes_pescados,
        capturas.saturating_add(u32::from(tipo != 6))
    );
    if tipo == 6 {
        assert_eq!(
            j.pc.lago,
            crate::campanha::EventoLago::Guardiao,
            "{}",
            j.fala
        );
    } else {
        assert_eq!(bolsa::quantidade(&j.f, item), saldo + 1, "{}", j.fala);
    }
    assert_eq!(j.f.comida, antes - 1);
    std::fs::write(
        dst.join(format!("pesca-{tipo}.txt")),
        format!("Semente {seed}. Primeiro peixe fisgado do tipo {tipo}. Uma carne consumida."),
    )
    .unwrap();
}

#[cfg(test)]
mod testes {
    use super::*;
    fn jogo(mapa: usize, hora: u32, vara: usize) -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.minutos = (hora * 60) as f32;
        j.f.comida = 3;
        j.f.bolsa = bolsa::vazia();
        j.f.campanha =
            serde_json::from_value(serde_json::json!({"flags":[45+vara],"sorte":8})).unwrap();
        j.pc.posicao = Some((mapa, (0., 0.)));
        iniciar(&mut j);
        j
    }
    // Último trecho da linha, usando os peixes do cardume da margem.
    fn recolher(j: &mut Jogo, tipo: usize) {
        let p = j.pc.pesca.as_mut().unwrap();
        p.indice = p.cardume.iter().position(|x| x.tipo == tipo).unwrap();
        p.alvo = p.lago.origem();
        p.pausa = 20;
        p.entrar(Recolher, 0);
        let mut s = Som::silencioso();
        // Um frame de três ciclos não deve creditar a mesma captura de novo.
        atualizar(j, Teclas::default(), 0.1, &mut s);
        assert!(j.pc.pesca.is_none());
        atualizar(j, Teclas::default(), 0.1, &mut s);
    }

    #[test]
    fn capturas_comuns_acumulam_nas_duas_margens_sem_duplicar() {
        let mut j = jogo(6, 10, 0);
        j.f.campanha.peixes_pescados = 98;
        for (i, mapa) in [6, 8, 6, 8, 6, 8].into_iter().enumerate() {
            j.pc.posicao = Some((mapa, (0., 0.)));
            iniciar(&mut j);
            recolher(&mut j, i);
            assert_eq!(bolsa::quantidade(&j.f, dados().peixes[i].item), 1);
            assert_eq!(j.f.campanha.peixes_pescados, 99 + i as u32);
        }
    }

    #[test]
    fn peixe_conta_mesmo_sem_espaco_ou_com_pilha_no_limite() {
        for pilha in [false, true] {
            let mut j = jogo(8, 12, 1);
            let item = dados().peixes[0].item;
            if pilha {
                assert!(bolsa::receber(&mut j.f, item, 99));
            } else {
                // Uma posição já está reservada à carne.
                for i in 0..(j.f.campanha.espacos_mochila() - 1) {
                    assert!(bolsa::receber(&mut j.f, i as u8, 1));
                }
            }
            assert!(!bolsa::cabe_uma(&j.f, item));
            j.f.campanha.peixes_pescados = 99;
            recolher(&mut j, 0);
            assert_eq!(j.f.campanha.peixes_pescados, 100);
            assert_eq!(bolsa::quantidade(&j.f, item), if pilha { 99 } else { 0 });
            assert!(j.fala.contains("Mochila cheia"));
        }
    }

    #[test]
    fn seadramon_e_cancelamento_nao_contam() {
        let mut j = jogo(6, 8, 0);
        j.f.campanha.peixes_pescados = 99;
        let mut s = Som::silencioso();
        atualizar(
            &mut j,
            Teclas {
                novas: VOLTAR,
                ..Default::default()
            },
            0.1,
            &mut s,
        );
        assert_eq!(j.f.campanha.peixes_pescados, 99);
        iniciar(&mut j);
        recolher(&mut j, 6);
        assert_eq!(j.pc.lago, crate::campanha::EventoLago::Guardiao);
        assert_eq!(j.f.campanha.peixes_pescados, 99);
    }

    #[test]
    fn cartao_antigo_com_peixes_na_bolsa_inicia_em_zero_e_persiste() {
        let mut j = jogo(6, 12, 1);
        let item = dados().peixes[1].item;
        assert!(bolsa::receber(&mut j.f, item, 6));
        let mut antiga = serde_json::to_value(&j.f).unwrap();
        antiga["campanha"]
            .as_object_mut()
            .unwrap()
            .remove("peixes_pescados");
        j.f = serde_json::from_value(antiga).unwrap();
        assert_eq!(j.f.campanha.peixes_pescados, 0);
        assert_eq!(bolsa::quantidade(&j.f, item), 6);
        recolher(&mut j, 1);
        assert!(bolsa::mudar(&mut j.f, item, -7));
        let bytes = serde_json::to_vec(&j.f).unwrap();
        j.f = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(bolsa::quantidade(&j.f, item), 0);
        assert_eq!(j.f.campanha.peixes_pescados, 1);
        assert_eq!(j.f.campanha.vara(), Some(1));
        iniciar(&mut j);
        recolher(&mut j, 2);
        assert_eq!(j.f.campanha.peixes_pescados, 2);
    }

    #[test]
    fn arremessos_na_agua_com_as_duas_varas() {
        for l in &dados().mapas {
            for vara in 0..2 {
                let j = jogo(l.id, 12, vara);
                let mut p = j.pc.pesca.unwrap();
                let (w, h) = if l.id == 6 { (1280, 256) } else { (768, 640) };
                let s = crate::paisagem::Surface {
                    w: w * 4,
                    h: h * 4,
                    terreno: false,
                    pixels: vec![],
                    altura: vec![],
                };
                p.fase = Forca;
                for a in -113..=113 {
                    for carga in 0..=15 {
                        p.alvo = l.alvo(a as f32 * 0.01, carga, vara);
                        assert!(l.agua(p.alvo), "{} {vara} {a} {carga} {:?}", l.id, p.alvo);
                        let (x, y) = p.camera(&s).tela(l.projetar(p.alvo));
                        assert!(
                            (24.0..1256.).contains(&x) && (60.0..720.).contains(&y),
                            "{} {vara} {a} {carga} {x} {y}",
                            l.id
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn cardume_completo_e_horas_do_guardiao() {
        for id in [6, 8] {
            for hora in [7, 8, 9, 16, 17, 18] {
                let mut p = jogo(id, hora, 0).pc.pesca.unwrap();
                let q = usize::from(id == 6 && matches!(hora, 8 | 17));
                for _ in 0..1500 {
                    p.mover()
                }
                assert_eq!(p.cardume.len(), 32 + q);
                assert_eq!(p.cardume.iter().filter(|x| x.tipo == 6).count(), q);
                for i in 0..6 {
                    assert!(p.quantos[i] > 0);
                    assert_eq!(
                        p.cardume.iter().filter(|x| x.tipo == i).count(),
                        p.quantos[i] as usize
                    )
                }
            }
        }
    }
    #[test]
    fn anzol_vazio_nao_da_premio_sem_recolher() {
        let mut j = jogo(8, 8, 1);
        let mut s = Som::silencioso();
        let mut p = j.pc.pesca.take().unwrap();
        p.entrar(Fisgar, 1);
        let destino = p.alvo;
        for _ in 0..2400 {
            assert!(!p.tick(&mut j, Teclas::default(), &mut s));
        }
        assert_eq!(p.fase, Vazio);
        assert_eq!(p.alvo, destino);
        assert_eq!(p.tempo, 0);
        let mut saiu = false;
        for _ in 0..200 {
            if p.tick(
                &mut j,
                Teclas {
                    pressionadas: OK,
                    ..Default::default()
                },
                &mut s,
            ) {
                saiu = true;
                break;
            }
        }
        assert!(saiu);
        assert_ne!(p.alvo, destino);
        assert_eq!(j.f.campanha.peixes_pescados, 0)
    }
    #[test]
    fn tensao_e_folga_fazem_perder_o_peixe() {
        for segurar in [true, false] {
            let mut j = jogo(6, 8, 1);
            let mut s = Som::silencioso();
            let mut p = j.pc.pesca.take().unwrap();
            p.indice = p.cardume.len() - 1;
            p.entrar(Recolher, 0);
            p.pausa = 20;
            p.puxando = segurar;
            p.tensao = if segurar { p.limite - 1 } else { 1 - p.limite };
            for _ in 0..10 {
                if p.puxar(&mut j, segurar, &mut s) {
                    break;
                }
            }
            assert!(j
                .fala
                .contains(if segurar { "arrebentou" } else { "frouxa" }));
            assert!(!j.f.campanha.recrutou(10));
            assert_eq!(j.f.campanha.peixes_pescados, 0)
        }
    }
}

#[cfg(test)]
#[test]
fn cem_capturas_com_controles() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let mut j = Jogo::novo(&dir, Default::default());
    let m = Mundo::novo(&dir);
    let a = Atores::carregar(&dir);
    let mut t = Tela::nova();
    let mut s = Som::silencioso();
    let tmp = std::env::temp_dir().join(format!("dw-cem-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let dst = tmp.as_path();
    crate::original::Fluxo::iniciar(&mut j);
    j.f.original = true;
    j.f.amigo = 3;
    j.f.comida = 99;
    j.f.bolsa = bolsa::vazia();
    j.f.minutos = 600.;
    j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[45]})).unwrap();
    j.preparar(true);
    j.pc.tela = crate::original::Pagina::Fora;
    j.pc.posicao = Some((6, (730., 142.)));
    j.modo = Modo::Atlas;
    j.veio = Modo::Campo;
    for i in 1..=100 {
        if i == 99 {
            assert!(bolsa::receber(&mut j.f, 38, 2));
        }
        ensaiar(
            &mut j,
            &m,
            &a,
            &mut t,
            &mut s,
            dst,
            if i % 2 == 0 { 0 } else { 3 },
        );
        assert_eq!(j.f.campanha.peixes_pescados, i);
        j.atualizar(
            Teclas {
                novas: OK,
                pressionadas: OK,
                ..Default::default()
            },
            1. / 30.,
            &mut s,
            &m,
        );
        assert_eq!(j.modo, Modo::Atlas);
        j.atualizar(Default::default(), 1. / 30., &mut s, &m);
        assert_eq!(j.f.campanha.flag(373), i == 100, "captura {i}");
        if i == 99 {
            let bytes = serde_json::to_vec(&j.f).unwrap();
            j.f = serde_json::from_slice(&bytes).unwrap();
        }
    }
    assert!(j.f.campanha.medalhas().any(|(i, _)| i == 9));
    assert_eq!(j.f.medalhas_de_campo(), 0);
    j.f.minutos = 480.;
    ensaiar(&mut j, &m, &a, &mut t, &mut s, dst, 6);
    assert_eq!(j.f.campanha.peixes_pescados, 100);
    for nome in [
        "classico-escolha-isca.png",
        "classico-lancamento.png",
        "classico-fisgada.png",
        "classico-tensao.png",
        "pesca-0.txt",
        "pesca-3.txt",
        "pesca-6.txt",
    ] {
        std::fs::remove_file(tmp.join(nome)).unwrap();
    }
    std::fs::remove_dir(tmp).unwrap();
}
