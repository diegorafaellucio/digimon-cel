// DGHA02, evento 5. Os índices de 0 a 10 seguem as falas no disco.
// Guardar a cena somente durante a visita. A flag 237 entra no fim.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Bakemon {
    #[default]
    Livre,
    Fala(usize),
    Saiu,
}
impl Campanha {
    fn avancar_bakemon(&mut self, segunda: bool) -> Option<Acao> {
        let e = encontro(35, 157)?;
        let i = match self.bakemon {
            Bakemon::Livre => 0,
            Bakemon::Fala(i @ (2 | 4 | 6)) if segunda != (i == 6) => 10,
            Bakemon::Fala(i @ 0..=6) => i + 1,
            _ => return None,
        };
        self.bakemon = Bakemon::Fala(i);
        if i == 7 {
            self.enfileirar(e, &[8, 9]);
        }
        Some(Acao::Fala(e.falas[i].texto.clone()))
    }

    pub fn fala_bakemon(&self) -> Option<usize> {
        if let Bakemon::Fala(i) = self.bakemon {
            Some(i)
        } else {
            None
        }
    }

    fn continuar_bakemon(&mut self, fala: Option<u32>) {
        self.bakemon = match (self.bakemon, fala) {
            (Bakemon::Fala(7), Some(255)) => Bakemon::Fala(8),
            (Bakemon::Fala(8), Some(0)) => Bakemon::Fala(9),
            (Bakemon::Fala(9), None) => {
                self.marcar(237);
                Bakemon::Saiu
            }
            (Bakemon::Fala(10), None) => Bakemon::Saiu,
            _ => return,
        };
    }

    // MAPHEAD 2876–2918. Dois Tsukaimon durante toda a visita.
    // O grupo com o ator 107 só entra no próximo acesso após o convite.
    fn elenco_cemiterio(&self, ns: &mut Vec<Npc>) {
        if self.bakemon == Bakemon::Livre && self.recrutou(37) {
            return;
        }
        ns.clear();
        for (p, ang) in [
            ((311.206, 445.864), 0.04586),
            ((124.132, 225.972), -0.28930),
        ] {
            ns.push(Npc {
                id: 96,
                p,
                ang,
                combate: true,
                pv: 700,
                bits: 400,
            });
        }
        if matches!(self.bakemon, Bakemon::Livre | Bakemon::Fala(0..=7)) {
            encontro(35, 157).unwrap().ator.inserir(ns, false, None);
        }
    }
}

/// O campo original executa 20 passos de roteiro por segundo.
/// A espera do grito e a do erro estão gravadas em DG.SCN.
/// Na corrida há dez reinícios em intervalos de cinco passos. O
/// restante é uma estimativa da chegada pelo deslocamento de EBAK.
pub fn transicao_bakemon(j: &crate::jogo::Jogo) -> bool {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return false;
    }
    let fim = match j.f.campanha.fala_bakemon() {
        Some(7) => 34.,
        Some(8) => 76.,
        Some(10) => 40.,
        _ => return false,
    };
    j.pc.tempo_fala * 20. + 0.0001 < fim
}

pub fn pose_bakemon(j: &crate::jogo::Jogo) -> (u8, f32) {
    let q = j.pc.tempo_fala * 20.;
    match j.f.campanha.fala_bakemon() {
        Some(7) if q < 34. => (13, q),
        Some(7) if q < 92. => (13, q - 34.),
        Some(8) => (4, if q < 50. { q % 5. } else { q - 50. }),
        Some(10) => (29, q),
        _ => (0, q),
    }
}

pub fn quadro_bakemon(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    if area != 35 || !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let i = j.f.campanha.fala_bakemon()?;
    let mut atores = vec![
        (0, (432., 268.), 1.97, false, 0.),
        (j.f.amigo, (375., 263.), 1.66, false, 0.),
    ];
    let mut centro = (430., 263.);
    if i <= 7 || (i == 10 && transicao_bakemon(j)) {
        atores.push((157, encontro(35, 157)?.ator.p, -0.88, false, 0.));
    } else if i == 8 && transicao_bakemon(j) {
        // DGHA02 123834, contornar a lápide sem cruzar o treinador.
        let u = (j.pc.tempo_fala * 20. / 76.).clamp(0., 1.);
        let x = 486.156 + 69.903 * u - 250. * u * (1. - u).powi(2);
        let y = 225.103 + 185.295 * u;
        let ang = (69.903_f32 - 250. * (1. - u) * (1. - 3. * u)).atan2(185.295);
        atores[0].2 = (x - 432.).atan2(y - 268.);
        atores[1].2 = (x - 375.).atan2(y - 263.);
        atores.push((157, (x, y), ang, true, 0.));
        centro = (430. + 25. * u, 263. + 74. * u);
    }
    Some((centro, 3.2, atores))
}

#[test]
fn bakemon_tres_erros_e_retorno_ao_cemiterio() {
    for erro in [2, 4, 6] {
        let mut c = Campanha::default();
        c.entrar(35);
        for _ in 0..=erro {
            c.interagir(35, 157).unwrap();
        }
        assert_eq!(c.fala_bakemon(), Some(erro));
        assert!(c.interlocutor_presente());
        let Acao::Fala(txt) = c.responder(35, 157, erro != 6).unwrap() else {
            panic!()
        };
        assert_eq!(txt, "Será que deixei ele bravo?");
        assert!(!c.interlocutor_presente());
        assert!(c.proxima_fala().is_none());
        assert!(!c.recrutou(37));
        assert!(c.interagir(35, 157).is_none());
        let mut ns = vec![];
        c.povoar_hora(35, 5, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [96, 96]);
        c.entrar(34);
        c.povoar_hora(35, 12, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [96, 96, 157]);
        assert!(c.interagir(35, 157).is_some());
    }
}
