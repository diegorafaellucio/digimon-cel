//! Giromon no restaurante. A lista vem do executável americano e
//! só a trilha do último combate depende da conclusão da campanha.
use crate::{
    icones::Paint,
    janela::*,
    jogo::{Jogo, Modo},
    som::Som,
    tela::*,
};
use std::sync::OnceLock;
struct Musica {
    nome: &'static str,
    repetir: bool,
    duracao: f32,
}
fn faixas() -> &'static [Musica] {
    static LISTA: OnceLock<Vec<Musica>> = OnceLock::new();
    LISTA.get_or_init(|| {
        include_str!("../recursos/dados/vitrola.tsv")
            .lines()
            .skip(1)
            .enumerate()
            .map(|(i, linha)| {
                let a = linha.split('\t').collect::<Vec<_>>();
                assert_eq!(i, a[0].parse::<usize>().unwrap());
                Musica {
                    nome: a[1],
                    repetir: a[4] != "-1",
                    duracao: a[5].parse::<u32>().unwrap() as f32 / 32000.,
                }
            })
            .collect()
    })
}
fn catalogo(finalizou: bool) -> &'static [Musica] {
    &faixas()[..if finalizou { 63 } else { 62 }]
}
#[derive(Default)]
pub struct Vitrola {
    estreia: bool,
    pos: usize,
    tocando: Option<usize>,
    tempo: f32,
    sem_som: bool,
}
impl Vitrola {
    pub fn ativa(&self) -> bool {
        self.tocando.is_some()
    }
    fn inicio(&self, n: usize) -> usize {
        self.pos.saturating_sub(3).min(n.saturating_sub(7))
    }
}
pub fn abrir(j: &mut Jogo) {
    j.pc.resposta = None;
    j.pc.vitrola = Some(Vitrola {
        estreia: j.f.campanha.marcar(64),
        ..Default::default()
    });
    j.dizer(
        "Giromon",
        "Instalei uma vitrola aqui no restaurante. Escolha uma música para ouvir!",
    );
}
pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    let Some(v) = j.pc.vitrola.as_mut() else {
        return;
    };
    if k.nova(VOLTAR | COMPARAR) {
        j.pc.vitrola = None;
        j.modo = Modo::Atlas;
        s.musica(j.faixa());
        return;
    }
    if v.estreia {
        if k.nova(OK | CLICK) {
            v.estreia = false;
            s.efeito(1)
        }
        return;
    }
    let lista = catalogo(j.f.campanha.finalizou());
    let n = lista.len();
    if let Some(i) = v.tocando {
        v.tempo += dt;
        if !lista[i].repetir && v.tempo >= lista[i].duracao {
            v.tocando = None;
        }
    }
    if k.nova(CIMA | BAIXO | ESQ | DIR) {
        let d = if k.nova(CIMA) {
            n - 1
        } else if k.nova(BAIXO) {
            1
        } else if k.nova(DIR) {
            7
        } else {
            n - 7
        };
        v.pos = (v.pos + d) % n;
        v.sem_som = false;
        s.efeito(0)
    }
    let (x, y) = k.mouse;
    let clique = k.nova(CLICK) && (493..1201).contains(&x) && (180..516).contains(&y);
    if clique {
        v.pos = v.inicio(n) + ((y - 180) / 48) as usize
    }
    if k.nova(OK) || clique {
        if v.tocando == Some(v.pos) {
            v.tocando = None;
        } else {
            v.sem_som = !s.disco(v.pos, lista[v.pos].repetir);
            if !v.sem_som {
                v.tempo = 0.;
                v.tocando = Some(v.pos);
                s.musica(crate::som::VITROLA);
            }
        }
    }
}
fn disco(t: &mut Tela, tempo: f32) {
    let mut p = Paint {
        tela: t,
        x: 536.,
        y: 121.,
        s: 1.,
    };
    for (r, c) in [
        (33., 0x506883),
        (32., 0x051323),
        (28., 0x233959),
        (26., 0x0d1f38),
        (23., 0x263854),
        (21., 0x051629),
        (16., 0x792238),
        (14., 0xff7354),
        (10., 0xffad5a),
        (4., INK),
    ] {
        p.dot(0., 0., r, c)
    }
    let (s, c) = (tempo * 3.5).sin_cos();
    p.line(18. * s, 18. * c, 28. * s, 28. * c, 3., LIGHT);
    p.line(-18. * s, -18. * c, -27. * s, -27. * c, 2., LIGHT);
    p.dot(-8. * c, 8. * s, 2.5, WHITE);
}
pub fn painel(t: &mut Tela, j: &Jogo) -> bool {
    let Some(v) = &j.pc.vitrola else { return false };
    if v.estreia {
        return false;
    }
    let lista = catalogo(j.f.campanha.finalizou());
    t.painel(465, 62, 766, 594);
    disco(t, v.tempo);
    t.texto(596, 109, "Vitrola", 31, WHITE);
    t.texto(597, 144, "Restaurante de Giromon", 17, MINT);
    t.centro(
        1133,
        122,
        &format!("{:02}  /  {}", v.pos + 1, lista.len()),
        20,
        LIGHT,
    );
    let inicio = v.inicio(lista.len());
    for i in inicio..inicio + 7 {
        let y = 204 + (i - inicio) as i32 * 48;
        let sel = v.pos == i;
        let cor = if sel { SUN } else { WHITE };
        if sel {
            t.caixa(493, y - 22, 708, 44, 11, 0x225065, 256);
            t.caixa(493, y - 13, 5, 26, 2, SUN, 256)
        }
        t.texto(
            514,
            y,
            &format!("{:02}", i + 1),
            16,
            if v.tocando == Some(i) { MINT } else { LIGHT },
        );
        let titulo = lista[i].nome;
        t.texto(561, y, titulo, if titulo.len() > 46 { 17 } else { 19 }, cor);
        if v.tocando == Some(i) {
            for k in 0..4 {
                let h = (13. + 8. * (v.tempo * 11. + k as f32 * 2.).sin()) as i32;
                t.caixa(1158 + k * 7, y + 10 - h, 4, h, 2, MINT, 256);
            }
        }
    }
    t.caixa(493, 525, 708, 2, 0, 0x2e506a, 256);
    let status = if v.sem_som {
        "Não foi possível iniciar o áudio."
    } else if let Some(i) = v.tocando {
        lista[i].nome
    } else {
        "Use esquerda e direita para mudar de página."
    };
    t.centro(847, 559, status, 18, if v.sem_som { SUN } else { MINT });
    t.caixa(623, 593, 32, 32, 8, SUN, 256);
    t.centro(639, 609, "X", 17, INK);
    t.texto(
        668,
        609,
        if v.tocando == Some(v.pos) {
            "Parar"
        } else {
            "Tocar"
        },
        19,
        WHITE,
    );
    t.caixa(926, 593, 32, 32, 8, LIGHT, 256);
    t.centro(942, 609, "C", 17, INK);
    t.texto(972, 609, "Sair", 19, WHITE);
    true
}
#[test]
fn desbloqueio_final() {
    assert_eq!(catalogo(false).len(), 62);
    assert_eq!(catalogo(true)[62].nome, "Last Battle Theme");
    assert_eq!(faixas().iter().filter(|m| !m.repetir).count(), 6);
}
