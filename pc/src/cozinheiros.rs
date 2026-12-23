//! ROOM05A e ROOM05B do disco USA. A seleção é feita em MAPHEAD.SCN
//! ao entrar na sala, antes de DG.SCN escolher o diálogo do balcão.
use crate::elenco::Npc;

// Índice da variável 27 do roteiro, em ordem. Os modelos dos moradores
// têm IDs de ator próprios. A ficha das refeições usa a espécie.
const BANCADA: [u32; 6] = [133, 132, 144, 145, 150, 174];
const ESPECIES: [u32; 6] = [9, 8, 22, 23, 28, 56];
const PRIMEIRA: [u16; 4] = [58, 61, 60, 59];
const GIROMON: u32 = 161;

pub fn especie(id: u32) -> Option<u32> {
    if id == GIROMON {
        Some(41)
    } else {
        BANCADA
            .iter()
            .position(|&ator| ator == id)
            .map(|i| ESPECIES[i])
    }
}

/// Flag de apresentação do balcão (81) ou da vitrola (6).
pub fn boas_vindas(id: u32) -> Option<u16> {
    if id == GIROMON {
        Some(64)
    } else {
        let indice = BANCADA.iter().position(|&ator| ator == id)?;
        PRIMEIRA.get(indice).copied()
    }
}

/// Retorna o ID do ator escolhido. Passe os minutos do relógio e dois
/// sorteios independentes. Conserve o resultado até a próxima visita.
pub fn turno(minuto: u32, sorte1: u32, sorte2: u32, tem: impl Fn(u16) -> bool) -> Option<u32> {
    let recrutado = |k: usize| tem(200 + ESPECIES[k] as u16);
    // Um recém-chegado se apresenta antes de qualquer turno ou convidado.
    for (k, &flag) in PRIMEIRA.iter().enumerate() {
        if recrutado(k) && !tem(flag) {
            return Some(BANCADA[k]);
        }
    }
    // Em ambas as salas: dois STORE_RANDOM 0x636e, testes <= 19 e <= 9.
    if recrutado(4) && sorte1 % 100 < 20 {
        return Some(BANCADA[4]);
    }
    if recrutado(5) && sorte2 % 100 < 10 {
        return Some(BANCADA[5]);
    }
    // O byte de hora 107 separa os quatro turnos de seis horas.
    // Sem o titular, o script volta a examinar os chefs na ordem original.
    let k = [2, 1, 0, 3][(minuto / 360 % 4) as usize];
    if recrutado(k) {
        return Some(BANCADA[k]);
    }
    (0..4).find(|&i| recrutado(i)).map(|i| BANCADA[i])
}

/// Seis registros dividem a mesma coordenada no MAP. Só um é instanciado.
/// Giromon fica junto da vitrola, separadamente, apenas na variante B.
pub fn elenco(area: usize, chef: Option<u32>, ns: &mut Vec<Npc>) {
    if !matches!(area, 214 | 215) {
        return;
    }
    ns.retain(|n| especie(n.id).is_none());
    let mut colocar = |id, p, ang| {
        ns.push(Npc {
            id,
            p,
            ang,
            combate: false,
            pv: 500,
            bits: 0,
        })
    };
    // Projeções do disco de (153, 0, 802) e (-918, 0, -1509).
    if let Some(id) = chef.filter(|id| BANCADA.contains(id)) {
        colocar(id, (360.819, 170.659), -1.02547);
    }
    if area == 215 {
        colocar(GIROMON, (79.583, 201.641), 0.98499);
    }
}

/// Animação ATC e seu tempo. Fora da conversa usa o repouso do modelo.
/// Ao atender, passe o tempo desde o início da fala. A saudação é uma
/// adaptação curta de poses dos próprios atores, sem avançar até o golpe.
pub fn gesto(id: u32, tempo: f32, atendendo: bool) -> (u8, f32) {
    let t = if tempo.is_finite() { tempo.max(0.) } else { 0. };
    if !atendendo || t >= 1.1 {
        return (0, t);
    }
    let maximo = match id {
        133 => 0.095, // Meramon se inclina.
        132 => 0.17,  // Tyrannomon aproxima as garras.
        144 => 0.13,  // Garurumon abaixa a cabeça.
        145 => 0.24,  // Frigimon levanta o braço.
        150 => 0.07,  // Vademon inclina a plataforma.
        174 => 0.18,  // Digitamamon abre a casca.
        GIROMON => 0.10,
        _ => return (0, t),
    };
    let peso = (t * (std::f32::consts::PI / 1.1)).sin();
    (2, maximo * peso * peso)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn visita(agora: u32, a: u32, b: u32, flags: &[u16]) -> Option<u32> {
        turno(agora, a, b, |f| flags.contains(&f))
    }

    #[test]
    fn primeira_visita_antes_dos_convidados() {
        let mut flags = vec![209, 208, 222, 223, 228, 256];
        for i in 0..4 {
            let n = visita(23 * 60, 0, 0, &flags).unwrap();
            assert_eq!(n, BANCADA[i]);
            let f = boas_vindas(n).unwrap();
            assert_eq!(f, PRIMEIRA[i]);
            flags.push(f);
        }
        assert_eq!(visita(23 * 60, 0, 0, &flags), Some(150));
        assert_eq!(boas_vindas(161), Some(64));
        assert_eq!(especie(161), Some(41));
    }

    #[test]
    fn troca_de_chef_e_substituto() {
        let todos = [209, 208, 222, 223, 58, 61, 60, 59];
        for minuto in 0..2880 {
            let esperado = [144, 132, 133, 145][(minuto as usize / 360) % 4];
            assert_eq!(visita(minuto, 0, 0, &todos), Some(esperado));
        }
        assert_eq!(visita(0, 0, 0, &[]), None);
        assert_eq!(visita(0, 0, 0, &[208, 61, 223, 59]), Some(132));
        assert_eq!(visita(0, 0, 0, &[223, 59]), Some(145));
    }

    #[test]
    fn sorteios_separados_e_prioridade_de_vademon() {
        let mut qtd = [0; 3];
        for a in 0..100 {
            for b in 0..100 {
                let id = visita(0, a, b, &[209, 58, 228, 256]).unwrap();
                qtd[match id {
                    150 => 0,
                    174 => 1,
                    133 => 2,
                    _ => unreachable!(),
                }] += 1;
            }
        }
        assert_eq!(qtd, [2000, 800, 7200]);
        assert_eq!(visita(0, 0, 9, &[209, 58, 256]), Some(174));
        assert_eq!(visita(0, 0, 10, &[209, 58, 256]), Some(133));
    }

    #[test]
    fn apenas_um_chef_e_uma_vitrola() {
        let mut ns = vec![];
        for n in BANCADA {
            elenco(215, Some(n), &mut ns);
            assert_eq!(ns.len(), 2);
            assert_eq!(ns[0].id, n);
            assert_eq!(ns[0].p, (360.819, 170.659));
            assert_eq!(ns[1].id, 161);
            assert_eq!(ns[1].p, (79.583, 201.641));
            assert!(ns.iter().all(|n| !n.combate));
            assert_eq!(gesto(n, 0.6, true).0, 2);
            assert_eq!(gesto(n, 1.3, true).0, 0);
            assert_eq!(gesto(n, 0.4, false).0, 0);
        }
        elenco(214, Some(132), &mut ns);
        assert_eq!(ns.len(), 1);
        assert_eq!(ns[0].id, 132);
        elenco(180, None, &mut ns);
        assert_eq!(ns.len(), 1);
        elenco(214, None, &mut ns);
        assert!(ns.is_empty());
    }
}
