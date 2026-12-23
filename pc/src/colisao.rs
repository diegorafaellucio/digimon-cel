//! Movimento no plano dos pés. A malha de chão já recua das paredes.
//! Somente os encontros entre atores precisam da soma dos seus raios.
use std::collections::VecDeque;
type P = (f32, f32);
type Obstaculo = (u32, P);
const Y: f32 = 0.8;

pub fn distancia(a: P, b: P) -> f32 {
    ((a.0 - b.0).powi(2) + ((a.1 - b.1) / Y).powi(2)).sqrt()
}

pub fn separacao(a: u32, b: u32) -> f32 {
    // Barbatana, arma ou cauda de um gigante não pode fechar um caminho.
    // O Unimon ferido (ator fixo de MIHA05) inclina a cabeça e o chifre
    // na direção de quem se aproxima. Reserve também o espaço do pescoço.
    let raio = |id| {
        match id {
            153 => 52.,
            // A broca do escavador fica à frente da cabeça. A passagem
            // norte de TUNN06 ainda precisa ficar livre ao tirar a rocha.
            158 => 44.5,
            _ => crate::portes::raio(id).clamp(10., 34.),
        }
    };
    raio(a) + raio(b)
}

fn deslocar(p: P, v: P, k: f32) -> P {
    (p.0 + v.0 * k, p.1 + v.1 * k)
}
fn vetor(p: P, q: P) -> P {
    (q.0 - p.0, q.1 - p.1)
}

fn limpo(id: u32, p: P, obst: &[Obstaculo]) -> bool {
    obst.iter()
        .all(|&(outro, c)| distancia(p, c) >= separacao(id, outro))
}

// Uma entrada antiga de área ou save pode já estar dentro do raio de um
// habitante. Permitir o movimento de saída, mas não aprofundar a colisão.
fn permitido(id: u32, p: P, q: P, obst: &[Obstaculo]) -> bool {
    obst.iter().all(|&(outro, c)| {
        let d = distancia(q, c);
        d >= separacao(id, outro) || d >= distancia(p, c)
    })
}

fn segmento(a: P, b: P, livre: &impl Fn(f32, f32) -> bool) -> bool {
    let n = distancia(a, b).ceil() as usize;
    let v = vetor(a, b);
    (1..=n).all(|i| {
        let q = deslocar(a, v, i as f32 / n as f32);
        livre(q.0, q.1)
    })
}

fn mover(id: u32, mut p: P, v: P, obst: &[Obstaculo], livre: &impl Fn(f32, f32) -> bool) -> P {
    let tamanho = distancia((0., 0.), v);
    if tamanho <= 0.0001 || !tamanho.is_finite() {
        return p;
    }
    // Subpassos limitam a travessia de quinas mesmo ao correr com dt alto.
    // Divisor binário para que os passos ortogonais de 2,5 e 2 pixels
    // continuem exatos durante trajetos compridos do roteiro.
    let n = (tamanho.ceil() as usize).next_power_of_two();
    let passo = (v.0 / n as f32, v.1 / n as f32);
    for _ in 0..n {
        let q = deslocar(p, passo, 1.);
        let pode = |q: P| livre(q.0, q.1) && permitido(id, p, q, obst);
        if pode(q) {
            p = q;
            continue;
        }
        let mut melhor = p;
        let mut nota = -1.;
        let mut tentar = |c: P| {
            let d = vetor(p, c);
            let proj = d.0 * passo.0 + d.1 * passo.1 / (Y * Y);
            if proj > nota && proj >= -0.0001 && pode(c) {
                nota = proj;
                melhor = c
            }
        };
        if passo.0 != 0. {
            tentar((q.0, p.1))
        }
        if passo.1 != 0. {
            tentar((p.0, q.1))
        }
        for &(outro, c) in obst {
            let d = distancia(p, c);
            if d < 0.001 || distancia(q, c) >= separacao(id, outro) {
                continue;
            }
            // Remover a componente do passo que entraria no outro ator.
            // No encontro frontal escolher uma lateral de maneira estável.
            let tangente = (-(p.1 - c.1) / (Y * d), (p.0 - c.0) * Y / d);
            let k = passo.0 * tangente.0 + passo.1 * tangente.1 / (Y * Y);
            let minimo = 0.42 * tamanho / n as f32;
            let avanco = if k < 0. {
                k.min(-minimo)
            } else {
                k.max(minimo)
            };
            tentar(deslocar(p, tangente, avanco));
            if k.abs() < 0.01 {
                tentar(deslocar(p, tangente, -avanco))
            }
        }
        if melhor == p {
            break;
        }
        p = melhor;
    }
    p
}

/// Os habitantes limitam o jogador. O parceiro cede a passagem depois.
pub fn andar(p: P, v: P, obst: &[Obstaculo], livre: impl Fn(f32, f32) -> bool) -> P {
    // Uma chegada do disco pode estar ocupada no turno atual. Escolher
    // a posição válida mais próxima sobre o mesmo trecho de piso.
    if !limpo(0, p, obst) {
        for raio in 1..=90 {
            for i in 0..48 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 48.).sin_cos();
                let q = (p.0 + c * raio as f32, p.1 + s * raio as f32 * Y);
                if livre(q.0, q.1) && limpo(0, q, obst) && segmento(p, q, &livre) {
                    return mover(0, q, v, obst, &livre);
                }
            }
        }
    }
    mover(0, p, v, obst, &livre)
}

// Posição de entrada ou correção quando o treinador volta sobre a trilha.
// Varrer primeiro o arco mais próximo do parceiro. Não atravessar uma
// parede para escolher um ponto na outra margem do lago ou do corredor.
// Ao seguir o treinador, reserve também espaço para as asas abertas de
// HerculesKabuterimon e para o focinho comprido de Greymon. O modelo de
// Greymon em repouso avança 56,2 unidades e a mochila ocupa mais 10,2.
// Não aumente o raio dos inimigos nem bloqueie portas ou corredores.
pub(crate) fn distancia_parceiro(id: u32) -> f32 {
    match id {
        5 | 60 => 68.,
        _ => separacao(0, id),
    }
}

fn ao_lado(p: P, seg: P, id: u32, obst: &[Obstaculo], livre: &impl Fn(f32, f32) -> bool) -> P {
    let r = distancia_parceiro(id);
    let mesmo = distancia(seg, p) < 0.001 || !livre(seg.0, seg.1);
    let inicio = if mesmo { p } else { seg };
    let ang = if mesmo {
        std::f32::consts::PI
    } else {
        ((seg.1 - p.1) / Y).atan2(seg.0 - p.0)
    };
    let mut reserva = (inicio, -1.);
    let base = if mesmo { r + 6. } else { r + 0.1 };
    for raio in [
        base,
        r + 0.1,
        r + 11.,
        r + 23.,
        r + 39.,
        r + 59.,
        r + 84.,
        r + 99.,
        r + 131.,
        r * 0.87,
        r * 0.7,
        r * 0.5,
        r * 0.3,
    ] {
        for i in 0..64 {
            let delta = if i % 2 == 0 { i / 2 } else { -(i + 1) / 2 };
            let (s, c) = (ang + delta as f32 * std::f32::consts::TAU / 64.).sin_cos();
            let q = (p.0 + c * raio, p.1 + s * raio * Y);
            if !livre(q.0, q.1) || !segmento(inicio, q, livre) {
                continue;
            }
            let margem = obst.iter().fold(raio / r, |m, &(npc, o)| {
                m.min(distancia(o, q) / separacao(id, npc))
            });
            if margem >= 1. {
                return q;
            }
            // Só numa área sem posição de tamanho integral. Maximizar a
            // folga em vez de travar o treinador ou sair do piso navegável.
            if margem > reserva.1 {
                reserva = (q, margem)
            }
        }
    }
    reserva.0
}

// Verificação contínua dos encontros na ligação reta entre dois pontos da trilha.
fn visivel(
    seg: P,
    alvo: P,
    id: u32,
    obst: &[Obstaculo],
    livre: &impl Fn(f32, f32) -> bool,
) -> bool {
    let v = vetor(seg, alvo);
    let n = v.0 * v.0 + v.1 * v.1 / (Y * Y);
    if n < 0.0001 {
        return true;
    }
    for &(npc, c) in obst {
        let u = vetor(seg, c);
        let k = ((u.0 * v.0 + u.1 * v.1 / (Y * Y)) / n).clamp(0., 1.);
        if distancia(c, deslocar(seg, v, k)) < separacao(id, npc) {
            return false;
        }
    }
    segmento(seg, alvo, livre)
}

// Um parceiro largo pode não caber na curva traçada pelo treinador ao
// passar rente a outro personagem. Procurar um desvio no piso local e
// guardar os passos na própria trilha para reaproveitá-los nos quadros
// seguintes. A pesquisa só ocorre se não há ponto visível à frente.
fn contornar(
    seg: P,
    p: P,
    id: u32,
    obst: &[Obstaculo],
    livre: &impl Fn(f32, f32) -> bool,
    trilha: &mut VecDeque<P>,
) {
    use std::collections::BinaryHeap;
    const N: usize = 65;
    let meio = N * N / 2;
    let ponto = |k: usize| {
        (
            seg.0 + ((k % N) as i32 - (N / 2) as i32) as f32 * 5.,
            seg.1 + ((k / N) as i32 - (N / 2) as i32) as f32 * 4.,
        )
    };
    let mut pai = [usize::MAX; N * N];
    let mut fila = BinaryHeap::new();
    let mut fim = meio;
    let mut menor = distancia(seg, p);
    let r = separacao(0, id);
    pai[meio] = meio;
    fila.push((0i32, 0i32, meio));
    while let Some((_, g, i)) = fila.pop() {
        let q = ponto(i);
        let d = distancia(q, p);
        if d < menor {
            menor = d;
            fim = i
        }
        let espera = deslocar(q, vetor(q, p), (1. - (r + 3.) / d.max(0.01)).max(0.));
        if d <= r + 6. || visivel(q, espera, id, obst, livre) {
            fim = i;
            break;
        }
        if i % N == 0 || i % N == N - 1 || i / N == 0 || i / N == N - 1 {
            continue;
        }
        for k in [
            i - 1,
            i + 1,
            i - N,
            i + N,
            i - N - 1,
            i - N + 1,
            i + N - 1,
            i + N + 1,
        ] {
            if pai[k] != usize::MAX {
                continue;
            }
            let v = ponto(k);
            let dist = distancia(v, p);
            if dist < r || !livre(v.0, v.1) || !visivel(q, v, id, obst, livre) {
                continue;
            }
            pai[k] = i;
            let custo = g + if k % N == i % N || k / N == i / N {
                50
            } else {
                71
            };
            fila.push((-custo - (dist * 10.) as i32, custo, k));
        }
    }
    if fim == meio {
        return;
    }
    trilha.clear();
    while fim != meio {
        trilha.push_front(ponto(fim));
        fim = pai[fim];
    }
}

#[allow(clippy::too_many_arguments)]
pub fn acompanhar(
    p: P,
    antigo: P,
    seg: P,
    amigo: u32,
    trilha: &mut VecDeque<P>,
    passo: f32,
    obst: &[Obstaculo],
    livre: impl Fn(f32, f32) -> bool,
) -> P {
    let r = distancia_parceiro(amigo);
    let d = distancia(seg, p);
    if d < r || !livre(seg.0, seg.1) || !limpo(amigo, seg, obst) {
        trilha.clear();
        return ao_lado(p, seg, amigo, obst, &livre);
    }
    if distancia(antigo, p) > 0.001 && trilha.back().is_none_or(|&q| distancia(q, antigo) > 1.4) {
        trilha.push_back(antigo);
        if trilha.len() > 192 {
            trilha.pop_front();
        }
    }
    if passo <= 0. || d <= r + 3. {
        return seg;
    }
    // Atalhar somente trechos visíveis. Em uma curva o alvo continua sendo
    // um ponto comprovadamente pisado pelo treinador antes da esquina.
    while trilha.front().is_some_and(|&q| distancia(seg, q) < 1.4) {
        trilha.pop_front();
    }
    let espera = deslocar(seg, vetor(seg, p), 1. - (r + 3.) / d);
    let alvo = if visivel(seg, espera, amigo, obst, &livre) {
        trilha.clear();
        p
    } else {
        if let Some(k) = trilha
            .iter()
            .rposition(|&q| visivel(seg, q, amigo, obst, &livre))
        {
            trilha.drain(..k);
        } else {
            contornar(seg, p, amigo, obst, &livre, trilha);
        }
        trilha.front().copied().unwrap_or(p)
    };
    let ate = distancia(seg, alvo);
    let k = passo.min(d - r - 3.).min(ate) / ate.max(0.001);
    let v = vetor(seg, alvo);
    let q = mover(amigo, seg, (v.0 * k, v.1 * k), obst, &livre);
    if distancia(q, seg) < 0.0001 && !trilha.is_empty() {
        trilha.pop_front();
    }
    q
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn chegada_ocupada() {
        let atores = [(117, (50., 100.)), (3, (103., 95.))];
        let livre = |x: f32, y: f32| x > 1. && x < 200. && y > 60. && y < 200.;
        let p = andar((53., 101.), (0., 0.), &atores, livre);
        let q = acompanhar(p, p, p, 3, &mut VecDeque::new(), 0., &atores, livre);
        assert!(livre(p.0, p.1) && livre(q.0, q.1));
        assert!(limpo(0, p, &atores) && limpo(3, q, &atores));
        assert!(distancia(p, q) >= separacao(0, 3));
    }

    fn percurso(
        mut p: P,
        id: u32,
        obst: &[Obstaculo],
        livre: impl Fn(f32, f32) -> bool,
        trechos: &[(P, usize)],
    ) -> P {
        let mut trilha = VecDeque::new();
        let mut q = acompanhar(p, p, p, id, &mut trilha, 0., obst, &livre);
        for &(v, n) in trechos {
            for _ in 0..n {
                let anterior = p;
                p = andar(p, v, obst, &livre);
                q = acompanhar(p, anterior, q, id, &mut trilha, 3.2, obst, &livre);
                assert!(livre(p.0, p.1) && livre(q.0, q.1));
                assert!(limpo(0, p, obst) && limpo(id, q, obst));
                assert!(distancia(p, q) + 0.001 >= separacao(0, id));
            }
        }
        assert!(distancia(p, q) < distancia_parceiro(id) + 8.);
        p
    }

    #[test]
    fn retorno_em_beco() {
        let p = percurso(
            (50., 0.),
            3,
            &[],
            |x, y| x > 0. && x < 300. && y.abs() < 3.,
            &[((2.5, 0.), 98), ((-2.5, 0.), 116), ((2.5, 0.), 66)],
        );
        assert_eq!(p, (170., 0.))
    }

    #[test]
    fn duas_esquinas() {
        let piso = |x: f32, y: f32| {
            x >= 0.
                && y >= 0.
                && ((x <= 160. && y <= 20.)
                    || (x >= 140. && x <= 160. && y <= 180.)
                    || (y >= 160. && y <= 180.))
        };
        let p = percurso(
            (60., 10.),
            126,
            &[],
            piso,
            &[((2.5, 0.), 36), ((0., 2.), 80), ((2.5, 0.), 100)],
        );
        assert_eq!(p, (400., 170.))
    }

    #[test]
    fn greymon_deixa_livre_a_mochila_ao_parar_na_vila() {
        let jogador = (107.86322, 465.8313);
        let raio = separacao(0,5);
        let mut trilha = VecDeque::new();
        for lado in [-1., 1.] {
            let anterior = (jogador.0 + lado * (raio + 3.), jogador.1);
            let apoio = acompanhar(jogador,jogador,anterior,5,&mut trilha,0.,&[],|_,_|true);
            assert!((apoio.0-jogador.0).abs()>56.2+10.2);
            assert_eq!(acompanhar(jogador,jogador,apoio,5,&mut trilha,3.,&[],|_,_|true),apoio);
        }
        assert_eq!(separacao(0,5),raio);
        assert_eq!(distancia_parceiro(3),separacao(0,3));
    }

    #[test]
    fn parceiro_largo_contorna_grupo() {
        let obst = [
            (3, (110., 50.)),
            (4, (180., 130.)),
            (38, (260., -10.)),
            (83, (390., 50.)),
        ];
        for id in [3, 5, 126] {
            let p = percurso(
                (0., 50.),
                id,
                &obst,
                |_, _| true,
                &[((2.5, 0.), 228), ((0., 0.), 50)],
            );
            assert!(p.0 > 480.)
        }
    }
}
