// Cada visita é persistida apenas ao terminar a fuga. Nos cinco mapas o
// ator do evento é o 171 e quem entra para a cidade é a espécie 53.
#[derive(Deserialize)]
struct Esconderijo {
    #[serde(flatten)]
    ator: Posicao,
    exige: Vec<u16>,
    flag: u16,
    pergunta: String,
    resposta: String,
    fuga: (f32, f32),
}

impl Campanha {
    fn esconderijo(&self, area: usize) -> Option<&'static Esconderijo> {
        dados().nanimon.iter().find(|n| {
            n.ator.area == area
                && n.exige.iter().all(|f| self.flags.contains(f))
                && !self.flags.contains(&n.flag)
                && !self.flags.contains(&253)
        })
    }

    fn elenco_nanimon(&self, area: usize, ns: &mut Vec<Npc>) {
        if dados().nanimon.iter().any(|n| n.ator.area == area) {
            ns.retain(|n| n.id != 171);
            if let Some(n) = self.esconderijo(area) {
                n.ator.inserir(ns, false, None);
            }
        }
    }

    pub fn espacos_mochila(&self) -> usize {
        if self.flags.contains(&48) {
            30
        } else if self.flags.contains(&47) {
            20
        } else {
            10
        }
    }

    fn concluir_fuga(&mut self, area: usize) -> Option<usize> {
        if self.local != Some(area) {
            return None;
        }
        let n = self.esconderijo(area)?;
        self.marcar(n.flag);
        // Reconstituir o contador de visitas do disco sem um segundo campo
        // no cartão. A ordem e o número de vezes que o mapa recarrega não importam.
        match dados()
            .nanimon
            .iter()
            .filter(|n| self.flags.contains(&n.flag))
            .count()
        {
            1 => {
                self.marcar(47);
            }
            5 => {
                self.marcar(48);
                self.marcar(253);
            }
            _ => return None,
        }
        Some(self.espacos_mochila())
    }
}

pub enum VisitaNanimon {
    Pergunta(usize),
    Resposta(usize),
    Fuga(usize, f32),
    Premio,
}

pub fn perguntar_nanimon(j: &mut crate::jogo::Jogo, area: usize) -> bool {
    if j.f.campanha.local != Some(area) || j.pc.nanimon.is_some() {
        return false;
    }
    let Some(n) = j.f.campanha.esconderijo(area) else {
        return false;
    };
    j.pc.resposta = None;
    j.pc.nanimon = Some(VisitaNanimon::Pergunta(area));
    j.dizer(&j.f.jogador.clone(), &n.pergunta);
    true
}

// As oito viradas são seguidas de uma corrida ao ponto indicado no MAP.
// A posição animada só participa da renderização durante a conversa.
pub fn fuga_nanimon(j: &crate::jogo::Jogo, area: usize) -> Option<((f32, f32), f32, bool)> {
    let Some(VisitaNanimon::Fuga(a, t)) = j.pc.nanimon else {
        return None;
    };
    if area != a {
        return None;
    }
    let n = j.f.campanha.esconderijo(area)?;
    let p = n.ator.p;
    let dx = n.fuga.0 - p.0;
    let dy = n.fuga.1 - p.1;
    if t < 0.67 {
        return Some((p, n.ator.ang + t * std::f32::consts::TAU * 2. / 0.67, false));
    }
    let f = ((t - 0.67) / 0.85).min(1.);
    Some(((p.0 + dx * f, p.1 + dy * f), dx.atan2(dy), true))
}

pub fn avancar_nanimon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    som: &mut crate::som::Som,
) {
    use crate::janela::{CLICK, OK, VOLTAR};
    use VisitaNanimon::*;
    let Some(cena) = j.pc.nanimon.take() else {
        return;
    };
    let confirmar = k.nova(CLICK | OK | VOLTAR);
    match cena {
        Fuga(a, t) => {
            if t + dt < 1.52 && !confirmar {
                j.pc.nanimon = Some(Fuga(a, t + dt));
                return;
            }
            if let Some(n) = j.f.campanha.concluir_fuga(a) {
                j.pc.nanimon = Some(Premio);
                j.dizer(&j.f.jogador.clone(), &format!("Achei um Chaveiro dimensional! Agora posso carregar até {n} tipos de itens."));
                som.efeito(2);
            } else {
                j.modo = crate::jogo::Modo::Atlas;
            }
        }
        c if !confirmar => j.pc.nanimon = Some(c),
        Pergunta(a) => {
            if let Some(n) = j.f.campanha.esconderijo(a) {
                j.pc.nanimon = Some(Resposta(a));
                j.dizer("Nanimon", &n.resposta);
                som.efeito(1);
            } else {
                j.modo = crate::jogo::Modo::Atlas;
            }
        }
        Resposta(a) => {
            j.pc.nanimon = Some(Fuga(a, 0.));
            som.efeito(1);
        }
        Premio => {
            j.modo = crate::jogo::Modo::Atlas;
            som.efeito(1);
        }
    }
}
