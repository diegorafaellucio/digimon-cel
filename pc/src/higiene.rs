//! A encenação usa o relógio visual dos ATC (20 Hz). O relógio do jogo,
//! a disciplina, o peso e os itens já foram atualizados por criacao/bolsa.
//! Nenhum passo daqui muda o chão usado pelo controle ou o save.
use crate::{
    atores::{duracao_cuidado, sons_cuidado, Atores},
    colisao::distancia,
    ilha::Area,
    jogo::{Ficha, Jogo, Modo},
    original::Fluxo,
    paisagem::Camera,
    som::Som,
    tela::{lerp, Tela, H, W},
};

type Pe = (f32, f32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Uso {
    Cabine,
    Campo,
    Penico,
}

#[derive(Clone, Copy)]
pub(crate) struct Higiene {
    area: usize,
    id: u32,
    uso: Uso,
    q: f32,
    origem: Option<Pe>,
    alvo: Option<Pe>,
}

pub(crate) fn iniciar(pc: &mut Fluxo, f: &Ficha, uso: Uso) {
    if f.original && !pc.ciclo_protegido {
        pc.higiene = pc.posicao.map(|(area, _)| Higiene {
            area,
            id: f.amigo,
            uso,
            q: 0.,
            origem: None,
            alvo: None,
        });
    }
}

pub(crate) fn cena_na_bolsa(j: &Jogo) -> bool {
    j.modo == Modo::Bolsa && j.pc.higiene.is_some_and(|h| h.uso == Uso::Penico)
}

pub(crate) fn cena_na_cabine(j: &Jogo) -> bool {
    j.modo == Modo::Conversa
        && j.autor == "Banheiro"
        && j.pc.higiene.is_some_and(|h| h.uso == Uso::Cabine)
}

impl Higiene {
    // O executável USA usa #4, todo o #10 e #2 ao deixar a cabine
    // (800de480). Ao expirar o prazo, #4, #10 e #12. A chamada de
    // 800de63c cria o montinho após o último quadro de #10. O item
    // 32 (800c574c) só resolve o efeito no disco. Aqui também mostramos
    // #10 sobre o penico, sem repetir nem retardar o consumo.
    fn chegada(self) -> f32 {
        match self.uso {
            Uso::Cabine => 19.,
            Uso::Campo => 6.,
            Uso::Penico => 0.,
        }
    }
    fn alivio(self) -> f32 {
        self.chegada() + duracao_cuidado(self.id, 10)
    }
    fn fim(self) -> f32 {
        self.alivio()
            + match self.uso {
                Uso::Cabine => 25.,
                Uso::Campo => duracao_cuidado(self.id, 12),
                Uso::Penico => 7.,
            }
    }
    fn ativa(self, j: &Jogo) -> bool {
        j.f.original
            && j.luta.is_none()
            && self.id == j.f.amigo
            && j.pc.posicao.is_some_and(|(id, _)| id == self.area)
            && (j.modo == Modo::Atlas || cena_na_cabine(j) || cena_na_bolsa(j))
    }
    fn avancar(&mut self, dt: f32, sons: &mut dyn FnMut(u8)) {
        let ate = (self.q + dt.max(0.) * 20.).min(self.fim());
        // Disparar os marcadores uma única vez mesmo se o passo atravessar
        // a fronteira de dois clipes ou várias passadas.
        let emitir = |anim, inicio: f32, fim: f32, sons: &mut dyn FnMut(u8)| {
            let mut a = self.q.max(inicio);
            let b = ate.min(fim);
            let n = duracao_cuidado(self.id, anim).max(1.);
            while a < b {
                let k = (a - inicio) % n;
                let passo = (n - k).min(b - a);
                if passo <= 0. || a + passo <= a {
                    break;
                }
                sons_cuidado(self.id, anim, k, k + passo, sons);
                a += passo;
            }
        };
        emitir(4, 0., self.chegada(), sons);
        emitir(10, self.chegada(), self.alivio(), sons);
        if self.uso != Uso::Penico {
            emitir(
                if self.uso == Uso::Cabine { 2 } else { 12 },
                self.alivio(),
                self.fim(),
                sons,
            );
        }
        self.q = ate;
    }
}

// A última marca no chão permanece visível depois de terminada a ação.
pub(crate) fn em_andamento(j: &Jogo) -> bool {
    j.pc.higiene.is_some_and(|h| h.ativa(j) && h.q < h.fim())
}

pub(crate) fn atualizar(j: &mut Jogo, dt: f32, som: &mut Som) {
    let Some(mut h) = j.pc.higiene else { return };
    if !h.ativa(j) {
        // C volta ao menu anterior. O próximo quadro no campo retoma a
        // pose, em vez de concluí-la por trás do painel opaco.
        if j.modo != Modo::Menu || h.uso != Uso::Penico {
            j.pc.higiene = None;
        }
        return;
    }
    h.avancar(dt, &mut |s| som.efeito(s));
    j.pc.higiene = (h.q < h.fim() || h.uso == Uso::Campo).then_some(h);
}

// (base da louça, elevação da borda, direção da saída). Coordenadas
// lógicas das malhas da célula 120, em vez do centro do retângulo de X.
// As portas fechadas do cânion e a cabine de perfil têm menos espaço.
fn assento(area: usize) -> Option<(Pe, f32, f32)> {
    Some(match area {
        0 => ((342., 255.), 12., 0.32),
        13 => ((254., 132.), 35., 0.16),
        22 | 23 => ((34., 358.), 30., 1.26),
        44 => ((394., 183.), 0., -0.32),
        57 => ((170., 254.), 27., 0.65),
        77 => ((152., 332.), 44., 0.31),
        79 => ((248., 147.), 13., -0.18),
        90 => ((625., 494.), 39., -0.96),
        139 => ((303., 101.), 22., 0.17),
        168..=179 | 204 | 238 => ((80., 379.), 31., 0.22),
        _ => return None,
    })
}

fn entre(a: Pe, b: Pe, t: f32) -> Pe {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn suave(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn desviar(a: &Area, fd: Pe, fc: Pe) -> Pe {
    let lado = if fc.0 < fd.0 { -1. } else { 1. };
    [(lado * 20., 5.), (lado * 15., -11.), (0., 14.), (0., -13.)]
        .into_iter()
        .map(|(dx, dy)| (fc.0 + dx, fc.1 + dy))
        .find(|&p| {
            distancia(fd, p) > 25.
                && (1..=4).all(|i| {
                    let (x, y) = entre(fc, p, i as f32 / 4.);
                    a.livre(x, y)
                })
        })
        .unwrap_or(fc)
}

#[derive(Clone, Copy)]
pub(crate) struct Quadro {
    pub pe: Pe,
    id: u32,
    anim: u8,
    q: f32,
    ang: f32,
    altura: f32,
    foco: f32,
    penico: f32,
    brilho: f32,
    cabine: bool,
}

pub(crate) fn quadro(j: &mut Jogo, a: &Area, fd: Pe, fc: Pe, ang: f32) -> Option<Quadro> {
    let mut h = j.pc.higiene?;
    if !h.ativa(j) || a.id != h.area || h.q >= h.fim() {
        return None;
    }
    let origem = *h.origem.get_or_insert(fc);
    let (assento, altura, direcao) = match h.uso {
        Uso::Cabine => assento(a.id)?,
        Uso::Campo => (
            desviar(a, fd, origem),
            0.,
            if fd.0 > origem.0 { 1.08 } else { -1.08 },
        ),
        Uso::Penico => (origem, 11., if fd.0 > origem.0 { 0.67 } else { -0.67 }),
    };
    let alvo = *h.alvo.get_or_insert(assento);
    // Não arrastar o personagem sentado pelo cenário se o jogador já
    // retomou a marcha. Interromper apenas a apresentação.
    if distancia(fc, origem) > 58. {
        j.pc.higiene = None;
        return None;
    }
    j.pc.higiene = Some(h);
    let mut out = Quadro {
        pe: alvo,
        id: h.id,
        anim: 10,
        q: h.q - h.chegada(),
        ang: direcao,
        altura,
        foco: 1.,
        penico: 0.,
        brilho: -1.,
        cabine: h.uso == Uso::Cabine,
    };
    let fim = h.fim();
    let depois = h.q - h.alivio();
    if h.uso == Uso::Penico {
        let u = suave((h.q + 0.5) / 6.) * suave((fim - h.q) / 7.);
        out.penico = u;
        out.foco = u;
        out.altura *= u;
        out.ang = ang + (direcao - ang) * u;
        out.q = h.q.min((duracao_cuidado(h.id, 10) - 1.).max(0.));
    } else if h.q < h.chegada() || h.uso == Uso::Cabine && depois >= 0. {
        let indo = h.q < h.chegada();
        let t = if indo {
            h.q / h.chegada()
        } else {
            (fim - h.q) / 25.
        };
        let inicio = if indo { origem } else { fc };
        // Uma passada até a soleira, depois subir no sentido da cabine.
        let porta = if h.uso == Uso::Cabine {
            (alvo.0 + direcao.sin() * 32., alvo.1 + direcao.cos() * 26.)
        } else {
            entre(inicio, alvo, 0.65)
        };
        let (de, para, u) = if t < 0.65 {
            (inicio, porta, t / 0.65)
        } else {
            (porta, alvo, (t - 0.65) / 0.35)
        };
        out.pe = entre(de, para, u);
        out.ang = (para.0 - de.0).atan2((para.1 - de.1) / 0.8);
        if !indo {
            out.ang += std::f32::consts::PI;
        }
        out.anim = if indo { 4 } else { 2 };
        out.q = (if indo { h.q } else { depois }) % duracao_cuidado(h.id, out.anim).max(1.);
        out.foco = suave(t);
        out.altura *= suave((t - 0.62) / 0.38);
    } else if h.uso == Uso::Campo && depois >= 0. {
        out.anim = 12;
        out.q = depois;
        out.foco = suave((fim - h.q) / 10.);
        // Volta a cabeça e dá um passo à frente, deixando à vista
        // o montinho exatamente no ponto em que terminou o gesto.
        out.pe = entre(alvo, fc, suave(depois / 7.));
        out.ang = direcao + (ang - direcao) * suave((depois - 8.) / 12.);
    }
    if h.uso != Uso::Campo {
        out.brilho = depois + 6.;
    }
    Some(out)
}

impl Quadro {
    pub fn foco(&self, fd: Pe) -> Pe {
        let ganho = if self.cabine { 0.49 } else { 0.84 };
        entre(
            fd,
            (self.pe.0, self.pe.1 - self.altura * 0.8 + 12.),
            self.foco * ganho,
        )
    }
    pub fn desenhar(self, atores: &Atores, x: f32, y: f32, e: f32, t: &mut Tela) {
        let y_pe = y - self.altura * 0.8 * e;
        if self.penico > 0. {
            desenhar_penico(t, x, y, e, self.penico);
        }
        // As cabines têm tanque e cobertura fixos no relevo. No assento
        // recortar só a silhueta, preservando o beiral semitransparente
        // sobre o parceiro. O piso fora do assento continua a ocultá-lo.
        let mut teto = Vec::new();
        if self.cabine && self.foco > 0.45 {
            let (largura, altura) = atores.medidas(self.id);
            let u = e * 0.145 * crate::portes::fator(self.id);
            let w = (largura * u * 0.8).max(21. * e);
            for j in
                (y_pe - altura * u * 1.2 - w * 0.4) as usize..((y_pe + 0.22 * w) as usize).min(H)
            {
                for i in (x - w) as usize..((x + w) as usize).min(W) {
                    let n = j * W + i;
                    if t.z[n] > self.altura.max(5.) {
                        teto.push((n, t.z[n], t.px[n]));
                        t.z[n] = 0.;
                    }
                }
            }
        }
        atores.cuidado_alto(
            self.id,
            self.anim,
            self.q,
            self.ang,
            x,
            y_pe,
            e,
            self.altura,
            t,
        );
        for (n, antiga, cor) in teto {
            if antiga > t.z[n] {
                let opacidade = if antiga >= 90. { 45. } else { 0. };
                let alpha = 256. - (256. - opacidade) * suave((self.foco - 0.45) / 0.38);
                t.px[n] = lerp(t.px[n], cor, alpha as u32);
                t.z[n] = antiga;
            }
        }
        if (0.0..16.).contains(&self.brilho) {
            let alto = atores.medidas(self.id).1 * 0.145 * crate::portes::fator(self.id);
            alivio(
                t,
                x,
                y_pe - 0.7 * alto * e,
                e,
                self.brilho,
                alto + self.altura,
            );
        }
    }
}

// Elipses no sistema de tela da malha. Respeitar as superfícies da frente,
// inclusive se a origem estiver fora do recorte da câmera.
struct Pintura<'a> {
    t: &'a mut Tela,
    x: f32,
    y: f32,
    e: f32,
    z: f32,
}

impl Pintura<'_> {
    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, cor: u32) {
        let (cx, cy) = (self.x + x * self.e, self.y + y * self.e);
        let (a, b) = (rx * self.e, ry * self.e);
        if a < 0.1 || b < 0.1 {
            return;
        }
        for j in (cy - b - 1.) as usize..((cy + b + 2.) as usize).min(H) {
            let r = ((j as f32 + 0.5 - cy) / b).powi(2);
            for i in (cx - a - 1.) as usize..((cx + a + 2.) as usize).min(W) {
                let k = j * W + i;
                if self.t.z[k] > self.z {
                    continue;
                }
                let d = (((i as f32 + 0.5 - cx) / a).powi(2) + r).sqrt();
                let cobertura = (0.5 + (1. - d) * a.min(b)).clamp(0., 1.);
                self.t.px[k] = lerp(self.t.px[k], cor, (256. * cobertura) as u32);
                if cobertura >= 0.5 {
                    self.t.z[k] = self.z
                }
            }
        }
    }
}

fn desenhar_penico(t: &mut Tela, x: f32, y: f32, e: f32, u: f32) {
    // Louça verde-água e aro de marfim, como o ícone do item 32.
    let mut p = Pintura {
        t,
        x,
        y,
        e: e * u,
        z: 3.,
    };
    p.oval(0., -1., 12., 4.3, 0x153647);
    p.oval(0., -1.4, 11., 3.4, 0x79bdbe);
    p.z = 7. * u;
    p.oval(0., -6., 13.4, 7.9, 0x143950);
    p.oval(0., -6.6, 12.6, 7., 0x257b88);
    p.oval(-1., -7.3, 11., 6.8, 0x4bc5b2);
    p.oval(-4., -7.8, 7.4, 6., 0x93ebca);
    p.z = 11. * u;
    p.oval(0., -10., 15.7, 7.9, 0x193146);
    p.oval(0., -10., 15., 7.2, 0x9ccac8);
    p.oval(0., -11.5, 15., 6.4, 0xfffae1);
    p.oval(0., -11.7, 11.3, 4.4, 0x205663);
    p.oval(0., -11., 10., 3.4, 0x489596);
    p.oval(-9., -8., 2., 0.7, 0xffffff);
}

pub(crate) fn chao(j: &Jogo, area: usize, cam: &Camera, e: f32, t: &mut Tela) {
    let Some(h) =
        j.pc.higiene
            .filter(|h| h.uso == Uso::Campo && area == h.area)
    else {
        return;
    };
    let Some(alvo) = h.alvo else { return };
    let q = h.q - h.alivio();
    if q < 0. {
        return;
    }
    let (x, y) = cam.tela(alvo);
    let u = suave((q + 1.) / 4.) + 0.18 * (1. - (q - 4.).abs() / 3.).max(0.);
    t.sombra(x, y, 12. * u * e, 135.);
    let mut p = Pintura {
        t,
        x,
        y,
        e: e * u,
        z: 4.,
    };
    // A espiral surge do pé do ATC, sobe e assenta.
    for (x, y, w) in [
        (0., -2.6, 9.),
        (-0.7, -6.8, 6.9),
        (0.65, -10.1, 4.),
        (1.96, -12.4, 1.86),
    ] {
        p.z = 4. - y;
        p.oval(x, y, w + 0.6, 0.34 * w + 1.3, 0x492239);
        p.oval(x, y - 0.2, w, 0.34 * w + 0.8, 0x974735);
        p.oval(x - 0.11 * w, y - 1., 0.88 * w, 0.27 * w + 0.49, 0xd47b3d);
        p.oval(x - 0.42 * w, y - 1.1, 0.27 * w, 0.08 * w, 0xffd37c);
    }
}

fn alivio(t: &mut Tela, x: f32, y: f32, e: f32, q: f32, z: f32) {
    let mut p = Pintura { t, x, y, e, z };
    for (lado, atraso) in [(1., 0.), (-1., 2.), (1., 5.)] {
        let fase = (q - atraso) / 11.;
        if (0.0..1.).contains(&fase) {
            let k = (fase * std::f32::consts::PI).sin();
            let dx = lado * (17. + fase * 9. + atraso);
            let dy = atraso * 3. - fase * 17.;
            p.oval(dx, dy, 2.1 * k, 4.4 * k, 0xffaf33);
            p.oval(dx, dy, 4. * k, 1.35 * k, 0xffe675);
            p.oval(dx, dy, 1.35 * k, 3.99 * k, 0xfffee2);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{bolsa, ilha::Ilha, janela::Teclas, paisagem::Mundo, passeio::Passeio};
    use std::path::Path;
    const VILA: usize = 204;
    const CALCADA: Pe = (102., 458.);

    fn recursos() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/recursos"))
    }

    fn partida() -> Jogo {
        let mut j = Jogo::novo(recursos(), Default::default());
        j.f.original = true;
        j.f.amigo = 3;
        j.preparar(true);
        j.modo = Modo::Atlas;
        j.explorando = Some(VILA);
        j.pc.posicao = Some((VILA, CALCADA));
        j
    }

    fn pedido() -> Jogo {
        let mut j = partida();
        j.relogio(240.);
        assert!(j.f.banheiro());
        assert!(j.pc.higiene.is_none());
        j
    }

    #[test]
    fn sem_pedido_nao_anima_nem_consome() {
        let mut j = partida();
        crate::portas::acao(&mut j, 31);
        assert!(!cena_na_cabine(&j));
        bolsa::abrir(&mut j, false);
        assert!(bolsa::receber(&mut j.f, 32, 1));
        assert!(bolsa::usar(&mut j, 32, &mut Som::silencioso()).is_err());
        assert_eq!(bolsa::quantidade(&j.f, 32), 1);
        assert!(j.pc.higiene.is_none());
    }

    #[test]
    fn sair_do_penico_e_reabrir_a_mochila_sem_perder_comando() {
        use crate::janela::{OK,VOLTAR};
        let mut j = pedido();
        j.pc.ativo=true;
        let mut s=Som::silencioso();
        let m=Mundo::novo(recursos());
        assert!(bolsa::receber(&mut j.f,32,1));
        assert!(bolsa::receber(&mut j.f,38,1));
        bolsa::abrir(&mut j,false);
        bolsa::usar(&mut j,32,&mut s).unwrap();
        assert!(cena_na_bolsa(&j));
        let atualizar=|j:&mut Jogo,s:&mut Som,b|{
            j.atualizar(Teclas{novas:b,pressionadas:b,..Default::default()},1./30.,s,&m);
        };
        for b in [VOLTAR,0,VOLTAR] {atualizar(&mut j,&mut s,b);}
        assert!(j.pc.higiene.is_none());
        crate::original::abrir_menu(&mut j);
        atualizar(&mut j,&mut s,OK);
        assert_eq!(j.modo,Modo::Bolsa);
        j.escolha=j.f.ordem_itens.iter().position(|v|*v==38).unwrap();
        let antes=bolsa::quantidade(&j.f,38);
        for b in [OK,OK] {atualizar(&mut j,&mut s,b);}
        assert_eq!(bolsa::quantidade(&j.f,38),antes-1);
        assert_eq!(bolsa::quantidade(&j.f,32),0);
    }

    #[test]
    fn uso_muda_a_ficha_uma_vez_e_mantem_o_controle() {
        let mut j = pedido();
        let mut s = Som::silencioso();
        let antiga = j.f.criacao.disciplina;
        crate::portas::acao(&mut j, 31);
        assert!(cena_na_cabine(&j));
        assert_eq!(j.f.criacao.disciplina, antiga + 2);
        assert!(!j.f.banheiro());
        let f = serde_json::to_vec(&j.f).unwrap();
        atualizar(&mut j, 1., &mut s);
        assert!(cena_na_cabine(&j));
        j.modo = Modo::Atlas;
        atualizar(&mut j, 0.5, &mut s);
        assert_eq!(j.pc.higiene.unwrap().q, 30.);
        atualizar(&mut j, 12., &mut s);
        assert!(j.pc.higiene.is_none());
        assert_eq!(f, serde_json::to_vec(&j.f).unwrap());
    }

    #[test]
    fn pedido_vencido_anima_sem_reaplicar_o_erro() {
        let mut j = pedido();
        let mut s = Som::silencioso();
        let erros = j.f.criacao.erros;
        j.relogio(42.);
        let h = j.pc.higiene.unwrap();
        assert_eq!(h.uso, Uso::Campo);
        assert!(!j.f.banheiro());
        let ilha = Ilha::nova(recursos());
        let a = ilha.area(VILA).unwrap();
        let mut pose = || quadro(&mut j, a, CALCADA, (140., 458.), 0.).unwrap().anim;
        assert_eq!(pose(), 4);
        atualizar(&mut j, h.chegada() / 20., &mut s);
        assert_eq!(
            quadro(&mut j, a, CALCADA, (140., 458.), 0.).unwrap().anim,
            10
        );
        atualizar(&mut j, duracao_cuidado(3, 10) / 20., &mut s);
        assert_eq!(
            quadro(&mut j, a, CALCADA, (140., 458.), 0.).unwrap().anim,
            12
        );
        assert_eq!(j.f.criacao.erros, erros + 1);
        j.pc.posicao = Some((180, CALCADA));
        atualizar(&mut j, 0.05, &mut s);
        assert!(j.pc.higiene.is_none());
    }

    #[test]
    fn som_independe_da_frequencia_e_nao_se_repete() {
        let mut j = pedido();
        for uso in [Uso::Campo, Uso::Cabine, Uso::Penico] {
            for id in [1, 3, 5, 42, 62, 64] {
                j.f.amigo = id;
                iniciar(&mut j.pc, &j.f, uso);
                let mut h = j.pc.higiene.unwrap();
                let mut rapido = h;
                let mut regular = Vec::new();
                let mut tudo = Vec::new();
                for _ in 0..1200 {
                    h.avancar(1. / 60., &mut |s| regular.push(s));
                }
                rapido.avancar(20., &mut |s| tudo.push(s));
                assert_eq!(regular, tudo, "ATC {id}, {uso:?}");
            }
        }
    }

    #[test]
    fn toda_cabine_da_ilha_tem_um_destino() {
        let ilha = Ilha::nova(recursos());
        for a in ilha.areas() {
            for l in 0..100 {
                for c in 0..100 {
                    let (x, y) = a.projetar(c as f32 + 0.5, l as f32 + 0.5);
                    if a.livre(x, y) && a.celula(x, y) == 120 {
                        assert!(assento(a.id).is_some(), "{}", a.codigo);
                    }
                }
            }
        }
    }

    // Render sem janela. As fotos são opcionais e não dependem de cartão.
    #[test]
    fn penico_na_mochila_e_no_campo_e_cabine() {
        let dir = recursos();
        let m = Mundo::novo(dir);
        let a = Atores::carregar(dir);
        let mut t = Tela::nova();
        let mut s = Som::silencioso();
        let ilha = Ilha::nova(dir);
        let fotos = std::env::var_os("DW_PREVIA_HIGIENE").map(std::path::PathBuf::from);
        if let Some(d) = &fotos {
            std::fs::create_dir_all(d).unwrap();
        }
        m.aguardar(0);
        let mut cena = Passeio::abrir(dir, &m, ilha.area(VILA).unwrap(), Some(CALCADA)).unwrap();
        let inicial = cena.p;
        let mut gravar = |j: &mut Jogo, nome: &str| {
            assert!(!cena.quadro(dir, &m, &ilha, &mut t, &a, j, Teclas::default(), 0.));
            assert_eq!(cena.p, inicial);
            if let Some(d) = &fotos {
                t.px.copy_from_slice(&cena.fundo);
                if cena_na_cabine(j) {
                    crate::interface::conversa(&mut t, j);
                }
                t.salvar(&d.join(format!("{nome}.png")));
            }
            cena.fundo.clone()
        };
        let mut j = pedido();
        bolsa::abrir(&mut j, false);
        assert!(bolsa::receber(&mut j.f, 32, 1));
        bolsa::usar(&mut j, 32, &mut s).unwrap();
        assert_eq!(bolsa::quantidade(&j.f, 32), 0);
        let repouso = gravar(&mut j, "penico-inicio");
        atualizar(&mut j, 1.2, &mut s);
        assert!(cena_na_bolsa(&j));
        let pose = gravar(&mut j, "penico-bolsa");
        assert_ne!(pose, repouso);
        atualizar(&mut j, 0.8, &mut s);
        assert!(cena_na_bolsa(&j));
        j.modo = Modo::Atlas;
        atualizar(&mut j, 0.05, &mut s);
        assert!(!cena_na_bolsa(&j));
        assert!(j.pc.higiene.is_some());
        assert_ne!(pose, gravar(&mut j, "penico-campo"));
        assert!(!j.f.banheiro());
        j = pedido();
        crate::portas::acao(&mut j, 31);
        let p = j.pc.higiene.unwrap();
        atualizar(&mut j, (p.chegada() + 24.) / 20., &mut s);
        gravar(&mut j, "cabine");
        j = pedido();
        j.relogio(42.);
        let p = j.pc.higiene.unwrap();
        atualizar(&mut j, (p.chegada() + 24.) / 20., &mut s);
        gravar(&mut j, "campo");
        atualizar(&mut j, (p.alivio() - p.chegada() - 24. + 10.) / 20., &mut s);
        gravar(&mut j, "lamento");
    }
}
