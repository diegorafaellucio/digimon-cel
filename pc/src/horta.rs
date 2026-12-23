// Eventos 81/83 da horta e 51 da Selva Tropical. O dia da última fruta
// fica na ficha para que sair da vila ou recarregar não reponha o objeto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PontoVerde {
    Tanemon,
    Fruta,
    Broto,
}

// O alcance da placa inclui chão que fica atrás do telhado na vista
// da vila. Na conversa, compor os três no corredor ao norte do canteiro.
// O ponto real da interação, o parceiro e a câmera livre não mudam.
pub fn quadro_horta(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    if area != 204 || !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    if j.f.campanha.recrutou(25) {
        if j.autor != "Vegiemon" {
            return None;
        }
        // Em TWNA04 a casa fica entre a câmera livre e a placa.
        // Compor a conversa ao norte dela, sem deslocar os pés em campo.
        let veg = dados().cidade.iter().find(|m| m.area == area && m.id == 147)?;
        return Some(((417., 122.), 3.15, vec![
            (j.f.amigo, (474., 108.), -1.34, false, 0.),
            (veg.id, (veg.p.0 + 10., 87.), 1.26, false, 0.),
            (0, (417., 107.), -1.27, false, 0.),
        ]));
    }
    if j.autor != "Palmon" || !j.f.campanha.recrutou(46) {
        return None;
    }
    let palmon = dados().cidade.iter().find(|m| m.area == area && m.id == 164)?;
    Some(((278., 137.), 3.15, vec![
        (j.f.amigo, (230., 123.), 1.23, false, 0.),
        (palmon.id, palmon.p, 0.55, false, 0.),
        (0, (322., 124.), -1.27, false, 0.),
    ]))
}

impl PontoVerde {
    pub fn dica(self) -> &'static str {
        match self {
            Self::Tanemon => "X    Falar com Tanemon",
            Self::Fruta => "X    Colher a Planta da chuva",
            Self::Broto => "X    Examinar o broto",
        }
    }
}
impl Campanha {
    pub fn regado(&self) -> bool {
        self.etapa(225) == 1
    }
    pub fn broto_disponivel(&self) -> bool {
        self.local == Some(14) && self.flags.contains(&86) && !self.flags.contains(&225)
    }
    pub fn planta_madura(&self, ultima: u32) -> bool {
        self.recrutou(46) && self.dia.saturating_sub(1) % 30 == 14 && self.dia != ultima
    }
    pub fn verde(&self, grade: Option<(f32, f32)>, ultima: u32) -> Option<PontoVerde> {
        if self.broto_disponivel() && self.celula == 51 && !self.regado() {
            return Some(PontoVerde::Broto);
        }
        if self.local != Some(204) || !self.recrutou(46) {
            return None;
        }
        let (x, y) = grade?;
        match ponto_horta(x as usize, y as usize) {
            81 => Some(PontoVerde::Tanemon),
            83 if self.planta_madura(ultima) => Some(PontoVerde::Fruta),
            _ => None,
        }
    }
    pub fn ouvir_tanemon(&mut self) -> &'static str {
        if !(7..19).contains(&self.hora) {
            return "Zzz...";
        }
        if !self.recrutou(46) || self.prosperidade() < 10 || self.recrutou(25) {
            return "Ah, que delícia! Tomar sol é tão bom...";
        }
        self.marcar(86);
        if self.prosperidade() >= 20 {
            self.falas.extend([
                (44, "Ah, lembrei de uma coisa!".to_owned()),
                (44, "Eu plantei uma Planta da chuva bem ali.".to_owned()),
                (
                    44,
                    "Ela dá frutos por volta do dia 15 de cada ano. Pode pegar!".to_owned(),
                ),
                (0, "Para que serve?".to_owned()),
            ])
        }
        "Já soube? Está crescendo uma planta estranha na Selva Tropical."
    }
    pub fn mais_falas(&self) -> bool {
        !self.falas.is_empty()
    }
    pub fn examinar_broto(&mut self) -> bool {
        if !self.broto_disponivel() || self.celula != 51 || self.regado() {
            return false;
        }
        let Some(e) = encontro(14, 147) else {
            return false;
        };
        if !self.flag(186) {
            self.enfileirar(e, &[2, 3, 4])
        } else {
            self.enfileirar(e, &[0, 1])
        }
        self.enfileirar(e, &[5, 6]);
        true
    }
    pub fn ofertar_planta(&mut self, id: Option<u8>) -> bool {
        if !self.broto_disponivel()
            || self.celula != 51
            || self.regado()
            || !self.flags.contains(&186)
        {
            return false;
        }
        let Some(e) = encontro(14, 147) else {
            return false;
        };
        match id {
            Some(121) => {
                self.mudar(225, 1);
                self.enfileirar(e, &[10, 11, 12, 13, 14, 15]);
                return true;
            }
            Some(_) => self.enfileirar(e, &[9]),
            None => self.enfileirar(e, &[7]),
        }
        false
    }
    fn legumes(&mut self, gosta: bool) {
        if !self.broto_disponivel() || !self.regado() || self.mais_falas() {
            return;
        }
        let Some(e) = encontro(14, 147) else { return };
        self.enfileirar(e, &[if gosta {17} else {18}, 19,20,21,22,23,24,25,26,27]);
    }
}
#[cfg(test)]
mod testes_horta {
    use super::*;
    fn cidade(p: u32) -> Campanha {
        let mut c = Campanha::default();
        c.marcar(246);
        for e in dados()
            .encontros
            .iter()
            .filter(|e| e.especie != 25 && e.especie != 46)
        {
            if c.prosperidade() + e.pontos <= p {
                c.marcar(e.flag);
            }
        }
        assert_eq!(c.prosperidade(), p);
        c.campo(204, 0, 15);
        c.hora = 7;
        c
    }
    #[test]
    fn rumor_horario_e_data() {
        for (p, h, rumor, dica) in [
            (9, 12, false, false),
            (10, 6, false, false),
            (10, 7, true, false),
            (19, 18, true, false),
            (20, 18, true, true),
            (20, 19, false, false),
        ] {
            let mut c = cidade(p);
            c.hora = h;
            c.ouvir_tanemon();
            assert_eq!(c.flags.contains(&86), rumor);
            assert_eq!(c.mais_falas(), dica);
        }
        let mut c = cidade(9);
        for (dia, ultima, ok) in [
            (14, 0, false),
            (15, 0, true),
            (15, 15, false),
            (16, 15, false),
            (45, 15, true),
        ] {
            c.campo(204, 0, dia);
            assert_eq!(c.planta_madura(ultima), ok);
        }
    }
    #[test]
    fn encontro_persiste_sem_premio_duplicado() {
        for opcao in [true, false] {
            let mut c = cidade(10);
            c.campo(14, 51, 15);
            assert!(!c.examinar_broto());
            c.campo(204, 0, 15);
            c.ouvir_tanemon();
            c.campo(14, 51, 15);
            assert!(c.examinar_broto());
            c.marcar(186);
            c.falas.clear();
            assert!(!c.ofertar_planta(Some(38)));
            c.falas.clear();
            assert!(c.examinar_broto());
            c.falas.clear();
            assert!(c.ofertar_planta(Some(121)));
            assert!(!c.ofertar_planta(Some(121)));
            let mut c: Campanha = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
            while c.proxima_fala().is_some() {}
            c.legumes(opcao);
            assert_eq!(c.falas.len(), 10);
            c.creditar_vegiemon();
            assert!(!c.recrutou(25));
            while c.proxima_fala().is_some() {}
            c.creditar_vegiemon();
            assert!(c.recrutou(25));
            assert_eq!(c.prosperidade(), 12);
            c.legumes(opcao);
            assert!(!c.examinar_broto());
            assert_eq!(c.prosperidade(), 12);
        }
    }
}
