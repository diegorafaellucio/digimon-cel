// MIST03.MAP, registro 0 e evento 5. A patrulha pertence à visita.
// A inclusão na cidade e a primeira conversa do escultor persistem via flags.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum EstadoKokatorimon {
    #[default]
    Livre,
    Pendente(u8),
    Fala(u8),
    Duelo,
    Revanche,
    Despediu,
}

#[derive(Clone, Default)]
struct VisitaKokatorimon {
    entrada: bool,
    escultor: bool,
    ave: Option<Npc>,
    estado: EstadoKokatorimon,
    xz: (f32, f32),
    trecho: usize,
    ciclo: usize,
    resto: f32,
}

// MIST03 +122. Cada destino XZ é seguido de uma pausa em ciclos.
// Modo 12, alcance zero. A tabela do SLUS 801148DC seleciona rotina
// 800B683C e o teste estrito de 800B6C18 nunca inicia perseguição.
const PATRULHA_KOKATORIMON: [(f32, f32, u8, usize); 4] = [
    (-700., 1321., 4, 60),
    (-700., -300., 4, 20),
    (-1251., -300., 2, 20),
    (-700., -300., 2, 10),
];

impl VisitaKokatorimon {
    // SLUS 800B6B6C, 800B75EC, 800B76A4. O repouso abre em q0.
    // O deslocamento longitudinal vem das raízes ECOC #2 e #4.
    // A curva de giro e o bloqueio entre atores usam o plano do PC.
    fn passo(&mut self, a: &crate::ilha::Area, pe: (f32, f32)) -> bool {
        let Some(n) = self.ave.as_mut() else {
            return false;
        };
        let (x, z, clipe, espera) = PATRULHA_KOKATORIMON[self.trecho / 2];
        if self.trecho % 2 != 0 {
            if self.ciclo >= espera {
                self.trecho = (self.trecho + 1) % 8;
                self.ciclo = 0;
            } else {
                self.ciclo += 1;
            }
            return false;
        }
        let q = self.ciclo % 16;
        let avanco = if clipe == 4 {
            crate::atores::avanco_corrida(168, q as f32 + 1.)
                - crate::atores::avanco_corrida(168, q as f32)
        } else {
            const ECOC: [f32; 17] = [
                0., 12.5, 25., 45., 65., 120., 150., 175., 200., 212.5, 225., 245., 265., 320.,
                350., 375., 400.,
            ];
            ECOC[q + 1] - ECOC[q]
        };
        let (dx, dz) = (x - self.xz.0, z - self.xz.1);
        let d = dx.hypot(dz);
        let u = (avanco / d.max(0.001)).min(1.);
        let (nx, nz) = if u == 1. {
            (x, z)
        } else {
            (self.xz.0 + dx * u, self.xz.1 + dz * u)
        };
        let alvo = a.projetar(50. + nx * 0.01, 50. - nz * 0.01);
        let dist = |p| crate::colisao::distancia(pe, p);
        if !a.livre(alvo.0, alvo.1)
            || (dist(alvo) < crate::colisao::separacao(0, 168) && dist(alvo) <= dist(n.p))
        {
            return false;
        }
        n.ang = (alvo.0 - n.p.0).atan2(alvo.1 - n.p.1);
        n.p = alvo;
        self.xz = (nx, nz);
        self.ciclo += 1;
        // Acaba ao alcançar a célula, não ao coincidir com seu centro.
        let cel = |x: f32, z: f32| ((50. + x / 100.) as i32, (50. - z / 100.) as i32);
        if cel(nx, nz) == cel(x, z) {
            self.trecho += 1;
            self.ciclo = 0;
        }
        q == 0 || q == 8
    }
}

impl Campanha {
    fn chegada_kokatorimon(&mut self, area: usize) {
        let cedo = (4..7).contains(&self.hora);
        if self.kokatorimon.entrada {
            if area == 117 && self.celula == 52 && cedo && !self.flag(250) && !self.flag(174) {
                // DG.SCN 334236 tenta 0647 no registro 0. O SLUS 800B616C
                // rejeita 6 != 168, mas o comando seguinte ainda grava 174.
                self.marcar(174);
            }
            return;
        }
        self.kokatorimon.entrada = true;
        if area == 117 {
            // MAPHEAD 6700..6730. O relógio não substitui o elenco em curso.
            self.flags.retain(|&f| f != 174);
            if cedo && !self.flag(250) {
                let n = atores_pantano(117)[0].ator(true);
                self.kokatorimon.ave = Some(n);
                self.kokatorimon.xz = (-489., 1213.);
                self.marcar(174);
            }
        } else if area == 204 {
            self.kokatorimon.escultor = self.estatua_kokatorimon()
                && !self.greymon_armado()
                && !(self.flag(354) && !self.flag(355))
                && (!self.flag(84) || cedo);
        }
    }

    fn elenco_kokatorimon(&self, ns: &mut Vec<Npc>) -> bool {
        use EstadoKokatorimon::*;
        let Some(mut n) = self.kokatorimon.ave else {
            return false;
        };
        if self.flag(250) && self.kokatorimon.estado != Despediu {
            return false;
        }
        ns.clear();
        if self.pe_kokatorimon().is_some() {
            n.combate = self.kokatorimon.estado == Livre;
            ns.push(n);
        }
        true
    }

    pub(crate) fn pe_kokatorimon(&self) -> Option<(f32, f32)> {
        use EstadoKokatorimon::*;
        if self.flag(250) || matches!(self.kokatorimon.estado, Fala(11 | 12) | Despediu) {
            return None;
        }
        Some(self.kokatorimon.ave?.p)
    }

    pub(crate) fn passo_kokatorimon(&self) -> Option<(u8, f32)> {
        let v = &self.kokatorimon;
        if v.estado != EstadoKokatorimon::Livre
            || v.trecho % 2 != 0
            || self.pe_kokatorimon().is_none()
        {
            return None;
        }
        Some((
            PATRULHA_KOKATORIMON[v.trecho / 2].2,
            v.ciclo as f32 + v.resto,
        ))
    }

    // Uma atualização por quadro de campo. Retorna o pulso de som dos passos.
    pub(crate) fn patrulhar_kokatorimon(
        &mut self,
        a: &crate::ilha::Area,
        pe: (f32, f32),
        dt: f32,
        ns: &mut [Npc],
    ) -> bool {
        if a.id != 117
            || self.local != Some(117)
            || self.pe_kokatorimon().is_none()
            || !dt.is_finite()
            || dt <= 0.
        {
            return false;
        }
        let Some(n) = ns.iter_mut().find(|n| n.id == 168) else {
            return false;
        };
        let v = &mut self.kokatorimon;
        if v.estado == EstadoKokatorimon::Revanche
            && crate::colisao::distancia(pe, n.p)
                >= (crate::colisao::separacao(0, 168) + 21.).max(48.)
        {
            v.estado = EstadoKokatorimon::Livre;
        }
        if v.estado != EstadoKokatorimon::Livre {
            return false;
        }
        v.resto += dt.min(0.25) * 20.;
        let mut som = false;
        while v.resto >= 1. {
            v.resto -= 1.;
            som |= v.passo(a, pe);
        }
        if let Some(ave) = v.ave {
            *n = ave;
        }
        som
    }

    fn iniciar_kokatorimon(&mut self) -> bool {
        use EstadoKokatorimon::*;
        if self.local != Some(117)
            || !matches!(self.kokatorimon.estado, Livre | Revanche)
            || self.pe_kokatorimon().is_none()
            || !self.falas.is_empty()
        {
            return false;
        }
        let Some(e) = encontro(117, 168).filter(|e| e.falas.len() == 13 && e.ficha.is_some())
        else {
            return false;
        };
        self.kokatorimon.estado = Pendente(0);
        self.enfileirar(e, &[0]);
        true
    }

    pub(crate) fn fala_kokatorimon(&self) -> Option<u8> {
        match self.kokatorimon.estado {
            EstadoKokatorimon::Fala(i) => Some(i),
            _ => None,
        }
    }

    fn continuar_kokatorimon(&mut self, exibindo: bool) {
        use EstadoKokatorimon::*;
        match (self.kokatorimon.estado, exibindo) {
            (Pendente(i), true) => self.kokatorimon.estado = Fala(i),
            (Fala(i @ 1..=11), true) => self.kokatorimon.estado = Fala(i + 1),
            (Fala(12), false) => {
                // DG.SCN 334026..334030. Só após a fala do treinador e a volta da câmera.
                self.marcar(250);
                self.kokatorimon.estado = Despediu;
            }
            _ => {}
        }
    }

    pub(crate) fn inimigo_kokatorimon(&mut self) -> Option<Npc> {
        if self.fala_kokatorimon() != Some(0) || self.flag(250) {
            return None;
        }
        let n = self.kokatorimon.ave?;
        self.kokatorimon.estado = EstadoKokatorimon::Duelo;
        Some(n)
    }

    fn vitoria_kokatorimon(&mut self, e: &Encontro) -> Option<String> {
        use EstadoKokatorimon::*;
        if self.local != Some(117) || self.kokatorimon.estado != Duelo {
            return None;
        }
        self.kokatorimon.estado = Pendente(1);
        self.enfileirar(e, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        Some("Kokatorimon quer conversar.".into())
    }

    pub(crate) fn retorno_kokatorimon(&mut self) {
        if self.kokatorimon.estado == EstadoKokatorimon::Duelo {
            self.kokatorimon.estado = EstadoKokatorimon::Revanche;
        }
    }

    fn sair_kokatorimon(&mut self) {
        use EstadoKokatorimon::*;
        let restantes = match self.kokatorimon.estado {
            Pendente(0) => 1,
            Pendente(1) => 12,
            Fala(i @ 1..=11) => 12 - i,
            _ => 0,
        };
        for _ in 0..restantes {
            self.falas.pop_front();
        }
        self.kokatorimon = VisitaKokatorimon::default();
    }

    // A escultura é independente do turno em que o artista trabalha.
    pub(crate) fn estatua_kokatorimon(&self) -> bool {
        self.flag(250)
    }

    pub(crate) fn bloqueio_estatua_kokatorimon(&self, grade: Option<(f32, f32)>) -> bool {
        // DG.SCN 471936, 007C 0021 0045 0203, SLUS 800C103C.
        self.estatua_kokatorimon()
            && grade.is_some_and(|(x, y)| (33.0..36.0).contains(&x) && (69.0..71.0).contains(&y))
    }

    fn escultor_kokatorimon(&self, ns: &mut Vec<Npc>) {
        ns.retain(|n| n.id != 168);
        if !self.kokatorimon.escultor {
            return;
        }
        if ns.len() >= 3 {
            ns.retain(|n| n.id != 43);
        }
        Posicao {
            area: 204,
            id: 168,
            p: (173.87, 498.977),
            ang: 0.30946,
        }
        .inserir(ns, false, None);
    }

    fn conversa_escultor(&mut self) -> Option<Acao> {
        if !self.kokatorimon.escultor || !self.falas.is_empty() {
            return None;
        }
        if self.marcar(84) {
            // TWNA, evento 8, DG.SCN 475760. Cinco caixas do escultor.
            for texto in [
                "Olhe esta escultura! O que achou?",
                "Que obra-prima! Até eu me surpreendo.",
                "Como assim? Está tirando sarro de mim!",
                "Do que estávamos falando? Ah, deixa para lá.",
            ] {
                self.falas.push_back((168, texto.into()));
            }
            Some(Acao::Fala("Você chegou bem na hora!".into()))
        } else {
            Some(Acao::Fala(
                "Em que imagem eu estava pensando? Quando descobrir, me avise.".into(),
            ))
        }
    }
}

#[cfg(test)]
mod testes_kokatorimon {
    use super::*;

    fn presentes(c: &mut Campanha, area: usize, hora: u32) -> Vec<Npc> {
        let mut ns = vec![];
        c.povoar_hora(area, hora, &mut ns);
        ns
    }

    #[test]
    fn aparicao_exclusiva_conforme_a_hora_da_entrada() {
        let mut c = Campanha::default();
        for (hora, aparece) in [(3, false), (4, true), (6, true), (7, false), (23, false)] {
            c.entrar(116);
            let ns = presentes(&mut c, 117, hora);
            assert_eq!(c.flag(174), aparece);
            assert_eq!(ns.iter().any(|n| n.id == 168), aparece);
            assert_eq!(c.pe_kokatorimon().is_some(), aparece);
            if aparece {
                assert_eq!(ns.len(), 1);
                assert_eq!(ns[0].p, (330.794, 134.801));
                assert!(ns[0].combate);
                assert_eq!(presentes(&mut c, 117, 7)[0].id, 168);
            } else {
                assert!(!c.iniciar_kokatorimon());
            }
        }
        c.campo(117, 52, 10);
        assert!(!presentes(&mut c, 117, 4).iter().any(|n| n.id == 168));
        assert!(c.flag(174));
        assert!(!c.iniciar_kokatorimon());
    }

    #[test]
    fn patrulha_no_piso_com_quatro_paradas_e_passos_sem_repetir() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = crate::ilha::Ilha::nova(&dir);
        let a = ilha.area(117).unwrap();
        let mut c = Campanha::default();
        let mut ns = presentes(&mut c, 117, 4);
        let p = (275., 258.);
        let mut sons = vec![];
        let mut paradas = vec![];
        for q in 1..=223 {
            let antes = c.passo_kokatorimon();
            if c.patrulhar_kokatorimon(a, p, 0.05, &mut ns) {
                sons.push(q);
            }
            assert!(a.livre(ns[0].p.0, ns[0].p.1));
            assert_eq!(c.pe_kokatorimon(), Some(ns[0].p));
            if antes.is_some() && c.passo_kokatorimon().is_none() {
                paradas.push(q);
            }
            if q == 98 {
                assert!(crate::colisao::distancia(ns[0].p, (295.294, 220.318)) < 0.1);
            }
        }
        assert_eq!(paradas, [4, 98, 140, 182]);
        assert_eq!(&sons[..6], &[1, 66, 74, 82, 90, 98]);
        assert_eq!(c.passo_kokatorimon().unwrap().0, 4);
        let mut d = Campanha::default();
        let mut ns2 = presentes(&mut d, 117, 5);
        for _ in 0..446 {
            d.patrulhar_kokatorimon(a, p, 0.025, &mut ns2);
        }
        assert_eq!(ns2[0].p, ns[0].p);
        assert!(d.iniciar_kokatorimon());
        assert!(!d.patrulhar_kokatorimon(a, p, 0.2, &mut ns2));
        assert_eq!(ns2[0].p, ns[0].p);
    }

    fn desafiar(c: &mut Campanha) {
        assert!(c.interagir(117, 168).is_none());
        assert!(c.iniciar_kokatorimon());
        assert!(!c.iniciar_kokatorimon());
        assert!(c.inimigo_kokatorimon().is_none());
        assert_eq!(c.proxima_fala(), Some((168, "Ei, você!".into())));
        assert_eq!(c.fala_kokatorimon(), Some(0));
        let n = c.inimigo_kokatorimon().unwrap();
        assert_eq!((n.id, n.pv, n.bits), (168, 4200, 2800));
        assert!(n.combate && c.inimigo_kokatorimon().is_none());
        assert_eq!(c.fala_kokatorimon(), None);
    }

    #[test]
    fn derrota_sem_credito_e_vitoria_ate_a_ultima_resposta() {
        let mut c = Campanha::default();
        presentes(&mut c, 117, 5);
        assert!(c.vitoria(117, 168).is_none());
        desafiar(&mut c);
        c.retorno_kokatorimon();
        assert!(!presentes(&mut c, 117, 5)[0].combate);
        assert!(c.vitoria(117, 168).is_none());
        assert!(!c.flag(250));
        desafiar(&mut c);
        assert!(c.vitoria(118, 168).is_none());
        assert!(c.vitoria(117, 168).is_some());
        c.retorno_kokatorimon();
        assert!(c.vitoria(117, 168).is_none());
        let e = encontro(117, 168).unwrap();
        let ficha = c.adversario(117, 168).unwrap();
        assert_eq!(ficha.golpes, [44, 42, 11, 97]);
        assert_eq!(ficha.pesos, [50, 10, 30, 10]);
        for i in 1..=12 {
            let f = &e.falas[i as usize];
            assert_eq!(c.proxima_fala(), Some((f.ator, f.texto.clone())));
            assert_eq!(c.fala_kokatorimon(), Some(i));
            assert_eq!(c.pe_kokatorimon().is_some(), i <= 10);
            let ns = presentes(&mut c, 117, 7);
            assert_eq!(ns.len(), usize::from(i <= 10));
            assert!(ns.iter().all(|n| n.id == 168 && !n.combate));
            assert_eq!(c.prosperidade(), 0);
            assert!(!c.estatua_kokatorimon());
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.flag(250) && c.recrutou(50) && c.estatua_kokatorimon());
        assert_eq!(c.prosperidade(), 2);
        assert!(presentes(&mut c, 117, 5).is_empty());
        assert!(c.vitoria(117, 168).is_none());
        c.entrar(116);
        assert!(presentes(&mut c, 117, 5).iter().all(|n| n.id != 168));
        assert!(!c.flag(174));
    }

    #[test]
    fn interrupcao_antes_da_partida_nao_deixa_falas_nem_credito() {
        let mut c = Campanha::default();
        presentes(&mut c, 117, 5);
        desafiar(&mut c);
        c.vitoria(117, 168).unwrap();
        c.proxima_fala().unwrap();
        c.entrar(116);
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.fala_kokatorimon(), None);
        assert!(c.pe_kokatorimon().is_none());
        assert!(!c.estatua_kokatorimon());
    }

    #[test]
    fn seis_celulas_da_estatua_e_duas_conversas_sem_retroceder_o_turno() {
        let mut c = Campanha::default();
        assert!(!c.bloqueio_estatua_kokatorimon(Some((34., 70.))));
        assert!(c.interagir(204, 168).is_none());
        c.marcar(250);
        c.marcar(224);
        let ns = presentes(&mut c, 204, 12);
        assert_eq!(ns.len(), 3);
        for id in [44, 146, 168] {
            assert!(ns.iter().any(|n| n.id == id));
        }
        assert!(!c.flag(84));
        for x in 32..=36 {
            for y in 68..=71 {
                assert_eq!(
                    c.bloqueio_estatua_kokatorimon(Some((x as f32 + 0.5, y as f32 + 0.5))),
                    (33..=35).contains(&x) && (69..=70).contains(&y)
                );
            }
        }
        assert!(!c.bloqueio_estatua_kokatorimon(None));
        assert!(
            matches!(c.interagir(204,168), Some(Acao::Fala(s)) if s == "Você chegou bem na hora!")
        );
        assert!(c.flag(84));
        for _ in 1..5 {
            assert_eq!(c.proxima_fala().unwrap().0, 168);
        }
        assert!(c.proxima_fala().is_none());
        assert!(presentes(&mut c, 204, 15).iter().any(|n| n.id == 168));
        assert!(
            matches!(c.interagir(204,168), Some(Acao::Fala(s)) if s.contains("Quando descobrir"))
        );
        assert!(c.proxima_fala().is_none());
        for (hora, aparece) in [(3, false), (4, true), (6, true), (7, false), (12, false)] {
            c.entrar(180);
            assert_eq!(
                presentes(&mut c, 204, hora).iter().any(|n| n.id == 168),
                aparece
            );
            assert!(c.estatua_kokatorimon());
        }
    }
}
