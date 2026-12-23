//! Personagens locais do passeio. Os encontros são independentes da aventura.
use std::path::Path;

#[derive(Clone, Copy, Debug)]
pub struct Npc {
    pub id: u32,
    pub p: (f32, f32),
    pub ang: f32,
    pub combate: bool,
    pub pv: i32,
    pub bits: i32,
}
// Os saves antigos guardavam apenas a espécie e removiam todos os iguais.
// A área já é armazenada à parte. Dentro dela, use também o ponto de origem.
pub fn encontro(id: u32, (x, y): (f32, f32)) -> u32 {
    0x8000_0000 | id | ((x as u32) << 8) | ((y as u32) << 19)
}
impl Npc {
    pub fn disponivel(&self, area: usize, derrotou: &[(usize, u32)]) -> bool {
        !self.combate
            || (!derrotou.contains(&(area, self.id))
                && !derrotou.contains(&(area, encontro(self.id, self.p))))
    }
}

pub struct Elenco {
    por_area: Vec<Vec<(u8, Npc)>>,
}
impl Elenco {
    pub fn novo(dir: &Path) -> Self {
        let mut por_area = vec![vec![]; 257];
        // Tabela numérica gerada por exportar-elenco.py. Uma linha por NPC,
        // sem depender de bibliotecas ou de scripts em tempo de execução.
        let texto = std::fs::read_to_string(dir.join("ilha/npcs.json")).unwrap_or_default();
        for linha in texto.lines() {
            if let Some((area, periodo, npc)) = registro(linha) {
                if let Some(lista) = por_area.get_mut(area) {
                    lista.push((periodo, npc));
                }
            }
        }
        Self { por_area }
    }

    /// Hora local inteira, mesmo relógio usado pelo ciclo dia/noite dos mapas.
    pub fn em(&self, id_area: usize, hora: u32) -> Vec<Npc> {
        let turno = if (7..19).contains(&(hora % 24)) { 1 } else { 2 };
        self.por_area
            .get(id_area)
            .into_iter()
            .flatten()
            .filter_map(|&(periodo, npc)| (periodo & turno != 0).then_some(npc))
            .collect()
    }
}

fn registro(linha: &str) -> Option<(usize, u8, Npc)> {
    let mut campos = linha
        .trim()
        .trim_end_matches(',')
        .strip_prefix('[')?
        .strip_suffix(']')?
        .split(',')
        .map(str::trim);
    let area = campos.next()?.parse().ok()?;
    let periodo = campos.next()?.parse().ok()?;
    let id = campos.next()?.parse().ok()?;
    let x: f32 = campos.next()?.parse().ok()?;
    let y: f32 = campos.next()?.parse().ok()?;
    let ang: f32 = campos.next()?.parse().ok()?;
    let combate = campos.next()?.parse().ok()?;
    let pv = campos.next()?.parse().ok()?;
    let bits = campos.next()?.parse().ok()?;
    if !(1..=3).contains(&periodo)
        || !(1..=179).contains(&id)
        || !(0.0..1280.).contains(&x)
        || !(0.0..1024.).contains(&y)
        || !ang.is_finite()
        || pv <= 0
        || bits < 0
        || campos.next().is_some()
    {
        return None;
    }
    Some((
        area,
        periodo,
        Npc {
            id,
            p: (x, y),
            ang,
            combate,
            pv,
            bits,
        },
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ilha::Ilha;
    use crate::paisagem::Mundo;
    #[test]
    fn mesma_especie_em_pontos_diferentes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let dupla = Elenco::novo(&dir).em(109, 21);
        assert_eq!(dupla.len(), 2);
        let vitorias = [(109, encontro(dupla[0].id, dupla[0].p))];
        assert!(!dupla[0].disponivel(109, &vitorias));
        assert!(dupla[1].disponivel(109, &vitorias));
        assert!(dupla[0].disponivel(110, &vitorias));
        assert!(!dupla[0].disponivel(109, &[(109, dupla[0].id)]));
    }
    #[test]
    fn turnos_locais_atc() {
        let dir = Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos");
        let e = Elenco::novo(&dir);
        let ilha = Ilha::nova(&dir);
        assert!(e
            .em(109, 7)
            .iter()
            .any(|x| x.id == 3 && x.combate && x.pv == 400));
        assert!(e.em(109, 19).iter().all(|x| x.id == 74 && x.combate));
        assert!(e.em(218, 12).iter().any(|x| x.id == 117 && !x.combate));
        assert!(e.em(204, 12).iter().all(|x| !x.combate));
        assert!(e.em(2048, 12).is_empty());
        for m in ilha.areas() {
            for hora in [0, 7, 18, 19] {
                let lista = e.em(m.id, hora);
                for (i, x) in lista.iter().enumerate() {
                    let (u, v) = x.p;
                    assert!(m.livre(u, v), "{} {} {} {}", m.codigo, x.id, u, v);
                    assert!(dir.join(format!("atores/{}.atc", x.id)).is_file());
                    for y in &lista[..i] {
                        assert!((y.p.0 - u).hypot(y.p.1 - v) >= 34.99);
                    }
                }
            }
        }
    }
    #[test]
    #[cfg_attr(debug_assertions, ignore)]
    fn acessiveis() {
        let dir = Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos");
        let e = Elenco::novo(&dir);
        let ilha = Ilha::nova(&dir);
        let mundo = Mundo::novo(&dir);
        let especiais = [204, 218, 180, 112, 109, 0, 1, 2, 110, 111];
        let mut total = 0;
        let mut areas = 0;
        for m in ilha.areas() {
            let mut lista = e.em(m.id, 8);
            for x in e.em(m.id, 21) {
                if !lista.iter().any(|q| q.p == x.p && q.id == x.id) {
                    lista.push(x);
                }
            }
            if lista.is_empty() {
                continue;
            }
            areas += 1;
            let w = m.largura;
            let mut piso = vec![false; w * m.altura];
            for (j, b) in piso.iter_mut().enumerate() {
                *b = m.livre((j % w) as f32 + 0.5, (j / w) as f32 + 0.5);
            }
            let indice = |(x, y): (f32, f32)| y as usize * w + x as usize;
            let inicio = indice(m.inicio());
            let mut fila = vec![inicio];
            piso[inicio] = false;
            let mut i = 0;
            while i < fila.len() {
                let j = fila[i];
                for k in [j - 1, j + 1, j - w, j + w] {
                    if piso[k] {
                        fila.push(k);
                        piso[k] = false;
                    }
                }
                i += 1;
            }
            for x in &lista {
                total += 1;
                assert!(fila.contains(&indice(x.p)), "acesso {} {}", m.codigo, x.id);
                if let Some(k) = especiais.iter().position(|&n| m.id == n) {
                    mundo.aguardar(k);
                    let s = mundo.obter(k).unwrap();
                    let (u, v) = x.p;
                    let z = [0., 8., 18., 28., 38.]
                        .map(|off| s.altura[((v - off) * 4.) as usize * s.w + (u * 4.) as usize]);
                    assert!(
                        z[2] <= 30 || z[1] <= 15,
                        "oclusão {} {} {:?} {:?}",
                        m.codigo,
                        x.id,
                        x.p,
                        z
                    );
                }
            }
        }
        println!("{total} variantes acessíveis em {areas} áreas");
        assert!(areas >= 100 && total >= 350);
    }
}
