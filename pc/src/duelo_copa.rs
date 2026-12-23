// Torneios de oito participantes. O cronômetro usa os mesmos quadros
// lógicos da luta, sem depender do tempo de exibição dos menus.
const DURACAO_COPA: u32 = 99 * 30;
#[derive(Clone, Copy)]
struct Partida {
    rodada: usize,
}
impl Regras {
    pub(crate) fn custo_copa(&self, id: usize) -> Option<i32> {
        self.golpes.get(id).map(|g| g.pm)
    }
}
impl Duelo {
    pub fn competicao(&self) -> bool {
        self.copa.is_some()
    }
    pub(crate) fn copa(
        j: &Jogo,
        rodada: usize,
        id: u32,
        ficha: [i32; 6],
        golpes: [usize; 4],
    ) -> Self {
        let [pv, pm, atq, def, vel, int] = ficha;
        let pos = (256., 160.);
        let mut l = Self::novo(j, id, pos, 0, Some(106));
        l.copa = Some(Partida { rodada });
        l.solo = false;
        l.ordens
            .retain(|o| !matches!(o, Ordem::Fugir | Ordem::Alvo));
        l.rivais[0] = Rival {
            id,
            pos,
            pv,
            max: pv,
            pm,
            mpmax: pm,
            bits: 0,
        };
        if j.f.ferido() || j.f.doente() {
            let [_, _, a, b, c, d] = j.f.criacao.atributos;
            let [at, df, vl, it] = [a, b, c, d].map(|v| v - v / 5);
            let par = &mut l.lados[0];
            par.base = [at, df, vl];
            par.atq = at;
            par.def = df;
            par.vel = vl;
            par.int = it;
            par.meta = (3000 - vl).max(1);
        }
        let mut o = Combatente::novo(&j.regras, id, atq, def, vel, int, |_| true);
        o.golpes = golpes;
        o.especial = golpes[3];
        l.lados[1] = o;
        l
    }
    fn apurar_copa(&mut self, j: &Jogo) {
        let inicio = self.ganhos.pv_inicial;
        let rival = &self.rivais[0];
        let limite = j.f.pv > 0 && rival.pv > 0;
        let venceu = j.f.pv > 0 && (!limite || inicio - j.f.pv < rival.max - rival.pv);
        self.fase = if venceu { 3 } else { 4 };
        let titulo = if venceu { "Vitória" } else { "Derrota" };
        let como = if limite {
            "por decisão"
        } else {
            "por nocaute"
        };
        self.msg = format!(
            "{titulo} {como} • Dano sofrido    {}     ×     {}",
            (inicio - j.f.pv).max(0),
            (rival.max - rival.pv).max(0)
        );
    }
    fn relogio_copa(&self, t: &mut Tela, j: &Jogo) {
        let Some(c) = self.copa else { return };
        let tempo = DURACAO_COPA.saturating_sub(self.quadro).div_ceil(30);
        let cor = if tempo < 10 { 0xff8380 } else { SUN };
        t.painel(399, 30, 286, 86);
        let nome = crate::campanha::torneio::titulo(j).to_uppercase();
        t.texto(
            420,
            57,
            &nome,
            if nome.chars().count() > 18 { 13 } else { 15 },
            MINT,
        );
        t.texto(
            420,
            87,
            ["Quartas de final", "Semifinal", "Final"][c.rodada],
            21,
            WHITE,
        );
        t.caixa(601, 44, 65, 58, 15, 0x213e57, 256);
        t.centro(634, 73, &format!("{tempo:02}"), 32, cor);
    }
}

#[cfg(test)]
mod testes_copa {
    use super::testes::{batalha, quadro};
    use super::*;
    fn preparar() -> Jogo {
        let mut j = batalha(500);
        j.f.original = true;
        j.f.max = 1500;
        j.f.pv = 550;
        j.f.pm = 0;
        j.modo = Modo::Atlas;
        let mut luta = Duelo::copa(&j, 0, 111, [2200, 0, 400, 400, 400, 400], [35, 33, 36, 255]);
        for lado in &mut luta.lados {
            lado.especial = 255;
            lado.golpes = [3, 255, 255, 255];
        }
        j.luta = Some(luta);
        j
    }
    #[test]
    fn tempo_esgotado_com_pm_zerado_e_empate() {
        let mut j = preparar();
        let mut s = Som::silencioso();
        for _ in 1..DURACAO_COPA {
            quadro(&mut j, &mut s, 0)
        }
        let l = j.luta.as_ref().unwrap();
        assert_eq!(l.fase, 0);
        assert_eq!(l.lados[0].carga.min(1979), 1979);
        quadro(&mut j, &mut s, 0);
        let l = j.luta.as_ref().unwrap();
        assert_eq!(l.fase, 4);
        assert!(l.msg.contains("decisão"));
        assert_eq!(j.f.pv, 550);
        assert_eq!(l.rivais[0].pv, 2200);
    }
    #[test]
    fn compara_perda_absoluta_da_rodada_e_nao_vida_restante() {
        let mut j = preparar();
        let mut s = Som::silencioso();
        let mut l = j.luta.take().unwrap();
        for (pv, inimigo, resultado) in [
            (450, 2099, 3),
            (450, 2100, 4),
            (450, 2101, 4),
            (0, 0, 4),
            (1, 0, 3),
            (0, 5, 4),
        ] {
            j.f.pv = pv;
            l.rivais[0].pv = inimigo;
            l.concluir(&mut j, &mut s);
            assert_eq!(l.fase, resultado);
            assert_eq!(l.socorro, 0);
        }
    }
    #[test]
    fn mochila_fuga_e_troca_de_alvo_indisponiveis() {
        let mut j = preparar();
        let mut s = Som::silencioso();
        for b in [MENU, VOLTAR, OK, COMPARAR] {
            quadro(&mut j, &mut s, b)
        }
        let l = j.luta.as_ref().unwrap();
        assert!(!l.nos_itens);
        assert!(!l
            .ordens
            .iter()
            .any(|o| matches!(o, Ordem::Fugir | Ordem::Alvo)));
        assert!(l.ordens.contains(&Ordem::Defender));
        assert_eq!(l.selecao, 0);
        assert_eq!(j.modo, Modo::Atlas);
    }
}
