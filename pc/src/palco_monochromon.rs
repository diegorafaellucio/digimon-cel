include!("portinhola.rs");

// GCAN11, seções 49 e 199..202 de DG.SCN. Relógio do roteiro em ciclos de
// 1/20 s. O piso e as curvas de raiz permanecem em unidades do MAP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AcaoLoja {
    Troca,
    Entrada,
    Proposta,
    Venda,
    Saida,
    Desistencia,
    Intervalo,
    Fim,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct MovimentoLoja {
    pub(crate) acao: AcaoLoja,
    pub(crate) q: f32,
    pub(crate) fim: f32,
}
const DONO: Pe = (-341., 292.);
const CAIXA: Pe = (133., 292.);
const ACESSO: Pe = (-980., -432.);
const FUNDO: Pe = (-980., 292.);
const PORTA: Pe = (-109., -853.);
const PEDIDO: Pe = (-501., -508.);

fn loja_tela((x, z): Pe) -> Pe {
    let (x, z) = (x + 1940., z + 2380.);
    let d = 463. / (0.55449654 * x + 0.30089491 * 986. + 0.77588391 * z);
    (
        192. + d * (0.81358776 * x - 0.58144214 * z),
        128. + d * (-0.17495298 * x + 0.9536573 * 986. - 0.24480441 * z),
    )
}
fn loja_mapa((x, y): Pe) -> Pe {
    let (u, v) = ((x - 192.) / 463., (y - 128.) / 463.);
    let d = 986. / (0.30089491 + 0.9536573 * v);
    (
        -1940. + d * (0.55449654 + 0.81358776 * u - 0.17495298 * v),
        -2380. + d * (0.77588391 - 0.58144214 * u - 0.24480441 * v),
    )
}
fn loja_dist(a: Pe, b: Pe) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn loja_olhar(a: Pe, b: Pe) -> f32 {
    (b.0 - a.0).atan2((b.1 - a.1) / 0.6)
}

// A última amostra de cada período encerra um passo completo, sem
// deslocamento lateral acumulado. A primeira do próximo ciclo é a mesma.
fn loja_raiz(id: u32, q: f32) -> Pe {
    const D: &[u8; 12436] = include_bytes!("../recursos/dados/passos-monochromon.dat");
    let ler = |k: usize| u32::from_le_bytes(D[k..k + 4].try_into().unwrap());
    let id = if id <= 165 && ler(4 + 8 * id as usize) > 0 {
        id as usize
    } else {
        0
    };
    let pos = ler(4 + 8 * id) as usize;
    let periodo = ler(8 + 8 * id) as usize;
    let q = q.max(0.);
    let base = (q / periodo as f32).floor();
    let n = q.floor() as usize % periodo;
    let par = |i: usize, k| f32::from_bits(ler(pos + 8 * i + k));
    let atual = |k| par(n, k) + (par(n + 1, k) - par(n, k)) * q.fract();
    (atual(0), atual(4) + par(periodo, 4) * base)
}
fn loja_duracao(id: u32, a: Pe, b: Pe) -> f32 {
    let d = loja_dist(a, b);
    (0..=350)
        .find(|&q| loja_raiz(id, q as f32).1 >= d)
        .unwrap_or(350) as f32
}
fn cliente_loja(turno: &Turno) -> u32 {
    turno.fregues().ator.id
}
fn fila_loja(t: &Turno) -> (Pe, Pe) {
    let (a, b) = t.origem.unwrap_or(((190., 175.), (146., 191.)));
    (loja_mapa(a), loja_mapa(b))
}
fn etapas_loja(id: u32, t: Pe, p: Pe) -> [f32; 3] {
    let a = loja_duracao(0, t, ACESSO).max(loja_duracao(165, DONO, CAIXA));
    let b = a + loja_duracao(0, ACESSO, FUNDO).max(loja_duracao(id, p, ACESSO));
    let c = b + loja_duracao(0, FUNDO, DONO).max(loja_duracao(id, ACESSO, FUNDO));
    [a, b, c]
}
fn iniciar_movimento(t: &Turno, id: u32, acao: AcaoLoja) -> MovimentoLoja {
    use AcaoLoja::*;
    let duracao = || loja_duracao(cliente_loja(t), PORTA, PEDIDO);
    let fim = match acao {
        Troca => {
            let (a, b) = fila_loja(t);
            etapas_loja(id, a, b)[2] + 60.
        }
        Entrada => 20. + duracao(),
        Proposta | Venda | Intervalo => 10.,
        Saida => 20. + duracao() + 20.,
        Desistencia => 10. + duracao() + 40.,
        Fim => 40.,
    };
    MovimentoLoja { acao, q: 0., fim }
}

#[derive(Clone, Copy)]
struct FiguraLoja {
    id: u32,
    pe: Pe,
    angulo: f32,
    clipe: u8,
    tempo: f32,
}
impl FiguraLoja {
    fn nova(id: u32, p: Pe, d: Pe, tempo: f32) -> Self {
        let pe = loja_tela(p);
        Self {
            id,
            pe,
            angulo: loja_olhar(pe, loja_tela(d)),
            clipe: 0,
            tempo,
        }
    }
    fn marchar(id: u32, a: Pe, b: Pe, d: Pe, q: f32) -> Self {
        let (lado, avanco) = loja_raiz(id, q);
        let dist = loja_dist(a, b);
        if dist <= avanco {
            return Self::nova(id, b, d, q);
        }
        let u = avanco / dist;
        let v = lado / dist * ((dist - avanco) / 20.).clamp(0., 1.);
        let pe = loja_tela((
            a.0 + (b.0 - a.0) * u - (b.1 - a.1) * v,
            a.1 + (b.1 - a.1) * u + (b.0 - a.0) * v,
        ));
        Self {
            id,
            pe,
            angulo: loja_olhar(loja_tela(a), loja_tela(b)),
            clipe: 2,
            tempo: q,
        }
    }
    fn som(&self) -> Option<u8> {
        if self.clipe != 2 {
            return None;
        }
        let q = self.tempo as u32;
        match self.id {
            165 if matches!(q % 24, 3 | 15) => Some(16),
            80 if matches!(q % 20, 3 | 13) => Some(10),
            68 if matches!(q % 16, 3 | 11) => Some(10),
            99 if q % 16 == 10 => Some(34),
            93 if matches!(q % 20, 2 | 12) => Some(8),
            _ => crate::atores::som_fatorial(self.id, 2, q),
        }
    }
    fn sombra(&self, t: &mut Tela, cam: &Camera) {
        let (x, y) = cam.tela(self.pe);
        let raio = (crate::portes::raio(self.id) * 0.86).clamp(9., 33.);
        t.sombra(x, y, cam.zoom * raio, 115.);
    }
    fn desenhar(&self, t: &mut Tela, a: &Atores, cam: &Camera) {
        let (x, y) = cam.tela(self.pe);
        a.canion(
            self.id,
            self.clipe,
            self.tempo,
            self.angulo,
            x,
            y,
            cam.zoom,
            t,
        );
    }
}
fn troca_loja(id: u32, t: Pe, p: Pe, q: f32) -> [FiguraLoja; 3] {
    let [a, b, c] = etapas_loja(id, t, p);
    let dono = FiguraLoja::marchar(165, DONO, CAIXA, DONO, q);
    let fd = if q < a {
        FiguraLoja::marchar(0, t, ACESSO, FUNDO, q)
    } else if q < b {
        FiguraLoja::marchar(0, ACESSO, FUNDO, DONO, q - a)
    } else {
        FiguraLoja::marchar(
            0,
            FUNDO,
            DONO,
            if q < c + 60. { CAIXA } else { PEDIDO },
            q - b,
        )
    };
    let fc = if q < a {
        FiguraLoja::nova(id, p, ACESSO, q)
    } else if q < b {
        FiguraLoja::marchar(id, p, ACESSO, FUNDO, q - a)
    } else {
        FiguraLoja::marchar(id, ACESSO, FUNDO, DONO, q - b)
    };
    [dono, fd, fc]
}
fn fregues_loja(id: u32, m: Option<MovimentoLoja>, tempo: f32) -> Option<FiguraLoja> {
    use AcaoLoja::*;
    let parado = FiguraLoja::nova(id, PEDIDO, DONO, tempo);
    let Some(m) = m else { return Some(parado) };
    match m.acao {
        Entrada if m.q < 20. => Some(FiguraLoja::nova(id, PORTA, PEDIDO, tempo)),
        Entrada => Some(FiguraLoja::marchar(id, PORTA, PEDIDO, DONO, m.q - 20.)),
        Saida | Desistencia => {
            let inicio = if m.acao == Saida { 20. } else { 10. };
            if m.q < inicio {
                return Some(parado);
            }
            let f = FiguraLoja::marchar(id, PEDIDO, PORTA, PEDIDO, m.q - inicio);
            (f.clipe == 2).then_some(f)
        }
        _ => Some(parado),
    }
}
fn sons_movimento(t: &Turno, id: u32, m: MovimentoLoja, ate: f32, tocar: &mut dyn FnMut(u8)) {
    use AcaoLoja::*;
    let fim = ate.min(m.fim);
    if m.q < 0.001 && fim >= 0.001 {
        match m.acao {
            Venda => tocar(155),
            Desistencia => tocar(156),
            Saida => tocar(157),
            _ => {}
        }
    }
    for n in m.q as u32 + 1..=fim as u32 {
        let mut instante = m;
        instante.q = n as f32;
        match m.acao {
            Troca => {
                let (a, b) = fila_loja(t);
                for f in troca_loja(id, a, b, instante.q) {
                    if let Some(s) = f.som() {
                        tocar(s);
                    }
                }
            }
            Entrada | Saida | Desistencia => {
                if let Some(s) =
                    fregues_loja(cliente_loja(t), Some(instante), 0.).and_then(|f| f.som())
                {
                    tocar(s);
                }
            }
            _ => {}
        }
    }
}

// 49/254 quando a flag 247 está ativa. Animação do EMNO na posição
// original, sem repetir o vendedor da fase temporária de atendimento.
pub fn loja_recrutada(t: &mut Tela, a: &Atores, cam: &Camera, tempo: f32) {
    let dono = evento().ator;
    let f = FiguraLoja {
        id: dono.id,
        pe: dono.p,
        angulo: dono.ang,
        clipe: 28,
        tempo: tempo * 20.,
    };
    f.sombra(t, cam);
    f.desenhar(t, a, cam);
}
fn elenco_loja(turno: &Turno, id: u32, tempo: f32) -> Vec<FiguraLoja> {
    let mov = turno.movimento;
    if let Some(MovimentoLoja {
        acao: AcaoLoja::Troca,
        q,
        ..
    }) = mov
    {
        let (t, p) = fila_loja(turno);
        return troca_loja(id, t, p, q).to_vec();
    }
    let conferencia = matches!(turno.fase, Intervalo | Resultado | Salario)
        || mov.is_some_and(|m| matches!(m.acao, AcaoLoja::Intervalo | AcaoLoja::Fim));
    let mut figuras = vec![
        FiguraLoja::nova(165, CAIXA, DONO, tempo),
        FiguraLoja::nova(0, DONO, if conferencia { CAIXA } else { PEDIDO }, tempo),
        FiguraLoja::nova(id, FUNDO, DONO, tempo),
    ];
    let cliente = mov.map_or_else(
        || {
            matches!(
                turno.fase,
                Pedido | Atendimento | Preco | Oferta | Recusa | Desistencia | Venda | Lucro
            )
        },
        |m| {
            matches!(
                m.acao,
                AcaoLoja::Entrada
                    | AcaoLoja::Proposta
                    | AcaoLoja::Venda
                    | AcaoLoja::Saida
                    | AcaoLoja::Desistencia
            )
        },
    );
    if cliente {
        if let Some(f) = fregues_loja(cliente_loja(turno), mov, tempo) {
            figuras.push(f);
        }
    }
    figuras
}
pub fn cena(t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) {
    let Some(turno) = &j.pc.balcao else {
        return;
    };
    if turno.fase == Convite && turno.movimento.is_none() {
        return;
    }
    let Some(s) = crate::atlas::indice_malha("GCAN11").and_then(|i| m.obter(i)) else {
        return;
    };
    let cam = Camera::nova(s, (192., 153.), 3.35);
    cam.pintar(s, t);
    desenhar_tampo(t, &cam, fase_tampo(turno, j.f.amigo));
    let mut figuras = elenco_loja(turno, j.f.amigo, j.pc.exibicao * 20.);
    // A malha do balcão reforça a tábua e as caixas laterais. Deslocar
    // só o desenho: o chifre fica atrás do treinador e o parceiro não
    // entra no caixote. As paradas e a duração seguem as células do MAP.
    let suavizar = |p: Pe, b: Pe| (1. - loja_dist(p, loja_tela(b)) / 37.).clamp(0., 1.);
    for f in &mut figuras {
        match f.id {
            0 => {
                let u = suavizar(f.pe, DONO);
                f.pe.0 -= 6. * u;
                f.pe.1 -= 6. * u;
            }
            165 => {
                let u = suavizar(f.pe, CAIXA);
                f.pe.0 += 14. * u;
                f.pe.1 -= 9. * u;
                if f.clipe == 0 {
                    f.angulo = -0.78;
                }
            }
            _ if f.id == j.f.amigo => {
                let u = suavizar(f.pe, FUNDO);
                f.pe.0 += 20. * u;
                // Livrar o rosto do parceiro atrás da tábua abaixada.
                f.pe.1 -= u * 10.;
            }
            _ => {}
        }
    }
    figuras.sort_by(|a, b| a.pe.1.total_cmp(&b.pe.1));
    for f in &figuras {
        f.sombra(t, &cam);
    }
    for f in &figuras {
        f.desenhar(t, a, &cam);
    }
}

#[cfg(test)]
mod testes_palco_monochromon {
    use super::*;

    #[test]
    fn monochromon_piso_e_alvos_do_roteiro() {
        for (a, b) in [
            (DONO, (156.074, 128.915)),
            (CAIXA, (209.491, 117.937)),
            (ACESSO, (122.443, 186.453)),
            (FUNDO, (68.747, 146.863)),
            (PORTA, (303.602, 173.647)),
            (PEDIDO, (206.959, 169.859)),
        ] {
            assert!(loja_dist(loja_tela(a), b) < 0.002);
            assert!(loja_dist(loja_mapa(b), a) < 0.03);
        }
        for (id, q) in [(80, 29.), (68, 26.), (99, 20.), (93, 24.)] {
            assert_eq!(loja_duracao(id, PORTA, PEDIDO), q);
            let mov = |acao, q| Some(MovimentoLoja { acao, q, fim: 100. });
            let cliente = fregues_loja(id, mov(AcaoLoja::Entrada, 20. + q), 0.).unwrap();
            assert_eq!(cliente.pe, loja_tela(PEDIDO));
            assert!(fregues_loja(id, mov(AcaoLoja::Saida, 20. + q), 0.).is_none());
            assert!(fregues_loja(id, mov(AcaoLoja::Desistencia, 10. + q), 0.).is_none());
        }
        let a = loja_mapa((190., 175.));
        let b = loja_mapa((146., 191.));
        for id in (1..=65).filter(|&id| id != 62) {
            let [i, j, k] = etapas_loja(id, a, b);
            assert!(i < j && j < k && k < 500.);
            let [d, t, p] = troca_loja(id, a, b, k);
            assert_eq!(d.pe, loja_tela(CAIXA));
            assert_eq!(t.pe, loja_tela(DONO));
            assert_eq!(p.pe, loja_tela(FUNDO));
        }
    }
    #[test]
    fn monochromon_esperas_e_pistas_sonoras() {
        let t = Turno::default();
        let sons = |acao, passo: f32| {
            let mut m = iniciar_movimento(&t, 3, acao);
            let mut s = Vec::new();
            while m.q < m.fim {
                let ate = (m.q + passo).min(m.fim);
                sons_movimento(&t, 3, m, ate, &mut |slot| s.push(slot));
                m.q = ate;
            }
            s
        };
        use AcaoLoja::*;
        for acao in [
            Troca,
            Entrada,
            Proposta,
            Venda,
            Saida,
            Desistencia,
            Intervalo,
            Fim,
        ] {
            assert_eq!(sons(acao, 0.63), sons(acao, 500.));
        }
        assert_eq!(sons(Entrada, 1.), [10, 10, 10]);
        assert_eq!(sons(Desistencia, 1.), [156, 10, 10, 10]);
        assert_eq!(sons(Venda, 1.), [155]);
        assert_eq!(sons(Saida, 1.), [157, 10, 10, 10]);
        assert!(sons(Troca, 1.).contains(&16));
    }
}
