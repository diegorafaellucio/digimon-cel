// MIST03, DG.SCN 332486..334034. Os comandos do roteiro rodam a 20 Hz.
// A patrulha para no ponto de contato, sem corrigir os pés físicos da dupla.
#[derive(Clone, Copy, Debug)]
pub struct MovimentoKokatorimon {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}

const SAIDA_MIST03: Pe = (-330., -2751.);
const FRENTE_MIST03: Pe = (0.60508327, 0.79616219);

fn projetar_mist03((x, z): Pe) -> Pe {
    let (fy, fz) = FRENTE_MIST03;
    let dz = z + 6600.;
    let k = 927. / (fy * 3800. + fz * dz);
    (384. + x * k, 320. + (fz * 3800. - fy * dz) * k)
}

fn piso_mist03((x, y): Pe) -> Pe {
    let (fy, fz) = FRENTE_MIST03;
    let v = (y - 320.) / 927.;
    let k = 3800. / (fy + v * fz);
    ((x - 384.) * k / 927., (fz - v * fy) * k - 6600.)
}

// 333818..333858. Emite 054E, testa c101 < 10, incrementa e espera dez.
// A décima primeira emissão em q100 é a última. 054A sincroniza a chegada.
// Uma nova emissão reinicia o clipe, mas conserva o avanço acumulado.
fn avanco_mist03(q: f32) -> (f32, f32) {
    let n = (q / 10.).floor().clamp(0., 10.);
    let r = q - 10. * n;
    let avanco =
        n * crate::atores::avanco_corrida(168, 10.) + crate::atores::avanco_corrida(168, r);
    (avanco, r)
}

#[derive(Clone, Copy)]
struct PartidaMist03 {
    piso: Pe,
    distancia: f32,
}

impl PartidaMist03 {
    fn nova(pe: Pe) -> Self {
        let piso = piso_mist03(pe);
        let distancia = (SAIDA_MIST03.0 - piso.0).hypot(SAIDA_MIST03.1 - piso.1);
        Self { piso, distancia }
    }

    fn quadro(self, q: f32) -> (Pe, Option<f32>) {
        let (s, r) = avanco_mist03(q);
        if s >= self.distancia {
            (projetar_mist03(SAIDA_MIST03), None)
        } else {
            let p = interpolar_gc(self.piso, SAIDA_MIST03, s / self.distancia);
            (projetar_mist03(p), Some(r))
        }
    }

    fn duracao(self) -> f32 {
        // Uma posição nova da patrulha pode encurtar a corrida, nunca os
        // dez comandos de espera. Limite defensivo para recursos ausentes.
        (100..=256)
            .find(|&q| avanco_mist03(q as f32).0 >= self.distancia)
            .unwrap_or(256) as f32
    }
}

fn movimento_kokatorimon(c: &Campanha, i: u8, entrada: bool) -> Option<MovimentoKokatorimon> {
    let fim = match (i, entrada) {
        (1, true) | (12, false) => 10.,
        (2 | 5 | 7 | 9 | 12, true) => 20.,
        (10, true) => 5.,
        (10, false) => PartidaMist03::nova(c.pe_kokatorimon()?).duracao(),
        _ => return None,
    };
    Some(MovimentoKokatorimon {
        q: 0.,
        fim,
        entrada,
    })
}

pub(crate) fn abrir_plano_kokatorimon(j: &mut crate::jogo::Jogo) {
    let Some(i) = j.f.campanha.fala_kokatorimon() else {
        return;
    };
    j.pc.tempo_fala = 0.;
    j.pc.cena_kokatorimon = movimento_kokatorimon(&j.f.campanha, i, true);
}

fn gesto_treinador_mist03(i: u8) -> Option<u8> {
    match i {
        2..=4 | 12 => Some(16),
        5..=6 => Some(19),
        7..=9 => Some(7),
        _ => None,
    }
}

// As marcações MMD são amostras inteiras, inclusive q0. O intervalo é
// aberto no começo, exceto na primeira emissão do clipe.
fn sons_gesto_mist03(id: u32, anim: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    if ate <= de {
        return;
    }
    let primeiro = if de == 0. { 0 } else { de.floor() as u32 + 1 };
    // Os gestos são finitos. Não percorrer o tempo que uma fala ficou aberta.
    for q in primeiro..=ate.min(67.).floor() as u32 {
        for som in crate::atores::sons_kokatorimon(id, anim, q) {
            tocar(som);
        }
    }
}

fn sons_partida_mist03(
    partida: PartidaMist03,
    parceiro: u32,
    gesto: f32,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if ate <= de {
        return;
    }
    // Sincronizar os passos de ECOC e o restante de FC #11. O início
    // do gesto pode estar a uma fração de quadro da primeira corrida.
    let mut inicio = de;
    let primeiro = if de == 0. { 0 } else { de.floor() as u32 + 1 };
    for q in primeiro..=ate.floor() as u32 {
        let instante = q as f32;
        sons_gesto_mist03(parceiro, 11, gesto + inicio, gesto + instante, tocar);
        inicio = instante;
        let (s, r) = avanco_mist03(instante);
        if s < partida.distancia {
            for slot in crate::atores::sons_kokatorimon(168, 4, r as u32) {
                tocar(slot);
            }
        }
    }
    sons_gesto_mist03(parceiro, 11, gesto + inicio, gesto + ate, tocar);
}

fn seguir_mist03(j: &mut crate::jogo::Jogo, i: u8) {
    let tempo = j.pc.tempo_fala;
    if !crate::original::continuacao(j) {
        j.pc.origem_kokatorimon = None;
        j.modo = crate::jogo::Modo::Atlas;
    } else if matches!(i, 2 | 3 | 5 | 7) {
        // A fala seguinte não reinicia o gesto. Em 333528 há outro
        // comando #7, portanto 8 → 9 é uma nova emissão.
        j.pc.tempo_fala = tempo;
    }
}

pub(crate) fn animar_kokatorimon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    let Some(i) = j.f.campanha.fala_kokatorimon() else {
        return false;
    };
    let dt = dt.max(0.);
    let tempo = j.pc.tempo_fala * 20.;
    if let Some(mut m) = j.pc.cena_kokatorimon {
        let ate = (m.q + dt * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        let mut tocar = |n| s.efeito(n);
        match (i, m.entrada) {
            (10, true) => sons_gesto_mist03(j.f.amigo, 11, m.q, ate, &mut tocar),
            (10, false) => {
                if let Some(pe) = j.f.campanha.pe_kokatorimon() {
                    sons_partida_mist03(
                        PartidaMist03::nova(pe),
                        j.f.amigo,
                        5. + tempo,
                        m.q,
                        ate,
                        &mut tocar,
                    );
                }
            }
            (12, false) => {
                let gesto = 20. + tempo;
                sons_gesto_mist03(0, 16, gesto + m.q, gesto + ate, &mut tocar);
            }
            _ => {}
        }
        if ate < m.fim {
            m.q = ate;
            j.pc.cena_kokatorimon = Some(m);
        } else {
            j.pc.cena_kokatorimon = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
            } else {
                seguir_mist03(j, i);
                // 0548 remove o ator antes do som 8/10 e do anúncio 255.
                if i == 10 {
                    s.efeito(12);
                }
            }
        }
        return true;
    }
    let avancar = k.nova(OK | CLICK | COMPARAR | VOLTAR);
    if i == 0 && tempo == 0. && (dt > 0. || avancar) {
        // 332486, 8/11. Não repetir em redesenhos dt=0 ou ao abrir a luta.
        s.efeito(117);
    }
    j.pc.tempo_fala += dt;
    let ate = j.pc.tempo_fala * 20.;
    if i == 10 {
        sons_gesto_mist03(j.f.amigo, 11, 5. + tempo, 5. + ate, &mut |n| s.efeito(n));
    } else if let Some(anim) = gesto_treinador_mist03(i) {
        sons_gesto_mist03(0, anim, 20. + tempo, 20. + ate, &mut |n| s.efeito(n));
    }
    if !avancar {
        return true;
    }
    s.efeito(1);
    if i == 0 {
        if let Some(n) = j.f.campanha.inimigo_kokatorimon() {
            j.pc.origem_kokatorimon = None;
            j.modo = crate::jogo::Modo::Atlas;
            j.desafiar(n, 117);
        }
        return true;
    }
    j.pc.cena_kokatorimon = movimento_kokatorimon(&j.f.campanha, i, false);
    if j.pc.cena_kokatorimon.is_none() {
        seguir_mist03(j, i);
    }
    true
}

// Preservar o ponto de contato do ator e do treinador. No plano visual a
// dupla olha para a ave. Quando a cauda do parceiro chega pelo mesmo eixo,
// trocar apenas o apoio de desenho por um ponto livre ao lado da conversa.
fn apoio_mist03(t: Pe, p: Pe, ave: Pe, id: u32) -> Pe {
    let folga = (crate::colisao::separacao(0, id) + 27.).max(57.);
    let y = p.1.clamp(t.1 - 15., t.1 + 4.).max(228.);
    if (p.0 - t.0).abs() >= folga && (p.0 - ave.0).abs() >= folga && p.1 == y {
        return p;
    }
    // As estátuas ao norte encobrem a reação #11 do parceiro em y < 228.
    let esquerda = (t.0.min(ave.0) - folga).max(167.);
    let direita = (t.0.max(ave.0) + folga).min(369.);
    let livre = |x: f32| (x - t.0).abs().min((x - ave.0).abs());
    let lado = if livre(esquerda) + 1. < livre(direita) {
        direita
    } else if livre(direita) + 1. < livre(esquerda) || t.0 <= ave.0 {
        esquerda
    } else {
        direita
    };
    (lado, y)
}

pub(crate) fn quadro_kokatorimon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if area != 117 || j.modo != crate::jogo::Modo::Conversa || !j.f.original {
        return None;
    }
    let c = &j.f.campanha;
    let i = c.fala_kokatorimon()?;
    // A posição da visita ainda permite manter o mesmo quadro depois de 0548.
    let ave = c.kokatorimon.ave?.p;
    let (t, p) = j.pc.origem_kokatorimon.unwrap_or((t, p));
    let id = j.f.amigo;
    let p = apoio_mist03(t, p, ave, id);
    let tempo = j.pc.tempo_fala * 20.;
    let m = j.pc.cena_kokatorimon;
    let entrada = m.is_some_and(|a| a.entrada);
    let saida = m.is_some_and(|a| !a.entrada);
    let q = m.map_or(0., |a| a.q);
    let mut alvo = ave;
    let mut pos = ave;
    let mut corrida = None;
    let mut ang = olhar_gc(ave, t);
    if i > 10 || (i == 10 && saida) {
        let trilha = PartidaMist03::nova(ave);
        let ciclo = if i > 10 { trilha.duracao() } else { q };
        (pos, corrida) = trilha.quadro(ciclo);
        ang = olhar_gc(ave, projetar_mist03(SAIDA_MIST03));
        // Durante a partida 004C renova a mira a cada dez ciclos.
        alvo = trilha.quadro((ciclo / 10.).floor().min(10.) * 10.).0;
    }
    let mut treinador = AtorCanion::novo(0, t, olhar_gc(t, alvo));
    let mut parceiro = AtorCanion::novo(id, p, olhar_gc(p, alvo));
    if let Some(anim) = gesto_treinador_mist03(i) {
        let gesto = if entrada { q } else { 20. + tempo + q };
        treinador = treinador.pose(anim, gesto);
    }
    if i == 10 {
        let gesto = if entrada { q } else { 5. + tempo + q };
        parceiro = parceiro.pose(11, gesto);
    }
    let mut atores = vec![treinador, parceiro];
    if i <= 10 {
        let mut rival = AtorCanion::novo(168, pos, ang);
        if let Some(r) = corrida {
            rival = rival.pose(4, r);
        }
        atores.push(rival);
    }
    let x = (t.0.min(p.0).min(ave.0) + t.0.max(p.0).max(ave.0)) * 0.5;
    let y = t.1.max(p.1).max(ave.1) + 2.;
    let retorno = if i == 12 && saida {
        (q / 10.).clamp(0., 1.)
    } else {
        0.
    };
    // A caixa abre na linha 502. Deixar a base das três silhuetas acima dela.
    let zoom = (364. / (y - t.1.min(ave.1) + 64.)).clamp(2., 3.05);
    Some(PlanoCanion {
        centro: interpolar_gc((x, y), t, retorno),
        zoom: zoom + (2.5 - zoom) * retorno,
        atores,
    })
}

#[cfg(test)]
mod testes_palco_kokatorimon {
    use super::*;
    use crate::{
        janela::{Teclas, OK},
        jogo::{Jogo, Modo},
        som::Som,
    };

    fn perto(a: Pe, b: Pe) {
        assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.01, "{a:?} {b:?}");
    }

    #[test]
    fn mist03_projecao_distancia_da_ronda_e_reemissoes() {
        let destino = (326.967, 440.366);
        perto(projetar_mist03(SAIDA_MIST03), destino);
        for (xz, pe, fim) in [
            ((-489., 1213.), (330.794, 134.801), 84),
            ((-700., 1321.), (308.597, 129.612), 85),
            ((-700., -300.), (295.294, 220.318), 52),
            ((-1251., -300.), (225.469, 220.318), 54),
            ((-714., -1813.), (275.683, 339.552), 22),
        ] {
            perto(projetar_mist03(xz), pe);
            let trilha = PartidaMist03::nova(pe);
            perto(trilha.quadro(0.).0, pe);
            assert!(trilha.quadro(fim as f32 - 1.).1.is_some());
            assert!(trilha.quadro(fim as f32).1.is_none());
            perto(trilha.quadro(fim as f32).0, destino);
            assert_eq!(trilha.duracao(), 100.);
        }
        for i in 0..=10 {
            assert_eq!(avanco_mist03(10. * i as f32), (480. * i as f32, 0.));
        }
        assert_eq!(avanco_mist03(118.), (5680., 18.));
    }

    #[test]
    fn mist03_fc_continua_a_fala_e_os_passos_terminam_na_chegada() {
        let trilha = PartidaMist03::nova((295.294, 220.318));
        let simular = |passo: f32, tempo: f32| {
            let mut sons = vec![];
            let mut tocar = |s| sons.push(s);
            sons_gesto_mist03(5, 11, 0., 5., &mut tocar);
            sons_gesto_mist03(5, 11, 5., 5. + tempo, &mut tocar);
            let mut q = 0.;
            while q < 100. {
                let ate = (q + passo).min(100.);
                sons_partida_mist03(trilha, 5, 5. + tempo, q, ate, &mut tocar);
                sons_partida_mist03(trilha, 5, 5. + tempo, ate, ate, &mut tocar);
                q = ate;
            }
            sons
        };
        for tempo in [0., 3.5, 11., 30., 45.] {
            let tudo = simular(100., tempo);
            assert_eq!(tudo, simular(0.25, tempo));
            assert_eq!(tudo.iter().filter(|&&s| s == 119).count(), 2);
            assert_eq!(tudo.iter().filter(|&&s| s == 10).count(), 11);
        }
        let mut slots = vec![];
        for (id, de, ate) in [(11, 0., 1.), (11, 1., 2.), (55, 24., 25.), (55, 25., 26.)] {
            sons_gesto_mist03(id, 11, de, ate, &mut |n| slots.push(n));
        }
        assert_eq!(slots, [122, 9, 42]);
    }

    #[test]
    fn mist03_duelo_depois_da_fala_credito_depois_da_camera() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        let mut s = Som::silencioso();
        let ok = Teclas {
            novas: OK,
            ..Default::default()
        };
        let t = (275., 258.);
        let p = (275., 290.);
        j.f.original = true;
        j.f.amigo = 5;
        j.explorando = Some(117);
        let mut ns = vec![];
        j.f.campanha.campo(117, 0, 12);
        j.f.campanha.povoar_hora(117, 5, &mut ns);
        let mut ave = ns[0];
        ave.p = (295.294, 220.318);
        j.f.campanha.kokatorimon.ave = Some(ave);
        assert!(falar_pantano(&mut j, 117, ave));
        assert_eq!(j.f.campanha.fala_kokatorimon(), Some(0));
        assert!(j.luta.is_none());
        let plano = quadro_kokatorimon(&j, 117, t, p).unwrap();
        assert_eq!(plano.atores.len(), 3);
        assert_eq!(plano.atores[0].pe, t);
        assert_eq!(plano.atores[2].pe, ave.p);
        assert!(quadro_kokatorimon(&j, 204, t, p).is_none());
        assert!(animar_kokatorimon(&mut j, ok, 0.05, &mut s));
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.luta.take().unwrap().ativo().pv, 4200);
        // A simulação de combate é verificada no percurso, aqui apenas
        // injetamos a notificação de vitória do duelo que acabou de abrir.
        assert!(j.f.campanha.vitoria(117, 168).is_some());
        assert!(crate::original::continuacao(&mut j));
        j.pc.origem_kokatorimon = Some((t, p));
        for i in 1..=12 {
            assert_eq!(j.f.campanha.fala_kokatorimon(), Some(i));
            let fim = match i {
                1 => 10.,
                2 | 5 | 7 | 9 | 12 => 20.,
                10 => 5.,
                _ => 0.,
            };
            assert_eq!(j.pc.cena_kokatorimon.map_or(0., |m| m.fim), fim);
            if fim > 0. {
                assert!(animar_kokatorimon(&mut j, ok, fim / 20., &mut s));
                assert_eq!(j.f.campanha.fala_kokatorimon(), Some(i));
                assert!(j.pc.cena_kokatorimon.is_none());
            }
            let plano = quadro_kokatorimon(&j, 117, t, p).unwrap();
            assert_eq!(plano.atores.len(), if i <= 10 { 3 } else { 2 });
            if i == 10 {
                assert_eq!(plano.atores[1].clipe, Some((11, 5.)));
            }
            assert!(animar_kokatorimon(&mut j, ok, 0.05, &mut s));
            assert!(!j.f.campanha.flag(250));
            if matches!(i, 10 | 12) {
                let fim = if i == 10 { 100. } else { 10. };
                let m = j.pc.cena_kokatorimon.unwrap();
                assert_eq!((m.entrada, m.fim), (false, fim));
                assert!(animar_kokatorimon(&mut j, ok, (fim - 1.) / 20., &mut s));
                assert_eq!(j.f.campanha.fala_kokatorimon(), Some(i));
                assert!(!j.f.campanha.flag(250));
                assert!(animar_kokatorimon(&mut j, ok, 0.1, &mut s));
            }
        }
        assert_eq!(j.modo, Modo::Atlas);
        assert!(j.pc.origem_kokatorimon.is_none());
        assert!(j.f.campanha.flag(250));
        assert_eq!(j.f.campanha.prosperidade(), 2);
    }
}
