// FRZL08, MAPHEAD 5694–5826 e DG.SCN 262504–264328.
// O encontro da visita é escolhido na carga. O texto da revanche
// consulta o relógio outra vez, quando o jogador fala com o rival.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum ElencoGarurumon {
    #[default]
    Pendente,
    Campo,
    Desafio,
    Ferido,
    Curado,
    Partiu,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum EtapaGarurumon {
    #[default]
    Livre,
    Pendente(u8),
    Fala(u8),
    Duelo,
    Retomar,
}

#[derive(Default, Clone, Copy)]
struct VisitaGarurumon {
    elenco: ElencoGarurumon,
    etapa: EtapaGarurumon,
}

impl Campanha {
    // 1D25 guarda ano (base zero), dia, hora e minuto a partir de
    // P29. SLUS 800FC420 incrementa os bytes P28..P31 a cada virada.
    // A frase pontual testa ==1, enquanto o MAPHEAD aceita >=1.
    fn contador_garurumon(&self) -> u32 {
        let Some(inicio) = self.dia_luta else {
            // Cartão anterior com 195 e sem a data.
            return u32::from(self.flag(195));
        };
        let ano = inicio.saturating_sub(1) / 30 % 100;
        (ano + self.dia.saturating_sub(inicio)).min(255)
    }

    fn elenco_garurumon(&mut self, npcs: &mut Vec<Npc>) {
        use ElencoGarurumon::*;
        if self.garurumon.elenco == Pendente {
            self.garurumon.elenco = if self.flag(222) {
                Campo
            } else if !self.flag(195) {
                Desafio
            } else if self.contador_garurumon() == 0 || self.hora < 15 {
                Campo
            } else if self.hora < 17 {
                Ferido
            } else {
                Curado
            };
        }
        npcs.retain(|n| n.id != 144);
        if self.garurumon.elenco == Campo {
            return;
        }
        npcs.clear();
        if self.garurumon.elenco != Partiu {
            // Após uma derrota deixar X disponível, sem prender o jogador
            // em desafios automáticos repetidos na mesma posição.
            let combate = self.garurumon.etapa == EtapaGarurumon::Livre;
            encontro(95, 144)
                .unwrap()
                .ator
                .inserir(npcs, combate, self.adversario(95, 144));
        }
    }

    fn ferido_garurumon(&self) -> bool {
        match self.garurumon.elenco {
            ElencoGarurumon::Ferido => true,
            ElencoGarurumon::Pendente => {
                self.contador_garurumon() >= 1 && (15..17).contains(&self.hora)
            }
            _ => false,
        }
    }
    pub(crate) fn fala_garurumon(&self) -> Option<u8> {
        match self.garurumon.etapa {
            EtapaGarurumon::Fala(i) => Some(i),
            _ => None,
        }
    }
    fn sair_garurumon(&mut self) {
        if matches!(
            self.garurumon.etapa,
            EtapaGarurumon::Pendente(_) | EtapaGarurumon::Fala(_)
        ) {
            self.falas.clear();
        }
        self.garurumon = VisitaGarurumon::default();
    }
    fn convidar_garurumon(&mut self) -> bool {
        use ElencoGarurumon::*;
        use EtapaGarurumon::{Livre, Retomar};
        if self.local != Some(95)
            || self.flag(222)
            || !matches!(self.garurumon.etapa, Livre | Retomar)
            || !self.falas.is_empty()
        {
            return false;
        }
        let e = encontro(95, 144).unwrap();
        let i = match self.garurumon.elenco {
            Desafio if !self.flag(195) => {
                self.enfileirar(e, &[0]);
                0
            }
            Ferido | Curado if self.flag(195) => {
                // 263382 compara <=17 (008B), diferente do MAPHEAD <17 (008D).
                let i = if (15..=17).contains(&self.hora) && self.contador_garurumon() == 1 {
                    7
                } else {
                    8
                };
                self.enfileirar(e, &[i, 9, 10]);
                i as u8
            }
            _ => return false,
        };
        self.garurumon.etapa = EtapaGarurumon::Pendente(i);
        true
    }
    fn continuar_garurumon(&mut self, exibindo: bool) {
        use EtapaGarurumon::*;
        self.garurumon.etapa = match (self.garurumon.etapa, exibindo) {
            (Pendente(i), true) => Fala(i),
            (Fala(7), true) => Fala(9),
            (Fala(15), true) => {
                // 0548 em 264248 remove o ator antes do anúncio 16.
                self.garurumon.elenco = ElencoGarurumon::Partiu;
                Fala(16)
            }
            (Fala(i), true) => Fala(i + 1),
            (Fala(6 | 16), false) => {
                self.garurumon.elenco = ElencoGarurumon::Partiu;
                Livre
            }
            (Fala(_) | Pendente(_), false) => Livre,
            (estado, _) => estado,
        }
    }
    fn aceitar_garurumon(&mut self) -> Option<Npc> {
        if self.local != Some(95) || self.flag(222) || !self.falas.is_empty() {
            return None;
        }
        match self.fala_garurumon()? {
            0 if !self.flag(195) => {}
            10 if self.flag(195) => {}
            _ => return None,
        }
        let e = encontro(95, 144)?;
        let a = self.adversario(95, 144)?;
        self.garurumon.etapa = EtapaGarurumon::Duelo;
        Some(Npc {
            id: 144,
            p: e.ator.p,
            ang: e.ator.ang,
            combate: true,
            pv: a.pv,
            bits: a.bits,
        })
    }
    fn vitoria_garurumon(&mut self, e: &Encontro) -> Option<String> {
        if self.local != Some(95) || self.garurumon.etapa != EtapaGarurumon::Duelo || self.flag(222)
        {
            return None;
        }
        if self.flag(195) {
            self.garurumon.etapa = EtapaGarurumon::Pendente(11);
            self.enfileirar(e, &[11, 12, 13]);
            self.falas
                .push_back((255, "{jogador} se esforça para convencer Garurumon!".into()));
            self.enfileirar(e, &[15, 16]);
        } else {
            self.garurumon.etapa = EtapaGarurumon::Pendente(1);
            self.enfileirar(e, &[1, 2, 3, 4, 5, 6]);
        }
        Some("Garurumon quer conversar.".into())
    }
    fn fechar_garurumon(&mut self) {
        match self.fala_garurumon() {
            Some(6) if self.marcar(195) => self.dia_luta = Some(self.dia),
            Some(16) => {
                self.marcar(222);
            }
            _ => {}
        }
    }
    pub(crate) fn retorno_garurumon(&mut self) -> bool {
        if self.garurumon.etapa != EtapaGarurumon::Duelo {
            return false;
        }
        self.garurumon.etapa = EtapaGarurumon::Retomar;
        true
    }
}

pub(crate) fn falar_garurumon(j: &mut crate::jogo::Jogo, area: usize, id: u32) -> bool {
    if (area, id) != (95, 144) {
        return false;
    }
    if j.f.campanha.convidar_garurumon() {
        j.pc.resposta = None;
        j.pc.origem_garurumon = None;
        crate::original::continuacao(j);
    }
    // O ator desta área é sempre do roteiro, nunca um duelo genérico.
    true
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoGarurumon {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}
fn movimento_garurumon(j: &crate::jogo::Jogo, i: u8, entrada: bool) -> Option<MovimentoGarurumon> {
    let fim = duracao_garurumon(j, i, entrada);
    (fim > 0.).then_some(MovimentoGarurumon {
        q: 0.,
        fim,
        entrada,
    })
}
pub(crate) fn abrir_plano_garurumon(j: &mut crate::jogo::Jogo) {
    if let Some(i) = j.f.campanha.fala_garurumon() {
        j.pc.cena_garurumon = movimento_garurumon(j, i, true);
    }
}
pub(crate) fn quadro_garurumon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || area != 95 || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    Some(plano_garurumon(j, j.f.campanha.fala_garurumon()?, t, p))
}

fn avancar_garurumon(j: &mut crate::jogo::Jogo, i: u8) {
    if let Some(n) = j.f.campanha.aceitar_garurumon() {
        j.modo = crate::jogo::Modo::Atlas;
        j.desafiar(n, 95);
        return;
    }
    let tempo = j.pc.tempo_fala;
    if crate::original::continuacao(j) {
        // FD #16 atravessa as duas escolhas. A fala 6 reinicia o gesto.
        if matches!(i, 2..=4) {
            j.pc.tempo_fala = tempo;
        }
        return;
    }
    j.pc.origem_garurumon = None;
    j.pc.cena_garurumon = None;
    j.modo = crate::jogo::Modo::Atlas;
}

const BOTOES_GARURUMON: [(i32, &str); 2] = [(156, "X"), (660, "C")];
pub(crate) fn opcoes_garurumon(t: &mut crate::tela::Tela, i: u8) {
    use crate::tela::{INK, LIGHT, MINT, SUN};
    let texto = &encontro(95, 144).unwrap().falas[i as usize].texto;
    for ((x, k), opcao) in BOTOES_GARURUMON.into_iter().zip(texto.split(" / ")) {
        t.caixa(x, 578, 464, 79, 15, INK, 180);
        t.caixa(x, 574, 464, 79, 15, 0x36617c, 255);
        t.caixa(x + 2, 576, 460, 75, 13, 0x18344f, 255);
        t.caixa(x + 16, 593, 45, 41, 10, INK, 256);
        t.centro(x + 38, 613, k, 20, SUN);
        t.texto(x + 78, 613, opcao, 21, if k == "X" { LIGHT } else { MINT });
    }
}

fn confirmar_garurumon(i: u8, k: crate::janela::Teclas) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    // Os dois destinos gravados em cada 0210 são iguais: 02E8 e 042C.
    // Escolher "Não, obrigado" também conduz ao compromisso para amanhã.
    if k.nova(OK | COMPARAR | VOLTAR) {
        return true;
    }
    if !k.nova(CLICK) {
        return false;
    }
    let (x, y) = k.mouse;
    !matches!(i, 2 | 5)
        || (574..653).contains(&y)
            && BOTOES_GARURUMON
                .iter()
                .any(|&(a, _)| (a..a + 464).contains(&x))
}
pub(crate) fn animar_garurumon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    let Some(i) = j.f.campanha.fala_garurumon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_garurumon {
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        sons_garurumon(j, i, m, ate, &mut |som| s.efeito(som));
        if ate >= m.fim {
            j.pc.cena_garurumon = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
            } else {
                avancar_garurumon(j, i);
            }
        } else {
            m.q = ate;
            j.pc.cena_garurumon = Some(m);
        }
        return true;
    }
    let anterior = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_garurumon(j, i, anterior, j.pc.tempo_fala * 20., &mut |som| {
        s.efeito(som)
    });
    if confirmar_garurumon(i, k) {
        s.efeito(1);
        // 263304/308 antes da corrida e 264316/320 antes do retorno da câmera.
        j.f.campanha.fechar_garurumon();
        j.pc.cena_garurumon = movimento_garurumon(j, i, false);
        if j.pc.cena_garurumon.is_none() {
            avancar_garurumon(j, i);
        }
    }
    true
}
#[cfg(test)]
mod testes_garurumon {
    use super::*;
    use crate::janela::{Teclas, CLICK, COMPARAR, OK};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    use std::path::Path;

    fn elenco(c: &mut Campanha, dia: u32, hora: u32) -> Vec<Npc> {
        let mut presentes = vec![Npc {
            id: 71,
            p: (527.381, 216.073),
            ang: 0.,
            pv: 2900,
            bits: 600,
            combate: true,
        }];
        c.campo(95, 0, dia);
        c.povoar_hora(95, hora, &mut presentes);
        presentes
    }
    fn marcar_revanche(dia: u32) -> Campanha {
        let mut c = Campanha::default();
        c.marcar(195);
        c.dia_luta = Some(dia);
        c
    }
    fn ler(c: &mut Campanha, i: u8) {
        let (ator, texto) = c.proxima_fala().unwrap();
        assert_eq!(c.fala_garurumon(), Some(i));
        let f = &encontro(95, 144).unwrap().falas[i as usize];
        assert_eq!(ator, f.ator);
        if i == 14 {
            assert!(texto.contains("{jogador}"));
        } else {
            assert_eq!(texto, f.texto);
        }
    }
    fn teclas(novas: u32) -> Teclas {
        Teclas {
            novas,
            ..Default::default()
        }
    }
    fn quadro(j: &mut Jogo, s: &mut Som, k: u32, ciclos: u32) {
        assert!(animar_garurumon(j, teclas(k), ciclos as f32 / 20., s));
    }
    fn espera(j: &mut Jogo, s: &mut Som, q: u32) {
        assert_eq!(j.pc.cena_garurumon.unwrap().fim, q as f32);
        if q > 1 {
            quadro(j, s, OK, q - 1);
            assert_eq!(j.pc.cena_garurumon.unwrap().q, (q - 1) as f32);
        }
        quadro(j, s, OK, 1);
        assert!(j.pc.cena_garurumon.is_none());
    }
    #[test]
    fn maphead_trava_a_ficha_mas_a_fala_consulta_o_relogio_do_contato() {
        for (dia, entrada, hora, pv, indice) in [
            (8, 16, 16, 0, 0),
            (9, 14, 15, 0, 0),
            (9, 15, 15, 2100, 7),
            (9, 16, 17, 2100, 7),
            (9, 17, 17, 4200, 7),
            (9, 23, 23, 4200, 8),
            (10, 15, 15, 2100, 8),
        ] {
            let mut c = marcar_revanche(8);
            let mostra = elenco(&mut c, dia, entrada);
            let segunda = elenco(&mut c, dia, hora);
            assert_eq!(mostra.len(), 1);
            assert_eq!(mostra[0].id, segunda[0].id);
            if pv == 0 {
                assert_eq!(mostra[0].id, 71);
                assert!(!c.convidar_garurumon());
                continue;
            }
            assert_eq!((mostra[0].id, segunda[0].pv), (144, pv));
            assert_eq!(c.adversario(95, 144).unwrap().pv, pv);
            assert_eq!(adversario(95, 144).unwrap().pv, 4200);
            assert!(c.convidar_garurumon());
            ler(&mut c, indice);
            assert!(c.aceitar_garurumon().is_none());
            ler(&mut c, 9);
            ler(&mut c, 10);
            let n = c.aceitar_garurumon().unwrap();
            assert_eq!((n.pv, n.bits), (pv, 3200));
            assert!(c.duelo_solo(95, 144));
            assert!(c.retorno_garurumon());
            assert!(c.vitoria(95, 144).is_none());
            assert!(!c.recrutou(22));
            assert!(!elenco(&mut c, dia, hora)[0].combate);
            assert!(c.convidar_garurumon());
        }
    }
    #[test]
    fn ano_interno_e_virada_diaria_de_p29() {
        for (inicio, dia, p29) in [
            (1, 1, 0),
            (30, 30, 0),
            (30, 31, 1),
            (31, 31, 1),
            (31, 32, 2),
            (60, 61, 2),
            (61, 61, 2),
            (5, 888, 255),
        ] {
            let mut c = marcar_revanche(inicio);
            let ns = elenco(&mut c, dia, 16);
            assert_eq!(c.contador_garurumon(), p29);
            assert_eq!(ns[0].id == 144, p29 >= 1);
        }
        let mut legado: Campanha = serde_json::from_str(r#"{"flags":[195]}"#).unwrap();
        assert_eq!(elenco(&mut legado, 8, 15)[0].pv, 2100);
    }
    #[test]
    fn mesma_saida_nas_duas_respostas_e_credito_apos_o_anuncio() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut s = Som::silencioso();
        for resposta in [OK, COMPARAR] {
            let mut j = Jogo::novo(&dir, Default::default());
            j.f.original = true;
            j.f.amigo = 5;
            j.f.jogador = "Diego".into();
            j.f.parceiro = "Garu".into();
            let c = &mut j.f.campanha;
            assert_eq!(elenco(c, 14, 13)[0].pv, 4200);
            assert!(c.vitoria(95, 144).is_none());
            assert!(c.convidar_garurumon());
            ler(c, 0);
            assert_eq!(c.aceitar_garurumon().unwrap().bits, 3200);
            assert!(!c.duelo_solo(95, 144));
            assert!(c.retorno_garurumon());
            assert!(!c.flag(195));
            assert!(c.convidar_garurumon());
            ler(c, 0);
            assert_eq!(c.aceitar_garurumon().unwrap().pv, 4200);
            assert!(c.vitoria(95, 144).is_some());
            assert!(c.vitoria(95, 144).is_none());
            assert!(crate::original::continuacao(&mut j));
            for i in 1..=6 {
                assert_eq!(j.f.campanha.fala_garurumon(), Some(i));
                assert!(!j.f.campanha.flag(195));
                quadro(
                    &mut j,
                    &mut s,
                    if matches!(i, 2 | 5) { resposta } else { OK },
                    1,
                );
            }
            assert_eq!(j.f.campanha.dia_luta, Some(14));
            assert!(j.f.campanha.flag(195));
            assert!(!j.f.campanha.flag(222));
            espera(&mut j, &mut s, 70);
            assert_eq!(j.modo, Modo::Atlas);
            assert!(elenco(&mut j.f.campanha, 14, 13).is_empty());
            j.f.campanha.campo(94, 0, 14);
            let c = &mut j.f.campanha;
            assert_eq!(elenco(c, 15, 16)[0].pv, 2100);
            assert!(falar_garurumon(&mut j, 95, 144));
            assert_eq!(j.f.campanha.fala_garurumon(), Some(7));
            quadro(&mut j, &mut s, OK, 1);
            assert_eq!(j.f.campanha.fala_garurumon(), Some(9));
            quadro(&mut j, &mut s, OK, 1);
            espera(&mut j, &mut s, 4);
            assert_eq!(j.f.campanha.fala_garurumon(), Some(10));
            assert!(j.fala.contains("Garu"));
            let c = &mut j.f.campanha;
            assert_eq!(c.aceitar_garurumon().unwrap().pv, 2100);
            assert!(c.vitoria(95, 144).is_some());
            assert!(crate::original::continuacao(&mut j));
            for i in 11..=16 {
                assert_eq!(j.f.campanha.fala_garurumon(), Some(i));
                assert!(!j.f.campanha.recrutou(22));
                assert_eq!(j.f.campanha.prosperidade(), 0);
                if i == 14 {
                    assert!(j.fala.contains("Diego"));
                }
                if i == 16 {
                    assert!(elenco(&mut j.f.campanha, 15, 16).is_empty());
                }
                quadro(&mut j, &mut s, OK, 1);
                if i == 14 {
                    espera(&mut j, &mut s, 40);
                }
                if i == 15 {
                    espera(&mut j, &mut s, 60);
                }
            }
            assert!(j.f.campanha.recrutou(22));
            assert_eq!(j.f.campanha.prosperidade(), 2);
            espera(&mut j, &mut s, 10);
            assert_eq!(j.modo, Modo::Atlas);
            assert!(j.f.campanha.vitoria(95, 144).is_none());
            assert!(elenco(&mut j.f.campanha, 15, 16).is_empty());
            j.f.campanha.campo(94, 0, 15);
            assert_eq!(elenco(&mut j.f.campanha, 15, 16)[0].id, 71);
        }
    }
    #[test]
    fn cliques_e_espera_de_entrada_no_duelo() {
        for i in [2, 5] {
            for (x, esperado) in [
                (150, false),
                (156, true),
                (619, true),
                (620, false),
                (660, true),
                (1123, true),
                (1124, false),
            ] {
                assert_eq!(
                    confirmar_garurumon(
                        i,
                        Teclas {
                            mouse: (x, 620),
                            ..teclas(CLICK)
                        }
                    ),
                    esperado
                );
            }
            assert!(!confirmar_garurumon(
                i,
                Teclas {
                    mouse: (156, 653),
                    ..teclas(CLICK)
                }
            ));
        }
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let j = Jogo::novo(&dir, Default::default());
        for i in [0, 10] {
            assert_eq!(movimento_garurumon(&j, i, false).unwrap().fim, 1.);
        }
    }
}
