//! Pontos de serviço da vila, em coordenadas do chão.
use crate::jogo::*;
pub const VILA: [((f32, f32), &str); 3] = [
    ((222., 397.), "Banco de itens"),
    ((87., 443.), "Banheiro"),
    ((304., 214.), "Horta de carne"),
];
pub fn perto(p: (f32, f32)) -> Option<(usize, (f32, f32))> {
    perto_na_vila(p, 0)
}
pub fn perto_na_vila(p: (f32, f32), etapa: usize) -> Option<(usize, (f32, f32))> {
    // A placa de Palmon e o balcão de Vegiemon ficam ao norte do
    // canteiro inicial. Manter o alcance na passagem ao lado da horta.
    let mut locais = VILA;
    locais[2].0 = match etapa {
        1 => (304., 167.),
        2 => (311., 166.),
        _ => VILA[2].0,
    };
    locais.iter()
        .enumerate()
        .find(|(i, e)| dist(p, e.0) < if *i==2 && etapa>0 {48.} else {44.})
        .map(|(i, e)| (30 + i, e.0))
}
// DG.SCN 207/11, base 694272. Os três ramos leem o contador 31.
// A operação 36,2414 sorteia de 0 a 9 e só o zero dá a safra de cinco.
// No PC a semente usa dados persistidos para manter a safra numa nova
// tentativa, mesmo depois de ir ao banco ou carregar a partida.
fn safra(f: &Ficha) -> i32 {
    let mut x = f
        .jogador
        .bytes()
        .fold(f.dia, |v, c| v.wrapping_mul(16777619) ^ c as u32);
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    if (x ^ (x >> 16)) % 10 == 0 {
        5
    } else {
        3
    }
}

fn colher_historia(j: &mut Jogo) {
    let palmon = j.f.campanha.recrutou(46);
    let vegiemon = j.f.campanha.recrutou(25);
    // 225 precede 246. A primeira entrega de Tanemon é sempre de três.
    let (nome, id, item) = if vegiemon {
        ("Vegiemon", 40, "filé")
    } else if palmon {
        ("Palmon", 39, "carne gigante")
    } else {
        ("Tanemon", 38, "carne")
    };
    if j.f.colheu == j.f.dia {
        return j.dizer(nome, "Você já recebeu a colheita de hoje. Volte amanhã.");
    }
    let n = if id == 38 && j.f.colheu == 0 {
        3
    } else {
        safra(&j.f)
    };
    // A entrega é indivisível no PC. receber() sozinho permitiria uma
    // entrega parcial de até 99, perdendo o resto do lote daquele dia.
    let atual = crate::bolsa::quantidade(&j.f, id);
    if atual > 99 - n || !crate::bolsa::receber(&mut j.f, id, n) {
        return j.dizer(
            nome,
            &format!("Libere espaço para {n} porções de {item}. Vou guardá-las até o fim do dia."),
        );
    }
    j.f.colheu = j.f.dia;
    let inicio = if n == 5 {
        "Ótima colheita!"
    } else {
        "Aqui estão"
    };
    j.dizer(
        nome,
        &format!("{inicio} {n} porções de {item}. Volte amanhã!"),
    );
}

pub fn colher(j: &mut Jogo, horta: bool) {
    if j.f.original {
        return colher_historia(j);
    }
    let nome = if horta { "Horta de carne" } else { "Palmon" };
    if j.f.colheu != j.f.dia {
        j.f.comida += 3;
        j.f.colheu = j.f.dia;
        j.dizer(
            nome,
            "Você recebeu três porções de carne. Volte amanhã para a próxima colheita.",
        )
    } else {
        j.dizer(nome, "Você já recolheu a carne de hoje. Volte amanhã.")
    }
}
pub fn acao(j: &mut Jogo, k: usize) {
    match k {
        30 => crate::bolsa::banco(j),
        31 => {
            let fez = j.f.usar_banheiro();
            if fez {
                crate::higiene::iniciar(&mut j.pc, &j.f, crate::higiene::Uso::Cabine);
            }
            j.dizer(
                "Banheiro",
                if fez {
                    "Seu parceiro usou o banheiro e está aliviado!"
                } else {
                    "Seu parceiro não precisa usar o banheiro agora."
                },
            );
        }
        32 => colher(j, true),
        _ => {}
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::bolsa::{quantidade, receber, vazia};

    fn partida() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.comida = 0;
        j.f.bolsa = vazia();
        j.f.dia = 1;
        j
    }

    #[test]
    fn os_tres_cultivadores_compartilham_a_colheita() {
        let mut j = partida();
        colher(&mut j, true);
        assert_eq!(quantidade(&j.f, 38), 3);
        j.f.campanha = serde_json::from_str(r#"{"flags":[246]}"#).unwrap();
        colher(&mut j, false);
        assert_eq!(quantidade(&j.f, 39), 0);
        j.f.dia += 1;
        colher(&mut j, false);
        assert_eq!(j.autor, "Palmon");
        assert_eq!(quantidade(&j.f, 39), safra(&j.f));
        j.f.campanha = serde_json::from_str(r#"{"flags":[246,225]}"#).unwrap();
        assert!(j.f.campanha.recrutou(147));
        colher(&mut j, true);
        assert_eq!(quantidade(&j.f, 40), 0);
        j.f.dia += 1;
        colher(&mut j, true);
        assert_eq!(j.autor, "Vegiemon");
        let n = safra(&j.f);
        assert_eq!(quantidade(&j.f, 40), n);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        colher(&mut j, true);
        assert_eq!(quantidade(&j.f, 40), n);
    }

    #[test]
    fn pilha_cheia_ou_parcial_nao_consumem_o_dia() {
        for n in [3, 5] {
            let mut j = partida();
            j.f.campanha = serde_json::from_str(r#"{"flags":[246,225]}"#).unwrap();
            while safra(&j.f) != n {
                j.f.dia += 1
            }
            assert!(receber(&mut j.f, 40, 99 - n));
            let cabe = j.f.clone();
            assert!(receber(&mut j.f, 40, 1));
            colher(&mut j, true);
            assert_eq!(j.f.colheu, 0);
            assert_eq!(quantidade(&j.f, 40), 100 - n);
            assert!(receber(&mut j.f, 40, n - 1));
            colher(&mut j, true);
            assert_eq!(j.f.colheu, 0);
            j.f = cabe;
            j.tempo += 1.72;
            colher(&mut j, true);
            assert_eq!(j.f.colheu, j.f.dia);
            assert_eq!(quantidade(&j.f, 40), 99);
        }
    }

    #[test]
    fn sem_espaco_para_uma_nova_pilha() {
        let mut j = partida();
        j.f.campanha = serde_json::from_str(r#"{"flags":[246,225]}"#).unwrap();
        for i in 0..10 {
            assert!(receber(&mut j.f, i, 1))
        }
        colher(&mut j, true);
        assert_eq!(j.f.colheu, 0);
        assert_eq!(quantidade(&j.f, 40), 0);
        assert!(j.fala.contains("espaço"));
    }
}
