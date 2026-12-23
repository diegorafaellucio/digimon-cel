// TROP01/5, MIHA01/5 e FACT02/9. A resposta negativa também executa
// a corrida de despedida e 0548/0948. Só outra visita pode sortear de novo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CenaRaro {
    Piximon,
    Mamemon,
    MetalMamemon,
}

impl CenaRaro {
    fn do_mapa(area: usize) -> Option<Self> {
        match area {
            12 => Some(Self::Piximon),
            19 => Some(Self::Mamemon),
            153 => Some(Self::MetalMamemon),
            _ => None,
        }
    }
    pub(crate) fn area(self) -> usize {
        match self {
            Self::Piximon => 12,
            Self::Mamemon => 19,
            Self::MetalMamemon => 153,
        }
    }
    pub(crate) fn id(self) -> u32 {
        match self {
            Self::Piximon => 173,
            Self::Mamemon => 137,
            Self::MetalMamemon => 149,
        }
    }
    fn dados(self) -> &'static Encontro {
        encontro(self.area(), self.id()).unwrap()
    }
    pub(crate) fn escolha(self) -> u8 {
        match self {
            Self::Piximon => 4,
            Self::Mamemon => 1,
            Self::MetalMamemon => 3,
        }
    }
    pub(crate) fn anuncio(self) -> u8 {
        if self == Self::Piximon {
            6
        } else {
            7
        }
    }
    fn recusa(self) -> u8 {
        self.anuncio() + 1
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum VisitaRaro {
    #[default]
    Sortear,
    Comum,
    Disponivel,
    Abrir(u8),
    Fala(u8),
    Duelo,
    Partiu,
}

impl Campanha {
    pub(crate) fn raro_na_visita(&self) -> Option<CenaRaro> {
        let cena = CenaRaro::do_mapa(self.local?)?;
        match self.raro {
            VisitaRaro::Disponivel | VisitaRaro::Abrir(_) | VisitaRaro::Duelo => Some(cena),
            VisitaRaro::Fala(i) if i != cena.anuncio() => Some(cena),
            _ => None,
        }
    }

    pub(crate) fn fala_raro(&self) -> Option<(CenaRaro, u8)> {
        if let VisitaRaro::Fala(i) = self.raro {
            Some((CenaRaro::do_mapa(self.local?)?, i))
        } else {
            None
        }
    }
    fn deixar_raro(&mut self) {
        if matches!(self.raro, VisitaRaro::Abrir(_) | VisitaRaro::Fala(_)) {
            self.falas.clear();
        }
        self.raro = VisitaRaro::Sortear;
        self.trajeto_raro = TrajetoRaro::default();
    }

    fn elenco_raro(&mut self, cena: CenaRaro, ns: &mut Vec<Npc>) {
        let e = cena.dados();
        // MAPHEAD 1818, 2206 e 8350. STORE_RANDOM(99) e <= 2. A entrada
        // do mapa já chamou sortear. Fixar a decisão sem avançar outra vez.
        if self.raro == VisitaRaro::Sortear {
            self.raro = if !self.flag(e.flag) && self.sorte % 100 <= 2 {
                self.trajeto_raro = TrajetoRaro::novo(cena);
                VisitaRaro::Disponivel
            } else {
                VisitaRaro::Comum
            };
        }
        ns.retain(|n| n.id != cena.id());
        if self.raro == VisitaRaro::Comum {
            return;
        }
        // MIHA01 e FACT02 pulam o trecho que carregaria os selvagens.
        // TROP01 sempre carrega seus dois atores antes do teste de Piximon.
        if e.exclusivo {
            ns.clear();
        }
        if self.raro_na_visita() == Some(cena) {
            self.posicao_raro(cena).inserir(ns, false, e.ficha);
        }
    }
    fn abrir_raro(&mut self, cena: CenaRaro, ini: u8, fim: u8) {
        let e = cena.dados();
        for i in ini..=fim {
            let f = &e.falas[i as usize];
            self.falas.push_back((f.ator, f.texto.clone()));
        }
        self.raro = VisitaRaro::Abrir(ini);
    }
    fn convidar_raro(&mut self, cena: CenaRaro) -> bool {
        if self.raro != VisitaRaro::Disponivel
            || self.raro_na_visita() != Some(cena)
            || self.flag(cena.dados().flag)
            || self.mais_falas()
        {
            return false;
        }
        self.abrir_raro(cena, 0, cena.escolha());
        true
    }
    fn continuar_raro(&mut self, exibindo: bool) {
        if !exibindo {
            return;
        }
        self.raro = match self.raro {
            VisitaRaro::Abrir(i) => VisitaRaro::Fala(i),
            VisitaRaro::Fala(i) => VisitaRaro::Fala(i + 1),
            anterior => anterior,
        };
    }
    fn recusar_raro(&mut self, cena: CenaRaro) -> bool {
        if self.fala_raro() != Some((cena, cena.escolha())) || self.mais_falas() {
            return false;
        }
        self.abrir_raro(cena, cena.recusa(), cena.recusa());
        true
    }
    fn aceitar_raro(&mut self, cena: CenaRaro) -> Option<Npc> {
        if self.fala_raro() != Some((cena, cena.escolha()))
            || self.mais_falas()
            || self.flag(cena.dados().flag)
        {
            return None;
        }
        let pos = self.posicao_raro(cena);
        let a = self.adversario(pos.area, pos.id)?;
        self.raro = VisitaRaro::Duelo;
        Some(Npc {
            id: pos.id,
            p: pos.p,
            ang: pos.ang,
            pv: a.pv,
            bits: a.bits,
            combate: true,
        })
    }
    fn vitoria_raro(&mut self, area: usize, id: u32) -> Option<String> {
        let cena = CenaRaro::do_mapa(area)?;
        if cena.id() != id
            || self.raro != VisitaRaro::Duelo
            || self.raro_na_visita() != Some(cena)
            || self.flag(cena.dados().flag)
        {
            return None;
        }
        self.abrir_raro(cena, cena.escolha() + 1, cena.anuncio());
        Some(format!("{} quer conversar.", cena.dados().nome))
    }
    pub(crate) fn retorno_raro(&mut self, area: usize) -> bool {
        if self.local == Some(area) && self.raro == VisitaRaro::Duelo {
            // A vitória teria substituído Duelo por Abrir. Em caso de
            // derrota no PC, o convite continua disponível pelo botão X.
            self.raro = VisitaRaro::Disponivel;
            true
        } else {
            false
        }
    }
    fn credito_raro(&mut self, cena: CenaRaro, apos_camera: bool) {
        // 62248 e 426932 antecedem 0050 0AFD. Em MIHA01 o comando
        // 84750 vem antes de somar três pontos e ligar o gatilho 213.
        if self.fala_raro() == Some((cena, cena.anuncio()))
            && !self.mais_falas()
            && (cena == CenaRaro::Mamemon) == apos_camera
        {
            self.marcar(cena.dados().flag);
        }
    }
}

pub(crate) fn falar_raro(j: &mut crate::jogo::Jogo, area: usize, id: u32) -> bool {
    let Some(cena) = CenaRaro::do_mapa(area).filter(|c| c.id() == id) else {
        return false;
    };
    if j.f.campanha.convidar_raro(cena) {
        j.pc.resposta = None;
        j.pc.origem_raro = None;
        crate::original::continuacao(j);
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoRaro {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}
fn movimento_raro(
    j: &crate::jogo::Jogo,
    cena: CenaRaro,
    i: u8,
    entrada: bool,
) -> Option<MovimentoRaro> {
    let fim = duracao_raro(j, cena, i, entrada);
    (fim > 0.).then_some(MovimentoRaro {
        q: 0.,
        fim,
        entrada,
    })
}
pub(crate) fn abrir_plano_raro(j: &mut crate::jogo::Jogo) {
    if let Some((cena, i)) = j.f.campanha.fala_raro() {
        j.pc.cena_raro = movimento_raro(j, cena, i, true);
    }
}
pub(crate) fn quadro_raro(j: &crate::jogo::Jogo, area: usize, t: Pe, p: Pe) -> Option<PlanoCanion> {
    let (cena, i) = j.f.campanha.fala_raro()?;
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa || area != cena.area() {
        return None;
    }
    Some(plano_raro(j, cena, i, t, p))
}

fn avancar_raro(j: &mut crate::jogo::Jogo, cena: CenaRaro, i: u8) {
    if i == cena.escolha() {
        if let Some(n) = j.f.campanha.aceitar_raro(cena) {
            j.modo = crate::jogo::Modo::Atlas;
            // Um único rival, mesmo quando Piximon divide a área.
            j.desafiar(n, cena.area());
        }
        return;
    }
    if i == cena.recusa() || i == cena.anuncio() {
        j.f.campanha.credito_raro(cena, true);
        j.f.campanha.raro = VisitaRaro::Partiu;
        j.pc.cena_raro = None;
        j.pc.origem_raro = None;
        j.modo = crate::jogo::Modo::Atlas;
        return;
    }
    let tempo = j.pc.tempo_fala;
    if crate::original::continuacao(j)
        && matches!((cena,i),(CenaRaro::Piximon,0..=2)|(CenaRaro::MetalMamemon,0..=2|4..=5))
    {
        j.pc.tempo_fala = tempo;
    }
}

const BOTOES_RARO: [(i32, &str); 2] = [(156, "X"), (660, "C")];
pub(crate) fn opcoes_raro(t: &mut crate::tela::Tela, cena: CenaRaro) {
    use crate::tela::{INK, LIGHT, MINT, SUN};
    let texto = &cena.dados().falas[cena.escolha() as usize].texto;
    for ((x, k), opcao) in BOTOES_RARO.into_iter().zip(texto.split(" / ")) {
        t.caixa(x, 578, 464, 79, 15, INK, 180);
        t.caixa(x, 574, 464, 79, 15, 0x36617c, 255);
        t.caixa(x + 2, 576, 460, 75, 13, 0x18344f, 255);
        t.caixa(x + 16, 593, 45, 41, 10, INK, 256);
        t.centro(x + 38, 613, k, 20, SUN);
        t.texto(x + 78, 613, opcao, 21, if k == "X" { LIGHT } else { MINT });
    }
}
fn resposta_raro(k: crate::janela::Teclas) -> Option<bool> {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    if k.nova(OK) {
        return Some(true);
    }
    if k.nova(COMPARAR | VOLTAR) {
        return Some(false);
    }
    if !k.nova(CLICK) {
        return None;
    }
    let (x, y) = k.mouse;
    if !(574..653).contains(&y) {
        return None;
    }
    BOTOES_RARO
        .iter()
        .position(|&(a, _)| (a..a + 464).contains(&x))
        .map(|i| i == 0)
}

pub(crate) fn animar_raro(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    let Some((cena, i)) = j.f.campanha.fala_raro() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_raro {
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        sons_raro(j, cena, i, m, ate, &mut |som| s.efeito(som));
        if ate >= m.fim {
            j.pc.cena_raro = None;
            if !m.entrada {
                avancar_raro(j, cena, i);
            }
        } else {
            m.q = ate;
            j.pc.cena_raro = Some(m);
        }
        return true;
    }
    let inicio = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_raro(j, cena, i, inicio, j.pc.tempo_fala * 20., &mut |som| {
        s.efeito(som)
    });
    if !k.nova(OK | COMPARAR | CLICK | VOLTAR) {
        return true;
    }
    if i == cena.escolha() {
        match resposta_raro(k) {
            Some(false) => {
                if j.f.campanha.recusar_raro(cena) {
                    s.efeito(1);
                    crate::original::continuacao(j);
                }
                return true;
            }
            Some(true) => {}
            None => return true,
        }
    }
    s.efeito(1);
    j.f.campanha.credito_raro(cena, false);
    j.pc.cena_raro = movimento_raro(j, cena, i, false);
    if j.pc.cena_raro.is_none() {
        avancar_raro(j, cena, i);
    }
    true
}

#[cfg(test)]
mod testes_roteiro_raro {
    use super::*;
    use crate::janela::{Teclas, CLICK, COMPARAR, OK, VOLTAR};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    use std::path::Path;
    use CenaRaro::*;

    fn base() -> Jogo {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 5;
        j.f.jogador = "Diego".into();
        j.f.dia = 16;
        j.preparar(true);
        j.modo = Modo::Atlas;
        j
    }
    fn povoar(j: &mut Jogo, cena: CenaRaro, h: u32) -> Vec<Npc> {
        let mut ns = j.elenco.em(cena.area(), h);
        j.f.campanha.povoar_hora(cena.area(), h, &mut ns);
        ns
    }
    fn visitar(j: &mut Jogo, cena: CenaRaro, valor: u32) -> Vec<Npc> {
        let c = &mut j.f.campanha;
        c.campo(0, 0, 16);
        c.campo(cena.area(), 0, 16);
        c.sorte = valor;
        let ns = povoar(j, cena, 12);
        assert_eq!(j.f.campanha.sorte, valor);
        ns
    }
    fn quadro(j: &mut Jogo, s: &mut Som, k: u32, passos: u32) {
        assert!(animar_raro(
            j,
            Teclas {
                novas: k,
                ..Default::default()
            },
            passos as f32 / 20.,
            s
        ));
    }
    fn aguardar(j: &mut Jogo, s: &mut Som) {
        for _ in 0..3 {
            let Some(m) = j.pc.cena_raro else {
                return;
            };
            quadro(j, s, OK, m.fim.ceil() as u32);
        }
        assert!(j.pc.cena_raro.is_none());
    }
    fn falar(j: &mut Jogo, s: &mut Som, cena: CenaRaro) {
        assert!(falar_raro(j, cena.area(), cena.id()));
        aguardar(j, s);
        for i in 0..cena.escolha() {
            assert_eq!(j.f.campanha.fala_raro(), Some((cena, i)));
            assert_eq!(
                j.fala,
                cena.dados().falas[i as usize]
                    .texto
                    .replace("{jogador}", "Diego")
            );
            quadro(j, s, OK, 1);
            aguardar(j, s);
        }
        assert_eq!(j.f.campanha.fala_raro(), Some((cena, cena.escolha())));
        assert!(j.fala.contains(" / "));
    }
    #[test]
    fn raros_maphead_fixa_sorteio_e_preserva_apenas_os_vizinhos_de_piximon() {
        let mut j = base();
        for (cena, dia, noite) in [(Piximon, 93, 78), (Mamemon, 81, 81), (MetalMamemon, 92, 87)] {
            for k in [3, 99, 103, 199] {
                let comuns = visitar(&mut j, cena, k);
                assert!(comuns.iter().all(|n| n.id == dia));
                assert_eq!(comuns.len(), if cena == Mamemon { 3 } else { 2 });
                j.f.campanha.sorte = 1;
                assert!(povoar(&mut j, cena, 20).iter().all(|n| n.id == noite));
                assert_eq!(j.f.campanha.raro_na_visita(), None);
                assert!(!j.f.campanha.convidar_raro(cena));
            }
            for k in [0, 1, 2, 100, 101, 102] {
                let ns = visitar(&mut j, cena, k);
                assert_eq!(ns.len(), if cena == Piximon { 3 } else { 1 });
                assert_eq!(
                    ns.iter()
                        .filter(|n| n.id == cena.id() && !n.combate)
                        .count(),
                    1
                );
                assert_eq!(j.f.campanha.raro_na_visita(), Some(cena));
                j.f.campanha.sorte = 99;
                let noite = povoar(&mut j, cena, 22);
                assert_eq!(noite.len(), ns.len());
                assert!(noite.iter().any(|n| n.id == cena.id()));
                assert_eq!(j.f.campanha.sorte, 99);
            }
        }
    }

    #[test]
    fn raros_recusa_requer_outra_visita_e_nao_recruta() {
        let mut j = base();
        let mut s = Som::silencioso();
        for (cena, tempo) in [(Piximon, 100.), (Mamemon, 141.), (MetalMamemon, 71.)] {
            visitar(&mut j, cena, 2);
            falar(&mut j, &mut s, cena);
            quadro(&mut j, &mut s, COMPARAR, 1);
            aguardar(&mut j, &mut s);
            assert_eq!(j.f.campanha.fala_raro(), Some((cena, cena.recusa())));
            assert_eq!(j.fala, cena.dados().falas[cena.recusa() as usize].texto);
            quadro(&mut j, &mut s, OK, 1);
            assert_eq!(j.pc.cena_raro.unwrap().fim, tempo);
            aguardar(&mut j, &mut s);
            assert!(j.luta.is_none());
            assert_eq!(j.modo, Modo::Atlas);
            assert_eq!(j.f.campanha.raro_na_visita(), None);
            assert!(!j.f.campanha.convidar_raro(cena));
            assert!(j.f.campanha.vitoria(cena.area(), cena.id()).is_none());
            assert_eq!(
                povoar(&mut j, cena, 12).len(),
                if cena == Piximon { 2 } else { 0 }
            );
            assert_eq!(j.f.campanha.prosperidade(), 0);
            visitar(&mut j, cena, 0);
            assert_eq!(j.f.campanha.raro_na_visita(), Some(cena));
        }
    }

    #[test]
    fn raros_batalha_unica_derrota_retentativa_anuncio_e_credito() {
        let mut s = Som::silencioso();
        for (cena, pv, bits, flag) in [
            (Piximon, 5200, 3600, 255),
            (Mamemon, 4800, 2800, 213),
            (MetalMamemon, 5600, 4000, 227),
        ] {
            let mut j = base();
            let ns = visitar(&mut j, cena, 101);
            let n = ns.iter().find(|n| n.id == cena.id()).unwrap();
            assert_eq!((n.pv, n.bits), (pv, bits));
            assert!(j.f.campanha.vitoria(cena.area(), cena.id()).is_none());
            for perdeu in [true, false] {
                falar(&mut j, &mut s, cena);
                quadro(&mut j, &mut s, OK, 1);
                assert!(j.luta.is_none());
                assert_eq!(j.pc.cena_raro.unwrap().fim, 1.);
                quadro(&mut j, &mut s, OK, 1);
                let luta = j.luta.take().unwrap();
                assert_eq!(luta.ilha, Some(cena.area()));
                assert_eq!(luta.oponentes().len(), 1);
                assert_eq!((luta.ativo().id, luta.ativo().pv), (cena.id(), pv));
                assert!(!j.f.campanha.flag(flag));
                if perdeu {
                    assert!(j.f.campanha.retorno_raro(cena.area()));
                    assert!(j.f.campanha.vitoria(cena.area(), cena.id()).is_none());
                    assert_eq!(j.f.campanha.raro_na_visita(), Some(cena));
                }
            }
            let c = &mut j.f.campanha;
            assert!(c.vitoria(216, cena.id()).is_none());
            assert!(c.vitoria(cena.area(), cena.id()).is_some());
            assert!(!c.retorno_raro(cena.area()));
            assert!(c.vitoria(cena.area(), cena.id()).is_none());
            assert!(crate::original::continuacao(&mut j));
            aguardar(&mut j, &mut s);
            for i in cena.escolha() + 1..cena.anuncio() {
                assert_eq!(j.f.campanha.fala_raro(), Some((cena, i)));
                assert_eq!(j.fala, cena.dados().falas[i as usize].texto);
                assert_eq!(j.f.campanha.raro_na_visita(), Some(cena));
                quadro(&mut j, &mut s, OK, 1);
                aguardar(&mut j, &mut s);
            }
            assert_eq!(j.f.campanha.fala_raro(), Some((cena, cena.anuncio())));
            assert_eq!(j.f.campanha.raro_na_visita(), None);
            assert_eq!(j.f.campanha.prosperidade(), 0);
            assert_eq!(
                povoar(&mut j, cena, 12).len(),
                if cena == Piximon { 2 } else { 0 }
            );
            quadro(&mut j, &mut s, OK, 1);
            assert_eq!(j.pc.cena_raro.unwrap().fim, 10.);
            quadro(&mut j, &mut s, OK, 9);
            assert_eq!(j.f.campanha.flag(flag), cena != Mamemon);
            quadro(&mut j, &mut s, OK, 1);
            assert_eq!(j.modo, Modo::Atlas);
            assert!(j.f.campanha.flag(flag));
            assert_eq!(j.f.campanha.prosperidade(), 3);
            assert!(j.f.campanha.vitoria(cena.area(), cena.id()).is_none());
            j.f.campanha =
                serde_json::from_slice(&serde_json::to_vec(&j.f.campanha).unwrap()).unwrap();
            assert_eq!(j.f.campanha.prosperidade(), 3);
            let volta = visitar(&mut j, cena, 1);
            assert_eq!(volta.len(), if cena == Mamemon { 3 } else { 2 });
            assert_eq!(j.f.campanha.raro_na_visita(), None);
        }
    }

    #[test]
    fn raros_escolha_sem_aceite_por_engano() {
        for (x, escolha) in [
            (155, None),
            (156, Some(true)),
            (619, Some(true)),
            (620, None),
            (659, None),
            (660, Some(false)),
            (1123, Some(false)),
            (1124, None),
        ] {
            assert_eq!(
                resposta_raro(Teclas {
                    novas: CLICK,
                    mouse: (x, 600),
                    ..Default::default()
                }),
                escolha
            );
        }
        assert_eq!(
            resposta_raro(Teclas {
                novas: VOLTAR,
                ..Default::default()
            }),
            Some(false)
        );
    }
}
