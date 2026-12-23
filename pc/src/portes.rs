//! O porte é uma classe da wiki, o peso é o valor inicial de criação no disco.
//! Os multiplicadores são uma escolha visual local, sem unidade física.
#[derive(Clone, Copy, Default)]
struct Porte {
    classe: &'static str,
    peso: u16,
    raio: u16,
    altura: u16,
}
fn obter(id: u32) -> Porte {
    static T: std::sync::OnceLock<[Porte; 180]> = std::sync::OnceLock::new();
    let lista = T.get_or_init(|| {
        let mut t = [Porte::default(); 180];
        for linha in include_str!("../recursos/dados/portes.tsv").lines().skip(1) {
            let s: Vec<_> = linha.split('\t').collect();
            let i: usize = s[0].parse().unwrap();
            t[i] = Porte {
                classe: s[3],
                peso: s[4].parse().unwrap(),
                raio: s[5].parse().unwrap(),
                altura: s[6].parse().unwrap(),
            };
        }
        t
    });
    lista.get(id as usize).copied().unwrap_or_default()
}
pub fn fator(id: u32) -> f32 {
    match obter(id).classe {
        "Small" => 0.85,
        "Large" => 1.15,
        _ => 1.,
    }
}
/// Dimensões de colisão originais, antes dos ajustes visuais de porte.
pub(crate) fn corpo_luta(id:u32)->(i32,i32){
    let p=obter(id);
    (i32::from(p.raio),i32::from(p.altura))
}
pub fn raio(id: u32) -> f32 {
    obter(id).raio.max(40) as f32 * 0.145 * fator(id)
}
pub fn legenda(id: u32) -> String {
    if id == 0 {
        return "Treinador de referência".into();
    }
    let p = obter(id);
    let classe = match p.classe {
        "Small" => "Pequeno",
        "Medium" => "Médio",
        "Large" => "Grande",
        _ => "Sem registro",
    };
    let peso = if p.peso > 0 {
        p.peso.to_string()
    } else {
        "—".into()
    };
    format!("Porte na wiki   {classe}     •     Peso base no jogo   {peso}")
}
