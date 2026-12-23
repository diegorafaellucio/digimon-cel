// Elementos móveis da Floresta Amida. As posições são projetadas da
// grade do disco, incluindo o eixo z do recuo após cada disparo.
#[derive(Clone, Copy)]
struct Disparo {
    origem: P,
    fim: P,
    impacto: P,
    dano: i32,
    tempo: f32,
}
pub(crate) fn fachada(x: f32, y: f32) -> bool {
    // Mesma matriz e planta da fachada de praca-clinica.mesh.
    let (s, c) = 0.3f32.sin_cos();
    let u = (x - 200.) * c + (y - 449.) * s / 0.6;
    let v = -(x - 200.) * s + (y - 449.) * c / 0.6;
    (-145. ..=0.).contains(&u) && (-80. ..=164.).contains(&v)
        || (0. ..=23.).contains(&u) && (80. ..=164.).contains(&v)
}
impl Passeio {
    fn recolocar(&mut self, a: &Area, p: P) {
        self.p = p;
        self.apoio = parceiro(a, p);
        self.trilha.clear();
    }
    fn amida(&mut self, j: &mut Jogo, a: &Area, ilha: &Ilha, dt: f32) {
        use crate::campanha::Passo;
        if let Some(mut tiro) = self.tiro.take() {
            tiro.tempo += dt;
            if tiro.tempo < 0.82 {
                let q = ((tiro.tempo - 0.19) / 0.34).clamp(0., 1.);
                let p = (
                    tiro.origem.0 + (tiro.fim.0 - tiro.origem.0) * q,
                    tiro.origem.1 + (tiro.fim.1 - tiro.origem.1) * q,
                );
                if a.livre(p.0, p.1) {
                    self.recolocar(a, p)
                }
                self.tiro = Some(tiro)
            } else {
                self.recolocar(a, tiro.fim);
                if j.f.pv <= 1 {
                    j.f.campanha.resgatar();
                    crate::original::continuacao(j);
                }
            }
            return;
        }
        match j.f.campanha.amida() {
            Passo::Conversa => {
                crate::original::continuacao(j);
            }
            Passo::Bosque => {
                if let Some(p) = ilha.area(79).and_then(|m| m.spawn(0)) {
                    self.passagem = Some(Saida {
                        x: self.p.0,
                        y: self.p.1,
                        destino: 79,
                        chegada: p,
                        gatilho: 71,
                    });
                }
            }
            Passo::Tiro(z) => {
                // SCRIPT_OP_DEAL_DAMAGE, pstat 200 = 50. Sem nocaute.
                let dano = (j.f.max / 2).min((j.f.pv - 1).max(0));
                j.f.pv -= dano;
                let (x, _) = a.grade(self.p.0, self.p.1).unwrap();
                let linha = 50. - z as f32 / 100.;
                let fim = (0..=12)
                    .flat_map(|i| [x - i as f32 * 0.5, x + i as f32 * 0.5])
                    .map(|x| a.projetar(x, linha))
                    .find(|p| a.livre(p.0, p.1))
                    .unwrap_or(self.p);
                self.tiro = Some(Disparo {
                    origem: self.p,
                    fim,
                    impacto: self.apoio,
                    dano,
                    tempo: 0.,
                });
            }
            Passo::Livre => {}
        }
    }
    fn portoes(&self, t: &mut Tela, cam: &Camera, a: &Area, j: &Jogo) {
        let Some(alvo) = j.f.campanha.alvo_amida() else {
            return;
        };
        for (i, col) in [34., 50., 65.5].into_iter().enumerate() {
            let (x, y) = cam.tela(a.projetar(col, 9.8));
            if y < -8. || y > H as f32 + 90. {
                continue;
            }
            let (x, y) = (x as i32, y as i32);
            let certo = alvo as usize == 68 + i;
            let cor = if certo { 0x64ffcc } else { 0xff8164 };
            t.sombra(x as f32, y as f32, 32., 168.);
            for s in [-1, 1] {
                t.caixa(x + s * 22 - 5, y - 42, 10, 43, 3, 0x472718, 256);
                t.caixa(x + s * 22 - 3, y - 40, 5, 36, 2, 0xb87a49, 256);
            }
            t.caixa(x - 39, y - 78, 78, 59, 11, 0x392332, 256);
            t.caixa(x - 36, y - 76, 72, 53, 9, 0xeaaa62, 256);
            t.caixa(x - 32, y - 72, 64, 45, 7, 0x183144, 256);
            for s in [-1, 1] {
                t.caixa(x + s * 26 - 2, y - 52, 4, 5, 2, SUN, 256);
            }
            if certo {
                t.caixa(x - 18, y - 68, 36, 36, 18, cor, 256);
                t.caixa(x - 12, y - 62, 24, 24, 12, 0x183144, 256);
            } else {
                for h in -13..=13 {
                    for s in [-1, 1] {
                        t.caixa(x + s * h - 3, y - 53 + h, 7, 7, 3, cor, 256);
                    }
                }
            }
        }
    }
}
impl Disparo {
    fn desenhar(&self, t: &mut Tela, cam: &Camera) {
        let (x, y) = cam.tela(self.impacto);
        let (x, y) = (x as i32, (y - 61.) as i32);
        let k = (self.tempo / 0.22).min(1.);
        if self.tempo < 0.32 {
            let topo = ((y + 150) as f32 * k) as i32 - 150;
            for (w, c) in [(11, 0xff4c36), (5, 0xffbe38), (2, WHITE)] {
                t.caixa(x - w, topo - 145, 2 * w + 1, 145, w, c, 230)
            }
        }
        if self.tempo > 0.14 {
            let q = (self.tempo - 0.14) / 0.68;
            for i in 0..13 {
                let (sy, sx) = (i as f32 * std::f32::consts::TAU / 13.).sin_cos();
                let len = 13. + q * 119.;
                let w = (12. * (1. - q)).max(1.) as i32;
                t.caixa(
                    x + (sx * len) as i32 - w,
                    y + (sy * len + 68. * q * q) as i32 - w,
                    2 * w,
                    2 * w,
                    w,
                    if i % 2 == 0 { SUN } else { WHITE },
                    241,
                )
            }
            let y = (y - 85 - (q * 58.) as i32).max(68);
            t.caixa(x - 67, y - 21, 134, 42, 15, INK, 248);
            t.centro(x, y, &format!("-{} PV", self.dano), 22, 0xff8868)
        }
    }
}
