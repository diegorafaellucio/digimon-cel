// FACT07. DG.SCN 444774 e 444840 ativam respectivamente os objetos 1 e 0,
// tocam 8/2 e esperam 20 ciclos. FD4E inicia a marcha sem um FD4A antes
// da viagem. O alvo no outro lado da parede serve de direção, nunca de spawn.
#[derive(Clone, Copy)]
struct PortaFatorial {
    cel: u8,
    q: f32,
    ouvido: f32,
}

impl PortaFatorial {
    fn nova(original: bool, area: usize, s: Saida) -> Option<Self> {
        (original && area == 158 && matches!((s.gatilho, s.destino), (81, 159 | 160) | (82, 162)))
            .then_some(Self {
                cel: s.gatilho,
                q: 0.,
                ouvido: -1.,
            })
    }

    // Apenas a fração posterior à abertura conta para o escurecimento normal.
    fn avancar(&mut self, dt: f32) -> f32 {
        let restante = (20. - self.q).max(0.) / 20.;
        self.q += dt * 20.;
        if (self.q - 20.).abs() < 0.0001 {
            self.q = 20.;
        }
        (dt - restante).max(0.)
    }

    fn tocar(&mut self, mut tocar: impl FnMut(u8)) {
        if self.ouvido < 0. {
            tocar(73);
        }
        if self.ouvido < 23. && self.q >= 23. {
            if let Some(slot) = crate::atores::som_fatorial(0, 2, 3) {
                tocar(slot);
            }
        }
        self.ouvido = self.q;
    }

    fn alvo(self) -> P {
        let (x, z) = if self.cel == 81 {
            (-1999., 800.)
        } else {
            (683., 4120.)
        };
        (50. + x / 100., 50. - z / 100.)
    }

    fn treinador(self, a: &Area, pe: P) -> (P, f32) {
        let (u, v) = self.alvo();
        let (x, y) = a.grade(pe.0, pe.1).unwrap_or((u, v));
        let (dx, dy) = (u - x, v - y);
        // BOYS #2 avança 400 em 20 ciclos. Só projetar durante o fade.
        let f = ((self.q - 20.) * 0.2 / dx.hypot(dy).max(0.001)).clamp(0., 1.);
        (a.projetar(x + f * dx, y + f * dy), dx.atan2(dy))
    }
}

impl Passeio {
    pub(crate) fn esperando_porta_fatorial(&self) -> bool {
        self.porta_fatorial.is_some_and(|p| p.q < 20.)
    }
    pub(crate) fn em_porta_fatorial(&self) -> bool {
        self.porta_fatorial.is_some()
    }
    pub(crate) fn sons_porta_fatorial(&mut self, s: &mut crate::som::Som) {
        if let Some(p) = &mut self.porta_fatorial {
            p.tocar(|slot| s.efeito(slot));
        }
    }
}

// Portas no plano dos dois vãos da malha de FACT07. A folha retangular
// e o motivo luminoso seguem o painel do TIM no MAP a partir de +66376.
// A translação linear aproxima o movimento. Não alterar o z dos atores.
fn portas_fatorial(t: &mut Tela, cam: &Camera, mov: Option<PortaFatorial>) {
    for (cel, ini, fim) in [
        (81, (55., 52.), (109., 280.)),
        (82, (355., 0.), (449., 73.)),
    ] {
        let subida = mov.filter(|p| p.cel == cel).map_or(0., |p| p.q / 20.);
        if subida >= 1. {
            continue;
        }
        let (x0, y0) = cam.tela(ini);
        let (x1, y1) = cam.tela(fim);
        for sy in y0.max(0.) as usize..(y1.ceil() as usize).min(H) {
            let y = cam.y + (sy as f32 + 0.5) / cam.zoom;
            for sx in x0.max(0.) as usize..(x1.ceil() as usize).min(W) {
                let x = cam.x + (sx as f32 + 0.5) / cam.zoom;
                let (u, v) = if cel == 81 {
                    let base = 142. + (118. - x) / 0.45;
                    ((base - 164.) / 116., 1. + (y - base) / 111.)
                } else {
                    ((x - 355.) / 94., 1. + (y - 73.) / 100.)
                };
                let v = v + subida;
                if !(0.0..1.).contains(&v) || !(0.0..1.).contains(&u) {
                    continue;
                }
                let dx = (u - 0.5).abs();
                let e = (0.5 - dx).min(v.min(1. - v));
                let placa = if e < 0.018 {
                    0x132233
                } else if e < 0.034 {
                    0xabffa0
                } else if e < 0.047 {
                    0x399b75
                } else if e < 0.08 {
                    if u < 0.08 || v < 0.08 {
                        0x67788b
                    } else {
                        0x192639
                    }
                } else if e < 0.094 {
                    0x121f2c
                } else if (0.33..0.53).contains(&v) && dx < (v - 0.33) * 0.81 {
                    if v < 0.504 {
                        0xcaff95
                    } else {
                        0x60ba77
                    }
                } else if v > 0.80 && v < 0.86 && dx < 0.34 {
                    if ((u + v) * 16.) as i32 % 2 == 0 {
                        0x8ba48e
                    } else {
                        0x17252f
                    }
                } else if (v * 8.).fract() < 0.038 {
                    0x202e41
                } else {
                    lerp(0x50637a, 0x202c40, (v * 204. + dx * 88.) as u32)
                };
                t.px[sy * W + sx] = placa;
            }
        }
    }
}

#[cfg(test)]
mod testes_portas_fatorial {
    use super::*;
    fn saida(gatilho: u8, destino: usize) -> Saida {
        Saida {
            x: 0.,
            y: 0.,
            gatilho,
            destino,
            chegada: (0., 0.),
        }
    }

    #[test]
    fn portas_da_grade_e_alvos_do_roteiro() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let a = ilha.area(158).unwrap();
        assert_eq!(a.codigo, "FACT07");
        for (cel, destino, pe, alvo) in [
            (81, 159, (101., 275.), (2.617, 258.508)),
            (81, 160, (101., 275.), (2.617, 258.508)),
            (82, 162, (376., 100.), (410.845, 55.166)),
        ] {
            assert_eq!(a.celula(pe.0, pe.1), cel);
            let s = saida(cel, destino);
            let mut p = PortaFatorial::nova(true, 158, s).unwrap();
            let (u, v) = p.alvo();
            assert!(dist(a.projetar(u, v), alvo) < 0.01);
            assert!(ilha.area(destino).unwrap().spawn(0).is_some());
            assert!(PortaFatorial::nova(false, 158, s).is_none());
            assert!(PortaFatorial::nova(true, 157, s).is_none());
            assert_eq!(p.avancar(1.), 0.);
            assert!(dist(p.treinador(a, pe).0, pe) < 0.01);
            p.avancar(0.15);
            assert!(dist(p.treinador(a, pe).0, alvo) < dist(pe, alvo));
        }
        assert!(PortaFatorial::nova(true, 158, saida(51, 157)).is_none());
    }

    #[test]
    fn vinte_ciclos_antes_da_marcha_sem_repetir_som() {
        let mut p = PortaFatorial::nova(true, 158, saida(81, 160)).unwrap();
        let mut sons = Vec::new();
        p.tocar(|s| sons.push(s));
        for _ in 0..19 {
            assert_eq!(p.avancar(0.05), 0.);
            p.tocar(|s| sons.push(s));
        }
        assert_eq!(sons, [73]);
        assert!((p.avancar(0.20) - 0.15).abs() < 0.0001);
        p.tocar(|s| sons.push(s));
        p.tocar(|s| sons.push(s));
        assert_eq!(sons, [73, 18]);
    }

    #[test]
    fn folha_recolhe_so_no_vao_acionado() {
        let mut t = Tela::nova();
        let cam = Camera {
            x: 0.,
            y: 0.,
            zoom: 2.,
        };
        let mut p = PortaFatorial::nova(true, 158, saida(81, 159)).unwrap();
        for (q, visivel) in [(0., true), (10., false), (20., false)] {
            t.px.fill(0);
            p.q = q;
            portas_fatorial(&mut t, &cam, Some(p));
            assert_eq!(t.px[374 * W + 164] != 0, visivel);
            assert_ne!(t.px[64 * W + 804], 0);
            assert_eq!(t.px[374 * W + 500], 0);
        }
    }
}
