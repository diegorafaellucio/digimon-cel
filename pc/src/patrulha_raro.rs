// TROP01 e MIHA01, ocorrência 0, tipo 12. FACT02/4 é tipo 1 e fica parado.
// XZ são as coordenadas do MAP. A posição projetada serve para o passeio,
// o ponto de contato, a batalha e os diálogos sem reposicionar o rival.
#[derive(Clone, Copy, Default)]
struct TrajetoRaro {
    pe: Pe,
    xz: Pe,
    ang: f32,
    volta: bool,
    estado: BuscaRaro,
    ciclo: usize,
    resto: f32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
enum BuscaRaro {
    #[default]
    Percurso,
    Virar(Pe),
    Correr(Pe),
    Pausa,
    Retomar,
}

impl TrajetoRaro {
    fn novo(cena: CenaRaro) -> Self {
        let ator = cena.dados().ator;
        Self {
            pe: ator.p,
            xz: raro_xz(cena).0,
            ang: ator.ang,
            ..Self::default()
        }
    }

    // SLUS 800B6C18. A janela é centrada na origem, não no pé móvel.
    fn detectar(cena: CenaRaro, fd: Pe) -> bool {
        let p = raro_xz(cena).0;
        let alcance = match cena {
            CenaRaro::Mamemon => 100.,
            CenaRaro::Piximon => 200.,
            CenaRaro::MetalMamemon => 0.,
        };
        (fd.0 - p.0).abs() < alcance && (fd.1 - p.1).abs() < alcance
    }
    fn mudar(&mut self, estado: BuscaRaro) {
        self.estado = estado;
        self.ciclo = 0;
    }
    fn clipe(&self) -> u8 {
        match self.estado {
            BuscaRaro::Correr(_) => 4,
            BuscaRaro::Pausa => 0,
            _ => 2,
        }
    }
    fn tamanho_passo(&self, cena: CenaRaro) -> f32 {
        let q = self.ciclo;
        if self.clipe() == 4 {
            return crate::atores::avanco_corrida(cena.id(), q as f32 + 1.)
                - crate::atores::avanco_corrida(cena.id(), q as f32);
        }
        if cena == CenaRaro::Piximon {
            return 18.75;
        }
        // EMAM #2, deslocamento longitudinal acumulado nas 15 amostras.
        const MARCHA: [f32; 15] = [
            0., 25., 40., 55., 75., 92., 115., 155., 175., 190., 205., 225., 242., 265., 310.,
        ];
        MARCHA[q % 14 + 1] - MARCHA[q % 14]
    }
    fn som(&self, cena: CenaRaro) -> Option<u8> {
        match cena {
            CenaRaro::Mamemon if matches!(self.ciclo % 14, 3 | 10) => Some(26),
            CenaRaro::Piximon if self.ciclo % 16 == (if self.clipe() == 4 { 8 } else { 10 }) => {
                Some(9)
            }
            _ => None,
        }
    }
    fn celula((x, z): Pe) -> (i32, i32) {
        // SLUS 800C0F28. O ajuste de sinal também vale em múltiplos de 100.
        (
            50 + (x as i32) / 100 - i32::from(x < 0.),
            50 - (z as i32) / 100 - i32::from(z > 0.),
        )
    }
    fn passo(&mut self, cena: CenaRaro, a: &crate::ilha::Area, treinador: Pe) -> Option<u8> {
        use BuscaRaro::*;
        let base = raro_xz(cena).0;
        let alvo = match self.estado {
            Percurso => {
                if let Some((col, lin)) = a.grade(treinador.0, treinador.1) {
                    let fd = ((col - 50.) * 100., (50. - lin) * 100.);
                    if Self::detectar(cena, fd) {
                        // 800B6D68 guarda um destino único. 800B70C8 troca
                        // a marcha pela corrida no ciclo seguinte.
                        self.mudar(Virar(fd));
                        return None;
                    }
                }
                match (cena, self.volta) {
                    (CenaRaro::Mamemon, false) => (1526., 2716.),
                    (CenaRaro::Piximon, true) => (-758., -1235.),
                    _ => base,
                }
            }
            Virar(fd) => {
                self.mudar(Correr(fd));
                return None;
            }
            Correr(fd) => fd,
            Pausa => {
                self.ciclo += 1;
                if self.ciclo >= 40 {
                    self.mudar(Retomar);
                }
                return None;
            }
            Retomar => base,
        };
        // Os dois alvos de TROP01 já estão na mesma célula. Não inverter
        // a direção de Piximon a cada ciclo por uma diferença de um pixel.
        let mesma = Self::celula(self.xz) == Self::celula(alvo);
        let pulso = self.som(cena);
        let mut colidiu = false;
        if !mesma {
            let (dx, dz) = (alvo.0 - self.xz.0, alvo.1 - self.xz.1);
            let u = (self.tamanho_passo(cena) / dx.hypot(dz).max(0.001)).min(1.);
            let novo = (self.xz.0 + dx * u, self.xz.1 + dz * u);
            let p = a.projetar(50. + novo.0 / 100., 50. - novo.1 / 100.);
            let dist = |p| crate::colisao::distancia(treinador, p);
            colidiu = !a.livre(p.0, p.1)
                || (dist(p) < crate::colisao::separacao(0, cena.id()) && dist(p) <= dist(self.pe));
            if !colidiu {
                self.ang = (p.0 - self.pe.0).atan2(p.1 - self.pe.1);
                self.pe = p;
                self.xz = novo;
            }
        }
        self.ciclo += 1;
        let chegou = Self::celula(self.xz) == Self::celula(alvo);
        match self.estado {
            Percurso if chegou => self.volta = !self.volta,
            Correr(_) if chegou || colidiu => self.mudar(Pausa),
            Retomar if chegou => {
                self.volta = false;
                self.mudar(Percurso);
            }
            _ => {}
        }
        pulso
    }
}
impl Campanha {
    fn posicao_raro(&self, cena: CenaRaro) -> Posicao {
        Posicao {
            p: self.trajeto_raro.pe,
            ang: self.trajeto_raro.ang,
            ..cena.dados().ator
        }
    }
    pub(crate) fn pe_raro(&self) -> Option<Pe> {
        self.raro_na_visita().map(|_| self.trajeto_raro.pe)
    }
    pub(crate) fn xz_raro(&self) -> Option<Pe> {
        self.raro_na_visita().map(|_| self.trajeto_raro.xz)
    }
    pub(crate) fn animacao_raro(&self, area: usize, id: u32, p: Pe) -> Option<(u8, f32)> {
        let cena = self.raro_na_visita()?;
        if self.raro != VisitaRaro::Disponivel
            || cena == CenaRaro::MetalMamemon
            || area != cena.area()
            || id != cena.id()
            || self.pe_raro() != Some(p)
        {
            return None;
        }
        let v = &self.trajeto_raro;
        Some((v.clipe(), v.ciclo as f32 + v.resto))
    }
    pub(crate) fn patrulhar_raro(
        &mut self,
        a: &crate::ilha::Area,
        treinador: Pe,
        dt: f32,
        ns: &mut [Npc],
    ) -> Option<u8> {
        let cena = self.raro_na_visita()?;
        if a.id != cena.area()
            || cena == CenaRaro::MetalMamemon
            || self.raro != VisitaRaro::Disponivel
            || !dt.is_finite()
            || dt <= 0.
        {
            return None;
        }
        let n = ns.iter_mut().find(|n| n.id == cena.id())?;
        let v = &mut self.trajeto_raro;
        v.resto += dt.min(0.25) * 20.;
        let mut som = None;
        while v.resto >= 1. {
            v.resto -= 1.;
            som = v.passo(cena, a, treinador).or(som);
        }
        n.p = v.pe;
        n.ang = v.ang;
        som
    }
}

#[cfg(test)]
mod testes_patrulha_raro {
    use super::*;
    use crate::colisao::{distancia, separacao};
    use crate::ilha::Ilha;
    use std::path::Path;
    use CenaRaro::*;

    fn iniciar(cena: CenaRaro) -> (Campanha, Vec<Npc>) {
        let mut c = Campanha::default();
        c.entrar(cena.area());
        c.sorte = 102;
        let mut ns = Vec::new();
        c.povoar_hora(cena.area(), 12, &mut ns);
        assert_eq!(c.pe_raro(), Some(cena.dados().ator.p));
        (c, ns)
    }
    fn ilha() -> Ilha {
        Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"))
    }

    #[test]
    fn raros_mamemon_alcanca_os_dois_lados_sem_novo_sorteio() {
        let ilha = ilha();
        let a = ilha.area(19).unwrap();
        let (mut c, mut ns) = iniciar(Mamemon);
        let leste = (987.151, 284.563);
        let oeste = (847., 264.);
        for q in 0..=321 {
            if matches!(q, 0 | 83 | 161 | 241 | 321) {
                let oeste_atual = matches!(q, 83 | 241);
                let t = if oeste_atual { oeste } else { leste };
                let p = c.pe_raro().unwrap();
                assert_eq!(p, ns[0].p);
                assert_eq!(p.0 < 900., oeste_atual);
                assert!(a.livre(t.0, t.1) && a.saida(t.0, t.1).is_none());
                let d = distancia(t, p);
                let min = separacao(0, 137);
                assert!(d >= min && d < (min + 21.).max(48.), "q{q} d={d}");
                if matches!(q, 83 | 161) {
                    assert!(super::testes::acessivel_desde(a, &ns, ns[0], a.inicio()));
                }
            }
            let slot = c.patrulhar_raro(a, leste, 0.05, &mut ns);
            assert_eq!(slot, matches!(q % 14, 3 | 10).then_some(26));
            assert!(a.livre(ns[0].p.0, ns[0].p.1));
            assert_eq!(c.sorte, 102);
        }
    }

    #[test]
    fn raros_contato_congela_posicao_ate_a_despedida() {
        let ilha = ilha();
        let a = ilha.area(19).unwrap();
        let (mut c, mut ns) = iniciar(Mamemon);
        for _ in 0..83 {
            c.patrulhar_raro(a, (847., 264.), 0.05, &mut ns);
        }
        let pe = c.pe_raro().unwrap();
        let xz = c.xz_raro();
        assert!(pe.0 < 850.);
        let conferir = |c: &mut Campanha| {
            let mut ns = vec![];
            c.povoar_hora(19, 20, &mut ns);
            assert_eq!(c.patrulhar_raro(a, (847., 264.), 0.25, &mut ns), None);
            assert_eq!(ns[0].p, pe);
            assert_eq!(c.pe_raro(), Some(pe));
            assert_eq!(c.xz_raro(), xz);
        };
        assert!(c.convidar_raro(Mamemon));
        conferir(&mut c);
        for _ in 0..=1 {
            c.proxima_fala().unwrap();
            conferir(&mut c);
        }
        let n = c.aceitar_raro(Mamemon).unwrap();
        assert!(n.combate);
        assert_eq!(n.p, pe);
        conferir(&mut c);
        c.vitoria(19, 137).unwrap();
        for _ in 2..=6 {
            c.proxima_fala().unwrap();
            conferir(&mut c);
        }
        c.proxima_fala().unwrap();
        assert_eq!(c.fala_raro(), Some((Mamemon, 7)));
        assert_eq!(c.xz_raro(), None);
        assert_eq!(c.pe_raro(), None);
    }

    #[test]
    fn raros_alarme_estrito_independe_do_ponto_atual_e_mira_uma_vez() {
        assert!(!TrajetoRaro::detectar(Piximon, (-968., -1235.)));
        assert!(TrajetoRaro::detectar(Piximon, (-967., -1235.)));
        assert!(!TrajetoRaro::detectar(Mamemon, (2848., 1343.)));
        assert!(TrajetoRaro::detectar(Mamemon, (2848., 1344.)));
        assert!(!TrajetoRaro::detectar(Mamemon, (1526., 2716.)));
        assert!(!TrajetoRaro::detectar(MetalMamemon, (-1702., -115.)));
        let ilha = ilha();
        let a = ilha.area(19).unwrap();
        let (mut c, mut ns) = iniciar(Mamemon);
        for _ in 0..83 {
            c.patrulhar_raro(a, (847., 264.), 0.05, &mut ns);
        }
        let t = Mamemon.dados().ator.p;
        c.patrulhar_raro(a, t, 0.05, &mut ns);
        let BuscaRaro::Virar(alvo) = c.trajeto_raro.estado else {
            panic!("não notou o treinador")
        };
        let longe = (847., 264.);
        c.patrulhar_raro(a, longe, 0.05, &mut ns);
        assert_eq!(c.trajeto_raro.estado, BuscaRaro::Correr(alvo));
        for _ in 0..100 {
            c.patrulhar_raro(a, longe, 0.05, &mut ns);
            if c.trajeto_raro.estado == BuscaRaro::Pausa {
                break;
            }
        }
        assert_eq!(c.trajeto_raro.estado, BuscaRaro::Pausa);
        for _ in 0..39 {
            c.patrulhar_raro(a, longe, 0.05, &mut ns);
        }
        assert_eq!(c.trajeto_raro.estado, BuscaRaro::Pausa);
        c.patrulhar_raro(a, longe, 0.05, &mut ns);
        assert_eq!(c.trajeto_raro.estado, BuscaRaro::Retomar);
        c.patrulhar_raro(a, longe, 0.05, &mut ns);
        assert_eq!(c.trajeto_raro.estado, BuscaRaro::Percurso);
    }
    #[test]
    fn raros_piximon_na_mesma_celula_e_metal_em_reposo() {
        let ilha = ilha();
        for (cena, t) in [
            (Piximon, (329.741, 136.816)),
            (MetalMamemon, (510.624, 367.551)),
        ] {
            let (mut c, mut ns) = iniciar(cena);
            let a = ilha.area(cena.area()).unwrap();
            let inicio = c.pe_raro();
            for q in 0..64 {
                let som = c.patrulhar_raro(a, t, 0.05, &mut ns);
                assert_eq!(som, (cena == Piximon && q % 16 == 10).then_some(9));
                assert_eq!(c.pe_raro(), inicio);
            }
        }
    }
}
