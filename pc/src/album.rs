// CARD.ALL tem 66 blocos TIM de 8 bits com paletas próprias de 256 cores.
fn arte(i: usize) -> &'static [u32] {
    use std::sync::OnceLock;
    static CACHE: [OnceLock<Vec<u32>>; 66] = [const { OnceLock::new() }; 66];
    CACHE[i].get_or_init(|| {
        let bloco = &include_bytes!("../recursos/dados/cartas.tim")[i * 28672..][..28672];
        let paleta: [u32; 256] = std::array::from_fn(|k| {
            let v = u16::from_le_bytes([bloco[20 + k * 2], bloco[21 + k * 2]]) as u32;
            let canal = |n: u32| ((v >> n) & 31) * 255 / 31;
            (canal(0) << 16) | (canal(5) << 8) | canal(10)
        });
        bloco[544..544 + 150 * 180]
            .iter()
            .map(|&v| paleta[v as usize])
            .collect()
    })
}
pub(super) fn carta(t: &mut Tela, i: usize, x: usize, y: usize, w: usize) {
    let src = arte(i);
    // Miniaturas integram o retângulo de origem para preservar os
    // contornos finos das cartas ao reduzir a arte de 150 para 40.
    if w == 40 {
        for v in 0..48 {
            for u in 0..40 {
                let mut rgb = [0u32; 3];
                let mut n = 0;
                for sy in v * 180 / 48..(v + 1) * 180 / 48 {
                    for sx in u * 150 / 40..(u + 1) * 150 / 40 {
                        let p = src[sy * 150 + sx];
                        rgb[0] += p >> 16;
                        rgb[1] += (p >> 8) & 255;
                        rgb[2] += p & 255;
                        n += 1;
                    }
                }
                t.px[(y + v) * W + x + u] = (rgb[0] / n << 16) | (rgb[1] / n << 8) | rgb[2] / n;
            }
        }
        return;
    }
    for v in 0..w * 6 / 5 {
        let b = (v * 180 * 256 + 180 * 128) / (w * 6 / 5);
        let b = b.saturating_sub(128).min(179 * 256);
        let q = b / 256 * 150;
        let r = (q + 150).min(179 * 150);
        for u in 0..w {
            let a = ((u * 150 * 256 + 150 * 128) / w)
                .saturating_sub(128)
                .min(149 * 256);
            let p = a / 256;
            let px = |linha: usize| {
                lerp(
                    src[linha + p],
                    src[linha + (p + 1).min(149)],
                    (a % 256) as u32,
                )
            };
            t.px[(y + v) * W + x + u] = lerp(px(q), px(r), (b % 256) as u32)
        }
    }
}
fn apresentacao(t: &mut Tela, i: usize, x: i32, y: i32, w: i32) {
    let (_, cor) = raridade(i);
    t.caixa(x - 7, y - 7, w + 14, w * 6 / 5 + 14, 10, INK, 250);
    t.caixa(x - 4, y - 4, w + 8, w * 6 / 5 + 8, 6, cor, 256);
    carta(t, i, x as usize, y as usize, w as usize);
}
pub fn navegar(j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
    if let Some(i) = j.pc.album {
        let mut x = i % 11;
        let mut y = i / 11;
        if k.nova(ESQ | DIR) {
            x = (x + if k.nova(ESQ) { 10 } else { 1 }) % 11;
        }
        if k.nova(CIMA | BAIXO) {
            y = (y + if k.nova(CIMA) { 5 } else { 1 }) % 6;
        }
        if k.nova(OK | VOLTAR | MENU | COMPARAR) {
            j.pc.album = None;
            s.efeito(1)
        } else if i != x + 11 * y {
            j.pc.album = Some(x + 11 * y);
            s.efeito(0)
        }
        return true;
    }
    if k.nova(OK | BAIXO | CIMA) {
        j.pc.album = Some(primeira(j));
        s.efeito(1);
        return true;
    }
    false
}
fn primeira(j: &Jogo) -> usize {
    (0..66)
        .find(|&i| j.f.campanha.album.qtd(i) > 0)
        .unwrap_or(0)
}
pub fn album(t: &mut Tela, j: &Jogo) {
    let a = &j.f.campanha.album;
    let sel = j.pc.album.unwrap_or_else(|| primeira(j));
    let qtd = a.reunidas();
    t.texto(200, 145, "Álbum de cartas", 27, WHITE);
    t.centro(704, 145, &format!("{qtd} / 66"), 20, MINT);
    t.barra(200, 171, 550, 6, qtd as f32 / 66., MINT);
    for i in 0..66 {
        let (x, y) = (202 + (i % 11) as i32 * 50, 201 + (i / 11) as i32 * 65);
        let foco = sel == i;
        let q = a.qtd(i);
        if foco {
            t.caixa(x - 4, y - 4, 48, 58, 8, SUN, 256)
        }
        if q > 0 {
            carta(t, i, x as usize, y as usize, 40);
            if q > 1 {
                t.caixa(x + 24, y + 30, 18, 19, 5, INK, 251);
                t.centro(x + 33, y + 39, &q.to_string(), 14, SUN)
            }
        } else {
            t.caixa(x, y, 40, 50, 6, if foco { 0x294660 } else { NAVY }, 256);
            t.centro(
                x + 20,
                y + 25,
                &format!("{i:02}"),
                15,
                if foco { WHITE } else { 0x7896aa },
            );
        }
    }
    t.caixa(768, 129, 2, 481, 1, 0x284159, 256);
    let q = a.qtd(sel);
    if q > 0 {
        apresentacao(t, sel, 803, 165, 255);
        let (tipo, cor) = raridade(sel);
        t.centro(931, 509, nome(sel), 22, WHITE);
        t.centro(931, 550, &format!("Nº {sel:02}    •    {tipo}"), 18, cor);
        t.centro(931, 590, &format!("Na coleção     × {q}"), 17, LIGHT);
    } else {
        t.caixa(808, 165, 246, 298, 14, 0x204059, 256);
        t.caixa(813, 170, 236, 288, 10, NAVY, 256);
        t.centro(931, 287, "?", 78, 0x496b82);
        t.centro(931, 366, &format!("Nº {sel:02}"), 21, LIGHT);
        t.centro(931, 513, "Ainda não obtida", 22, WHITE);
        t.centro(931, 556, "Procure a loja de cartas", 17, LIGHT);
        t.centro(931, 582, "na Savana Gear.", 17, LIGHT);
    }
    t.caixa(300, 653, 680, 47, 15, INK, 235);
    t.centro(
        640,
        678,
        if j.pc.album.is_some() {
            "Setas    Selecionar carta      C    Voltar às abas"
        } else {
            "X    Ver coleção      Esquerda e direita    Trocar de aba      Esc    Voltar"
        },
        18,
        WHITE,
    )
}
pub fn desenhar(t: &mut Tela, j: &Jogo) -> bool {
    let e = j.pc.comercio;
    if e == Fora {
        return false;
    }
    if let Recompra(item,n) = e {
        recompra::desenhar(t,j,item,n);
        return true;
    }
    let (lista, venda) = match e {
        Negociar(v) => (vitrine(j, v), v),
        _ => (vec![], false),
    };
    let id = match e {
        Resultado(id, _) => Some(id as usize),
        Abrir(ids, n) => Some(ids[n] as usize),
        Venda => Some(30),
        Negociar(_) => Some(lista[j.escolha]),
        _ => None,
    };
    if let Some(i) = id {
        apresentacao(t, i, 875, 135, 255);
        t.caixa(863, 57, 279, 60, 12, INK, 245);
        t.centro(1003, 87, nome(i), 21, WHITE);
    }
    let n = if lista.is_empty() {
        opcoes(e).len()
    } else {
        lista.len()
    };
    let h = 92 + 55 * n.min(6) as i32;
    let y = if n <= 2 { 58 } else { 480 - h };
    t.painel(126, y, 516, h);
    t.texto(
        154,
        y + 41,
        if let Abrir(_, n) = e {
            ["Carta 1 de 3", "Carta 2 de 3", "Carta 3 de 3"][n]
        } else {
            "Saldo"
        },
        21,
        MINT,
    );
    t.centro(524, y + 41, &format!("{} Bits", j.f.dinheiro), 20, WHITE);
    let inicio = j.escolha.saturating_sub(2).min(n.saturating_sub(6));
    for i in inicio..(inicio + 6).min(n) {
        let sel = i == j.escolha;
        let cor = if sel { INK } else { WHITE };
        let yy = y + 95 + 55 * (i - inicio) as i32;
        t.caixa(142, yy - 23, 484, 46, 12, if sel { SUN } else { NAVY }, 256);
        let (titulo, valor) = if lista.is_empty() {
            let custo = match (e, i) {
                (Maquina | Resultado(..), 0) => "100 Bits",
                (Manual, 0) => "50.000 Bits",
                (Mercado | Pacote, 0) => "500 Bits",
                (Venda, 0) => "1.500 Bits",
                _ => "",
            };
            (opcoes(e)[i].to_string(), custo.to_string())
        } else {
            let id = lista[i];
            (
                format!("{}   × {}", nome(id), j.f.campanha.album.qtd(id)),
                format!("{} Bits", preco(id) / if venda { 2 } else { 1 }),
            )
        };
        t.texto(160, yy, &titulo, 19, cor);
        t.centro(550, yy, &valor, 18, cor)
    }
    t.centro(
        640,
        653,
        if n > 0 {
            "Setas    Escolher      X    Confirmar      C    Voltar"
        } else {
            "X    Avançar"
        },
        18,
        SUN,
    );
    true
}
