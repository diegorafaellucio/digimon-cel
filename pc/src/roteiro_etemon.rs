// MAYO04A/81 e 51, MAYO08A/8. Só o ingresso na cidade persiste entre visitas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CenaEtemon {
    Inscricao,
    Arvore,
    Vendedor,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum VisitaEtemon {
    #[default]
    Livre,
    Pendente(CenaEtemon, u8),
    Fala(CenaEtemon, u8),
    Duelo,
    Afastar,
}

impl Campanha {
    pub(crate) fn fala_etemon(&self) -> Option<(CenaEtemon, u8)> {
        if let VisitaEtemon::Fala(c, i) = self.etemon {
            Some((c, i))
        } else {
            None
        }
    }

    fn sair_etemon(&mut self) {
        use VisitaEtemon::*;
        if matches!(self.etemon, Fala(..) | Pendente(..)) {
            self.falas.clear();
        }
        self.etemon = Livre;
        self.etemon_partiu = false;
    }

    fn continuar_etemon(&mut self, exibindo: bool) {
        use VisitaEtemon::*;
        self.etemon = match (self.etemon, exibindo) {
            (Pendente(c, i), true) => Fala(c, i),
            (Fala(c, i), true) => Fala(c, i + 1),
            (Fala(CenaEtemon::Arvore, 6), false) => {
                // DG.SCN 35988..35994. O anúncio termina antes da flag. O segundo
                // inimigo de MAPHEAD só reaparece no próximo carregamento.
                self.marcar(242);
                self.etemon_partiu = true;
                Livre
            }
            (Fala(..) | Pendente(..), false) => Livre,
            (estado, _) => estado,
        };
    }

    fn vitoria_etemon(&mut self, e: &Encontro) -> Option<String> {
        if self.local != Some(3) || self.etemon != VisitaEtemon::Duelo {
            return None;
        }
        self.etemon = VisitaEtemon::Pendente(CenaEtemon::Arvore, 2);
        self.enfileirar(e, &[2, 3, 4, 5, 6]);
        Some("Etemon quer conversar.".into())
    }

    // Na derrota, sair da célula de disparo antes de permitir nova tentativa.
    pub(crate) fn retorno_etemon(&mut self) -> bool {
        if self.etemon != VisitaEtemon::Duelo {
            return false;
        }
        self.etemon = VisitaEtemon::Afastar;
        true
    }

    fn venda_etemon(&mut self, inicio: u8, fim: u8) {
        self.etemon = VisitaEtemon::Pendente(CenaEtemon::Vendedor, inicio);
        // 55222 seleciona o ator 8 e o comando seguinte de locutor
        // (55842 FD1B) só ocorre nas opções de pagamento.
        for i in inicio..=fim {
            let f = &dados().savana.venda[i as usize];
            self.falas
                .push_back((if i < 7 { 162 } else { f.ator }, f.texto.clone()));
        }
    }
}

// DG.SCN 55888..56060 reserva o preço antes de verificar o inventário e
// restitui os Bits para a pilha cheia. Publicar apenas a troca já concluída
// evita perder a pilha ou o pagamento ao cancelar o seletor no PC.
const BANANA_ETEMON: u8 = 109;

fn pagar_banana(f: &mut crate::jogo::Ficha) -> bool {
    let preco = dados().savana.preco;
    if f.dinheiro < preco || !crate::bolsa::receber(f, BANANA_ETEMON, 1) {
        return false;
    }
    f.dinheiro -= preco;
    true
}

pub(crate) fn terminar_banana(j: &mut crate::jogo::Jogo, pilha: Option<(u8, i32)>) -> bool {
    use crate::bolsa::{mudar, pode_descartar, quantidade};
    use crate::jogo::Modo;
    if j.modo != Modo::Bolsa || j.f.campanha.fala_etemon() != Some((CenaEtemon::Vendedor, 9)) {
        return false;
    }
    if let Some((id, n)) = pilha {
        if !(1..=99).contains(&n)
            || !pode_descartar(j, id)
            || j.f.ordem_itens.get(j.escolha) != Some(&id)
            || quantidade(&j.f, id) != n
            || quantidade(&j.f, BANANA_ETEMON) != 0
            || crate::bolsa::cabe_uma(&j.f, BANANA_ETEMON)
        {
            return false;
        }
        let mut tentativa = j.f.clone();
        if !mudar(&mut tentativa, id, -n) || !pagar_banana(&mut tentativa) {
            return false;
        }
        j.f = tentativa;
        j.f.campanha.venda_etemon(10, 10);
    }
    j.escolha = 0;
    if !crate::original::continuacao(j) {
        j.pc.origem_etemon = None;
        j.pc.cena_etemon = None;
        j.modo = Modo::Atlas;
    }
    true
}

fn avancar_etemon(j: &mut crate::jogo::Jogo, recusar: bool) -> bool {
    use CenaEtemon::*;
    let Some((cena, i)) = j.f.campanha.fala_etemon() else {
        return false;
    };
    match (cena, i) {
        (Arvore, 1) => {
            j.f.campanha.etemon = VisitaEtemon::Duelo;
            j.modo = crate::jogo::Modo::Atlas;
            j.desafiar(etemon(), 3);
            return true;
        }
        (Vendedor, 3) if j.f.dinheiro >= dados().savana.preco => j.f.campanha.venda_etemon(4, 7),
        (Vendedor, 7) => {
            let pagina = if recusar || j.f.dinheiro < dados().savana.preco {
                11
            } else if pagar_banana(&mut j.f) {
                10
            } else if crate::bolsa::quantidade(&j.f, BANANA_ETEMON) >= 99 {
                8
            } else {
                9
            };
            j.f.campanha.venda_etemon(pagina, pagina);
        }
        (Vendedor, 9) => {
            crate::bolsa::abrir(j, false);
            return true;
        }
        _ => {}
    }
    let tempo = j.pc.tempo_fala;
    let continua = crate::original::continuacao(j);
    if (cena, i) == (Arvore, 4) && continua {
        // O gesto #7 começa antes da fala 4 e atravessa a fala 5.
        j.pc.tempo_fala = tempo;
    }
    continua
}
