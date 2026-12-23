#[cfg(test)]
mod testes_agenda {
    use super::*;
    use crate::combate;

    fn jogo() -> Jogo {
        let dir = std::path::Path::new("recursos");
        let mut j = Jogo::novo(dir, Default::default());
        j.f.original = true;
        j.f.amigo = 5;
        j.f.campanha.sorte = 123;
        j.f.campanha.marcar(91);
        j.f.campanha.marcar(203);
        j.f.campanha.marcar(205);
        j.f.dia = 1;
        j.f.minutos = 590.;
        j.preparar(true);
        j
    }
    fn tecla(j: &mut Jogo, s: &mut Som, k: u32) {
        let teclas = Teclas {
            novas: k,
            pressionadas: k,
            ..Default::default()
        };
        if j.luta.is_some() {
            combate::atualizar(j, teclas, 1. / 30., s)
        } else {
            atualizar(j, teclas, s)
        }
    }
    fn elenco(c: &mut Campanha) {
        for i in 203..=258 {
            if !matches!(i, 215 | 216 | 229 | 230 | 243 | 244) {
                c.marcar(i);
            }
        }
        c.marcar(18);
    }
    fn campo(c: &mut Campanha) {
        // Um encontro real de cada espécie, com área e origem de grupos.json.
        for (a, id, p) in [
            (13, 67, (267.748, 338.432)),
            (22, 69, (393.931, 136.577)),
            (0, 74, (119.551, 165.215)),
            (149, 76, (320.117, 235.812)),
            (70, 82, (226.901, 146.401)),
            (0, 83, (119.551, 165.215)),
        ] {
            c.vitoria_arena(a, id, p, 9);
        }
    }
    #[test]
    fn selvagens_abrem_cinco_copas_sem_dar_prosperidade() {
        let mut c = Campanha::default();
        elenco(&mut c);
        let faltam = |c: &Campanha| {
            agenda()
                .copas
                .iter()
                .filter(|p| p.id != 5 && !p.aberta(c))
                .map(|p| p.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(faltam(&c), [10, 11, 13, 15, 16]);
        let saldo = c.prosperidade();
        c.vitoria_arena(155, 92, (0., 0.), 10);
        assert!(!c.flags.contains(&292));
        campo(&mut c);
        campo(&mut c);
        assert_eq!(saldo, c.prosperidade());
        assert!(faltam(&c).is_empty());
        assert_eq!(c.flags.iter().filter(|&&id| id == 269).count(), 1);
        let mut n = Campanha::default();
        n.vitoria_arena(80, 88, (351.249, 494.467), 19);
        assert!(n.flags.contains(&267) && !n.flags.contains(&288));
        n.vitoria_arena(80, 88, (351.249, 494.467), 7);
        assert!(n.flags.contains(&288));
    }
    #[test]
    fn todas_as_datas_com_inscricao_lutas_e_retorno() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        let mut rodadas = 0;
        let mut torneios = 0;
        let mut titulos = 0;
        let mut tipos = std::collections::BTreeSet::new();
        for (dia, eventos) in agenda().calendario.iter().enumerate() {
            for (index, &id) in eventos.iter().enumerate() {
                j.f.campanha = Campanha::default();
                let c = &mut j.f.campanha;
                c.sorte = 1540 + torneios;
                c.marcar(91);
                elenco(c);
                campo(c);
                if dia % 2 == 1 {
                    c.marcar(50);
                }
                let copa = &agenda().copas[id];
                j.f.amigo = copa.permitidos[0];
                j.f.dia = dia as u32 + 1;
                j.f.minutos = 600.;
                j.f.comida = 0;
                j.f.bolsa = bolsa::vazia();
                j.f.ordem_itens.clear();
                j.f.dinheiro = 0;
                j.preparar(true);
                j.f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
                j.f.max = 9999;
                j.f.pv = 9999;
                j.f.pm = 9999;
                for i in 0..58 {
                    j.f.aprender(i);
                }
                let ataques = combate::aprendidos(&j);
                let forte = ataques.iter().max_by_key(|a| a.2).unwrap();
                j.f.equipados = vec![forte.0];
                assert_eq!(eventos_dia(&j, 0), *eventos);
                cidade(&mut j, 81);
                tecla(&mut j, &mut s, OK);
                for _ in 0..index {
                    tecla(&mut j, &mut s, BAIXO);
                }
                tecla(&mut j, &mut s, OK);
                tecla(&mut j, &mut s, OK);
                assert_eq!(j.f.campanha.inscricao.unwrap().cidade, Some(id));
                cidade(&mut j, 54);
                assert_eq!(titulo(&j), nomedacopa(id));
                let mut v = 0;
                while matches!(j.pc.copa, Some(Chaves(_))) {
                    assert!(v < 3);
                    for k in [OK, DIR, OK] {
                        tecla(&mut j, &mut s, k);
                    }
                    for f in 0..3200 {
                        if j.luta.as_ref().unwrap().fase >= 3 {
                            break;
                        }
                        tecla(&mut j, &mut s, if f % 2 == 0 { ESPECIAL } else { EXTRA });
                    }
                    let fase = j.luta.as_ref().unwrap().fase;
                    assert!(matches!(fase, 3 | 4), "torneio {id} dia {dia}");
                    if fase == 3 {
                        v += 1;
                    }
                    tecla(&mut j, &mut s, OK);
                    rodadas += 1;
                }
                let Some(Podio(ref chave, bits, item)) = j.pc.copa else {
                    panic!("Pódio {id}")
                };
                let esperado = match v {
                    3 => premios()[id].campeao,
                    2 => premios()[id].vice,
                    _ => premios()[id].outros,
                };
                assert_eq!(chave.vitorias, v);
                assert_eq!(j.f.dinheiro, bits);
                assert_eq!(bits, esperado[0]);
                assert_eq!(j.f.minutos, 960.);
                tecla(&mut j, &mut s, OK);
                assert_eq!(bolsa::quantidade(&j.f, item), esperado[2]);
                assert_eq!(
                    j.f.campanha.embarque,
                    Some((if dia % 2 == 1 { 223 } else { 208 }, 3))
                );
                assert!(j.f.campanha.inscricao.is_none());
                assert!(j.pc.copa.is_none());
                torneios += 1;
                tipos.insert(id);
                if v == 3 {
                    titulos += 1;
                }
            }
        }
        println!(
            "Arena: {torneios} torneios de {} modalidades, {rodadas} lutas e {titulos} títulos.",
            tipos.len()
        );
        assert_eq!((torneios, tipos.len()), (116, 21));
    }
    #[test]
    fn balcao_do_bar_e_consulta_dos_dois_saloes() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        for a in [208, 223] {
            let mut ns = vec![];
            povoar(a, &mut ns);
            povoar(a, &mut ns);
            assert_eq!(ns.len(), if a == 223 { 3 } else { 1 });
            assert!(ns.iter().all(|n| !n.combate));
        }
        cidade(&mut j, 83);
        assert!(j.f.campanha.flags.contains(&93));
        assert_eq!(j.f.campanha.falas.len(), 2);
        j.f.campanha.falas.clear();
        cidade(&mut j, 83);
        assert_eq!(j.f.campanha.falas.len(), 5);
        j.f.campanha.falas.clear();
        cidade(&mut j, 84);
        assert_eq!(j.f.campanha.falas.len(), 2);
        j.f.campanha.falas.clear();
        cidade(&mut j, 82);
        for i in [1, 2, 0] {
            tecla(&mut j, &mut s, BAIXO);
            assert!(matches!(j.pc.copa,Some(Cidade(PaginaArena::Informacoes(n)))if n==i));
        }
        tecla(&mut j, &mut s, VOLTAR);
        assert_eq!(j.modo, Modo::Atlas);
    }
    #[test]
    fn cancelar_remarcar_valer_horario_e_impedir_dupla_inscricao() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        j.f.dia = 30;
        j.f.minutos = 1250.;
        for _ in 0..2 {
            cidade(&mut j, 81);
            for k in [OK, DIR, OK, OK] {
                tecla(&mut j, &mut s, k);
            }
            assert_eq!(j.f.campanha.inscricao.unwrap().dia, 31);
            cidade(&mut j, 54);
            assert!(j.fala.contains("amanhã"));
            atender(&mut j, 81);
            assert!(j.fala.contains("Greymon"));
            cidade(&mut j, 81);
            for k in [BAIXO, OK] {
                tecla(&mut j, &mut s, k);
            }
            assert!(j.f.campanha.inscricao.is_none());
        }
        cidade(&mut j, 81);
        for k in [OK, DIR, OK, OK] {
            tecla(&mut j, &mut s, k);
        }
        j.f.dia = 31;
        j.f.minutos = 599.;
        cidade(&mut j, 54);
        assert!(j.pc.copa.is_none());
        j.f.minutos = 1380.;
        cidade(&mut j, 54);
        assert!(matches!(j.pc.copa, Some(Chaves(_))));
        j.pc.copa = None;
        j.f.minutos = 1381.;
        cidade(&mut j, 54);
        assert!(j.pc.copa.is_none() && j.f.campanha.inscricao.is_none());
    }
}
