//! Roteiro do --teste. As ações passam pela mesma entrada do jogo de PC.
//! A busca lê as colisões, mas quem move o treinador é Jogo::atualizar.
use crate::{
    janela::{Teclas, BAIXO, CIMA, CORRER, DIR, ESQ, GUIA, MENU, OK, VOLTAR},
    jogo::{dist, habitantes, Ficha, Jogo, Modo, TREINO},
    mapas::{livre, saidas, NOMES, TAMANHOS},
    paisagem::Mundo,
    som::Som,
};
use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

type P = (f32, f32);

// Correndo a 110 px/s por dois quadros de 1/44 s, os deslocamentos
// ortogonais são exatos em f32, inclusive com a escala vertical de 0,8.
const DT: f32 = 1. / 44.;

fn caminho(m: usize, origem: P, alvo: P, automatica: bool, obs: &[(u32, P)]) -> Vec<u32> {
    let (w, h) = TAMANHOS[m];
    let nx = w / 5 + 3;
    let ny = h / 4 + 3;
    let col = origem.0 as usize / 5 + 1;
    let lin = origem.1 as usize / 4 + 1;
    let inicio = lin * nx + col;
    let ponto = |i: usize| {
        (
            origem.0 + ((i % nx) as f32 - col as f32) * 5.,
            origem.1 + ((i / nx) as f32 - lin as f32) * 4.,
        )
    };
    let mut fila = VecDeque::from([inicio]);
    let mut antes = vec![None; nx * ny];
    antes[inicio] = Some((inicio, 0));
    while let Some(mut i) = fila.pop_front() {
        let p = ponto(i);
        let ok = if let Some((id, _)) = obs.iter().find(|a| a.1 == alvo) {
            crate::colisao::distancia(p, alvo) <= crate::colisao::separacao(0, *id) + 10.
        } else {
            dist(p, alvo) <= if automatica { 10. } else { 23. }
        };
        if ok {
            let mut teclas = Vec::new();
            while i != inicio {
                let (pai, k) = antes[i].unwrap();
                teclas.extend([k | CORRER; 2]);
                i = pai;
            }
            teclas.reverse();
            return teclas;
        }
        for (j, k) in [(i - 1, ESQ), (i + 1, DIR), (i - nx, CIMA), (i + nx, BAIXO)] {
            if antes[j].is_some() {
                continue;
            }
            let q = ponto(j);
            if !livre(m, q.0, q.1)
                || obs.iter().any(|&(id, p)| {
                    crate::colisao::distancia(q, p) < crate::colisao::separacao(0, id) + 1.0
                })
            {
                continue;
            }
            // Evita passar raspando nas quinas e acionar outra porta sem querer.
            if [(2., 0.), (-2., 0.), (0., 2.), (0., -2.)]
                .iter()
                .any(|&(x, y)| !livre(m, q.0 + x, q.1 + y))
            {
                continue;
            }
            if saidas(m).iter().any(|s| {
                let porta = (s.x, s.y);
                (!automatica || porta != alvo) && dist(porta, q) < 17.
            }) {
                continue;
            }
            antes[j] = Some((i, k));
            fila.push_back(j);
        }
    }
    panic!("{} sem rota de {origem:?} a {alvo:?}", NOMES[m])
}

struct Roteiro<'a> {
    j: Jogo,
    mundo: &'a Mundo,
    som: Som,
    anterior: u32,
    quadros: usize,
    entrou: [bool; NOMES.len()],
}

impl Roteiro<'_> {
    fn quadro(&mut self, k: u32) {
        let teclas = Teclas {
            pressionadas: k,
            novas: k & !self.anterior,
            ..Default::default()
        };
        self.anterior = k;
        self.j.atualizar(teclas, DT, &mut self.som, self.mundo);
        self.quadros += 1;
        let m = self.j.f.m;
        for p in [self.j.f.pos, self.j.seg] {
            assert!(
                livre(m, p.0, p.1),
                "Personagem fora do piso em {} {p:?}",
                NOMES[m]
            );
        }
        if self.j.modo == Modo::Campo {
            self.entrou[m] = true
        }
    }

    fn tecla(&mut self, k: u32) {
        self.quadro(k);
        self.quadro(0);
    }

    fn esperar(&mut self, destino: usize) {
        assert_eq!(
            self.j.viagem.as_ref().map(|v| v.d),
            Some(destino),
            "Transição incorreta"
        );
        for _ in 0..100 {
            if self.j.viagem.is_none() && self.j.trava <= 0. {
                break;
            }
            self.quadro(0)
        }
        assert!(self.j.viagem.is_none() && self.j.trava <= 0.);
        assert_eq!(self.j.modo, Modo::Campo);
        assert_eq!(self.j.f.m, destino);
        let mapa = self.mundo.obter(destino).expect("Mapa não carregado");
        assert_eq!(
            (mapa.w, mapa.h),
            (TAMANHOS[destino].0 * 4, TAMANHOS[destino].1 * 4)
        );
    }

    fn ir(&mut self, alvo: P, automatica: bool) {
        assert_eq!(self.j.modo, Modo::Campo);
        let m = self.j.f.m;
        for k in caminho(m, self.j.f.pos, alvo, automatica, &self.j.visiveis()) {
            self.quadro(k);
            if self.j.viagem.is_some() {
                break;
            }
        }
        self.quadro(0);
        assert_eq!(
            self.j.viagem.is_some(),
            automatica,
            "Porta inesperada em {}",
            NOMES[m]
        );
        assert!(
            dist(self.j.f.pos, alvo) <= 23.1 || self.j.alvo().is_some_and(|(_, p)| p == alvo),
            "Desvio em {} até {alvo:?} em {:?}",
            NOMES[m],
            self.j.f.pos
        );
    }

    fn usar(&mut self, p: P, k: usize) {
        self.ir(p, false);
        assert_eq!(self.j.alvo().map(|a| a.0), Some(k), "Interação em {p:?}");
        self.tecla(OK);
    }

    fn passar(&mut self, m: usize, automatica: bool) {
        let (i, e) = saidas(self.j.f.m)
            .iter()
            .enumerate()
            .find(|(_, s)| self.j.f.destino(s.destino) == m)
            .unwrap();
        if automatica {
            self.ir((e.x, e.y), true)
        } else {
            self.usar((e.x, e.y), 10 + i)
        }
        self.esperar(m);
        assert_eq!(self.j.f.pos, e.chegada);
    }

    fn conversar(&mut self, autor: &str) {
        self.usar(habitantes(self.j.f.m)[0].1, 0);
        assert_eq!(self.j.modo, Modo::Conversa);
        assert_eq!(self.j.autor, autor);
        assert!(!self.j.fala.is_empty());
        self.tecla(OK);
        assert_eq!(self.j.modo, Modo::Campo);
    }

    fn menu(&mut self, i: usize) {
        self.tecla(MENU);
        assert_eq!(self.j.modo, Modo::Menu);
        for _ in 0..i {
            self.tecla(BAIXO)
        }
        assert_eq!(self.j.escolha, i);
        self.tecla(OK);
    }

    fn vencer(&mut self) {
        let (i, &(_, p)) = habitantes(4)
            .iter()
            .enumerate()
            .find(|(_, h)| h.0 == 34)
            .unwrap();
        let f = self.j.f.clone();
        self.usar(p, i);
        assert_eq!(self.j.modo, Modo::Batalha);
        assert_eq!(self.j.luta.as_ref().unwrap().ativo().id, 34);
        let mut atacou = false;
        for _ in 0..12000 {
            let Some(l) = self.j.luta.as_ref() else { break };
            if l.fase == 1 {
                atacou = true
            }
            self.quadro(0)
        }
        assert!(atacou, "Sem ataque autônomo");
        assert_eq!(self.j.modo, Modo::Campo);
        assert!(self.j.luta.is_none() && self.j.viagem.is_none());
        assert_eq!(self.j.f.missao, 3);
        assert_ne!(self.j.f.feitos[4] & (1 << i), 0);
        assert!(self.j.f.pv > 0 && self.j.f.pm < f.pm);
        assert_eq!(self.j.f.xp, f.xp + 32);
        assert_eq!(self.j.f.dinheiro, f.dinheiro + 100);
        assert_eq!(self.j.f.comida, f.comida + 1);
    }

    fn salvar_e_retomar(&mut self, dir: &Path) {
        let arquivo = self.j.arquivo.clone();
        self.menu(7);
        let previa = Ficha::ler(&arquivo).expect("Falha no salvamento");
        assert_eq!(
            serde_json::to_vec(&previa).unwrap(),
            serde_json::to_vec(&self.j.f).unwrap()
        );
        self.tecla(VOLTAR);
        self.menu(9);
        assert_eq!(self.j.modo, Modo::Titulo);
        let salvo = Ficha::ler(&arquivo).unwrap();
        assert_eq!(
            serde_json::to_vec(&salvo).unwrap(),
            serde_json::to_vec(&self.j.f).unwrap()
        );
        let copia =
            Ficha::ler(&arquivo.with_extension("bak")).expect("Cópia de segurança inválida");
        assert_eq!(
            serde_json::to_vec(&copia).unwrap(),
            serde_json::to_vec(&previa).unwrap()
        );

        // Uma instância nova precisa detectar e carregar o arquivo sozinha.
        self.j = Jogo::novo(dir, arquivo);
        assert!(self.j.salvo);
        assert_eq!(self.j.escolha, 1);
        self.tecla(CIMA);
        self.tecla(OK);
        assert_eq!(self.j.modo, Modo::Confirma);
        self.tecla(VOLTAR);
        assert_eq!(self.j.modo, Modo::Titulo);
        assert_eq!(self.j.escolha, 1);
        self.tecla(OK);
        assert_eq!(
            serde_json::to_vec(&self.j.f).unwrap(),
            serde_json::to_vec(&salvo).unwrap()
        );
        self.esperar(salvo.m);
    }
}

// A pasta deve ser inédita. Só removemos os três arquivos gerados no teste.
struct Temporario(PathBuf);
impl Drop for Temporario {
    fn drop(&mut self) {
        for ext in ["json", "bak", "novo"] {
            let _ = fs::remove_file(self.0.with_extension(ext));
        }
        let _ = fs::remove_dir(self.0.parent().unwrap());
    }
}

#[cfg(test)]
#[test]
fn retorno_a_exploracao_e_recuperacao_do_backup() {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let pasta = std::env::temp_dir().join(format!("digimon-volta-{}-{t}", std::process::id()));
    fs::create_dir(&pasta).unwrap();
    let tmp = Temporario(pasta.join("jogo.json"));
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let ilha = crate::ilha::Ilha::nova(&dir);
    let selva = ilha.por_codigo("TROP01").unwrap();
    let mut j = Jogo::novo(&dir, tmp.0.clone());
    j.iniciar(false);
    j.f.exploracao = Some((selva.id, selva.inicio()));
    j.salvar();
    j.f.exploracao = None;
    j.salvar();
    fs::write(&tmp.0, b"{").unwrap();
    let mut retorno = Jogo::novo(&dir, tmp.0.clone());
    assert!(retorno.salvo);
    retorno.iniciar(true);
    assert!(retorno.popup.contains("recuperado"));
    assert_eq!(retorno.f.exploracao, Some((selva.id, selva.inicio())));
    retorno.salvar();
    assert!(Ficha::ler(&tmp.0.with_extension("bak")).is_some());
    assert_eq!(Ficha::ler(&tmp.0).unwrap().exploracao, retorno.f.exploracao);
    retorno.explorando = Some(selva.id);
    retorno.modo = Modo::Atlas;
    assert_eq!(retorno.faixa(), 2);
    retorno.f.minutos = 1439.95;
    retorno.f.derrotou.push((109, 3));
    retorno.f.feitos[4] = 1;
    retorno.relogio(0.05);
    assert!(retorno.f.derrotou.is_empty() && retorno.f.feitos[4] == 0);
    assert_eq!(retorno.f.dia, 2);
}

pub fn validar(dir: &Path, mundo: &Mundo) {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let pasta = std::env::temp_dir().join(format!("digimon-pc-{}-{t}", std::process::id()));
    fs::create_dir(&pasta).expect("Pasta temporária para testar salvamentos");
    let temp = Temporario(pasta.join("jogo.json"));
    let mut r = Roteiro {
        j: Jogo::novo(dir, temp.0.clone()),
        mundo,
        som: Som::silencioso(),
        anterior: 0,
        quadros: 0,
        entrou: [false; NOMES.len()],
    };
    assert_eq!(r.j.modo, Modo::Titulo);
    assert!(!r.j.salvo);
    r.tecla(OK);
    assert_eq!(r.j.modo, Modo::Inicio);
    for _ in 0..3 {
        r.tecla(OK)
    }
    assert_eq!(r.j.f.amigo, 3);
    r.esperar(0);
    assert_eq!(r.j.f.missao, 0);
    r.tecla(GUIA);
    assert_eq!(r.j.modo, Modo::Guia);
    r.tecla(VOLTAR);
    r.passar(1, true);
    r.conversar("Jijimon");
    assert_eq!(r.j.f.missao, 1);
    r.passar(0, false);
    let comida = r.j.f.comida;
    r.conversar("Palmon");
    r.conversar("Palmon");
    assert_eq!(r.j.f.comida, comida + 3);
    r.usar(crate::portas::VILA[0].0, 30);
    assert_eq!(r.j.modo, Modo::Banco);
    r.tecla(VOLTAR);
    r.usar(crate::portas::VILA[1].0, 31);
    assert_eq!(r.j.autor, "Banheiro");
    r.tecla(OK);
    r.usar(crate::portas::VILA[2].0, 32);
    assert_eq!(r.j.autor, "Horta de carne");
    assert_eq!(r.j.f.comida, comida + 3);
    r.tecla(OK);
    r.passar(3, true);
    for (i, &(p, _)) in TREINO.iter().enumerate() {
        r.usar(p, 20 + i);
        assert_eq!(r.j.f.treino[i], 1);
    }
    assert_eq!(r.j.f.missao, 2);
    r.menu(1);
    assert_eq!(r.j.f.comida, comida + 2);
    r.tecla(VOLTAR);
    r.salvar_e_retomar(dir);

    // Verifica a recusa antes da batalha e o corredor ao liberar as pedras.
    r.passar(4, false);
    r.passar(8, true);
    r.conversar("Drimogemon");
    assert_eq!(r.j.f.missao, 2);
    assert!(!livre(8, 130., 124.));
    r.passar(4, false);
    r.vencer();
    r.passar(8, false);
    r.usar((188., 225.), 0);
    r.esperar(9);
    assert_eq!(r.j.f.missao, 4);
    r.ir((130., 124.), false);
    r.salvar_e_retomar(dir);
    r.passar(4, true);
    r.passar(9, false);
    r.conversar("Drimogemon");

    // Testa os acessos laterais e volta à vila pela praça.
    for m in [4, 5, 6, 7, 5, 4, 2, 0, 1] {
        r.passar(m, false);
    }
    let (xp, bits) = (r.j.f.xp, r.j.f.dinheiro);
    r.conversar("Jijimon");
    assert_eq!(r.j.f.missao, 5);
    r.conversar("Jijimon");
    assert_eq!((r.j.f.xp, r.j.f.dinheiro), (xp + 80, bits + 500));
    r.salvar_e_retomar(dir);
    assert!(r.entrou.iter().all(|&v| v));
    println!("Missão de Jijimon concluída em {} quadros, {} cenários, seis treinos, vitória e três retomadas.",r.quadros,r.entrou.len());
}
