// GIAS03, evento 5. O primeiro texto após o terceiro duelo é a fala
// 1, e o aviso da cidade é a fala 8. A fila ainda não lida guarda as demais.
pub fn fala_final_patamon(j: &crate::jogo::Jogo) -> Option<usize> {
    let c = &j.f.campanha;
    if !j.f.original
        || j.modo != crate::jogo::Modo::Conversa
        || !matches!(c.despedida, Some((72, _)))
        || c.flags.contains(&231)
    {
        return None;
    }
    8usize.checked_sub(c.falas.len()).filter(|i| *i != 0)
}

// DG.SCN espera cinco passos antes do #28 e quarenta até exibir a
// quinta fala. A sexta não reinicia o gesto. O sétimo texto volta ao #0.
const SAIDA_PATAMON: f32 = 100.;
pub fn transicao_patamon(j: &crate::jogo::Jogo) -> bool {
    let limite = match fala_final_patamon(j) {
        Some(5) => 45.,
        Some(8) => SAIDA_PATAMON,
        _ => return false,
    };
    j.pc.tempo_fala * 20. + 0.0001 < limite
}

pub fn pose_patamon(j: &crate::jogo::Jogo) -> (u8, f32) {
    let q = j.pc.tempo_fala * 20.;
    match fala_final_patamon(j) {
        Some(5 | 6) if q >= 5. => (28, q - 5.),
        Some(8) => (4, q % 10.),
        _ => (0, q),
    }
}

pub fn avancar_patamon(j: &mut crate::jogo::Jogo, dt: f32, s: &mut crate::som::Som) -> bool {
    let esperando = transicao_patamon(j);
    let inicio = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt;
    if matches!(fala_final_patamon(j), Some(5 | 6)) {
        // EPAT.MMD, numeração MMD a partir de 1, primeiro quadro
        // do gesto em t=5. Não repetir o som ao mudar de caixa.
        let cruzou = |q: f32| inicio < q && j.pc.tempo_fala * 20. >= q;
        if cruzou(14.) {
            s.efeito(7);
        }
        for q in (19..=55).step_by(4) {
            if cruzou(q as f32) {
                s.efeito(8);
            }
        }
    }
    esperando
}

// GIAS03, evento 5. Só a composição visual usa estes pés. Os pontos de
// caminhada, câmera livre, contato e saque continuam nas posições de campo.
pub fn quadro_patamon(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    if area != 72 || !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let c = &j.f.campanha;
    let e = encontro(72, 151)?;
    // Depois de fechar o anúncio, (72, None) ainda bloqueia o grupo
    // normal nesta visita. Não usar esse plano em outras conversas.
    if c.flags.contains(&e.flag) {
        return None;
    }
    let presente = match c.despedida {
        Some((72, Some(151))) => true,
        Some((72, None)) => false,
        // Abertura, pergunta de revanche ou recusa. O evento é exclusivo.
        None if j.autor == j.nome(151) || matches!(j.pc.resposta, Some((72, n)) if n.id == 151) => {
            true
        }
        _ => return None,
    };
    let mut atores = vec![
        (0, (300., 394.), -1.95, false, 0.),
        (j.f.amigo, (357., 392.), -1.68, false, 0.),
    ];
    if presente {
        atores.push((151, e.ator.p, 0.82, false, 0.));
    } else if transicao_patamon(j) && j.pc.tempo_fala * 20. < 24. {
        // DG.SCN 203852. O alvo (-1673,122) fica fora da tela, à esquerda.
        // EPAT #4 reinicia a cada dez passos, antes do som no quadro
        // 13. Interpolar a raiz Z, que já avançou 697,5 ao ser reiniciada.
        // Do ponto (28,400) até a célula (33,48) são cerca de 24 passos.
        let raiz = [
            0., -5., 85., 220., 340., 450., 505., 560., 612.5, 665., 697.5,
        ];
        let t = j.pc.tempo_fala * 20.;
        let i = (t as usize) % 10;
        let d = raiz[i] + (raiz[i + 1] - raiz[i]) * t.fract();
        let u = ((697.5 * (t / 10.).floor() + d) / 1723.57).min(1.);
        let (x, y) = e.ator.p;
        let (dx, dy) = (-46.198 - x, 407.099 - y);
        let p = (x + dx * u, y + dy * u);
        for (_, pe, ang, _, _) in &mut atores {
            *ang = (p.0 - pe.0).atan2(p.1 - pe.1);
        }
        atores.push((151, p, dx.atan2(dy), true, 0.));
    }
    Some(((298., 399.), 3.1, atores))
}

// As duas primeiras vitórias abrem uma pergunta diretamente na saída
// da batalha, sem passar por um quadro do Atlas. Só refazer esse quadro.
pub fn refazer_quadro_patamon(j: &crate::jogo::Jogo, em_combate: bool) -> bool {
    em_combate
        && j.luta.is_none()
        && j.explorando == Some(72)
        && j.f.original
        && j.modo == crate::jogo::Modo::Conversa
        && matches!(j.pc.resposta, Some((72, n)) if n.id == 151)
}

#[cfg(test)]
#[test]
fn patamon_grupo_normal_so_na_proxima_visita() {
    let mut c = Campanha::default();
    c.campo(72, 0, 1);
    let antes = c.prosperidade();
    for _ in 0..3 {
        assert_eq!(c.interagir(72, 151), Some(Acao::Batalha));
        assert!(c.vitoria(72, 151).is_some());
    }
    for autor in [151, 0, 151, 0, 151, 0, 151] {
        assert_eq!(c.proxima_fala().map(|f| f.0), Some(autor));
        assert!(c.interlocutor_presente());
        assert!(!c.recrutou(31));
    }
    assert_eq!(c.proxima_fala().map(|f| f.0), Some(255));
    assert!(!c.interlocutor_presente());
    assert!(!c.recrutou(31));
    assert!(c.proxima_fala().is_none());
    assert!(c.recrutou(31));
    assert_eq!(c.prosperidade(), antes + 1);
    assert!(c.proxima_fala().is_none());
    assert_eq!(c.prosperidade(), antes + 1);
    // Grupo de dia, conforme ilha/npcs.json. A lógica de passeio aplica
    // elenco_despedida depois de povoar_hora e antes da colisão.
    let grupo = || {
        vec![Npc {
            id: 75,
            p: (233.58, 429.124),
            ang: -0.0469,
            combate: true,
            pv: 1100,
            bits: 300,
        }]
    };
    let mut npcs = grupo();
    c.povoar_hora(72, 9, &mut npcs);
    c.elenco_despedida(72, &mut npcs);
    assert!(npcs.is_empty());
    c.campo(73, 0, 1);
    c.campo(72, 0, 1);
    let mut npcs = grupo();
    c.povoar_hora(72, 9, &mut npcs);
    c.elenco_despedida(72, &mut npcs);
    assert!(npcs.iter().any(|n| n.id == 75));
    assert!(!npcs.iter().any(|n| n.id == 151));
}
