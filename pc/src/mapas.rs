//! Colisões planas e passagens do jogo de PC.
//!
//! Cada coordenada é o apoio dos pés em pixels lógicos da respectiva cena.
//! Os contornos já recuam das bordas dos barrancos e dos telhados projetados.
//! A consulta não depende da câmera, da iluminação nem da cor de um pixel.

pub const NOMES: [&str; 10] = [
    "Cidade Arquivo",
    "Casa de Jijimon",
    "Praça central",
    "Academia Verde",
    "Floresta Nativa",
    "Margem do lago",
    "Costa",
    "Clareira",
    "Desfiladeiro",
    "Passagem aberta",
];

pub const TAMANHOS: [(usize, usize); 10] = [
    (768, 640),
    (640, 384),
    (768, 640),
    (640, 768),
    (640, 768),
    (768, 640),
    (896, 512),
    (768, 640),
    (640, 768),
    (640, 768),
];

pub const INICIO: (f32, f32) = (415., 410.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saida {
    pub x: f32,
    pub y: f32,
    pub destino: usize,
    pub chegada: (f32, f32),
}

type Ponto = (f32, f32);

// O marcador e a posição de retorno ficam juntos na definição de cada ponta.
// As chegadas ficam 28 px para dentro, fora do raio de ativação automática.
const fn ligar(
    a: usize,
    porta_a: Ponto,
    volta_a: Ponto,
    b: usize,
    porta_b: Ponto,
    volta_b: Ponto,
) -> (Saida, Saida) {
    (
        Saida {
            x: porta_a.0,
            y: porta_a.1,
            destino: b,
            chegada: volta_b,
        },
        Saida {
            x: porta_b.0,
            y: porta_b.1,
            destino: a,
            chegada: volta_a,
        },
    )
}

const CASA: (Saida, Saida) = ligar(0, (398., 378.), (398., 406.), 1, (400., 354.), (400., 326.));
const PRACA: (Saida, Saida) = ligar(0, (432., 608.), (432., 580.), 2, (425., 38.), (425., 66.));
const ACADEMIA: (Saida, Saida) = ligar(0, (34., 475.), (62., 475.), 3, (606., 614.), (578., 614.));
const BOSQUE: (Saida, Saida) = ligar(2, (32., 207.), (60., 207.), 4, (608., 196.), (580., 196.));
const TRILHA: (Saida, Saida) = ligar(3, (423., 737.), (423., 709.), 4, (368., 40.), (368., 68.));
const MARGEM: (Saida, Saida) = ligar(4, (33., 699.), (55., 682.), 5, (200., 40.), (200., 68.));
const COSTA: (Saida, Saida) = ligar(5, (736., 348.), (708., 348.), 6, (32., 176.), (60., 176.));
const CLAREIRA: (Saida, Saida) = ligar(5, (388., 610.), (388., 582.), 7, (281., 40.), (281., 68.));
const ENCOSTA: (Saida, Saida) = ligar(6, (195., 482.), (195., 454.), 7, (734., 150.), (706., 150.));

const DESFILADEIRO: (Saida, Saida) =
    ligar(4, (444., 686.), (444., 658.), 8, (606., 193.), (578., 193.));

// O jogo resolve 8 para 9 depois do deslizamento. A volta não muda.
pub fn saidas(m: usize) -> &'static [Saida] {
    match m {
        0 => &[CASA.0, PRACA.0, ACADEMIA.0],
        1 => &[CASA.1],
        2 => &[PRACA.1, BOSQUE.0],
        3 => &[ACADEMIA.1, TRILHA.0],
        4 => &[BOSQUE.1, TRILHA.1, MARGEM.0, DESFILADEIRO.0],
        5 => &[MARGEM.1, COSTA.0, CLAREIRA.0],
        6 => &[COSTA.1, ENCOSTA.0],
        7 => &[CLAREIRA.1, ENCOSTA.1],
        8 | 9 => &[DESFILADEIRO.1],
        _ => &[],
    }
}

// Perímetros navegáveis. A sequência acompanha a silhueta vista de cima,
// inclusive os móveis da oficina e a fachada inclinada de cada construção.
type Vertice = (i16, i16);
#[rustfmt::skip]
const VALE: &[Vertice] = &[
    (18,472),(93,422),(134,399),(131,324),(144,266),(119,211),
    (101,160),(87,100),(126,96),(174,127),(239,150),(295,164),
    (365,153),(449,155),(509,139),(612,119),(622,126),(622,246),
    (567,280),(528,326),(506,370),(475,411),(416,455),(395,507),(377,631),
    (345,736),(194,744),(156,689),(126,602),(96,530),(17,492),
];

#[rustfmt::skip]
const LIMITES: [&[Vertice]; 10] = [
    // 0. Os três edifícios são contornados pela frente e pelo lado direito.
    &[
        (18,434),(165,434),(178,411),(190,398),(207,397),(211,389),
        (263,388),(266,400),(294,402),(317,416),(336,410),(331,387),
        (351,391),(371,391),(376,378),(425,370),(432,380),(451,379),
        (469,367),(477,343),(473,323),
        (457,256),(455,244),(361,229),(321,244),(252,234),(220,217),(235,203),(293,194),(322,188),(347,196),(417,202),(455,211),(475,220),(504,230),(570,242),(603,268),(647,291),(642,313),
        (634,349),(658,397),(627,462),(609,516),(598,583),(569,626),
        (165,626),(127,613),(85,579),(63,520),(22,502),
    ],
    // 1. A faixa inferior conduz à porta entre as duas bancadas.
    &[
        (82,165),(129,159),(142,172),(182,164),(199,150),(296,139),
        (328,138),(349,127),(407,124),(501,165),(511,212),(603,217),
        (609,351),(573,368),(103,368),(91,347),
    ],
    // 2. Lado norte aberto para a vila. O lado sul passa atrás dos dutos.
    &[
        (16,177),(135,173),(194,164),(253,131),(281,70),(332,22),
        (573,22),(600,59),(605,124),(658,146),(688,183),(748,220),
        (748,275),(698,280),(687,316),(695,377),(724,407),(696,441),
        (685,476),(663,502),(627,554),(554,601),(439,617),(385,614),
        (351,580),(316,575),(312,550),(265,550),(250,574),(238,577),
        (231,536),(191,500),(176,436),(182,395),(155,331),(102,296),
        (85,267),(63,234),(15,229),
    ],
    // 3. Entrada por trás da cerca. O intervalo entre os dois painéis é aberto.
    &[
        (22,198),(53,181),(141,134),(194,103),(216,104),(271,142),
        (351,174),(437,177),(468,171),(487,180),(533,168),(577,116),
        (620,98),(623,326),(600,360),(583,433),(583,484),(559,505),
        (498,514),(449,535),(443,603),(502,593),(574,577),(623,567),
        (623,643),(593,660),(539,691),(486,748),(226,752),(178,713),
        (149,674),(204,657),(271,646),(328,638),(322,529),(285,522),
        (207,535),(199,587),(101,589),(57,575),(34,548),(23,483),
        (81,470),(96,364),(85,310),(18,295),
    ],
    // 4. Corredor em volta da grelha da floresta e bifurcação sudoeste.
    &[
        (278,21),(422,20),(442,73),(433,119),(528,132),(619,145),
        (625,242),(565,254),(527,293),(508,321),(504,368),(477,410),
        (501,461),(542,484),(542,533),(499,567),(478,621),(466,691),
        (461,711),(431,711),
        (414,645),(345,634),(304,652),(245,645),(199,661),(144,613),
        (104,654),(52,718),(16,725),(16,638),(45,566),(96,500),
        (118,444),(127,410),(114,357),(103,318),(122,260),(141,227),
        (196,171),(237,124),(266,72),
    ],
    // 5. Barranco ocidental, mata a sudeste e trilha estreita atrás da cabine.
    &[
        (17,121),(92,100),(150,65),(174,19),(246,19),(276,67),
        (317,81),(402,72),(495,73),(546,99),(655,88),(675,164),
        (639,207),(658,261),(729,292),(753,316),(753,415),(660,441),
        (578,445),(521,471),(483,532),(476,624),(288,624),(247,597),
        (172,563),(126,552),(100,532),(101,437),(92,384),(74,346),
        (64,268),(40,238),(16,228),
    ],
    // 6. Reentrância na falésia e passagem entre a bateria e a colina.
    &[
        (15,143),(111,145),(187,155),(199,202),(246,233),(291,228),
        (341,192),(394,171),(458,198),(521,183),(507,151),(489,133),
        (534,110),(558,80),(527,25),(603,22),(660,44),(735,63),
        (776,97),(840,143),(863,168),(838,196),(801,237),(811,282),
        (878,349),(880,484),(738,487),(668,447),(593,438),(504,427),
        (442,416),(311,450),(263,495),(95,495),(66,454),(104,388),
        (89,329),(107,295),(80,248),(16,230),
    ],
    // 7. Boqueirão entre o depósito de cabos e a grande árvore seca.
    &[
        (230,20),(350,21),(374,63),(457,82),(514,69),(638,43),(706,52),
        (750,95),(750,168),(687,186),(642,201),(600,252),(609,333),
        (657,377),(734,418),(750,482),(750,546),(720,564),(662,563),
        (593,538),(532,550),(459,590),(349,567),(223,586),(148,572),
        (80,553),(15,550),(15,363),(85,346),(169,310),(216,284),
        (309,293),(350,252),(351,202),(323,155),(291,123),(258,103),
    ],
    // 8 e 9. A mesma encosta vista antes e depois de abrir a passagem.
    VALE,
    VALE,
];

// Objetos isolados dentro de cada perímetro. As placas deixam livre a área
// de interação na frente, mesmo nas quinas da moldura.
#[rustfmt::skip]
const OBSTACULOS: [&[&[Vertice]]; 10] = [
    &[],
    &[
        &[(101,256),(121,231),(176,223),(205,241),(211,328),(177,348),(112,346),(98,329)],
        &[(237,238),(325,234),(336,262),(333,350),(239,350)],
        &[(462,243),(558,228),(570,257),(563,346),(462,343)],
    ],
    &[],
    &[
        &[(495,386),(534,349),(630,337),(657,433),(597,459),(551,456),(520,437)],
        &[(65,583),(84,550),(118,546),(143,566),(141,605),(79,613)],
        &[(282,188),(356,182),(356,241),(282,246)],
        &[(173,320),(241,305),(247,366),(169,374)],
        &[(430,309),(506,326),(495,384),(424,371)],
        &[(201,447),(274,421),(286,480),(207,502)],
        &[(465,117),(522,101),(532,158),(473,174)],
    ],
    &[],
    &[
        &[(211,212),(247,171),(257,132),(326,118),(343,102),(411,111),
          (433,180),(460,226),(449,274),(387,290),(286,302),(235,288)],
    ],
    &[
        &[(449,311),(462,249),(505,202),(559,211),(607,262),(625,331),
          (597,398),(542,422),(475,402)],
    ],
    &[
        &[(280,329),(340,291),(399,299),(445,351),(422,411),
          (380,452),(342,453),(294,425)],
    ],
    &[&[(57,69),(283,69),(265,166),(237,189),(206,205),(169,223),(119,245),(70,242)]],
    &[],
];

// Sem divisão em segmentos horizontais. Compartilhar um vértice entre
// duas arestas conta como um cruzamento só, mesmo em coordenadas inteiras.
fn contem(poligono: &[Vertice], x: f32, y: f32) -> bool {
    let mut dentro = false;
    let mut a = poligono[poligono.len() - 1];
    for &b in poligono {
        let (ay, by) = (a.1 as f32, b.1 as f32);
        if (ay > y) != (by > y) {
            let intersecao = a.0 as f32 + (y - ay) * (b.0 - a.0) as f32 / (by - ay);
            if x < intersecao {
                dentro = !dentro;
            }
        }
        a = b;
    }
    dentro
}

pub fn livre(m: usize, x: f32, y: f32) -> bool {
    m < LIMITES.len()
        && x.is_finite()
        && y.is_finite()
        && contem(LIMITES[m], x, y)
        && !OBSTACULOS[m].iter().any(|ilha| contem(ilha, x, y))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::VecDeque;

    fn area(m: usize) -> usize {
        if m == 9 {
            8
        } else {
            m
        }
    }

    fn distancia(a: Ponto, b: Ponto) -> f32 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    #[test]
    fn todas_as_areas_formam_um_circuito_conectado_de_ida_e_volta() {
        let mut visitado = [false; NOMES.len()];
        let mut fila = VecDeque::from([0]);
        while let Some(m) = fila.pop_front() {
            if visitado[m] {
                continue;
            }
            visitado[m] = true;
            if m == 8 {
                assert_eq!(saidas(8), saidas(9));
                fila.push_back(9);
            }
            for s in saidas(m) {
                assert_ne!(s.destino, m);
                let reversa = saidas(s.destino)
                    .iter()
                    .find(|r| r.destino == area(m))
                    .expect("A saída exige uma ligação de volta");
                let destino = (reversa.x, reversa.y);
                assert!((24.0..=32.0).contains(&distancia(destino, s.chegada)));
                for r in saidas(s.destino) {
                    assert!(distancia((r.x, r.y), s.chegada) > 14.);
                }
                // O corredor da porta ao ponto de chegada é contínuo.
                for i in 0..=28 {
                    let t = i as f32 / 28.;
                    let x = s.chegada.0 + (destino.0 - s.chegada.0) * t;
                    let y = s.chegada.1 + (destino.1 - s.chegada.1) * t;
                    assert!(
                        livre(s.destino, x, y),
                        "Corredor {} em ({x},{y})",
                        s.destino
                    );
                }
                fila.push_back(s.destino);
            }
        }
        assert!(visitado.into_iter().all(|x| x));
    }

    #[test]
    fn todos_os_acessos_e_personagens_estao_no_mesmo_piso() {
        #[rustfmt::skip]
        let alvos: [&[Ponto]; 10] = [
            &[INICIO, (321.,452.)],
            &[(336.,192.)],
            &[(367.,287.)],
            &[(320.,254.),(464.,391.),(205.,387.),(240.,508.),(500.,185.),(115.,178.)],
            &[(309.,201.),(162.,395.),(441.,478.),(545.,214.)],
            &[(548.,278.),(344.,340.)],
            &[(306.,262.),(609.,213.)],
            &[(404.,249.),(461.,458.)],
            &[(238.,263.),(188.,225.)],
            &[(238.,263.),(188.,225.),(130.,124.)],
        ];
        // Busca em largura com vizinhos ortogonais, sem atalhos nas diagonais.
        // Os discos das saídas são evitados na busca. Assim é possível chegar
        // a cada área de interação sem ser transportado no meio do caminho.
        for (m, &(w, h)) in TAMANHOS.iter().enumerate() {
            let (nx, ny) = (w / 4, h / 4);
            let mut visto = vec![false; nx * ny];
            let inicio = saidas(m)[0];
            let pt = saidas(inicio.destino)
                .iter()
                .find(|r| r.destino == area(m))
                .unwrap()
                .chegada;
            let mut fila = VecDeque::from([(pt.0 as usize / 4, pt.1 as usize / 4)]);
            while let Some((i, j)) = fila.pop_front() {
                if i >= nx || j >= ny || visto[i + j * nx] {
                    continue;
                }
                let p = ((i * 4) as f32, (j * 4) as f32);
                if !livre(m, p.0, p.1) || saidas(m).iter().any(|s| distancia((s.x, s.y), p) <= 14.)
                {
                    continue;
                }
                visto[i + j * nx] = true;
                fila.extend([(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)]);
            }
            let alcançado = |p: Ponto, r: f32| {
                assert!(livre(m, p.0, p.1), "Alvo bloqueado em {}: {p:?}", NOMES[m]);
                assert!(
                    visto.iter().enumerate().any(|(k, &ok)| {
                        let q = (((k % nx) * 4) as f32, ((k / nx) * 4) as f32);
                        ok && distancia(p, q) <= r
                    }),
                    "Sem acesso em {}: {p:?}",
                    NOMES[m]
                );
            };
            for &p in alvos[m] {
                alcançado(p, 4.);
            }
            for s in saidas(m) {
                alcançado((s.x, s.y), 20.);
                let volta = saidas(s.destino)
                    .iter()
                    .find(|r| r.destino == area(m))
                    .unwrap();
                alcançado(volta.chegada, 4.);
            }
        }
    }

    #[test]
    fn abrir_a_passagem_preserva_o_piso_que_ja_era_livre() {
        assert!(!livre(8, 130., 124.));
        assert!(livre(9, 130., 124.));
        for y in (0..768).step_by(4) {
            for x in (0..640).step_by(4) {
                let (x, y) = (x as f32, y as f32);
                assert!(!livre(8, x, y) || livre(9, x, y));
            }
        }
    }

    #[test]
    fn telhados_paredes_moveis_e_agua_ficam_fora_do_piso() {
        #[rustfmt::skip]
        let bloqueados = [
            (0,379,192),(0,388,191),(0,379,251),(0,433,265),
            (0,219,323),(0,67,304),(0,607,141),(0,358,384),(0,445,376),
            (1,150,319),(1,288,285),(1,520,306),(1,600,162),
            (2,78,287),(2,725,452),(2,297,566),
            (3,322,222),(3,464,358),(3,244,464),(3,224,600),
            (4,72,155),(4,591,380),(5,41,422),(5,352,191),(5,336,268),
            (6,866,246),(6,544,327),(7,363,431),(7,164,231),
            (8,132,160),(8,534,372),(9,308,116),(9,525,461),
        ];
        for (m, x, y) in bloqueados {
            assert!(!livre(m, x as f32, y as f32), "Colisão ausente {m} {x} {y}");
        }
        for (i, (w, h)) in TAMANHOS.into_iter().enumerate() {
            for (x, y) in [
                (0., 0.),
                (w as f32, h as f32),
                (f32::NAN, 34.),
                (75., f32::INFINITY),
            ] {
                assert!(!livre(i, x, y));
            }
        }
        assert!(!livre(NOMES.len(), 0., 0.));
        assert!(saidas(NOMES.len()).is_empty());
    }
}
