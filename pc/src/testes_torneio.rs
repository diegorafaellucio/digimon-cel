#[cfg(test)]
mod testes {
    use super::*;

    // Somente os dados distribuídos no PC. O caminho do cartão fica vazio e
    // as retomadas de campanha abaixo fazem a ida e volta do JSON em memória.
    fn jogo() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 32;
        j.f.dia = 21;
        j.f.minutos = 540.;
        j.f.dinheiro = 0;
        j.f.bolsa = bolsa::vazia();
        j.f.comida = 0;
        j.f.ordem_itens.clear();
        j.f.campanha.sorte = 1977;
        j.preparar(true);
        j.modo = Modo::Atlas;
        j
    }

    fn tecla(j: &mut Jogo, s: &mut Som, tecla: u32) {
        let k = Teclas {
            novas: tecla,
            pressionadas: tecla,
            ..Default::default()
        };
        atualizar(j, k, s);
    }

    fn retomar(j: &mut Jogo) {
        let bytes = serde_json::to_vec(&j.f.campanha).unwrap();
        j.f.campanha = serde_json::from_slice(&bytes).unwrap();
    }

    fn inscrever(j: &mut Jogo, s: &mut Som) {
        atender(j, 81);
        assert!(matches!(j.pc.copa, Some(Balcao(Pergunta::Explicar, 0))));
        tecla(j, s, OK);
        assert!(matches!(j.pc.copa, Some(Balcao(Pergunta::Regras, 0))));
        tecla(j, s, OK);
        assert!(j.pc.copa.is_none());
        let c = &j.f.campanha;
        assert_eq!(c.inscricao.unwrap().parceiro, j.f.amigo);
        assert!((37..=39).all(|n| c.flags.contains(&n)));
    }

    fn entrar(j: &mut Jogo, s: &mut Som) {
        inscrever(j, s);
        j.f.dia = j.f.campanha.inscricao.unwrap().dia;
        j.f.minutos = 600.;
        atender(j, 51);
        assert!(matches!(j.pc.copa, Some(Chaves(_))));
    }

    // O controlador inicia um duelo real. Apenas o vencedor é injetado,
    // sem depender de tempo de renderização ou da IA de combate.
    fn etapa(j: &mut Jogo, s: &mut Som, venceu: bool) {
        let Some(Chaves(c)) = &j.pc.copa else {
            panic!("Faltou a chave da próxima rodada");
        };
        let esperado = c.rival();
        tecla(j, s, OK);
        let d = j.luta.take().unwrap();
        assert!(d.competicao());
        assert_eq!(d.ativo().id, esperado);
        assert!(matches!(j.pc.copa, Some(Disputa(_))));
        resultado(j, venceu);
    }

    #[test]
    fn chave_sem_repeticao_e_vencedores_das_duplas() {
        let mut c = Campanha::default();
        for jogador in [19, 32, 51, 60] {
            let mut vagas = [false; 8];
            for semente in 1..=64 {
                c.sorte = semente;
                let mut chave = Chave::nova(&mut c, jogador);
                let mut participantes = chave.fases[0];
                let vaga = participantes.iter().position(|&id| id == jogador).unwrap();
                vagas[vaga] = true;
                participantes.sort_unstable();
                assert_eq!(participantes, [19, 32, 51, 60, 67, 74, 102, 111]);
                let vitorias = semente as usize % 4;
                let mut adversarios = Vec::new();
                while chave.rodada < 3 {
                    let rival = chave.rival();
                    assert_ne!(rival, jogador);
                    assert!(!adversarios.contains(&rival));
                    adversarios.push(rival);
                    let ganhou = chave.rodada < vitorias;
                    chave.avancar(&mut c, ganhou);
                }
                assert_eq!(chave.vitorias, vitorias);
                assert_eq!(chave.fases[3][0] == jogador, vitorias == 3);
                for k in 0..3 {
                    for i in 0..(4 >> k) {
                        let dupla = &chave.fases[k][2 * i..2 * i + 2];
                        assert!(dupla.contains(&chave.fases[k + 1][i]));
                    }
                }
            }
            assert!(vagas.iter().all(|&saiu| saiu));
        }
    }

    #[test]
    fn sorteios_de_fichas_respeitam_niveis_e_limites_do_disco() {
        let mut j = jogo();
        for candidato in candidatos() {
            j.f.amigo = if candidato.id == 32 { 19 } else { 32 };
            let (min, max, finalizador) = match candidato.id {
                67 | 102 | 111 => (2450, 4550, 255),
                74 | 32 => (2450, 4550, 76),
                19 => (4900, 9100, 93),
                51 => (4900, 9100, 100),
                60 => (6125, 9999, 93),
                _ => panic!("Adversário fora da copa"),
            };
            assert_eq!(candidato.finalizador, finalizador);
            assert!(!candidato.golpes.is_empty());
            for (i, &g) in candidato.golpes.iter().enumerate() {
                assert!(g < 58 && j.regras.custo_copa(g).is_some());
                assert!(!candidato.golpes[..i].contains(&g));
            }
            let mut valores = Vec::new();
            for semente in 1..=64 {
                j.f.campanha.sorte = semente;
                let d = candidato.duelo(&mut j, semente as usize % 3);
                let rival = d.ativo();
                assert_eq!(rival.id, candidato.id);
                assert_eq!(rival.max, rival.pv);
                assert!((min..=max).contains(&rival.pv));
                valores.push(rival.pv);
            }
            assert!(valores.iter().any(|&pv| pv != valores[0]));
        }
    }

    #[test]
    fn inscricao_e_porta_usam_horarios_distintos_no_ano_seguinte() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        for (dia, anual, minuto, aceita) in [
            (20, 20, 1439., false),
            (21, 21, 0., true),
            (21, 21, 1439., true),
            (22, 22, 599., true),
            (22, 22, 600., false),
            (30, 30, 1439., false),
            (31, 1, 0., false),
            (51, 21, 0., true),
            (52, 22, 600., false),
        ] {
            j.f.dia = dia;
            j.f.minutos = minuto;
            assert_eq!(dia_do_ano(&j), anual);
            assert_eq!(aberta(&j), aceita);
        }
        atender(&mut j, 81);
        assert!(j.pc.copa.is_none() && j.f.campanha.inscricao.is_none());
        j.f.minutos = 599.;
        inscrever(&mut j, &mut s);
        retomar(&mut j);
        assert_eq!(j.f.campanha.inscricao.unwrap().dia, 52);
        for (minuto, entra) in [(599., false), (600., true), (1379., true), (1380., false)] {
            j.f.minutos = minuto;
            atender(&mut j, 51);
            assert_eq!(matches!(j.pc.copa, Some(Chaves(_))), entra);
            j.pc.copa = None;
        }
        j.f.minutos = 1381.;
        calendario(&mut j);
        assert!(j.f.campanha.inscricao.is_none());
    }

    #[test]
    fn evolucao_mesmo_para_outro_inseto_cancela_inscricao() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        j.f.amigo = 111;
        atender(&mut j, 81);
        assert!(j.pc.copa.is_none() && j.f.campanha.inscricao.is_none());
        j.f.amigo = 32;
        j.f.campanha.marcar(346);
        inscrever(&mut j, &mut s);
        assert_eq!(j.f.campanha.inscricao.unwrap().dia, 22);
        j.f.amigo = 19;
        calendario(&mut j);
        assert!(j.f.campanha.inscricao.is_none());
        assert!((37..=39).all(|n| !j.f.campanha.flags.contains(&n)));
        assert!(j.f.campanha.flags.contains(&346));
        j.f.dia = 22;
        j.f.minutos = 600.;
        atender(&mut j, 51);
        assert!(j.pc.copa.is_none());
    }

    #[test]
    fn eliminado_recupera_um_quinto_e_recebe_carne_gigante() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        entrar(&mut j, &mut s);
        j.f.max = 933;
        j.f.criacao.atributos[0] = 933;
        j.f.criacao.atributos[1] = 602;
        j.f.pv = 0;
        j.f.pm = 23;
        etapa(&mut j, &mut s, false);
        assert_eq!((j.f.pv, j.f.pm), (186, 143));
        assert_eq!(j.f.minutos, 960.);
        assert_eq!(j.f.dinheiro, 0);
        assert!(matches!(j.pc.copa, Some(Podio(_, 0, 39))));
        assert!(j.f.campanha.inscricao.is_none());
        tecla(&mut j, &mut s, OK);
        assert_eq!(bolsa::quantidade(&j.f, 39), 1);
    }

    #[test]
    fn vice_recebe_dois_mil_e_apenas_um_dos_dois_itens() {
        let mut itens = [false; 2];
        let mut s = Som::silencioso();
        let mut j = jogo();
        for semente in 1..=32 {
            j.f.campanha = Campanha::default();
            j.f.campanha.sorte = semente;
            j.f.bolsa = bolsa::vazia();
            j.f.ordem_itens.clear();
            j.f.dinheiro = 0;
            j.f.dia = 21;
            entrar(&mut j, &mut s);
            etapa(&mut j, &mut s, true);
            etapa(&mut j, &mut s, true);
            etapa(&mut j, &mut s, false);
            let id = j.f.campanha.premio_copa.unwrap();
            assert!(matches!(id, 87 | 88));
            assert_eq!(j.f.campanha.flags.contains(&346), id == 87);
            assert_eq!(j.f.dinheiro, 2000);
            itens[(id - 87) as usize] = true;
            tecla(&mut j, &mut s, OK);
            assert_eq!(bolsa::quantidade(&j.f, id), 1);
            assert_eq!(bolsa::quantidade(&j.f, 87) + bolsa::quantidade(&j.f, 88), 1);
            if itens == [true, true] {
                break;
            }
        }
        assert_eq!(itens, [true, true]);
    }

    #[test]
    fn premiacao_na_virada_do_dia_e_pilha_cheia() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        assert!(bolsa::receber(&mut j.f, 39, 99));
        entrar(&mut j, &mut s);
        j.f.minutos = 1379.;
        etapa(&mut j, &mut s, false);
        assert_eq!((j.f.dia, j.f.minutos), (23, 299.));
        assert_eq!(j.f.campanha.torneios, [0, 1, 0]);
        tecla(&mut j, &mut s, OK);
        assert!(j.pc.copa.is_none());
        assert_eq!(j.f.campanha.premio_copa, Some(39));
        assert_eq!(bolsa::quantidade(&j.f, 39), 99);
        assert!(bolsa::mudar(&mut j.f, 39, -1));
        atender(&mut j, 81);
        assert!(j.f.campanha.premio_copa.is_none());
        assert_eq!(bolsa::quantidade(&j.f, 39), 99);
    }
    #[test]
    fn descarte_exige_confirmacao_e_preserva_o_restante() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        for id in 0..j.f.campanha.espacos_mochila() {
            assert!(bolsa::receber(&mut j.f, id as u8, 2));
        }
        j.f.campanha.premio_copa = Some(112);
        atender(&mut j, 81);
        let id = escolhas(&j)[0];
        tecla(&mut j, &mut s, OK);
        tecla(&mut j, &mut s, OK);
        assert_eq!(bolsa::quantidade(&j.f, id), 2);
        assert!(matches!(j.pc.copa, Some(Descartar(0))));
        for b in [OK, BAIXO, OK] {
            tecla(&mut j, &mut s, b);
        }
        assert_eq!(bolsa::quantidade(&j.f, id), 0);
        assert_eq!(bolsa::quantidade(&j.f, 112), 1);
        assert!(j.f.campanha.premio_copa.is_none());
        for outro in 0..j.f.campanha.espacos_mochila() as u8 {
            if outro != id {
                assert_eq!(bolsa::quantidade(&j.f, outro), 2);
            }
        }
    }
    #[test]
    fn campeao_com_mochila_cheia_retira_uma_vez_sem_exceder_o_teto() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        j.f.dinheiro = 999_875;
        for id in 0..j.f.campanha.espacos_mochila() {
            assert!(bolsa::receber(&mut j.f, id as u8, 1));
        }
        let ordem = j.f.ordem_itens.clone();
        entrar(&mut j, &mut s);
        for _ in 0..3 {
            etapa(&mut j, &mut s, true);
            assert_eq!(j.f.pv, j.f.max);
            assert_eq!(j.f.pm, j.f.criacao.atributos[1]);
        }
        assert_eq!(j.f.dinheiro, 999_999);
        assert!(matches!(j.pc.copa, Some(Podio(_, 124, 112))));
        tecla(&mut j, &mut s, OK);
        assert!(matches!(j.pc.copa, Some(Descartar(_))));
        tecla(&mut j, &mut s, VOLTAR);
        assert!(j.pc.copa.is_none());
        assert_eq!(j.f.ordem_itens, ordem);
        assert_eq!(bolsa::quantidade(&j.f, 112), 0);
        retomar(&mut j);
        assert_eq!(j.f.campanha.premio_copa, Some(112));
        assert!(bolsa::mudar(&mut j.f, 0, -1));
        atender(&mut j, 81);
        assert_eq!(bolsa::quantidade(&j.f, 112), 1);
        assert!(j.f.campanha.premio_copa.is_none());
        retomar(&mut j);
        atender(&mut j, 81);
        assert_eq!(bolsa::quantidade(&j.f, 112), 1);
        assert_eq!(j.f.dinheiro, 999_999);
    }
}
