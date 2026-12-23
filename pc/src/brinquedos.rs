// OMOC01–08. A fantasia e o resgate são eventos independentes.
// As flags vêm do DG.SCN. As etapas locais conservam a porta ao recarregar.
#[derive(Deserialize)]
struct Brinquedos {
    atores: Vec<AtorBrinquedo>,
    lutas: Vec<GuardaBrinquedo>,
    bau: (f32, f32),
}
#[derive(Deserialize)]
struct AtorBrinquedo {
    #[serde(flatten)]
    pos: Posicao,
    evento: usize,
}
impl std::ops::Deref for AtorBrinquedo {
    type Target = Posicao;
    fn deref(&self) -> &Posicao {
        &self.pos
    }
}
#[derive(Deserialize)]
struct GuardaBrinquedo {
    area: usize,
    id: u32,
    #[serde(flatten)]
    ficha: Adversario,
}
#[derive(Default)]
pub enum EventoBrinquedo {
    #[default]
    Fora,
    Coral,
    Cartas,
    Caixas,
    Duelo(usize, Npc),
    Grupo(usize, Npc, Vec<Npc>, (f32, f32)),
}
impl EventoBrinquedo {
    pub fn opcoes(&self) -> Option<[&'static str; 2]> {
        match self {
            Self::Coral => Some(["Ouvir o coral", "Agora não"]),
            Self::Cartas => Some(["Entregar as cartas", "Ficar com elas"]),
            Self::Caixas => Some(["Caixa grande", "Caixa pequena"]),
            _ => None,
        }
    }
}
fn guarda_brinquedo(a: usize, id: u32) -> Option<Adversario> {
    dados()
        .brinquedos
        .lutas
        .iter()
        .find(|n| n.area == a && n.id == id)
        .map(|n| n.ficha)
}
impl Campanha {
    fn elenco_brinquedos(&self, a: usize, ns: &mut Vec<Npc>) {
        if !(144..=151).contains(&a) {
            return;
        }
        ns.clear();
        for n in dados().brinquedos.atores.iter().filter(|n| n.area == a) {
            if (a == 144 && !self.recrutou(14))
                || (a == 145 && (self.parceiro == 14 || self.recrutou(14)))
                || (a == 146 && n.id == 122 && !self.flags.contains(&350))
                || (a == 151 && !self.flags.contains(&270) && self.etapa(271) == 0)
            {
                continue;
            }
            let f = guarda_brinquedo(a, n.id);
            ns.push(Npc {
                id: n.id,
                p: match (a,n.evento) {
                    (146,6)=>HAGU_TIN,
                    (151,_) if n.id==70 => PE_WARU,
                    (146,k @ 7..=8) if self.coral_formado=>tela_tin(CORAL_TIN[k-7]),
                    (145,_) if n.id==138 && self.flag(116)=>tela_emon(queda_emon(24.)),
                    _=>n.p
                },
                ang: if a==146 && n.id==122 {0.} else {n.ang},
                // OMOC02 / 254. Depois da primeira inspeção o urso fica no chão.
                // O evento 7 de OMOC07 termina em 28/298 sem iniciar luta.
                combate: f.is_some() && a != 151 && !(a == 150 && n.evento == 7),
                pv: f.map_or(500, |v| v.pv),
                bits: f.map_or(0, |v| v.bits),
            });
        }
    }
    fn porta_sorteada(&mut self, a: usize) {
        if (148..=150).contains(&a) {
            let p = if self.flags.contains(&270) {
                3
            } else {
                self.sorteio(3) as u8
            };
            self.mudar(270, p + 1)
        }
    }
    pub fn porta_brinquedo(&self, a: usize, k: u8) -> Option<(usize, usize)> {
        match (a, k) {
            (147, 81) if self.flags.contains(&349) => Some((148, 0)),
            (148..=150, 81..=83) if self.flags.contains(&270) || self.etapa(270) == k - 80 => {
                Some((a + 1, 0))
            }
            (148, 51) => Some((147, 1)),
            (149, 51) => Some((148, 3)),
            (150, 51) => Some((149, 2)),
            (151, 51) => Some((150, 2)),
            _ => None,
        }
    }
    pub fn dica_brinquedo(&self, a: usize, k: u8) -> Option<&'static str> {
        match (a, k) {
            (145, 81) if !self.recrutou(14) && self.parceiro != 14 => {
                Some("X    Examinar a fantasia")
            }
            (146, 51) => Some("X    Falar com Tinmon"),
            (147, 81) if !self.flags.contains(&349) => Some("X    Examinar a porta"),
            (148..=150, 81..=83) => Some(
                [
                    "X    Abrir a porta esquerda",
                    "X    Abrir a porta central",
                    "X    Abrir a porta direita",
                ][(k - 81) as usize],
            ),
            (151, 81) => Some("X    Examinar as caixas"),
            _ => None,
        }
    }
    pub fn baus_brinquedos(&self, a: usize, chao: &mut Vec<crate::bolsa::Queda>) {
        if a == 151
            && !self.flags.contains(&668)
            && !chao.iter().any(|q| q.pos == dados().brinquedos.bau)
        {
            chao.push(crate::bolsa::Queda {
                area: a,
                item: 27,
                pos: dados().brinquedos.bau,
            })
        }
    }
}
fn tinmon(j: &mut crate::jogo::Jogo) -> bool {
    use crate::bolsa::{quantidade,mudar};
    let i=if j.f.campanha.recrutou(14) {19}
    else if j.f.campanha.flag(270) {
        if quantidade(&j.f,120)>0 && mudar(&mut j.f,120,-1) {0} else {16}
    } else if j.f.campanha.flag(349) {17}
    else if j.f.amigo==14 {21}
    else {18};
    abrir_tinmon(j,i)
}
fn fantasia(j: &mut crate::jogo::Jogo) -> bool {
    if j.f.amigo == 14 || j.f.campanha.recrutou(14) {
        return false;
    }
    let reexame=j.f.campanha.flag(116);
    j.pc.fantasia=Some(CenaFantasia::nova(j.f.amigo,reexame));
    let c = &mut j.f.campanha;
    c.falas.push_back((
        0,
        "Essa fantasia é diferente das outras. Que presença impressionante!".into(),
    ));
    if reexame {return conversar_gelo(j);}
    c.falas.push_back((0, "Tem um zíper nas costas.".into()));
    if j.f.amigo == 11 {
        c.falas.push_back((0, "O que houve, {parceiro}?!".into()));
    } else {
        c.falas.push_back((
            0,
            "Quer entrar, {parceiro}?".into(),
        ));
        c.falas.push_back((0, "Só alguém bem flexível e escorregadio conseguiria passar.".into()))
    }
    conversar_gelo(j)
}
include!("waru.rs");

// Os limites da câmera deixam a célula 51 de OMOC08 fora da tela. Na
// sala do avião, cada porta só ocupa duas linhas na imagem projetada.
pub fn celula_brinquedo(a: usize, k: u8, (x, y): (f32, f32)) -> u8 {
    if k != 0 && k != 128 {
        return k;
    }
    match a {
        145 if (x - 448.).hypot(y - 241.) < 62. => 81,
        146 if (x - 456.).hypot(y - 264.) < 66. => 51,
        147 if (x - 231.).hypot(y - 132.) < 32. => 81,
        149 if y <= 234. => [144., 256., 369.]
            .iter()
            .position(|p| (x - p).abs() < 45.)
            .map_or(k, |n| 81 + n as u8),
        149 if y >= 244. && (155.0..=357.).contains(&x) => 51,
        151 if y >= 342. && (52.0..332.).contains(&x) => 51,
        151 if (x - 192.).hypot(y - 159.) < 85. => 81,
        _ => k,
    }
}
pub fn cena_brinquedo(j: &mut crate::jogo::Jogo, a: usize, k: u8, ok: bool) -> bool {
    if !ok {
        return false;
    }
    match (a, k) {
        (145, 81) => return fantasia(j),
        (146, 51) => return tinmon(j),
        (147, 81) if !j.f.campanha.flags.contains(&349) => {
            j.dizer(&j.f.jogador.clone(), "Não abre.")
        }
        (148..=150, 81..=83) if j.f.campanha.porta_brinquedo(a, k).is_none() => {
            let antes = j.f.pv;
            j.f.pv = (antes - (j.f.max / 10).max(1)).max(1);
            j.dizer(
                "Armadilha",
                &format!(
                    "Porta errada! {} perdeu {} PV.",
                    j.f.parceiro,
                    antes - j.f.pv
                ),
            )
        }
        (151, 81) => return caixas(j),
        _ => return false,
    }
    true
}
pub fn falar_brinquedo(j: &mut crate::jogo::Jogo, a: usize, n: Npc) -> bool {
    use EventoBrinquedo::*;
    match (a, n.id) {
        (144, 98) => {
            if [19, 24, 57].iter().all(|&i| j.f.campanha.album.qtd(i) > 0) {
                j.escolha = 0;
                j.pc.brinquedo = Cartas;
                j.dizer(
                    "ClearAgumon",
                    "Troca as cartas de Hagurumon, ToyAgumon e WaruMonzaemon por uma Bandagem X?",
                )
            } else {
                j.dizer(
                    "ClearAgumon",
                    "Coleciono cartas. Procuro Hagurumon, ToyAgumon e WaruMonzaemon.",
                )
            }
        }
        (144, 84) => j.dizer(
            "ToyAgumon",
            "Já jogou curling? Fazer dez pontos é para quem tem talento!",
        ),
        (144, 76) => j.dizer(
            "Tankmon",
            "Cada peixe gosta de uma isca. O guardião do lago aparece de manhã e no fim da tarde.",
        ),
        (145, 138) => return fantasia(j),
        (146, 123) if n.p == dados().brinquedos.atores[4].p => return tinmon(j),
        (146, 122 | 123) => {
            if !j.f.campanha.flag(350) {return false;}
            let i=if n.id==122 {33} else if n.p.0>FD_TIN.0 {34} else {35};
            return abrir_tinmon(j,i)
        },
        (150, 98) if !n.combate => {
            j.f.campanha.marcar(298);
            j.dizer("ClearAgumon", "Já avisei! Não brinque comigo!")
        },
        (148..=150, _) if n.combate => {
            let i = dados()
                .brinquedos
                .atores
                .iter()
                .filter(|p| p.area == a)
                .position(|p| p.p == n.p)
                .unwrap_or(0);
            let frases: &[&str] = match a {
                148 => &[
                    "Qual será a porta certa?",
                    "Não vou deixar você passar!",
                    "Sua chance de ganhar é mínima!",
                ],
                149 => &["Eliminar os inimigos!", "Invasão inimiga confirmada!"],
                _ => &[
                    "O que foi?!",
                    "Saia daqui!",
                    "Já avisei! Não brinque comigo!",
                ],
            };
            j.pc.brinquedo = Duelo(a, n);
            j.dizer(&j.nome(n.id).to_owned(), frases[i])
        }
        (151, 70) => return caixas(j),
        _ => return false,
    }
    true
}
pub fn avancar_brinquedo(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::{janela::*, jogo::Modo};
    use EventoBrinquedo::*;
    if matches!(j.pc.brinquedo, Fora) || j.f.campanha.mais_falas() {
        return false;
    }
    if j.pc.brinquedo.opcoes().is_some() {
        if k.nova(CIMA | BAIXO | DIR | ESQ) {
            j.escolha = 1 - usize::from(j.escolha == 1);
            return true;
        }
        if k.nova(CLICK) {
            if !(726..1135).contains(&k.mouse.0) || !(363..471).contains(&k.mouse.1) {
                return true;
            }
            j.escolha = ((k.mouse.1 - 363) / 54) as usize
        }
    }
    if !k.nova(OK | VOLTAR | CLICK | COMPARAR) {
        return false;
    }
    let outra = k.nova(VOLTAR | COMPARAR) || j.escolha == 1;
    j.escolha = 0;
    let c = &mut j.f.campanha;
    match std::mem::take(&mut j.pc.brinquedo) {
        Cartas if !outra => {
            if ![19, 24, 57].iter().all(|&i| c.album.qtd(i) > 0) {
                j.modo = Modo::Atlas;
                return true;
            }
            if crate::bolsa::receber(&mut j.f, 107, 1) {
                for i in [19, 24, 57] {
                    j.f.campanha.album.dar_carta(i);
                }
                j.dizer(
                    "ClearAgumon",
                    "Aqui está a Bandagem X. Obrigado pelas três cartas!",
                )
            } else {
                j.dizer(
                    "ClearAgumon",
                    "A mochila está cheia. Guarde as cartas e volte depois.",
                )
            }
            return true;
        }
        Coral => return false, // A decisão é tratada em animar_tinmon.
        // SOMENTE o controlador de OMOC08 seleciona e anima as tampas.
        Caixas => return false,
        Grupo(a, n, outros, parceiro) => {
            j.modo = Modo::Atlas;
            if c.local == Some(a) && n.disponivel(a, &j.f.derrotou) {
                j.desafiar(n, a);
                if let Some(mut luta) = j.luta.take() {
                    luta.reunir(j, &outros, parceiro);
                    j.luta = Some(luta);
                }
            }
            return true;
        }
        Duelo(a, n) => {
            j.modo = Modo::Atlas;
            if c.local == Some(a) && (a != 151 || !c.flags.contains(&270)) {
                if a == 151 {
                    c.mudar(271, 6)
                }
                j.desafiar(n, a)
            }
            return true;
        }
        _ => {}
    }
    if !conversar_gelo(j) {
        j.modo = Modo::Atlas
    }
    true
}
