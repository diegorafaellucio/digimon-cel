// Monte Infinito. Os quatro encontros usam gatilhos de cenário.
// Airdramon, Devimon e MetalGreymon só somam prosperidade no desfecho.
#[derive(Deserialize)]
struct Monte {
    lutas: Vec<ChefeMonte>,
    margem: Vec<(i32, i32)>,
    volta: (f32, f32),
}
#[derive(Deserialize)]
struct ChefeMonte {
    #[serde(flatten)]
    pos: Posicao,
    #[serde(flatten)]
    ficha: Adversario,
    recuo: Option<(f32, f32)>,
}
fn chefe_monte(area: usize) -> Option<&'static ChefeMonte> {
    dados().monte.lutas.iter().find(|n| n.pos.area == area)
}
fn flag_monte(a: usize) -> u16 {
    match a {
        204 => 88,
        247 => 321,
        254 => 254,
        222 => 326,
        _ => unreachable!(),
    }
}
pub fn volta_monte() -> (f32, f32) {
    dados().monte.volta
}
pub fn recuo_monte() -> (f32, f32) {
    chefe_monte(254).unwrap().recuo.unwrap()
}
impl Campanha {
    fn anunciar_monte(&mut self) -> Option<String> {
        if !self.recrutou(5)
            || self.flags.contains(&50)
            || self.prosperidade() < 50
            || matches!(self.parceiro,0..=4|15..=18|29..=32|43..=46)
        {
            return None;
        }
        if self.marcar(354) {
            self.falas.extend([
                (0, "O que aconteceu?".into()),
                (117, "A entrada do Monte Infinito apareceu!".into()),
                (0, "O quê? Sério? Onde?".into()),
                (117, "Atrás da cachoeira da cidade.".into()),
                (0, "Nossa, tão perto!".into()),
                (
                    117,
                    "Acredito que nosso último inimigo está no Monte Infinito.".into(),
                ),
                (0, "Então é o último desafio. Eu vou!".into()),
                (
                    117,
                    "Boa sorte! Mas sem pressa. Só vá quando estiver preparado.".into(),
                ),
            ]);
            return Some("Eu estava esperando por você. Finalmente chegou o dia!".into());
        }
        None
    }
    fn chegada_monte(&mut self, a: usize) {
        self.visita_monte = VisitaMonte::default();
        for f in [88, 321, 254, 326, 355] {
            self.mudar(f, 0);
        }
        // O comando CE4B 3C01 de 479762 chama a recuperação na chegada
        // da própria luta. Visitas posteriores ao quarto via 205 não repetem.
        if a == 206
            && self.local == Some(204)
            && self.flag(355)
            && self.flag(88)
            && !self.finalizou()
        {
            self.mudar(355, 1);
        }
    }
    fn elenco_monte(&self, area: usize, ns: &mut Vec<Npc>) {
        if area == 206 && self.etapa(355) != 0 {
            ns.clear();
            // 206/60, 0548 oculta Botamon e 7546/7547 traz Jijimon.
            for (id, p, ang) in [
                (131, (310.422, 117.970), -2.24324),
                (117, (199.484, 124.587), -2.61697),
                (138, (125.945, 94.308), 0.52077),
            ] {
                if id != 138 || self.flag(214) {
                    Posicao { area, id, p, ang }.inserir(ns, false, None);
                }
            }
            return;
        }
        let Some(n) = chefe_monte(area) else {
            return;
        };
        if area == 204 && !matches!(self.fala_monte(), Some((CenaMonte::Airdramon, _))) {
            return;
        }
        // MAPHEAD 13754 e 13946 escolhe os atores uma vez por visita.
        // Os selvagens só aparecem na próxima entrada após o confronto.
        if matches!(area, 247 | 254) && self.visita_monte.partiu {
            ns.clear();
            return;
        }
        if self.flags.contains(&flag_monte(area)) {
            return;
        }
        if area != 204 {
            ns.clear();
        }
        n.pos.inserir(ns, false, Some(n.ficha));
    }
    pub fn passagem_monte(&self, grade: Option<(f32, f32)>) -> bool {
        if !(self.flags.contains(&354) && self.flags.contains(&88)) {
            return false;
        }
        // Faixa 58 de TWNA02. Na malha unificada a margem entre as duas
        // metades da queda d'água fica fora da superfície caminhável.
        grade.is_some_and(|(x, y)| dados().monte.margem.contains(&(x as i32, y as i32)))
    }
    pub fn guarda_monte(&self, a: usize, d: usize) -> bool {
        matches!((a, d), (247, 248) | (222, 225)) && !self.flags.contains(&flag_monte(a))
    }
    fn vitoria_monte(&mut self, a: usize, id: u32) -> Option<String> {
        let chefe = chefe_monte(a)?;
        let f = flag_monte(a);
        if self.local != Some(a) || chefe.pos.id != id || self.etapa(f) != 3 || self.flag(f) {
            return None;
        }
        if !self.visita_monte.duelo {
            return None;
        }
        self.mudar(f, 4);
        Some(
            match a {
                204 => "Airdramon derrotado.",
                247 => "Devimon derrotado.",
                254 => "Megadramon derrotado.",
                222 => "MetalGreymon derrotado.",
                _ => unreachable!(),
            }
            .into(),
        )
    }
    fn fechar_guarda(&mut self, a: usize) {
        self.marcar(flag_monte(a));
        self.visita_monte.partiu = true;
        self.visita_monte.duelo = false;
        self.mudar(flag_monte(a), 0);
        if a == 204 {
            self.marcar(355);
            self.marcar(354);
            self.embarque = Some((206, 1));
        }
    }
}

pub fn cena_monte(j: &mut crate::jogo::Jogo, a: usize, cel: u8, interagir: bool) -> bool {
    disparar_monte(j, a, cel, interagir)
}
