#[cfg(test)]
mod testes_arena {
    use super::*;

    fn elenco(ids: &[u32]) -> Campanha {
        let mut c = Campanha::default();
        c.sorte = 98323;
        for &id in ids {
            c.marcar(200 + id as u16);
        }
        c
    }

    #[test]
    fn tabelas_da_cidade_nao_misturam_a_copa_dos_besouros() {
        let a = agenda();
        assert_eq!(a.calendario.len(), 30);
        assert_eq!(a.copas.len(), 22);
        assert_eq!(a.fichas.len(), 102);
        assert_eq!(a.calendario[0].as_slice(), &[0, 1, 2, 3, 18]);
        assert_eq!(a.calendario[6].as_slice(), &[0, 1, 2, 3, 4, 8]);
        assert!(a.calendario[29].is_empty());
        let mut dias = [0usize; 22];
        for dia in &a.calendario {
            assert!(dia.len() <= 6);
            for (n, &id) in dia.iter().enumerate() {
                assert!(!dia[..n].contains(&id));
                dias[id] += 1;
            }
        }
        assert_eq!(dias.iter().sum::<usize>(), 116);
        assert_eq!(dias[5], 0);
        assert_eq!(dias[4], 4);
        let mut fichas = std::collections::BTreeSet::new();
        let mut entradas = 0;
        for (id, copa) in a.copas.iter().enumerate() {
            assert_eq!(copa.id, id);
            assert_eq!(dias[id] == 0, id == 5);
            assert_eq!(copa.base == 0, id == 5);
            assert_eq!(copa.participantes.is_empty(), id == 5);
            assert!(!copa.nome.is_empty() && copa.letra.len() == 1);
            for &especie in &copa.participantes {
                entradas += 1;
                fichas.insert(especie);
                let f = ficha_copa(Some(id), especie);
                assert_eq!(f.id, especie);
                assert_eq!(
                    (f.multi, f.divisor),
                    match f.nivel {
                        3 => (1, 1),
                        4 => (2, 1),
                        5 => (25, 10),
                        _ => panic!("Nível desconhecido em {especie}"),
                    }
                );
                assert!(!f.golpes.is_empty() && f.golpes.iter().all(|&g| g < 58));
                assert!(matches!(f.finalizador, 58..=112 | 255));
            }
        }
        assert_eq!(entradas, 490);
        assert_eq!(fichas.len(), 102);
        assert_eq!(ficha_copa(Some(1), 68).golpes.as_slice(), &[46, 47, 40]);
        assert_eq!(ficha_copa(Some(1), 68).finalizador, 255);
        assert_eq!(ficha_copa(None, 19).base, 350);
    }

    #[test]
    fn inscricao_exige_elenco_adequado_e_qualificacao_do_parceiro() {
        let copas = &agenda().copas;
        let ausentes = Campanha::default();
        assert!(copas[0].aberta(&ausentes));
        assert!(copas[0].aceita(12) && copas[0].penalizados.contains(&12));
        assert!(!copas[0].aceita(2));
        assert!(copas[6].aceita(3) && !copas[6].aceita(17));
        assert!(copas[17].aceita(39) && !copas[17].aceita(32));
        for (i, n) in [(1, 8), (2, 24), (6, 8)] {
            let copa = &copas[i];
            assert!(!copa.aberta(&elenco(&copa.participantes[..n - 1])));
            assert!(copa.aberta(&elenco(&copa.participantes[..n])));
        }
        // Grau A exige oito concorrentes e quatro Ultimate do evento 11.
        let mut c = elenco(&[5, 6, 7, 12, 13, 14, 19, 20]);
        assert!(!copas[3].aberta(&c));
        c.marcar(226);
        assert!(copas[3].aberta(&c));
        let mut c = elenco(&copas[4].participantes[..8]);
        assert!(!copas[4].aberta(&c));
        c.marcar(18);
        assert!(copas[4].aberta(&c));
        // Nature Cup pede oito no total e quatro da primeira faixa (até 60).
        let mut c = elenco(&[19, 25, 32, 74, 77, 86, 91, 93]);
        assert!(!copas[15].aberta(&c));
        c.marcar(246);
        assert!(copas[15].aberta(&c));
        // Filth Cup baixa esses mínimos para três e dois, respectivamente.
        assert!(!copas[17].aberta(&elenco(&[11, 73, 87])));
        assert!(copas[17].aberta(&elenco(&[11, 39, 87])));
    }

    fn conferir_chave(c: &mut Campanha, mut chave: Chave, parceiro: u32, vitorias: usize) {
        let vaga = chave.vaga;
        assert_eq!(chave.fases[0][vaga], parceiro);
        for k in 0..3 {
            let pos = vaga >> k;
            assert_eq!(chave.rodada, k);
            assert_eq!(chave.fases[k][pos], parceiro);
            assert_eq!(chave.rival(), chave.fases[k][pos ^ 1]);
            let ganhou = k < vitorias;
            chave.avancar(c, ganhou);
            assert_eq!(
                chave.vencedores[k][pos / 2],
                if ganhou { pos } else { pos ^ 1 }
            );
            if !ganhou {
                break;
            }
        }
        assert_eq!((chave.rodada, chave.vitorias), (3, vitorias));
        // Após a eliminação do jogador as duplas restantes também são resolvidas.
        for k in 0..3 {
            for i in 0..(4 >> k) {
                let origem = chave.vencedores[k][i];
                assert_eq!(origem / 2, i);
                assert_eq!(chave.fases[k + 1][i], chave.fases[k][origem]);
            }
        }
    }

    #[test]
    fn todas_as_copas_agendadas_fecham_as_tres_rodadas() {
        let a = agenda();
        let mut c = elenco(&(0..112).collect::<Vec<_>>());
        c.marcar(18);
        for copa in &a.copas {
            if copa.id == 5 {
                continue;
            }
            assert!(copa.aberta(&c), "Copa {}", copa.id);
            for &parceiro in &copa.permitidos {
                assert!(copa.aceita(parceiro));
                for vitorias in 0..=3 {
                    let chave = copa.chave(&mut c, parceiro).expect("Chave ausente");
                    assert_eq!(chave.cidade, Some(copa.id));
                    for (i, &id) in chave.fases[0].iter().enumerate() {
                        if i != chave.vaga {
                            assert!(!matches!(id, 63..=65));
                            assert!(copa.participantes.iter().any(|&original| {
                                let final_ = match original {
                                    63 => 48,
                                    64 => 54,
                                    65 => 42,
                                    n => n,
                                };
                                final_ == id
                            }));
                        }
                    }
                    conferir_chave(&mut c, chave, parceiro, vitorias);
                }
            }
        }
    }

    #[test]
    fn grau_d_resolve_espelhos_por_vaga_e_so_repete_com_elenco_curto() {
        let d = &agenda().copas[0];
        assert!(d.chave(&mut Campanha::default(), 3).is_none());
        let ids = [3, 4, 17, 18, 31, 32, 45, 46];
        for n in 1..=8 {
            let mut c = elenco(&ids[..n]);
            for vitorias in 0..=3 {
                let chave = d.chave(&mut c, 3).unwrap();
                let mut rivais = chave.fases[0].to_vec();
                rivais.remove(chave.vaga);
                rivais.sort_unstable();
                rivais.dedup();
                let esperados = if n == 8 { &ids[1..] } else { &ids[..n] };
                assert_eq!(rivais.as_slice(), esperados);
                conferir_chave(&mut c, chave, 3, vitorias);
            }
        }
    }

    #[test]
    fn sorteio_de_variantes_aplica_trocas_so_aos_adversarios() {
        let versao_zero = &agenda().copas[10];
        let mut c = elenco(&[57, 58, 59, 60, 61, 63, 64, 65]);
        let chave = versao_zero.chave(&mut c, 63).unwrap();
        let mut grupo = chave.fases[0];
        assert_eq!(grupo[chave.vaga], 63);
        grupo.sort_unstable();
        assert_eq!(grupo, [42, 54, 57, 58, 59, 60, 61, 63]);
        let mut grupo = versao_zero.chave(&mut c, 57).unwrap().fases[0];
        grupo.sort_unstable();
        assert_eq!(grupo, [42, 48, 54, 57, 58, 59, 60, 61]);
    }

    #[test]
    fn premios_das_quatro_colocacoes_e_sorteio_do_grau_s() {
        let itens = [
            7, 40, 11, 80, 99, 255, 77, 95, 74, 75, 111, 72, 79, 86, 92, 89, 101, 98, 71, 81, 76,
            78,
        ];
        for id in (0..22).filter(|&id| id != 5) {
            for vitorias in 0..=3 {
                let mut c = elenco(&[]);
                let (bits, item) = premio_cidade(&mut c, id, vitorias);
                let (valor, objeto, lote) = match vitorias {
                    3 => {
                        let valor = match id {
                            0..=4 => 2000 * (id as i32 + 1),
                            11..=17 => 8000,
                            _ => 5000,
                        };
                        (valor, itens[id], if id == 1 { 3 } else { 1 })
                    }
                    2 => match id {
                        0 => (500, 39, 2),
                        1 => (1000, 40, 1),
                        2 => (2000, 6, 1),
                        3 => (3000, 11, 1),
                        4 => (4000, 12, 1),
                        6..=10 => (2000, 3, 1),
                        11..=17 => (3000, 9, 1),
                        _ => (2000, 18, 1),
                    },
                    _ => (0, 39, 1),
                };
                assert_eq!(bits, valor, "Evento {id}, vitórias {vitorias}");
                assert_eq!(c.lote_arena, Some(lote));
                if id == 4 && vitorias == 3 {
                    assert!(matches!(item, 99 | 100 | 102));
                } else {
                    assert_eq!(item, objeto);
                }
                assert_eq!(c.flags.contains(&(15 + id as u16)), vitorias == 3);
            }
        }
        let mut sorteados = std::collections::BTreeSet::new();
        let mut c = elenco(&[]);
        c.nivel = 10;
        for _ in 0..64 {
            sorteados.insert(premio_cidade(&mut c, 4, 3).1);
        }
        assert_eq!(sorteados.into_iter().collect::<Vec<_>>(), [99, 100, 102]);
        assert_eq!(c.nivel, 10);
        assert_eq!(c.flags.iter().filter(|&&f| f == 19).count(), 1);
    }

    #[test]
    fn calendario_vira_o_ano_e_lote_so_entra_inteiro() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 3;
        j.f.campanha = elenco(&[3]);
        j.f.dia = 30;
        j.f.minutos = 1000.;
        assert!(eventos_dia(&j, 0).is_empty());
        assert_eq!(eventos_dia(&j, 1), [0]);
        let copa = &agenda().copas[0];
        assert!(motivo(&j, 1, copa).is_none());
        assert!(motivo(&j, 2, copa).is_some());
        j.f.dia = 31;
        j.f.minutos = 600.;
        assert!(motivo(&j, 0, copa).is_none());
        j.f.minutos = 601.;
        assert!(motivo(&j, 0, copa).is_some());

        j.f.comida = 0;
        j.f.bolsa = bolsa::vazia();
        j.f.ordem_itens.clear();
        assert!(bolsa::receber(&mut j.f, 40, 97));
        let (_, item) = premio_cidade(&mut j.f.campanha, 1, 3);
        assert_eq!(item, 40);
        j.f.campanha.premio_copa = Some(item);
        entregar(&mut j);
        assert_eq!(bolsa::quantidade(&j.f, item), 97);
        assert_eq!(j.f.campanha.premio_copa, Some(item));
        assert_eq!(j.f.campanha.lote_arena, Some(3));
        let memoria = serde_json::to_vec(&j.f.campanha).unwrap();
        j.f.campanha = serde_json::from_slice(&memoria).unwrap();
        assert!(bolsa::mudar(&mut j.f, item, -1));
        entregar(&mut j);
        assert!(j.f.campanha.premio_copa.is_none() && j.f.campanha.lote_arena.is_none());
        assert_eq!(bolsa::quantidade(&j.f, item), 99);
        assert!(bolsa::mudar(&mut j.f, item, -3));
        entregar(&mut j);
        assert_eq!(bolsa::quantidade(&j.f, item), 96);
    }

    #[test]
    fn medalhas_do_evento_204_51_exigem_a_serie_completa_uma_vez() {
        for (primeira, ultima, medalha) in
            [(15, 19, 364), (21, 25, 365), (26, 32, 366), (33, 36, 367)]
        {
            for ausente in primeira..=ultima {
                let mut c = elenco(&[]);
                for flag in primeira..=ultima {
                    if flag != ausente {
                        c.marcar(flag);
                    }
                }
                medalhas(&mut c);
                assert!(!c.flags.contains(&medalha));
                c.marcar(ausente);
                medalhas(&mut c);
                medalhas(&mut c);
                assert!(c.flags.contains(&medalha));
                assert_eq!(c.medalhas().count(), 1);
                assert_eq!(c.falas.len(), 1);
            }
        }
        // No DG.SCN 204/51 o predicado 529 compara o atributo 17,
        // títulos de torneio, distinto do total de duelos vencidos.
        let mut c = elenco(&[]);
        c.torneios = [99, 100, 397];
        medalhas(&mut c);
        assert!(!c.flags.contains(&368));
        c.torneios[0] += 1;
        medalhas(&mut c);
        medalhas(&mut c);
        assert!(c.flags.contains(&368));
        assert_eq!(c.falas.len(), 1);
    }
}
