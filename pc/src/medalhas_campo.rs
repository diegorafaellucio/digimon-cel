//! Medalhas conferidas ao explorar a ilha. O álbum usa as mesmas posições
//! de MEDAL.TMD e o cartão continua guardando apenas as flags de campanha.
use super::Campanha;
use crate::jogo::Ficha;

impl Campanha {
    pub fn medalhas(&self) -> impl Iterator<Item = (usize, &'static str)> {
        [
            (0, "Graus", self.flag(364)),
            (1, "Versões", self.flag(365)),
            (2, "Elementos", self.flag(366)),
            (3, "Espécies", self.flag(367)),
            (4, "100 títulos", self.flag(368)),
            (5, "Técnicas", self.flag(369)),
            (6, "61 Digimons", self.flag(370)),
            (7, "Atributos máx.", self.flag(371)),
            (8, "Curling", self.flag(372)),
            (9, "100 peixes", self.flag(373)),
            (10, "Final", self.medalha_final()),
            (11, "Cidade próspera", self.flag(375)),
            (12, "66 cartas", self.flag(376)),
            (13, "999.999 Bits", self.flag(377)),
            (14, "10 anos", self.flag(378)),
        ]
        .into_iter()
        .filter_map(|(i, nome, ok)| ok.then_some((i, nome)))
    }
}

impl Ficha {
    // SLUS USA 800AA138 chama 800AB66C no controle do treinador.
    // O retorno é uma máscara transitória para juntar avisos do mesmo quadro.
    pub(crate) fn medalhas_de_campo(&mut self) -> u16 {
        if !self.original {
            return 0;
        }
        // 800DCE50..54 começa com ano e dia internos em zero. A cada
        // 30 viradas o ano aumenta e volta a zero após 99 (800DD1FC..270).
        // No PC o dia inicial é 1, inclusive em cartões de versões anteriores.
        let ano = (self.dia.saturating_sub(1) / 30) % 100;
        let mut novas = 0;
        for (indice, ganhou) in [
            // 800AB688..6C8. O texto diz 56, mas o laço começa em
            // zero e só concede o prêmio ao chegar ao índice 57.
            (
                5,
                !self.campanha.flag(369) && (0..=56).all(|k| self.sabe(k)),
            ),
            // 800AB7B8..844 verifica flags 513 a 573, uma por forma criada.
            // O catálogo de avistamentos inclui rivais e não conta aqui.
            (
                6,
                !self.campanha.flag(370)
                    && self.criados.len() >= 61
                    && (1..=61).all(|id| self.criados.contains(&id)),
            ),
            // 800AB6CC..750 lê os limites de PV/PM, mesmo com PV/PM gastos.
            (
                7,
                self.criacao.atributos == [9999, 9999, 999, 999, 999, 999],
            ),
            // 800AB848..87C. O contador vem da captura, mesmo com mochila cheia.
            (9, self.campanha.peixes_pescados >= 100),
            // 800AB880..8D0. O disco lê um contador de 4 bits por carta.
            // O álbum do PC já expõe essas quantidades, inclusive 0 e 65.
            (
                12,
                !self.campanha.flag(376) && (0..66).all(|i| self.campanha.album.qtd(i) != 0),
            ),
            (13, self.dinheiro == 999_999),
            (14, ano == 10),
        ] {
            // 800FF840 soma 364 ao índice. Só o domínio das formas dá nível.
            if ganhou && self.campanha.marcar(364 + indice) {
                if indice == 6 {
                    self.campanha.alterar_nivel(1);
                }
                novas |= 1 << indice;
            }
        }
        novas
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{
        jogo::{Jogo, Modo},
        original,
        som::Som,
    };

    fn ficha() -> Ficha {
        Ficha {
            original: true,
            ..Ficha::default()
        }
    }

    #[test]
    fn cartas_ausencia_de_cada_meio_byte_impede_a_medalha() {
        // 801067EC..80106840 lê ids pares na metade baixa e ímpares na alta.
        // Simular os 33 bytes do cartão USA e passar pela API real do álbum.
        for falta in 0..66 {
            let mut bytes = [0x11u8; 33];
            bytes[falta / 2] = if falta % 2 == 0 { 0x10 } else { 0x01 };
            let mut f = ficha();
            for (k, byte) in bytes.into_iter().enumerate() {
                for (i, n) in [(2 * k, byte & 15), (2 * k + 1, byte >> 4)] {
                    for _ in 0..n {
                        assert!(f.campanha.album.receber(i));
                    }
                }
            }
            assert_eq!(f.campanha.album.qtd(falta), 0);
            assert_eq!(f.campanha.album.qtd(falta ^ 1), 1);
            assert_eq!(f.medalhas_de_campo(), 0, "65 cartas, falta a {falta}");
            assert!(!f.campanha.flag(376));
            assert!(f.campanha.album.receber(falta));
            assert_eq!(f.medalhas_de_campo(), 1 << 12, "última carta {falta}");
            assert_eq!(
                f.campanha.medalhas().collect::<Vec<_>>(),
                [(12, "66 cartas")]
            );
            assert_eq!(f.medalhas_de_campo(), 0);
        }
    }

    #[test]
    fn cartas_repetidas_ou_fora_do_album_nao_substituem_a_ultima() {
        let mut f = ficha();
        for i in 0..65 {
            for _ in 0..9 {
                assert!(f.campanha.album.receber(i));
            }
            assert!(!f.campanha.album.receber(i));
        }
        assert!(!f.campanha.album.receber(66));
        assert_eq!(f.medalhas_de_campo(), 0);
        assert!(f.campanha.album.receber(65));
        // Só vale o saldo de cada id ao retornar ao campo, sem histórico.
        for _ in 0..9 {
            assert!(f.campanha.album.dar_carta(32));
        }
        assert_eq!(f.medalhas_de_campo(), 0);
        assert!(f.campanha.album.receber(32));
        assert_eq!(f.medalhas_de_campo(), 1 << 12);
    }

    #[test]
    fn cartas_medalha_persistente_apos_troca_e_recarga() {
        let mut f = ficha();
        for i in 0..66 {
            assert!(f.campanha.album.receber(i));
        }
        let bytes = serde_json::to_vec(&f).unwrap();
        let mut outra: Ficha = serde_json::from_slice(&bytes).unwrap();
        assert!(!outra.campanha.flag(376));
        assert_eq!(outra.medalhas_de_campo(), 1 << 12);
        assert!(outra.campanha.album.dar_carta(1));
        let bytes = serde_json::to_vec(&outra).unwrap();
        let mut retomada: Ficha = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(retomada.campanha.album.qtd(1), 0);
        assert_eq!(
            retomada.campanha.medalhas().collect::<Vec<_>>(),
            [(12, "66 cartas")]
        );
        assert_eq!(retomada.medalhas_de_campo(), 0);
        assert!(retomada.campanha.album.receber(1));
        assert_eq!(retomada.medalhas_de_campo(), 0);
        assert_eq!(retomada.campanha.flags, [376]);
    }

    #[test]
    fn carteira_exata_sem_acumular_compras_ou_repetir_credito() {
        let mut f = ficha();
        for saldo in [0, 999_998, 1_000_000] {
            f.dinheiro = saldo;
            assert_eq!(f.medalhas_de_campo(), 0);
        }
        f.dinheiro = 999_999;
        assert_eq!(f.medalhas_de_campo(), 1 << 13);
        assert!(f.campanha.flag(377));
        f.dinheiro -= 100;
        assert_eq!(f.medalhas_de_campo(), 0);
        f.dinheiro += 100;
        assert_eq!(f.medalhas_de_campo(), 0);
        assert_eq!(
            f.campanha.medalhas().collect::<Vec<_>>(),
            [(13, "999.999 Bits")]
        );
    }

    #[test]
    fn seis_parametros_simultaneos_independem_da_vida_e_dos_pm_atuais() {
        let mut f = ficha();
        f.pv = 1;
        f.pm = 0;
        f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
        for k in 0..6 {
            f.criacao.atributos[k] -= 1;
            assert_eq!(f.medalhas_de_campo(), 0, "parâmetro {k}");
            f.criacao.atributos[k] += 1;
        }
        assert_eq!(f.medalhas_de_campo(), 1 << 7);
        assert!(f.campanha.flag(371));
        assert_eq!((f.pv, f.pm), (1, 0));
        f.criacao.atributos = [100, 100, 10, 10, 10, 10];
        assert_eq!(f.medalhas_de_campo(), 0);
        assert!(f.campanha.flag(371));
    }

    #[test]
    fn dez_anos_apos_trezentas_viradas_e_reinicio_do_calendario() {
        for dia in [1, 270, 271, 300, 331, 3000, 3001, 3300] {
            let mut f = ficha();
            f.dia = dia;
            assert_eq!(f.medalhas_de_campo(), 0, "dia {dia}");
        }
        for dia in [301, 302, 330, 3301] {
            let mut f = ficha();
            f.dia = dia;
            assert_eq!(f.medalhas_de_campo(), 1 << 14, "dia {dia}");
            assert!(f.campanha.flag(378));
        }
    }

    #[test]
    fn tres_no_mesmo_quadro_e_recarga_sem_alterar_o_restante_da_ficha() {
        let mut f = ficha();
        f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
        f.dinheiro = 999_999;
        f.dia = 301;
        f.campanha.marcar(372);
        f.campanha.marcar(375);
        let mut esperado = f.clone();
        for n in [371, 377, 378] {
            esperado.campanha.marcar(n);
        }
        assert_eq!(f.medalhas_de_campo(), (1 << 7) | (1 << 13) | (1 << 14));
        let bytes = serde_json::to_vec(&f).unwrap();
        assert_eq!(bytes, serde_json::to_vec(&esperado).unwrap());
        let mut outra: Ficha = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(outra.medalhas_de_campo(), 0);
        assert_eq!(
            outra.campanha.medalhas().map(|m| m.0).collect::<Vec<_>>(),
            [7, 8, 11, 13, 14]
        );
    }

    #[test]
    fn apenas_na_exploracao_e_aviso_unico_sem_sobrescrever_o_anterior() {
        let mut j = Jogo::novo(std::path::Path::new("recursos"), Default::default());
        let mut s = Som::silencioso();
        j.f.dinheiro = 999_999;
        assert_eq!(j.f.medalhas_de_campo(), 0);
        j.f.original = true;
        j.preparar(true);
        j.pc.ativo = true;
        j.modo = Modo::Atlas;
        let quadro = |j: &mut Jogo, s: &mut Som| {
            original::atualizar(j, Default::default(), 1. / 20., s);
        };
        quadro(&mut j, &mut s);
        assert!(!j.f.campanha.flag(377));
        j.pc.posicao = Some((204, (400., 380.)));
        j.modo = Modo::Conversa;
        quadro(&mut j, &mut s);
        assert!(!j.f.campanha.flag(377));
        j.modo = Modo::Atlas;
        j.aviso("Recompensa anterior");
        quadro(&mut j, &mut s);
        assert!(j.f.campanha.flag(377));
        assert_eq!(j.popup, "Recompensa anterior");
        j.dura = 0.;
        j.f.dinheiro -= 1;
        quadro(&mut j, &mut s);
        assert_eq!(j.popup, "Medalha conquistada • 999.999 Bits");
        j.dura = 0.;
        quadro(&mut j, &mut s);
        assert_eq!(j.dura, 0.);
    }

    #[test]
    fn album_do_jogador_exibe_as_tres_estampas_sem_mudar_as_demais() {
        use crate::{
            atores::Atores,
            tela::{Tela, W},
        };
        let dir = std::path::Path::new("recursos");
        let mut j = Jogo::novo(dir, Default::default());
        let a = Atores::carregar(dir);
        let mut t = Tela::nova();
        j.pc.ativo = true;
        j.pc.tela = original::Pagina::Jogador;
        j.pc.aba = 2;
        j.modo = Modo::Menu;
        j.f = ficha();
        j.f.campanha.marcar(372);
        original::painel(&mut t, &j, &a);
        if let Some(pasta) = std::env::var_os("DW_FOTOS_CAMPANHA") {
            t.salvar(&std::path::Path::new(&pasta).join("album-antes.png"));
        }
        let antes = t.px.clone();
        j.f.criacao.atributos = [9999, 9999, 999, 999, 999, 999];
        j.f.dinheiro = 999_999;
        j.f.dia = 301;
        j.f.medalhas_de_campo();
        t.px.fill(0);
        original::painel(&mut t, &j, &a);
        if let Some(pasta) = std::env::var_os("DW_FOTOS_CAMPANHA") {
            t.salvar(&std::path::Path::new(&pasta).join("album-depois.png"));
        }
        for i in 0..15 {
            let x = 250 + (i % 5) * 156;
            let y = 178 + (i / 5) * 124;
            let mudou = (y..y + 115).any(|lin| {
                let pos = lin * W + x;
                antes[pos..pos + 147] != t.px[pos..pos + 147]
            });
            assert_eq!(mudou, matches!(i, 7 | 13 | 14), "estampa {i}");
        }
    }
    #[test]
    fn ultima_carta_volta_ao_campo_e_muda_so_o_decimo_terceiro_espaco() {
        use crate::{
            atores::Atores,
            tela::{Tela, W},
        };
        let dir = std::path::Path::new("recursos");
        let mut j = Jogo::novo(dir, Default::default());
        let a = Atores::carregar(dir);
        let mut t = Tela::nova();
        let mut som = Som::silencioso();
        j.pc.ativo = true;
        j.f = ficha();
        for id in 0..65 {
            assert!(j.f.campanha.album.receber(id));
        }
        j.f.campanha.marcar(372);
        j.pc.posicao = Some((204, (400., 380.)));
        j.modo = Modo::Atlas;
        original::atualizar(&mut j, Default::default(), 0.05, &mut som);
        assert!(!j.f.campanha.flag(376));
        let album = |j: &mut Jogo, t: &mut Tela, lado: &str| {
            j.pc.tela = original::Pagina::Jogador;
            j.pc.aba = 2;
            j.modo = Modo::Menu;
            t.px.fill(0);
            original::painel(t, j, &a);
            if let Some(dir) = std::env::var_os("DW_FOTOS_CAMPANHA") {
                t.salvar(&std::path::Path::new(&dir).join(format!("colecao-{lado}.png")));
            }
        };
        album(&mut j, &mut t, "antes");
        let antes = t.px.clone();
        assert!(j.f.campanha.album.receber(65));
        assert!(!j.f.campanha.flag(376));
        j.pc.tela = original::Pagina::Fora;
        j.modo = Modo::Atlas;
        j.dura = 0.;
        original::atualizar(&mut j, Default::default(), 0.05, &mut som);
        assert!(j.f.campanha.flag(376));
        assert_eq!(j.popup, "Medalha conquistada • 66 cartas");
        album(&mut j, &mut t, "depois");
        for i in 0..15 {
            let x = 250 + (i % 5) * 156;
            let y = 178 + (i / 5) * 124;
            let mudou = (y..y + 115).any(|lin| {
                let pos = lin * W + x;
                antes[pos..pos + 147] != t.px[pos..pos + 147]
            });
            assert_eq!(mudou, i == 12, "estampa {i}");
        }
    }

    #[test]
    fn tecnicas_confere_cada_bit_de_zero_a_cinquenta_e_seis() {
        for falta in 0u8..=56 {
            // A ficha inicial já traz o golpe 2. Zerar os bits no cartão
            // de teste para cobrir também a ausência dessa técnica.
            let mut dados = serde_json::to_value(ficha()).unwrap();
            dados["criacao"]["aprendidos"] = 0u64.into();
            let mut f: Ficha = serde_json::from_value(dados).unwrap();
            for k in 0..=57 {
                if k != falta {
                    assert!(f.aprender(k));
                }
            }
            assert_eq!(f.criacao.tecnicas, 57);
            assert_eq!(f.medalhas_de_campo(), 0, "técnica {falta} ausente");
            assert!(f.aprender(falta));
            assert_eq!(f.medalhas_de_campo(), 1 << 5);
            assert!(f.campanha.flag(369));
            assert_eq!(f.medalhas_de_campo(), 0);
        }
        let mut f = ficha();
        for k in 0..=56 {
            f.aprender(k);
        }
        assert!(!f.sabe(57));
        assert_eq!(f.medalhas_de_campo(), 1 << 5);
    }

    #[test]
    fn formas_exige_um_de_cada_sem_contar_repetidos_e_so_sobe_um_nivel() {
        for falta in 1u32..=61 {
            let mut f = ficha();
            f.criados = (0..=62).filter(|id| *id != falta).collect();
            f.criados.extend([62, 174, 62]);
            f.campanha.alterar_nivel(4);
            let anterior = f.campanha.nivel_treinador();
            assert_eq!(f.medalhas_de_campo(), 0, "faltou criar {falta}");
            assert_eq!(f.campanha.nivel_treinador(), anterior);
            f.criados.push(falta);
            assert_eq!(f.medalhas_de_campo(), 1 << 6);
            assert!(f.campanha.flag(370));
            assert_eq!(f.campanha.nivel_treinador(), anterior + 1);
            assert_eq!(f.medalhas_de_campo(), 0);
            assert_eq!(f.campanha.nivel_treinador(), anterior + 1);
        }
        let mut f = ficha();
        f.criados = (1..=61).collect();
        f.campanha.alterar_nivel(10);
        assert_eq!(f.medalhas_de_campo(), 1 << 6);
        assert_eq!(f.campanha.nivel_treinador(), 10);
    }

    #[test]
    fn cem_peixes_concede_uma_vez_e_persiste_quando_reabre() {
        let mut f = ficha();
        f.campanha.peixes_pescados = 99;
        assert_eq!(f.medalhas_de_campo(), 0);
        for n in [100, 101, 800] {
            let mut g = f.clone();
            g.campanha.peixes_pescados = n;
            assert_eq!(g.medalhas_de_campo(), 1 << 9);
            assert!(g.campanha.flag(373));
            let mut volta: Ficha =
                serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            assert_eq!(volta.campanha.peixes_pescados, n);
            assert_eq!(volta.medalhas_de_campo(), 0);
            assert!(volta.campanha.flag(373));
        }
    }

    #[test]
    fn album_quatro_criterios_mudam_apenas_as_posicoes_do_disco() {
        use crate::{
            atores::Atores,
            tela::{Tela, W},
        };
        let dir = std::path::Path::new("recursos");
        let mut j = Jogo::novo(dir, Default::default());
        let mut som = Som::silencioso();
        let a = Atores::carregar(dir);
        let mut t = Tela::nova();
        j.f = ficha();
        // Os demais prêmios ficam no mesmo lugar enquanto os quatro
        // critérios novos são atingidos numa ficha preparada.
        for id in [0, 1, 2, 3, 4, 7, 8, 10, 11, 13, 14] {
            j.f.campanha.marcar(364 + id);
        }
        assert_eq!(j.f.campanha.medalhas().count(), 11);
        j.pc.ativo = true;
        j.pc.posicao = Some((204, (400., 380.)));
        let mostrar = |j: &mut Jogo, t: &mut Tela, lado: &str| {
            j.pc.tela = original::Pagina::Jogador;
            j.pc.aba = 2;
            j.modo = Modo::Menu;
            t.px.fill(0);
            original::painel(t, j, &a);
            if let Some(pasta) = std::env::var_os("DW_FOTOS_CAMPANHA") {
                t.salvar(&std::path::Path::new(&pasta).join(format!("album-quatro-{lado}.png")));
            }
        };
        mostrar(&mut j, &mut t, "antes");
        let antes = t.px.clone();
        j.f.criados = (1..=61).collect();
        j.f.campanha.peixes_pescados = 100;
        for k in 0..=56 {
            j.f.aprender(k);
        }
        for id in 0..66 {
            assert!(j.f.campanha.album.receber(id));
        }
        j.pc.tela = original::Pagina::Fora;
        j.modo = Modo::Atlas;
        j.aviso("Pesca concluída");
        let passo = |j: &mut Jogo, s: &mut Som| {
            original::atualizar(j, Default::default(), 0.05, s);
        };
        passo(&mut j, &mut som);
        assert_eq!(j.popup, "Pesca concluída");
        j.dura = 0.;
        passo(&mut j, &mut som);
        assert_eq!(j.popup, "4 medalhas conquistadas • Veja o álbum");
        assert_eq!(
            j.f.campanha.medalhas().map(|p| p.0).collect::<Vec<_>>(),
            (0..15).collect::<Vec<_>>()
        );
        let bytes = serde_json::to_vec(&j.f).unwrap();
        j.f = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(j.f.medalhas_de_campo(), 0);
        assert_eq!(j.f.campanha.medalhas().count(), 15);
        mostrar(&mut j, &mut t, "depois");
        for i in 0..15 {
            let x = 250 + (i % 5) * 156;
            let y = 178 + (i / 5) * 124;
            let mudou = (y..y + 115).any(|lin| {
                let pos = lin * W + x;
                antes[pos..pos + 147] != t.px[pos..pos + 147]
            });
            assert_eq!(mudou, matches!(i, 5 | 6 | 9 | 12), "estampa {i}");
        }
    }
}
