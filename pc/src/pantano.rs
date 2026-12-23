// STIC01/02 e GKYO02. Os índices abaixo são os de MAPHEAD.SCN, não IDs de espécie.
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Pantano {
    otamamon: bool,
    audiencia: bool,
    peixe: bool,
}
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum EventoPantano {
    #[default]
    Fora,
    Desafio,
    Ignorar,
    Encantamento,
    Presente,
}
#[derive(Deserialize)]
struct AtorPantano {
    pos: Posicao,
    ficha: Adversario,
}
fn atores_pantano(area: usize) -> &'static [AtorPantano] {
    static GRUPOS: OnceLock<std::collections::HashMap<usize, Vec<AtorPantano>>> = OnceLock::new();
    GRUPOS
        .get_or_init(|| {
            let mut grupos = std::collections::HashMap::new();
            let dados: Vec<AtorPantano> =
                serde_json::from_str(include_str!("../recursos/dados/pantano.json"))
                    .expect("Elenco do pântano");
            for n in dados {
                grupos.entry(n.pos.area).or_insert_with(Vec::new).push(n);
            }
            grupos
        })
        .get(&area)
        .map_or(&[], Vec::as_slice)
}
impl AtorPantano {
    fn ator(&self, combate: bool) -> Npc {
        Npc {
            id: self.pos.id,
            p: self.pos.p,
            ang: self.pos.ang,
            combate,
            pv: self.ficha.pv,
            bits: self.ficha.bits,
        }
    }
}
impl Campanha {
    pub fn dissipando(&self) -> bool {
        self.nevoa.dissipando
    }
    pub fn vila_gekomon(&self) -> bool {
        self.flags.contains(&319)
    }
    fn elenco_pantano(&self, area: usize, ns: &mut Vec<Npc>) {
        if !matches!(area, 116..=118 | 121 | 138 | 139 | 141) {
            return;
        }
        if area == 117 && self.elenco_kokatorimon(ns) {
            return;
        }
        let dia = (7..19).contains(&self.hora);
        let densa = self.nevoa_densa();
        let indices: &[usize] = match area {
            116 if densa => &[0, 1, 2],
            116 if dia => &[3, 4],
            116 => &[5, 6],
            117 if densa => &[1, 2, 3],
            117 if dia => &[4, 5],
            117 => &[6, 7],
            118 if densa => &[0],
            118 if dia => &[1, 2],
            118 => &[3, 4],
            121 if densa => &[0, 1, 2],
            121 if dia => &[3, 4, 5],
            121 => &[6, 7],
            138 if dia => &[0, 1, 2],
            138 => &[3, 4, 5],
            139 if self.pantano.audiencia => &[3, 5, 6, 7],
            139 if self.pantano.otamamon => &[4],
            139 if dia => &[0, 1],
            139 => &[2, 3],
            141 => &[0, 1, 2, 3],
            _ => return,
        };
        let elenco = atores_pantano(area);
        ns.clear();
        let briga =
            area != 141 && !(area == 139 && (self.pantano.audiencia || self.pantano.otamamon));
        ns.extend(indices.iter().map(|&i| elenco[i].ator(briga)));
    }
    fn vitoria_otamamon(&mut self) -> Option<String> {
        if !self.pantano.otamamon || !self.marcar(309) {
            return None;
        }
        self.pantano.otamamon = false;
        self.pantano.audiencia = true;
        self.embarque = Some((141, 0));
        self.falas.extend([
            (109, "Que maldade!".into()),
            (0, "Espere! O que foi?".into()),
            (0, "!".into()),
            (
                110,
                "Nosso mestre está chamando. Venha conosco. Coax!".into(),
            ),
            (0, "Ah, não!".into()),
        ]);
        Some("Os Gekomon cercaram a clareira!".into())
    }
}
fn presente_pantano(j: &mut crate::jogo::Jogo) {
    if !crate::bolsa::receber(&mut j.f, 67, 1) {
        // Não substituir um item do jogador sem autorização. Voltar ao trono retoma a entrega.
        j.f.campanha.pantano.peixe = true;
        j.dizer(
            "ShogunGekomon",
            "Sua mochila está cheia. Abra espaço e volte para buscar o peixe.",
        );
        return;
    }
    let c = &mut j.f.campanha;
    c.pantano.peixe = false;
    c.falas.extend([
        (0, "Recebi um robalo digital!".into()),
        (119, "É um peixe muito raro. Vai ser útil para você.".into()),
        (
            0,
            "Obrigado! Por que você não vem para a cidade, Shogun?".into(),
        ),
        (
            119,
            "Sou o chefe de cem Gekomon do pântano. Sinto muito, mas não posso ir.".into(),
        ),
        (
            119,
            "Vou ajudar no que puder daqui. Venha me visitar quando quiser!".into(),
        ),
    ]);
    conversar_gelo(j);
}
// GKYO02/5 é uma chegada dirigida. Não disparar em uma visita comum ao salão.
pub fn audiencia_pantano(j: &mut crate::jogo::Jogo) -> bool {
    let c = &mut j.f.campanha;
    if !std::mem::take(&mut c.pantano.audiencia) {
        return false;
    }
    let resposta = if c.flags.contains(&112) {
        "Já estive lá."
    } else {
        "Ainda não."
    };
    c.falas.extend([
        (
            119,
            "{jogador} e {parceiro}, certo? Agradeço a visita à nossa vila!".into(),
        ),
        (0, "Desculpe pelo que fizemos com Otamamon.".into()),
        (119, "Não se preocupe.".into()),
        (0, "Hein?".into()),
        (
            119,
            "Sou grato a vocês! Soube que estão se esforçando para salvar a ilha.".into(),
        ),
        (0, "Você soube?".into()),
        (
            119,
            "Quero ajudar. Já foram à Floresta Nebulosa, ao norte daqui?".into(),
        ),
        (0, resposta.into()),
        (119, "A névoa é constante por lá. É fácil se perder.".into()),
        (
            119,
            "Mas vocês precisam conhecer Cherrymon, o chefe da floresta.".into(),
        ),
    ]);
    if c.flags.contains(&147) {
        c.falas.extend([
            (0, "Já o encontrei. A névoa se dissipou.".into()),
            (119, "Impressionante! Como posso ajudar, então?".into()),
            (119, "Já sei. Quero lhe dar isto.".into()),
        ]);
        j.pc.pantano = EventoPantano::Presente;
    } else {
        c.falas.extend([
            (0, "Cherrymon? Nunca ouvi falar de um Digimon assim.".into()),
            (119, "É Cherrymon quem cria a névoa.".into()),
            (
                119,
                "Ele a criou para proteger a floresta do perigo.".into(),
            ),
            (0, "Mas isso nos atrapalha!".into()),
            (
                119,
                "Acho que ele sabe o que provocou os problemas da ilha.".into(),
            ),
            (
                119,
                "Vale a pena atravessar a névoa para encontrá-lo.".into(),
            ),
            (
                0,
                "Se ao menos pudéssemos fazer algo a respeito da névoa...".into(),
            ),
            (119, "Só Cherrymon consegue dissipá-la.".into()),
            (
                119,
                "Mas há uma forma de atravessá-la. Vou lançar um feitiço em vocês.".into(),
            ),
            (0, "O que vai acontecer?".into()),
            (
                119,
                "Vocês poderão enxergar o caminho mesmo na neblina.".into(),
            ),
            (0, "Que ótimo!".into()),
            (119, "Muito bem, vou começar.".into()),
            (119, "Coax, coax!".into()),
        ]);
        j.pc.pantano = EventoPantano::Encantamento;
    }
    conversar_gelo(j)
}
fn trono_pantano(j: &mut crate::jogo::Jogo) -> bool {
    if j.f.campanha.pantano.peixe {
        presente_pantano(j);
        return true;
    }
    let c = &mut j.f.campanha;
    if c.flags.contains(&116) && j.f.amigo != 14 {
        c.flags.retain(|&v| v != 116);
        c.falas.extend([
            (
                119,
                "Está com um problema, não é? Aquela fantasia...".into(),
            ),
            (0, "Você sabe dela?".into()),
            (119, "Não me subestime. Numemon consegue vesti-la.".into()),
            (
                119,
                "E depois que ele entrar nela... Bem, experimente!".into(),
            ),
        ]);
        return conversar_gelo(j);
    }
    if c.flags.contains(&122) {
        return cena_lago(j, 141, 81, true);
    }
    j.dizer("ShogunGekomon", "Boa sorte!");
    true
}
pub fn cena_pantano(j: &mut crate::jogo::Jogo, area: usize, cel: u8, ok: bool) -> bool {
    ok && (area, cel) == (141, 81) && trono_pantano(j)
}
pub fn falar_pantano(j: &mut crate::jogo::Jogo, area: usize, n: Npc) -> bool {
    let c = &mut j.f.campanha;
    match (area, n.id) {
        (117, 168) => {
            if !c.iniciar_kokatorimon() { return true; }
        }
        (139, 109) if c.pantano.otamamon => {
            for s in [
                "Cabeça de passarinho!",
                "Cabeça-oca!",
                "Tonto!",
                "Cabeça de vento!",
                "Bobo, bobo!",
                "Seu fedelho!",
            ] {
                c.falas.push_back((109, s.into()));
            }
            c.falas.push_back((0, "O que foi que você disse?!".into()));
            j.pc.pantano = EventoPantano::Desafio;
            j.escolha = 0;
        }
        (141, 119) => return trono_pantano(j),
        (141, 110) if n.p.0 > 440. => {
            c.marcar(122);
            c.falas.extend([
                (110, "O Shogun colecionava itens raros.".into()),
                (
                    110,
                    "Agora ele está apaixonado pelas cartas de Digimon.".into(),
                ),
                (
                    110,
                    "Traga uma carta rara para ele e ganhe pontos de mérito.".into(),
                ),
                (110, "Acumule os pontos para trocar por itens!".into()),
            ]);
        }
        (141, 110) if n.p.1 > 400. => {
            if c.flags.contains(&205) {
                // DG.SCN USA 0x602ae anuncia a entrada, sem gravar 310.
                c.falas.extend([
                    (110, "Com licença... Quero ir à cidade. Coax!".into()),
                    (0, "Tudo bem, mas o que houve?".into()),
                    (
                        110,
                        "Quero lutar na arena. Dizem que nós, os Gekomon, somos uns caipiras."
                            .into(),
                    ),
                    (110, "Somos do interior, mas também temos orgulho!".into()),
                    (0, "Entendo como se sente. Vá em frente e boa sorte!".into()),
                    (110, "Gekomon entrou na arena!".into()),
                ]);
            } else {
                c.falas.push_back((110, "Bem... Não, nada. Coax.".into()));
            }
        }
        (141, 110) => {
            let s = if c.flags.contains(&122) {
                "Só dá para pescar no Lago Olho de Dragão."
            } else {
                "Para trás, para trás!"
            };
            c.falas.push_back((110, s.into()));
        }
        _ => return false,
    }
    conversar_gelo(j)
}
pub fn avancar_pantano(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::*;
    use EventoPantano::*;
    if j.pc.pantano == Fora || j.f.campanha.mais_falas() {
        return false;
    }
    let cancelar = k.nova(VOLTAR | COMPARAR);
    if j.pc.pantano == Desafio {
        if k.nova(CIMA | ESQ | BAIXO | DIR) {
            j.escolha = 1 - j.escolha.min(1);
            return true;
        }
        if k.nova(CLICK) {
            if !(806..1215).contains(&k.mouse.0) || !(354..462).contains(&k.mouse.1) {
                return true;
            }
            j.escolha = ((k.mouse.1 - 354) / 54) as usize;
        }
    }
    if !k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        return true;
    }
    match std::mem::take(&mut j.pc.pantano) {
        Desafio if !cancelar && j.escolha == 0 => {
            j.modo = crate::jogo::Modo::Atlas;
            j.desafiar(atores_pantano(139)[4].ator(true), 139);
        }
        Desafio => {
            j.pc.pantano = Ignorar;
            let nome = j.f.jogador.clone();
            j.dizer(&nome, "Ele está blefando. Não vou brigar com criança.");
        }
        Encantamento => {
            j.f.campanha.marcar(319);
            j.f.campanha.marcar(114);
            j.dizer(
                "ShogunGekomon",
                "Pronto! Agora sigam para a Floresta Nebulosa.",
            );
        }
        Presente => {
            j.f.campanha.marcar(319);
            presente_pantano(j);
        }
        Ignorar => return false,
        Fora => unreachable!(),
    }
    true
}
pub fn painel_pantano(t: &mut crate::tela::Tela, j: &crate::jogo::Jogo) {
    use crate::tela::*;
    if j.pc.pantano != EventoPantano::Desafio || j.f.campanha.mais_falas() {
        return;
    }
    t.painel(788, 296, 445, 184);
    t.texto(816, 332, "Escolha uma resposta", 21, MINT);
    for (i, s) in ["Isso me irritou!", "Vou ignorar."].iter().enumerate() {
        let y = 354 + 54 * i as i32;
        let sel = j.escolha == i;
        t.caixa(806, y, 409, 48, 12, if sel { SUN } else { NAVY }, 256);
        t.centro(1010, y + 24, s, 21, if sel { INK } else { WHITE });
    }
}

// Posições de encenação. A câmera e os apoios de exploração voltam ao
// normal ao fechar a conversa. Evita que o treinador esconda o interlocutor.
pub fn quadro_pantano(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let c = &j.f.campanha;
    let ator = |id, p, ang| (id, p, ang, false, 0.);
    let amigo = j.f.amigo;
    match area {
        139 if c.pantano.audiencia => {
            let mut ns = vec![
                ator(0, (366., 580.), -2.6),
                ator(amigo, (409., 576.), -2.32),
            ];
            let t = match c.falas.len() {
                4.. => 0.,
                3 => 0.4,
                2 => 0.75,
                _ => 1.,
            };
            let elenco = atores_pantano(139);
            for (i, (x, y)) in [
                (3, (284., 552.)),
                (5, (361., 518.)),
                (6, (491., 607.)),
                (7, (271., 617.)),
            ] {
                let p = elenco[i].pos.p;
                let pos = (p.0 + (x - p.0) * t, p.1 + (y - p.1) * t);
                ns.push(ator(110, pos, (378. - pos.0).atan2(578. - pos.1)));
            }
            Some(((380., 590.), 2.65, ns))
        }
        139 if c.pantano.otamamon
            && matches!(
                j.pc.pantano,
                EventoPantano::Desafio | EventoPantano::Ignorar
            ) =>
        {
            let n = atores_pantano(139)[4].pos;
            Some((
                (390., 603.),
                3.5,
                vec![
                    ator(0, (316., 589.), 1.73),
                    ator(amigo, (279., 618.), 1.96),
                    ator(n.id, n.p, -1.38),
                ],
            ))
        }
        119 if c.dissipando() || c.nevoa.pergunta || j.autor == j.nome(121) => Some((
            (213., 172.),
            2.4,
            vec![
                ator(121, (153.334, 157.017), 0.82),
                ator(0, (190.306, 191.123), -2.31),
                ator(amigo, (219.404, 173.830), -1.82),
            ],
        )),
        141 if matches!(
            j.pc.pantano,
            EventoPantano::Encantamento | EventoPantano::Presente
        ) =>
        {
            let mut ns = vec![
                ator(0, (311.268, 278.976), 2.55),
                ator(amigo, (384.466, 280.), -3.12),
            ];
            for n in atores_pantano(141) {
                ns.push(ator(n.pos.id, n.pos.p, n.pos.ang))
            }
            Some(((320., 247.), 2., ns))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "testes_pantano.rs"]
mod testes_pantano;

// O coaxar de GKYO02/5 envia bolhas de luz da trompa até os dois alvos.
// Trajetórias no plano da cena, sempre atrás da caixa de texto.
pub fn encantamento(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera, tempo: f32) {
    use crate::tela::*;
    let (ox, oy) = cam.tela((440., 92.));
    for (i, alvo) in [(311.268, 278.976), (384.466, 280.)]
        .into_iter()
        .enumerate()
    {
        let (ax, ay) = cam.tela(alvo);
        let sinal = if i == 0 { -1. } else { 1. };
        for k in 0..25 {
            let v = (tempo * 0.77 - k as f32 / 25.).rem_euclid(1.);
            let u = v * v * (3. - 2. * v);
            let fase = (u * 3. + tempo * 0.7 + i as f32 * 0.5) * std::f32::consts::TAU;
            let (s, c) = fase.sin_cos();
            let a = (ox + (ax - ox) * u + u * (1. - u) * sinal * 385. + s * (12. + 48. * u)) as i32;
            let b = (oy + (ay - oy - 26.) * u - 50. * u * (1. - u) + c * 12.) as i32;
            let r = if k % 7 == 0 { 7 } else { 2 + (k % 4) };
            let luz = if i == 0 { SUN } else { MINT };
            t.caixa(a - r * 2, b - r * 2, 4 * r + 1, 4 * r + 1, 2 * r, luz, 42);
            t.caixa(a - r, b - r, 2 * r + 1, 2 * r + 1, r, luz, 166);
            t.caixa(a - r / 2 - 1, b - r / 2 - 1, 3, 3, 1, WHITE, 240);
            if k % 7 == 0 {
                t.caixa(a - 1, b - 12, 3, 25, 1, WHITE, 208);
                t.caixa(a - 9, b - 1, 19, 3, 1, WHITE, 208);
            }
        }
    }
}

// Duas camadas de névoa se movem em velocidades distintas. Amostragem a
// cada 16 pixels com interpolação, mantendo o caminho central mais legível.
pub fn bruma(t: &mut crate::tela::Tela, tempo: f32, densa: bool) {
    use crate::tela::*;
    let densidade = if densa { 1.0 } else { 0.34 };
    for (y, linha) in t.px.chunks_exact_mut(W).enumerate() {
        let v = y as f32 / H as f32;
        let cor = lerp(0xc1e5ed, 0xb6dacb, (v * 200.) as u32);
        let opacidade = |x: usize| {
            let u = x as f32 / W as f32;
            let onda = (v * 18. + (u * 6.3 - tempo * 0.37).sin() * 1.3 + tempo * 0.22).sin();
            let fio = (v * 39. + (u * 11. + tempo * 0.27).cos() * 1.6 - tempo * 0.41).sin();
            let borda = ((u - 0.5).powi(2) * 3.5 + (v - 0.5).powi(2) * 2.0).min(1.);
            ((59. + borda * 72. + (1.0 + onda) * 16. + (fio + 1.) * 7.) * densidade) as i32
        };
        let mut inicio = opacidade(0);
        for (i, parte) in linha.chunks_exact_mut(16).enumerate() {
            let fim = opacidade((i + 1) * 16);
            for (k, p) in parte.iter_mut().enumerate() {
                let a = inicio + ((fim - inicio) * k as i32 >> 4);
                *p = lerp(*p, cor, a as u32);
            }
            inicio = fim;
        }
    }
}
