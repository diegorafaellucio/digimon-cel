//! Fluxo da edição americana. O estado do cartão é guardado em arquivos do PC.
use crate::{
    atores::Atores,
    interface::retrato,
    janela::*,
    jogo::{Ficha, Jogo, Modo},
    paisagem::{Camera, Mundo},
    som::Som,
    tela::*,
};
use std::path::PathBuf;
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Pagina {
    #[default]
    Fora,
    PressStart,
    Principal,
    Cartao,
    Arquivos,
    Confirmar,
    SemCartao,
    Competicao,
    Perguntas,
    Nome,
    Cena,
    Grade,
    Digimon,
    Jogador,
    Treino,
    Sessao,
    SobreTreino,
    Dormir,
    Bonus,
}
use Pagina::*;
#[path = "ginasio.rs"]
pub(crate) mod ginasio;
#[derive(Default)]
pub struct Fluxo {
    pub tela: Pagina,
    pub(crate) berco: Option<crate::berco::Berco>,
    pub(crate) refeicao: Option<crate::refeicao::Refeicao>,
    pub(crate) ciclo_protegido: bool,
    pub bonus: crate::bonus::Bonus,
    ginasio: Option<ginasio::Sessao>,
    pub feira: crate::feira::Etapa,
    pub consulta: crate::clinica::Consulta,
    pub maquina: Option<crate::maquina::Maquina>,
    pub tesouros: crate::campanha::tesouros::Etapa,
    pub comercio: crate::campanha::comercio::Etapa,
    pub album: Option<usize>,
    pub tunel: crate::campanha::EventoTunel,
    pub obra: crate::campanha::CenaObra,
    pub cena_canion: Option<crate::campanha::MovimentoCanion>,
    pub retomada_canion: Option<(usize,(f32,f32),Option<(f32,f32)>)>,
    pub koda: Option<crate::campanha::PassoKoda>,
    pub recuar_bosque: bool,
    pub besouro: Option<crate::campanha::MovimentoBesouro>,
    pub meramon: Option<(u8,f32)> ,
    pub fabrica: crate::campanha::EventoFabrica,
    pub canion: crate::campanha::EventoCanion,
    pub bosque: crate::campanha::EventoBosque,
    pub inverno: crate::campanha::EventoGelo,
    pub saida_mojyamon: Option<f32>,
    pub cena_frigimon: Option<crate::campanha::MovimentoFrigimon>,
    pub origem_frigimon: Option<((f32,f32),(f32,f32))>,
    pub angemon: Option<crate::campanha::MovimentoAngemon>,
    pub lago: crate::campanha::EventoLago,
    pub pantano: crate::campanha::EventoPantano,
    pub brinquedo: crate::campanha::EventoBrinquedo,
    pub fantasia: Option<crate::campanha::CenaFantasia>,
    pub waru: Option<crate::campanha::CenaWaru>,
    pub pequena_waru: bool,
    pub tinmon: Option<crate::campanha::CenaTinmon>,
    pub mansao: crate::campanha::EventoMansao,
    pub cena_skullgreymon: Option<crate::campanha::MovimentoSkullGreymon>,
    pub origem_skullgreymon: Option<((f32,f32),(f32,f32))>,
    pub nanimon: Option<crate::campanha::VisitaNanimon>,
    pub cena_monte: Option<crate::campanha::MovimentoMonte>,
    pub origem_monte: Option<((f32,f32),(f32,f32))>,
    pub cena_desfecho: Option<crate::campanha::MovimentoDesfecho>,
    pub origem_desfecho: Option<((f32,f32),(f32,f32))>,
    pub filme: Option<crate::campanha::Filme>,
    pub gravou_final: bool,
    pub(crate) final_temporario: Option<Box<Ficha>>,
    pub tempo_fala: f32,
    pub tempo_ogro: f32,
    pub cena_fabrica: Option<crate::campanha::MovimentoFabrica>,
    pub cena_ninjamon: Option<crate::campanha::MovimentoNinjamon>,
    pub origem_ninjamon: Option<((f32,f32),(f32,f32))>,
    pub gesto_ninjamon: f32,
    pub cena_leomon: Option<crate::campanha::MovimentoLeomon>,
    pub origem_leomon: Option<((f32,f32),(f32,f32))>,
    pub leomon_reencontro: bool,
    pub tema_leomon: bool,
    pub cena_kokatorimon: Option<crate::campanha::MovimentoKokatorimon>,
    pub origem_kokatorimon: Option<((f32, f32), (f32, f32))>,
    pub passo_kokatorimon: bool,
    pub passo_raro: Option<u8>,
    pub cena_garurumon: Option<crate::campanha::MovimentoGarurumon>,
    pub cena_raro: Option<crate::campanha::MovimentoRaro>,
    pub origem_raro: Option<((f32, f32), (f32, f32))>,
    pub cena_vegiemon: Option<crate::campanha::MovimentoVegiemon>,
    pub origem_vegiemon: Option<((f32, f32), (f32, f32))>,
    pub origem_garurumon: Option<((f32,f32),(f32,f32))>,
    pub cena_vademon: Option<crate::campanha::MovimentoVademon>,
    pub origem_vademon: Option<((f32,f32),(f32,f32))>,
    pub cena_etemon: Option<crate::campanha::MovimentoEtemon>,
    pub origem_etemon: Option<((f32,f32),(f32,f32))>,
    pub tempo_fabrica: f32,
    pub balcao: Option<crate::campanha::balcao::Turno>,
    pub pesca: Option<crate::pesca::Pesca>,
    pub curling: Option<crate::campanha::curling::Evento>,
    pub pedido: Option<crate::campanha::restaurante::Pedido>,
    pub vitrola: Option<crate::campanha::vitrola::Vitrola>,
    pub copa: Option<crate::campanha::torneio::Sessao>,
    pub voo: Option<crate::campanha::expresso::Pedido>,
    pub leito: bool,
    pub resposta: Option<(usize, crate::elenco::Npc)>,
    duelo_apos_fala: Option<(usize, crate::elenco::Npc)>,
    pub ativo: bool,
    acao: usize,
    cartao: usize,
    slot: usize,
    letras: String,
    segundo: bool,
    amigo: u32,
    pub linha: usize,
    pub aba: usize,
    pub posto: usize,
    pub(crate) higiene: Option<crate::higiene::Higiene>,
    pub raiz: PathBuf,
    sem_cartao: bool,
    pub posicao: Option<(usize, (f32, f32))>,
    ultima_checagem: Option<(u32, u32, u32)>,
    aviso_medalhas: u16,
    pub exibicao: f32,
}
impl Fluxo {
    pub fn iniciar(j: &mut Jogo) {
        j.pc = Self {
            ativo: true,
            tela: PressStart,
            raiz: j
                .arquivo
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .to_path_buf(),
            ..Default::default()
        };
        j.modo = Modo::Titulo;
        j.escolha = 0;
    }
    pub fn arquivo(&self, n: usize) -> PathBuf {
        self.raiz
            .join(format!("cartao{}-{:02}.json", self.cartao + 1, n + 1))
    }
    fn ler(&self, n: usize) -> Option<Ficha> {
        let p = self.arquivo(n);
        Ficha::ler(&p).or_else(|| Ficha::ler(&p.with_extension("bak")))
    }
    pub fn salva(&self) -> bool {
        !self.sem_cartao
    }
}
fn ir(j: &mut Jogo, p: Pagina, e: usize) {
    j.pc.tela = p;
    j.escolha = e;
    j.dura = 0.;
    j.pc.exibicao = 0.;
}
fn opcoes(j: &mut Jogo, k: Teclas, n: usize, s: &mut Som) {
    if k.nova(CIMA | BAIXO | DIR | ESQ) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { n - 1 } else { 1 }) % n;
        s.efeito(0)
    }
}
fn pergunta(j: &mut Jogo, sem: bool) {
    j.pc.sem_cartao = sem;
    j.f = Ficha::default();
    j.f.original = true;
    j.f.bolsa = crate::bolsa::vazia();
    j.f.comida = 0;
    j.f.dinheiro = 0;
    j.f.minutos = 480.;
    j.tem_aparelho = true;
    j.pergunta = 0;
    j.pc.segundo = false;
    j.pc.letras.clear();
    ir(j, Perguntas, 0);
}
fn concluir_nomes(j: &mut Jogo) {
    j.f.amigo = j.pc.amigo;
    if j.f.amigo == 17 {
        j.f.criacao.atributos = [700, 700, 70, 80, 60, 70]
    }
    j.preparar(true);
    j.f.equipados = crate::combate::aprendidos(j)
        .iter()
        .take(3)
        .map(|t| t.0)
        .collect();
    j.pc.linha = 0;
    j.f.exploracao = Some((204, (417.901, 381.540)));
    j.f.pos = crate::mapas::INICIO;
    j.f.m = 0;
    j.trava = 0.45;
    j.viagem = None;
    j.luta = None;
    ir(j, Cena, 0);
    if !j.pc.sem_cartao {
        j.salvar();
        if j.popup.starts_with("Progresso") {
            j.dura = 0.
        }
    }
}
fn jogar(j: &mut Jogo) {
    j.modo = Modo::Campo;
    j.veio = Modo::Campo;
    j.viagem = None;
    j.luta = None;
    j.explorando = None;
    j.pc.posicao = None;
    ir(j, Fora, 0);
}
pub(crate) fn teclado() -> Vec<(i32, i32, char)> {
    let mut v: Vec<_> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let n = if i < 26 {
                i
            } else if i < 52 {
                i - 26
            } else {
                i - 52 + 30
            };
            (
                443 + if i >= 26 { 390 } else { 0 } + 60 * (n % 5) as i32,
                105 + 57 * (n / 5) as i32,
                c,
            )
        })
        .collect();
    v.extend([(239, 449, '<'), (239, 531, '>')]);
    v
}
fn nome(j: &mut Jogo, k: Teclas) {
    let teclas = teclado();
    let (x, y, _) = teclas[j.escolha];
    if k.nova(ESQ | DIR | BAIXO | CIMA) {
        let (dx, dy) = if k.nova(ESQ) {
            (-1, 0)
        } else if k.nova(DIR) {
            (1, 0)
        } else if k.nova(BAIXO) {
            (0, 1)
        } else {
            (0, -1)
        };
        if let Some((i, _)) = teclas
            .iter()
            .enumerate()
            .filter(|(_, v)| (v.0 - x) * dx + (v.1 - y) * dy > 0)
            .min_by_key(|(_, v)| {
                ((v.0 - x) * dy - (v.1 - y) * dx).abs() * 4 + (v.0 - x).abs() + (v.1 - y).abs()
            })
        {
            j.escolha = i
        }
    }
    if k.nova(CLICK) {
        let Some(i) = teclas.iter().position(|&(x, y, c)| {
            (x - k.mouse.0).abs() < if c == '<' || c == '>' { 85 } else { 28 }
                && (y - k.mouse.1).abs() < 27
        }) else {
            return;
        };
        j.escolha = i
    }
    if k.nova(OK | CLICK | VOLTAR | MENU) {
        let a = if k.nova(VOLTAR) {
            '<'
        } else if k.nova(MENU) {
            '>'
        } else {
            teclas[j.escolha].2
        };
        match a {
            '<' => {
                if j.pc.letras.pop().is_none() {
                    if j.pc.segundo {
                        j.pc.letras = j.f.jogador.clone();
                        j.pc.segundo = false;
                        j.escolha = 63
                    } else {
                        j.pergunta = 1;
                        ir(j, Perguntas, 0)
                    }
                } else if j.escolha == 63 {
                    j.escolha = 0
                }
            }
            '>' => {
                if j.pc.letras.is_empty() {
                    j.aviso("Escolha ao menos uma letra");
                    return;
                }
                if !j.pc.segundo {
                    j.f.jogador = std::mem::take(&mut j.pc.letras);
                    j.pc.segundo = true;
                    j.escolha = 0
                } else {
                    j.f.parceiro = std::mem::take(&mut j.pc.letras);
                    concluir_nomes(j)
                }
            }
            c => {
                if j.pc.letras.len() < 6 {
                    j.pc.letras.push(c)
                }
                if j.pc.letras.len() == 6 {
                    j.escolha = 63
                }
            }
        }
    }
}
fn escolher_slot(j: &mut Jogo) {
    let n = j.pc.slot;
    if j.pc.acao == 0 {
        if j.pc.arquivo(n).exists() {
            j.aviso("Espaço ocupado. Escolha um espaço vazio.");
            return;
        }
        j.arquivo = j.pc.arquivo(n);
        pergunta(j, false);
    } else if j.pc.acao == 1 {
        if j.pc.ler(n).is_none() {
            j.aviso("Não foi possível ler este arquivo");
            return;
        }
        j.arquivo = j.pc.arquivo(n);
        j.pc.sem_cartao = false;
        j.iniciar(true);
        if j.modo == Modo::Campo {
            jogar(j)
        }
    } else {
        // Remoção reversível. O original do usuário e o progresso da prévia
        // nunca são destinos desta tela.
        let p = j.pc.arquivo(n);
        let pasta = j.pc.raiz.join("arquivos-removidos");
        let hora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let dest = pasta.join(format!("{hora}-{}-{}.json", j.pc.cartao, n));
        let mover = || -> std::io::Result<()> {
            std::fs::create_dir_all(&pasta)?;
            if p.with_extension("bak").is_file() {
                std::fs::rename(p.with_extension("bak"), dest.with_extension("bak"))?
            }
            if p.is_file() {
                std::fs::rename(&p, &dest)?
            }
            Ok(())
        };
        let ok = mover().is_ok();
        ir(j, Arquivos, n);
        j.aviso(if ok {
            "Arquivo removido do cartão"
        } else {
            "Não foi possível remover o arquivo"
        })
    }
}
pub fn dialogo(j: &mut Jogo, area: usize, n: crate::elenco::Npc, txt: &str) {
    if (area,n.id) == (35,157) {
        if let Some(i) = j.f.campanha.fala_bakemon() {
            j.pc.resposta = (i < 7).then_some((area,n));
            let autor = if matches!(i,0|3|5|7) { j.nome(157).to_owned() } else { j.f.jogador.clone() };
            j.dizer(&autor,txt);
            return;
        }
    }
    j.pc.resposta = txt.contains("[C]").then_some((area, n));
    j.dizer(&j.nome(n.id).to_owned(), txt);
}
pub fn encontro(j: &mut Jogo, area: usize, n: crate::elenco::Npc, segunda: bool) -> bool {
    use crate::campanha::Acao;
    if segunda && (area, n.id) == (1, 152) {
        if j.f.comida == 0 {
            j.dizer("Kunemon", "Você não tem carne para oferecer.");
            return true;
        }
        if j.f.campanha.alimentar(area, n.id) {
            crate::bolsa::mudar(&mut j.f, 38, -1);
        }
    }
    let resposta = if segunda {
        j.f.campanha.responder(area, n.id, true)
    } else {
        j.f.campanha.interagir(area, n.id)
    };
    match resposta {
        Some(Acao::Batalha) => {
            if let Some(fala) = crate::campanha::abertura_duelo(area, n.id)
                .filter(|_| (area, n.id) != (72,151) || !j.f.campanha.revanche_patamon()) {
                j.pc.duelo_apos_fala = Some((area, n));
                dialogo(j, area, n, fala);
            } else {
                j.modo = Modo::Atlas;
                j.desafiar(n, area);
            }
        }
        Some(Acao::Fala(txt)) => {
            // GIAS02, evento 5. DG.SCN 200858, 201014 e 201140 aplicam
            // 20% dos PV máximos antes da primeira fala de cada contato.
            // A terceira abordagem já marcou a entrada de Elecmon na cidade.
            if (area, n.id) == (71, 140) {
                let dano = (j.f.max / 5).min((j.f.pv - 1).max(0));
                j.f.pv -= dano;
            }
            dialogo(j, area, n, &txt);
        }
        None => return false,
    }
    true
}
pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) -> bool {
    if !j.pc.ativo {
        return false;
    }
    j.pc.exibicao += dt;
    if crate::refeicao::avancar(j,k,dt,s) {return true;}
    if crate::higiene::cena_na_bolsa(j) {
        // A cena pertence a uma única abertura da mochila. Não capturar
        // o primeiro comando do próximo item se o jogador sair com C.
        if k.nova(MENU | VOLTAR | OK) {j.pc.higiene=None;}
        if !k.nova(MENU | VOLTAR) {return true;}
    }
    ginasio::atualizar(j, k, dt, s);
    if j.pc.berco.is_some() {
        crate::berco::atualizar(j, k, dt, s);
        return true;
    }
    if crate::campanha::curling::aguardar_saida(j, dt, s) {return true;}
    if j.modo == Modo::Conversa && j.explorando == Some(72) && j.f.original
        && crate::campanha::avancar_patamon(j, dt, s) {return true;}
    if j.modo == Modo::Conversa && j.f.campanha.fala_bakemon().is_some() {
        let aguardando=crate::campanha::transicao_bakemon(j);
        let inicio = j.pc.tempo_fala * 20.;
        j.pc.tempo_fala += dt;
        // EBAK.MMD 279, banco 1. O segundo grito só ocorre se a
        // última fala de Bakemon permanecer aberta até o quadro 18.
        let cruzou = |q:f32| inicio < q && j.pc.tempo_fala * 20. >= q;
        match j.f.campanha.fala_bakemon() {
            Some(7) if cruzou(18.) || cruzou(52.) => s.efeito(6),
            Some(10) if cruzou(15.) => s.efeito(6),
            _ => {}
        }
        if aguardando {return true;}
    }
    if j.modo == Modo::Conversa && j.pc.nanimon.is_some() {
        crate::campanha::avancar_nanimon(j, k, dt, s);
        return true;
    }
    if j.modo == Modo::Conversa && j.pc.copa.is_some() {
        crate::campanha::torneio::atualizar(j,k,s);
        return true;
    }
    if j.modo == Modo::Conversa && j.pc.voo.is_some() {
        crate::campanha::expresso::atualizar(j,k,s);
        return true;
    }
    if j.modo == Modo::Conversa && j.pc.vitrola.is_some() {
        crate::campanha::vitrola::atualizar(j,k,dt,s);
        return true;
    }
    if j.modo == Modo::Conversa && j.pc.pedido.is_some() {
        crate::campanha::restaurante::atualizar(j,k,s);
        return true;
    }
    if j.modo == Modo::Conversa && j.pc.curling.is_some() {
        crate::campanha::curling::atualizar(j,k,dt,s);
        return true;
    }
    if std::mem::take(&mut j.pc.passo_kokatorimon) { s.efeito(10); }
    if let Some(slot) = j.pc.passo_raro.take() { s.efeito(slot); }
    if j.modo == Modo::Conversa && crate::campanha::animar_garurumon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_tinmon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_waru(j,k,dt,s){return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_fantasia(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_raro(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_vegiemon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_vademon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_etemon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_kokatorimon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_leomon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_ninjamon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_fabrica(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_canion(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_koda(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_besouro(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_greymon(j,k,dt,s) {return true;}
    if j.modo == Modo::Conversa && crate::campanha::animar_obra(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_meramon(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_desfecho(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_monte(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_skullgreymon(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_frigimon(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_mojyamon(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::animar_angemon(j,k,dt,s) {
        return true;
    }
    if j.modo == Modo::Conversa && j.pc.pesca.is_some() {
        crate::pesca::atualizar(j, k, dt, s);
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::balcao::atualizar(j, k, dt, s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::comercio::atualizar(j, k, s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::campanha::tesouros::atualizar(j, k, s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::maquina::atualizar(j, k, s) {
        return true;
    }
    if j.modo == Modo::Conversa
        && (crate::campanha::avancar_copias(j, k)
            || crate::campanha::avancar_mansao(j, k)
            || crate::campanha::avancar_brinquedo(j, k)
            || crate::campanha::avancar_pantano(j, k)
            || crate::campanha::avancar_nevoa(j, k)
            || crate::campanha::avancar_lago(j, k)
            || crate::campanha::avancar_gelo(j, k)
            || crate::campanha::avancar_bosque(j, k)
            || crate::campanha::avancar_canion(j, k)
            || crate::campanha::avancar_fabrica(j, k)
            || crate::campanha::avancar_tunel(j, k))
    {
        s.efeito(1);
        return true;
    }
    if j.modo == Modo::Conversa && crate::clinica::atualizar(j, k, s) {
        return true;
    }
    if j.modo == Modo::Conversa && crate::feira::atualizar(j, k, s) {
        return true;
    }
    if j.modo == Modo::Conversa && k.nova(COMPARAR | VOLTAR | OK | CLICK) {
        if let Some((area, n)) = j.pc.duelo_apos_fala.take() {
            j.modo = Modo::Atlas;
            j.desafiar(n, area);
            s.efeito(1);
            return true;
        }
        if let Some((area, n)) = j.pc.resposta.take() {
            let segunda = if (area,n.id)==(35,157) && k.nova(CLICK)
                && matches!(j.f.campanha.fala_bakemon(),Some(2|4|6)) {
                match k.mouse {
                    (310..=605,575..=643)=>false,
                    (674..=969,575..=643)=>true,
                    _=>{j.pc.resposta=Some((area,n)); return true;}
                }
            } else { k.nova(COMPARAR | VOLTAR) };
            if (area,n.id) == (35,157) || k.nova(COMPARAR) || j.fala.contains("[X]") {
                s.efeito(1);
                if encontro(j, area, n, segunda) {
                    return true;
                }
            }
        }
    }
    if j.modo == Modo::Titulo && j.pc.tela == Fora {
        ir(j, Principal, 0)
    }
    if j.modo == Modo::Menu && j.f.original && j.pc.tela == Fora {
        ir(j, Grade, 0);
    }
    if j.pc.tela == Fora {
        if j.f.original && j.modo == Modo::Atlas && j.luta.is_none() && j.pc.posicao.is_some() {
            // Conferir a cada retorno ao campo. Um prêmio pode ser recebido
            // sem a troca de minuto que dispara a verificação de evolução.
            j.pc.aviso_medalhas |= j.f.medalhas_de_campo();
            if !j.pc.ciclo_protegido && j.pc.duelo_apos_fala.is_none()
                && j.pc.resposta.is_none() && crate::berco::iniciar(j)
            {
                j.pc.ultima_checagem = None;
                return true;
            }
            let momento = (j.f.amigo, j.f.dia, j.f.minutos as u32);
            let especial = j.f.forma_especial();
            if especial.is_some() || j.pc.ultima_checagem != Some(momento) {
                let ocupado = especial.is_some() && (j.pc.ciclo_protegido
                    || j.pc.duelo_apos_fala.is_some() || j.pc.resposta.is_some()
                    || j.viagem.is_some() || j.pc.copa.is_some() || j.pc.curling.is_some()
                    || j.pc.pesca.is_some() || j.pc.balcao.is_some() || j.pc.ginasio.is_some()
                    || crate::higiene::em_andamento(j) || !j.f.campanha.livre_para_berco());
                if !ocupado {
                    j.pc.ultima_checagem = Some(momento);
                }
                if let Some(id) = especial.or_else(|| j.f.natural()).filter(|_| !ocupado) {
                    j.anterior = j.f.amigo;
                    j.formas = vec![id];
                    j.escolha = 0;
                    j.efeito = 2.4;
                    j.modo = Modo::Evoluir;
                    j.dura = 0.;
                    s.efeito(4);
                    return true;
                }
            }
            if j.pc.aviso_medalhas != 0 && j.dura <= 0. {
                let novas = std::mem::take(&mut j.pc.aviso_medalhas);
                let nomes: Vec<_> = j.f.campanha.medalhas()
                    .filter_map(|(i, nome)| (novas & (1 << i) != 0).then_some(nome))
                    .collect();
                if let [nome] = nomes.as_slice() {
                    j.aviso(format!("Medalha conquistada • {nome}"));
                } else if nomes.len() == 2 {
                    j.aviso(format!("Medalhas • {}", nomes.join(" • ")));
                } else if !nomes.is_empty() {
                    // Manter o aviso dentro da faixa de 586 px do campo.
                    j.aviso(format!("{} medalhas conquistadas • Veja o álbum", nomes.len()));
                }
            }
        }
        return false;
    }
    if j.pc.tela == Bonus {
        crate::bonus::atualizar(j, k, dt, s);
        return true;
    }
    let mut ok = k.nova(OK);
    let volta = k.nova(VOLTAR);
    if ok {
        s.efeito(1)
    }
    if matches!(j.pc.tela, Principal | PressStart) {
        if k.nova(VISOR | ATALHO_ATLAS | PREVIA) {
            j.pc.tela = Fora;
            j.veio = Modo::Titulo;
            if k.nova(PREVIA) {
                j.arquivo = j.pc.raiz.join("progresso.json");
                j.pc.ativo = false;
                j.salvo = Ficha::ler(&j.arquivo).is_some()
                    || Ficha::ler(&j.arquivo.with_extension("bak")).is_some();
                j.escolha = usize::from(j.salvo);
            } else if k.nova(VISOR) {
                j.comparar = false;
                j.pagina = 0;
                j.pose = 0;
                j.modo = Modo::Visor;
                j.escolha = j.lista.iter().position(|a| a.0 == 3).unwrap_or(0);
            } else {
                j.modo = Modo::Atlas;
                j.f = Ficha::default();
                j.preparar(true)
            }
            return true;
        }
    }
    match j.pc.tela {
        Fora => return false,
        PressStart => {
            if ok || k.nova(CLICK | MENU) {
                ir(j, Principal, 0)
            } else if volta {
                j.sair = true
            }
        }
        Principal | Cartao => {
            let p = j.pc.tela;
            let n = if p == Principal {
                4
            } else if j.pc.acao == 0 {
                3
            } else {
                2
            };
            opcoes(j, k, n, s);
            if k.nova(CLICK) && (416..864).contains(&k.mouse.0) && k.mouse.1 >= 190 {
                let i = ((k.mouse.1 - 190) / 94) as usize;
                if i < n {
                    j.escolha = i;
                    ok = true
                }
            }
            if volta {
                if p == Principal {
                    ir(j, PressStart, 0)
                } else {
                    ir(j, Principal, j.pc.acao)
                }
            } else if ok {
                if p == Principal {
                    j.pc.acao = j.escolha;
                    if j.pc.acao==1 {
                        if let Some(f)=j.pc.final_temporario.take() {
                            j.f=*f;
                            j.pc.sem_cartao=true;
                            j.preparar(false);
                            jogar(j);
                            return true;
                        }
                    }
                    ir(j, if j.pc.acao == 3 { Competicao } else { Cartao }, 0)
                } else if j.escolha == 2 {
                    ir(j, SemCartao, 1)
                } else {
                    j.pc.cartao = j.escolha;
                    let n = (0..15)
                        .find(|&i| j.pc.ler(i).is_some() == (j.pc.acao != 0))
                        .unwrap_or(0);
                    ir(j, Arquivos, n)
                }
            }
        }
        Competicao => {
            if ok || volta {
                ir(j, Principal, 3)
            }
        }
        Arquivos => {
            opcoes(j, k, 15, s);
            if volta {
                ir(j, Cartao, j.pc.cartao)
            } else if ok {
                let p = j.pc.arquivo(j.escolha);
                let ocupado = p.exists() || p.with_extension("bak").exists();
                if ocupado && j.pc.acao == 0 {
                    j.aviso("Espaço ocupado. Escolha um espaço vazio.");
                } else if !ocupado && j.pc.acao != 0 {
                    j.aviso("Espaço vazio");
                } else {
                    j.pc.slot = j.escolha;
                    ir(j, Confirmar, usize::from(j.pc.acao == 2));
                }
            }
        }
        Confirmar | SemCartao => {
            opcoes(j, k, 2, s);
            if volta || ok && j.escolha == 1 {
                if j.pc.tela == SemCartao {
                    ir(j, Cartao, 2)
                } else {
                    ir(j, Arquivos, j.pc.slot)
                }
            } else if ok {
                if j.pc.tela == SemCartao {
                    pergunta(j, true)
                } else {
                    escolher_slot(j)
                }
            }
        }
        Perguntas => {
            opcoes(j, k, 2, s);
            if k.nova(CLICK) && (406..1049).contains(&k.mouse.0) && (447..516).contains(&k.mouse.1)
            {
                j.escolha = usize::from(k.mouse.0 >= 726);
                ok = true;
            }
            if volta {
                if j.pergunta == 1 {
                    j.pergunta = 0;
                    j.escolha = usize::from(!j.tem_aparelho)
                } else {
                    ir(j, Principal, 0)
                }
            } else if ok {
                if j.pergunta == 0 {
                    j.tem_aparelho = j.escolha == 0;
                    j.pergunta = 1;
                    j.escolha = 0
                } else {
                    j.pc.amigo = if j.escolha == 0 { 3 } else { 17 };
                    ir(j, Nome, 0)
                }
            }
        }
        Nome => nome(j, k),
        Cena => {
            if ok || k.nova(CLICK) {
                j.pc.linha += 1;
                j.pc.exibicao = 0.;
                if j.pc.linha >= crate::campanha::abertura().len() {
                    jogar(j)
                }
            }
        }
        _ => comandos(j, k, s),
    }
    true
}
pub fn abrir_menu(j: &mut Jogo) {
    j.modo = Modo::Menu;
    ir(j, Grade, 0);
}
pub(crate) fn area_treino(j: &Jogo) -> Option<usize> {
    j.pc.posicao.map(|p| p.0).or(j.explorando)
}
pub fn treino_no_gelo(j: &Jogo) -> bool {
    area_treino(j) == Some(99)
}
// DG.SCN 108/81–86 usa a flag 219 nos seis títulos. A segunda
// reforma afeta os ganhos de outros três postos sem mudar a placa.
pub(crate) fn placa_academia(j: &Jogo, posto: usize) -> &'static str {
    if j.f.campanha.recrutou(19) {
        ["Corrida revisada", "Rocha revisada", "Luva de boxe revisada",
         "Árvore revisada", "Cachoeira revisada", "Aula revisada"][posto]
    } else {
        ["Corrida", "Empurrar a rocha", "Luva de boxe",
         "Golpear a árvore", "Cachoeira", "Aula"][posto]
    }
}
pub fn posto_treino(j: &Jogo) -> &'static str {
    match (area_treino(j), j.pc.posto) {
        (Some(112), i) => return placa_academia(j, i),
        (Some(119), 5) => return "Ensinamentos da floresta",
        (Some(107), 1) => return "Empurrar a rocha",
        (Some(107), 3) => return "Golpear o boneco",
        (Some(108), 2) => return "Máquina de martelo",
        (Some(108), 0) => return "Esteira",
        (Some(165), 4) => return "Treino na sucata",
        _ => {}
    }
    match (treino_no_gelo(j), j.pc.posto) {
        (true, 1) => "Bloco de gelo",
        (true, 2) => "Estalactites",
        _ => crate::jogo::TREINO[j.pc.posto].1,
    }
}
pub fn treinar(j: &mut Jogo, i: usize) {
    j.pc.posto = i;
    j.modo = Modo::Menu;
    ir(j, Treino, 0)
}
fn voltar(j: &mut Jogo) {
    j.modo = Modo::Atlas;
    ir(j, Fora, 0);
}
fn comandos(j: &mut Jogo, k: Teclas, s: &mut Som) {
    let sair = k.nova(VOLTAR | MENU);
    let ok = k.nova(OK);
    match j.pc.tela {
        Grade => {
            if sair {
                voltar(j);
                return;
            }
            let pesca = crate::pesca::disponivel(j);
            if pesca
                && k.nova(CLICK)
                && (970..1120).contains(&k.mouse.0)
                && (211..386).contains(&k.mouse.1)
            {
                j.escolha = 6;
                crate::pesca::iniciar(j);
                return;
            }
            if pesca && ((j.escolha == 2 && k.nova(DIR)) || (j.escolha == 0 && k.nova(ESQ))) {
                j.escolha = 6;
                s.efeito(0);
                return;
            }
            if j.escolha == 6 {
                if !pesca || k.nova(ESQ | DIR | CIMA | BAIXO) {
                    j.escolha = if k.nova(DIR) { 0 } else { 2 };
                    s.efeito(0)
                } else if ok {
                    crate::pesca::iniciar(j)
                }
                return;
            }
            if k.nova(CIMA | BAIXO) {
                j.escolha = (j.escolha + 3) % 6;
                s.efeito(0)
            }
            if k.nova(ESQ | DIR) {
                j.escolha = 3 * (j.escolha / 3) + (j.escolha + if k.nova(ESQ) { 2 } else { 1 }) % 3;
                s.efeito(0)
            }
            let mut clique = false;
            if k.nova(CLICK) {
                for i in 0..6 {
                    if (k.mouse.0 - 440 - (i % 3) * 200).abs() < 93
                        && (k.mouse.1 - 299 - (i / 3) * 194).abs() < 91
                    {
                        j.escolha = i as usize;
                        clique = true;
                    }
                }
            }
            if ok || clique {
                j.pc.aba = 0;
                match j.escolha {
                    0 => {
                        j.pc.tela = Fora;
                        crate::bolsa::abrir(j, false)
                    }
                    1 => ir(j, Digimon, 0),
                    2 => ir(j, Jogador, 0),
                    3 => {
                        j.f.elogiar();
                        voltar(j);
                        j.aviso(format!("Você elogiou {}.", j.f.parceiro))
                    }
                    4 => {
                        j.f.repreender();
                        voltar(j);
                        j.aviso(format!("Você repreendeu {}.", j.f.parceiro))
                    }
                    _ if j.f.sono() => ir(j, Dormir, 0),
                    _ => j.aviso("Seu parceiro ainda não está com sono."),
                }
            }
        }
        Dormir => {
            opcoes(j, k, 2, s);
            if sair {
                ir(j, Grade, 5)
            } else if ok {
                let area = j.pc.posicao.map(|p| p.0).or(j.explorando);
                let msg = j.f.repousar_no_mapa(area);
                let gravar = j.escolha == 0;
                voltar(j);
                j.aviso(msg);
                if gravar {
                    salvar(j)
                }
            }
        }
        Digimon | Jogador => {
            let dg = j.pc.tela == Digimon;
            if !dg && j.pc.aba == 3 && crate::campanha::comercio::navegar(j, k, s) {
                return;
            }
            if sair {
                ir(j, Grade, if dg { 1 } else { 2 });
                return;
            }
            if k.nova(DIR | ESQ) {
                let n = if dg { 2 } else { 4 };
                j.pc.aba = (j.pc.aba + if k.nova(ESQ) { n - 1 } else { 1 }) % n;
                j.escolha = 0;
                s.efeito(0);
            }
            if dg && j.pc.aba == 1 {
                let lista = crate::combate::aprendidos(j);
                if !lista.is_empty() {
                    if k.nova(CIMA | BAIXO) {
                        j.escolha = (j.escolha + if k.nova(CIMA) { lista.len() - 1 } else { 1 })
                            % lista.len()
                    }
                    if ok {
                        let id = lista[j.escolha].0;
                        let mut nova = j.f.equipados.clone();
                        if let Some(i) = nova.iter().position(|&g| g == id) {
                            nova.remove(i);
                        } else {
                            if nova.len() >= 3 {
                                nova.remove(0);
                            }
                            nova.push(id);
                        }
                        if lista
                            .iter()
                            .any(|(g, _, p, _)| *g != 45 && *p > 0 && nova.contains(g))
                        {
                            j.f.equipados = nova
                        } else {
                            j.aviso("Mantenha pelo menos uma técnica de ataque.")
                        }
                    }
                }
            }
        }
        Treino | Sessao => {
            opcoes(j, k, 3, s);
            if sair || ok && j.escolha == 2 {
                voltar(j)
            } else if ok {
                if j.pc.tela == Treino {
                    ir(j, if j.escolha == 0 { Sessao } else { SobreTreino }, 0)
                } else {
                    if j.escolha == 1 {
                        return crate::bonus::iniciar(j);
                    }
                    let i = j.pc.posto;
                    let area = area_treino(j);
                    let antes = j.f.criacao.atributos;
                    let ganho = j.f.treinar_em(i, area);
                    j.preparar(false);
                    voltar(j);
                    j.dizer(posto_treino(j), &ganho);
                    if !ginasio::normal(j, antes, s) {
                        s.efeito(4)
                    }
                }
            }
        }
        SobreTreino => {
            if ok || sair {
                ir(j, Treino, 0)
            }
        }
        _ => {}
    }
}
pub fn salvar(j: &mut Jogo) {
    if j.pc.sem_cartao {
        j.aviso("A partida foi iniciada sem cartão de memória.");
        return;
    }
    j.f.exploracao = j.pc.posicao;
    j.salvar();
    j.f.exploracao = None;
}
fn rotulo(t: &mut Tela, x: i32, y: i32, w: i32, label: &str, ativo: bool) {
    t.caixa(x, y, w, 48, 10, if ativo { SUN } else { NAVY }, 256);
    t.centro(
        x + w / 2,
        y + 24,
        label,
        21,
        if ativo { INK } else { WHITE },
    )
}
fn texto(t: &mut Tela, autor: &str, txt: &str) {
    t.painel(111, 497, 1058, 181);
    t.texto(152, 534, autor, 24, MINT);
    let mut linha = String::new();
    let mut y = 578;
    for s in txt.split_whitespace() {
        if linha.chars().count() + s.chars().count() > 74 {
            t.texto(154, y, &linha, 22, WHITE);
            linha.clear();
            y += 32
        }
        if !linha.is_empty() {
            linha.push(' ')
        }
        linha.push_str(s)
    }
    t.texto(154, y, &linha, 22, WHITE);
    t.centro(1118, 640, "X", 21, SUN)
}
fn cena(t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) {
    let Some(f) = crate::campanha::abertura().get(j.pc.linha) else {
        return;
    };
    let casa = f.casa;
    let Some(fundo) = m.obter(casa as usize) else {
        t.px.fill(INK);
        return;
    };
    let cam = Camera::nova(
        fundo,
        if casa { (322., 246.) } else { (395., 519.) },
        if casa { 2.62 } else { 2.48 },
    );
    cam.pintar(fundo, t);
    let mut atores = if casa {
        vec![
            (30, (361.37, 138.22), 0.14),
            (117, (286.81, 158.72), 0.975),
            (1, (212.24, 192.18), 1.46),
            (0, (352.59, 245.90), -2.65),
            (j.f.amigo, (280., 254.), 2.68),
        ]
    } else {
        vec![
            (117, (370., 410.), if j.pc.linha < 25 { 0.44 } else { 3.14 }),
            (30, (449., 415.), 0.045),
            (29, (288., 551.), 2.16),
            (0, (421.51, 474.14), if j.pc.linha < 26 { 3.14 } else { 0. }),
            (j.f.amigo, (373., 525.), 2.61),
            (16, (279., 475.), 0.45),
            (15, (541., 455.), -0.7),
            (2, (494., 424.), -0.5),
            (44, (484., 537.), -1.9),
            (1, (352., 552.), 2.41),
        ]
    };
    if !casa && j.pc.linha >= 26 {
        let u = if j.pc.linha > 26 {
            1.
        } else {
            (j.pc.exibicao * 1.7).min(1.)
        };
        atores[4].1 = (373. + 42. * u, 525. - 33. * u)
    }
    elenco_cena(t, j, a, cam, &mut atores);
    let quem = match f.ator {
        0 => j.f.jogador.as_str(),
        252 => j.f.parceiro.as_str(),
        n => j.nome(n),
    };
    let fala = f
        .texto
        .replace("{jogador}", &j.f.jogador)
        .replace("{parceiro}", &j.f.parceiro);
    texto(t, quem, &fala);
}
fn elenco_cena(
    t: &mut Tela,
    j: &Jogo,
    a: &Atores,
    cam: Camera,
    atores: &mut [(u32, (f32, f32), f32)],
) {
    atores.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
    for &(id, p, ang) in atores.iter() {
        let (x, y) = cam.tela(p);
        t.sombra(x, y, 32., 120.);
        let andando = id == j.f.amigo && j.pc.linha == 26 && j.pc.exibicao < 0.6;
        a.desenhar(
            id,
            andando as u8,
            j.tempo,
            ang,
            x,
            y,
            cam.zoom,
            W,
            H,
            &mut t.px,
            &mut t.z,
        )
    }
}
pub fn abertura(t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) {
    let p = if j.pc.tela == Fora {
        Principal
    } else {
        j.pc.tela
    };
    if p == Cena {
        cena(t, j, a, m);
        return;
    }
    let noite = matches!(p, Perguntas | Nome);
    let pos = (60. + 26. * (j.tempo * 0.17).sin()) as usize * W;
    let fonte = if noite { &t.noite } else { &t.dia };
    t.px.copy_from_slice(&fonte[pos..pos + W * H]);
    t.dim(INK, if noite { 142 } else { 58 });
    let arte = |t: &mut Tela, k: usize, y: usize, ativo: bool| {
        t.arte(
            416,
            y,
            448,
            88,
            560 * 288 + (3 * k + usize::from(ativo)) * 448 * 88,
        )
    };
    match p {
        PressStart => {
            t.arte(360, 92, 560, 288, 0);
            arte(t, 11, 491, (j.tempo * 3.4).sin() >= 0.);
        }
        Principal | Cartao => {
            let (base, n) = if p == Principal {
                (0, 4)
            } else {
                match j.pc.acao {
                    0 => (4, 3),
                    1 => (7, 2),
                    _ => (9, 2),
                }
            };
            if p==Principal && j.pc.final_temporario.is_some() {
                t.caixa(295,605,690,46,16,INK,235);
                t.centro(640,628,"Continuar retoma o final em memória até fechar o jogo.",20,MINT);
            }
            t.caixa(386, 162, 508, 94 * n as i32 + 49, 26, INK, 205);
            for i in 0..n {
                arte(t, base + i, 190 + 94 * i, i == j.escolha)
            }
        }
        Arquivos => {
            t.painel(233, 41, 814, 630);
            t.texto(
                275,
                89,
                &format!("Cartão de memória {}", j.pc.cartao + 1),
                26,
                WHITE,
            );
            t.texto(871, 89, &format!("{} / 15", j.escolha + 1), 19, MINT);
            for r in 0..5 {
                let i = (j.escolha / 5) * 5 + r;
                let cor = if i == j.escolha { SUN } else { NAVY };
                let y = 132 + r as i32 * 102;
                t.caixa(265, y, 750, 88, 13, cor, 256);
                let tinta = if i == j.escolha { INK } else { WHITE };
                t.texto(292, y + 44, &format!("{:02}", i + 1), 26, tinta);
                if let Some(f) = j.pc.ler(i) {
                    retrato(t, a, f.amigo, 0, j.tempo, 0.45, 396., (y + 44) as f32, 76.);
                    t.texto(
                        474,
                        y + 29,
                        &format!("{}     •     {}", f.jogador, f.parceiro),
                        21,
                        tinta,
                    );
                    t.texto(
                        474,
                        y + 60,
                        &format!(
                            "{}    •    Dia {}    •    {} Bits",
                            j.nome(f.amigo),
                            f.dia,
                            f.dinheiro
                        ),
                        17,
                        tinta,
                    )
                } else {
                    t.texto(382, y + 44, "Vazio", 22, tinta)
                }
            }
        }
        Perguntas => crate::interface::inicio(t, j, a),
        Nome => {
            t.painel(92, 42, 1096, 545);
            t.texto(
                148,
                106,
                if j.pc.segundo { "Parceiro" } else { "Seu nome" },
                24,
                SUN,
            );
            for (i, (x, y, c)) in teclado().into_iter().enumerate() {
                let sel = i == j.escolha;
                let tam = if i >= 62 { 182 } else { 53 };
                if sel {
                    t.caixa(x - tam / 2, y - 24, tam, 49, 10, SUN, 256)
                }
                let txt = match c {
                    '<' => "Apagar".into(),
                    '>' => "OK".into(),
                    _ => c.to_string(),
                };
                t.centro(x, y, &txt, 26, if sel { INK } else { WHITE })
            }
            retrato(
                t,
                a,
                if j.pc.segundo { j.pc.amigo } else { 117 },
                0,
                j.tempo,
                0.25,
                233.,
                264.,
                205.,
            );
            t.painel(92, 604, 567, 82);
            t.texto(150, 646, &format!("{:_<6}", j.pc.letras), 34, MINT);
            t.texto(
                712,
                646,
                "X   Inserir       Tab   OK       Esc   Apagar",
                19,
                WHITE,
            )
        }
        Confirmar | SemCartao | Competicao => {
            let txt = if p == SemCartao {
                "Continuar sem poder salvar?"
            } else if p == Competicao {
                "Insira os dados de competição do jogador 1."
            } else {
                [
                    "Iniciar uma nova aventura?",
                    "Carregar esta aventura?",
                    "Remover este arquivo do cartão?",
                ][j.pc.acao]
            };
            t.painel(256, 208, 768, 291);
            t.centro(
                640,
                270,
                if p == Competicao {
                    "Battle Mode"
                } else if p == SemCartao {
                    "Sem cartão de memória"
                } else {
                    "Cartão de memória"
                },
                28,
                MINT,
            );
            t.centro(640, 335, txt, 24, WHITE);
            if p == Competicao {
                rotulo(t, 515, 393, 250, "Voltar", true)
            } else {
                for (i, s) in ["Sim", "Não"].iter().enumerate() {
                    rotulo(t, 333 + 320 * i as i32, 392, 294, s, j.escolha == i)
                }
            }
        }
        _ => {}
    }
}

pub fn continuacao(j: &mut Jogo) -> bool {
    if let Some((id, txt)) = j.f.campanha.proxima_fala() {
        let nome = match id {
            0 => &j.f.jogador,
            116 => "Analogman",
            254 if matches!(j.f.campanha.fala_bosque(),Some((crate::campanha::CenaBosque::Meteoro,_))) => "???mon",
            254 => "???",
            253 => "Inscrição",
            255 if j.f.campanha.alvo_amida().is_some() => "Floresta Amida",
            255 if matches!(j.f.campanha.fala_canion(),Some((crate::campanha::CenaCanion::Resgate | crate::campanha::CenaCanion::Tunel,21))) => "Cidade Arquivo",
            255 if j.f.campanha.fala_canion().is_some() => "Grande Cânion",
            255 if matches!(j.f.campanha.fala_fabrica(),Some((crate::campanha::CenaFabrica::Andromon,5..=8))) => "Arquivo recuperado",
            255 if matches!(j.f.campanha.fala_vademon(),Some(0|15)) => "Monte Panorama",
            255 if j.f.campanha.fala_garurumon()==Some(14) => "Terra Gelada",
            255 if matches!(j.f.campanha.fala_vegiemon(), Some((crate::campanha::CenaVegiemon::Planta,_))) => "Horta",
            255 if j.f.campanha.fala_vegiemon() == Some((crate::campanha::CenaVegiemon::Broto,5)) => "Selva Tropical",
            255 if j.pc.tinmon.is_some_and(|f| (4..=9).contains(&f.i)) => "Coral dos Tinmon",
            255 => "Cidade Arquivo",
            252 => &j.f.parceiro,
            _ => j.nome(id),
        }
        .to_owned();
        let txt = txt
            .replace("{jogador}", &j.f.jogador)
            .replace("{parceiro}", &j.f.parceiro);
        // A fuga continua durante as duas falas e a dupla caminha
        // mesmo se o jogador avançar depressa depois da partida do barco.
        use crate::campanha::CenaCanion::{NovaFortaleza,Resgate};
        let gesto = crate::campanha::fala_final_patamon(j) == Some(6)
            || matches!(j.f.campanha.fala_canion(),Some((NovaFortaleza,17)|(Resgate,13..=21)));
        let tempo = j.pc.tempo_fala;
        j.dizer(&nome, &txt);
        if gesto { j.pc.tempo_fala = tempo; }
        crate::campanha::abrir_plano_bosque(j);
        crate::campanha::abrir_plano_canion(j);
        crate::campanha::abrir_plano_fabrica(j);
        crate::campanha::abrir_plano_ninjamon(j);
        crate::campanha::abrir_plano_leomon(j);
        crate::campanha::abrir_plano_kokatorimon(j);
        crate::campanha::abrir_plano_etemon(j);
        crate::campanha::abrir_plano_vademon(j);
        crate::campanha::abrir_plano_garurumon(j);
        crate::campanha::abrir_plano_raro(j);
        return true;
    }
    false
}
pub fn painel(t: &mut Tela, j: &Jogo, a: &Atores) {
    if j.pc.tela == Grade {
        crate::icones::menu(t, j);
        if crate::pesca::disponivel(j) {
            crate::pesca::icone(t, j.escolha == 6)
        }
        return;
    }
    if j.pc.tela == Bonus {
        return crate::bonus::desenhar(t, j);
    }
    let f = &j.f;
    let c = &f.criacao;
    let dg = j.pc.tela == Digimon;
    if !matches!(j.pc.tela, Digimon | Jogador) {
        if j.pc.tela == SobreTreino {
            let nome = posto_treino(j);
            if area_treino(j) == Some(112) {
                let descricao = [
                    "Corra na pista para aumentar a velocidade e os PV máximos.",
                    "Empurre a rocha para aumentar os PV máximos e o ataque.",
                    "Resista aos golpes da luva para aumentar a defesa e a inteligência.",
                    "Golpeie a árvore para aumentar o ataque e a velocidade.",
                    "Aguente a queda de água para aumentar os PM máximos e a defesa.",
                    "Estude com seu parceiro para aumentar a inteligência e os PM máximos.",
                ][j.pc.posto];
                texto(t, nome, descricao);
                return;
            }
            let explicacao=match nome{
                "Empurrar a rocha"=>"Empurre a rocha para aumentar o máximo de PV.",
                "Golpear o boneco"=>"Golpeie o boneco para aumentar a força de ataque.",
                "Máquina de martelo"=>"Resista aos golpes do martelo para aumentar a defesa.",
                "Esteira"=>"Corra contra o movimento da esteira para aumentar a velocidade.",
                "Treino na sucata"=>"Concentre-se no meio do lixo para aumentar o máximo de PM.",
                "Bloco de gelo"=>"Empurre o bloco de gelo para aumentar o máximo de PV e a defesa do parceiro.",
                "Estalactites"=>"Pegue as estalactites que caem para aumentar a defesa e a velocidade.",
                _=>[
                "Acompanhe o ritmo dos golpes para aumentar a velocidade do seu parceiro.",
                "Resista às pancadas para aumentar o máximo de PV.",
                "Enfrente a cachoeira para aumentar a defesa.",
                "Empurre a pedra para aumentar a força de ataque.",
                "Concentre-se para aumentar o máximo de PM.",
                "Treine a inteligência para aprender técnicas e receber novas ordens de batalha."
            ][j.pc.posto]};
            texto(t, nome, explicacao);
        } else {
            let (titulo, opcoes): (&str, &[&str]) = match j.pc.tela {
                Dormir => ("Quer dormir?", &["Dormir e salvar", "Dormir"]),
                Sessao => ("Treinamento", &["Normal", "Treino bônus", "Sair"]),
                _ => (posto_treino(j), &["Começar", "Explicação", "Sair"]),
            };
            t.painel(170, 424, 940, 253);
            t.texto(213, 463, titulo, 25, SUN);
            for (i, n) in opcoes.iter().enumerate() {
                rotulo(t, 210, 499 + i as i32 * 54, 418, n, i == j.escolha)
            }
        }
        return;
    }
    t.dim(INK, 112);
    let tabs: &[&str] = if dg {
        &["Status", "Técnicas"]
    } else {
        &["Jogador", "Evolução", "Medalhas", "Cartas"]
    };
    for (i, n) in tabs.iter().enumerate() {
        let x = 191 + i as i32 * 216;
        t.caixa(
            x,
            46,
            207,
            62,
            12,
            if j.pc.aba == i { MINT } else { NAVY },
            256,
        );
        t.centro(x + 103, 72, n, 23, if j.pc.aba == i { INK } else { LIGHT });
    }
    t.painel(165, 96, 950, 555);
    match (dg, j.pc.aba) {
        (true, 0) => {
            t.texto(207, 135, "PERFIL", 17, SUN);
            if f.original {
                t.texto(329, 135, &format!("Geração {}    •    Vidas {} / 3", f.geracao(), f.vidas()), 18, MINT);
                t.texto(674, 135, &format!("Longevidade restante    {} h", f.longevidade()), 18, SUN);
            }
            t.texto(207, 179, "Nome", 21, LIGHT);
            t.texto(329, 179, &f.parceiro, 27, WHITE);
            t.texto(207, 220, "Digimon", 21, LIGHT);
            t.texto(329, 220, j.nome(f.amigo), 23, MINT);
            t.texto(674, 179, &format!("Idade     {}", f.idade()), 22, WHITE);
            t.texto(873, 179, &format!("Peso     {} G", c.peso), 22, WHITE);
            if let Some((d, h)) = f.horario_sono() {
                t.texto(
                    674,
                    220,
                    &format!(
                        "Sono     {:02}:{:02} – {:02}:{:02}",
                        d / 60,
                        d % 60,
                        h / 60,
                        h % 60
                    ),
                    20,
                    LIGHT,
                )
            }
            t.caixa(194, 250, 887, 2, 0, 0x416481, 256);
            t.texto(207, 284, "CONDIÇÃO", 17, SUN);
            t.texto(576, 284, "PARÂMETROS", 17, SUN);
            retrato(t, a, f.amigo, 0, j.tempo, 0.53, 370., 408., 201.);
            for (i, (nome, num)) in [("Felicidade", c.felicidade), ("Disciplina", c.disciplina)]
                .iter()
                .enumerate()
            {
                let y = 545 + 45 * i as i32;
                t.texto(208, y, nome, 19, WHITE);
                t.barra(
                    335,
                    y - 6,
                    162,
                    12,
                    *num as f32 / 100.,
                    if i == 0 { 0xff7690 } else { MINT },
                )
            }
            for (i, n) in ["PV", "PM", "Ataque", "Defesa", "Velocidade", "Inteligência"]
                .iter()
                .enumerate()
            {
                let y = 325 + 50 * i as i32;
                let valor = c.atributos[i];
                let num = match i {
                    0 => f.pv,
                    1 => f.pm,
                    _ => valor,
                };
                let max = if i < 2 { valor } else { 999 };
                t.texto(576, y + 5, n, 21, LIGHT);
                let cor = match i {
                    0 => 0xff7785,
                    1 => 0x70c9ff,
                    _ => MINT,
                };
                let label = if i < 2 {
                    format!("{num} / {max}")
                } else {
                    num.to_string()
                };
                t.texto(745, y, &label, 22, WHITE);
                t.barra(745, y + 17, 310, 7, num as f32 / max.max(1) as f32, cor)
            }
        }
        (true, _) => {
            t.texto(213, 146, "TÉCNICAS", 18, SUN);
            t.texto(694, 146, "PODER", 17, LIGHT);
            t.texto(876, 146, "PM", 17, LIGHT);
            let tecnicas = crate::combate::aprendidos(j);
            for (i, (g, n, p, m)) in tecnicas.iter().enumerate().skip(j.escolha / 5 * 5).take(5) {
                let y = 200 + 48 * (i % 5) as i32;
                if i == j.escolha {
                    t.caixa(201, y - 22, 862, 44, 11, 0x275373, 256)
                }
                if let Some(k) = j.f.equipados.iter().position(|e| e == g) {
                    t.caixa(216, y - 14, 29, 29, 7, MINT, 256);
                    t.centro(230, y, &(k + 1).to_string(), 18, INK)
                }
                t.texto(267, y, n, 22, WHITE);
                t.texto(694, y, &p.to_string(), 21, WHITE);
                t.texto(876, y, &m.to_string(), 21, MINT);
            }
            t.caixa(196, 435, 887, 2, 0, 0x416481, 256);
            t.texto(212, 469, "GOLPE FINAL", 18, SUN);
            if let Some((n, p)) = crate::combate::finalizador(j) {
                t.texto(267, 514, n, 24, WHITE);
                t.texto(694, 514, &p.to_string(), 22, WHITE)
            }
            t.texto(
                212,
                594,
                "X   Equipar ou retirar uma técnica     •     Até três por vez",
                19,
                MINT,
            )
        }
        (false, 0) => {
            t.texto(213, 150, "Nome", 22, LIGHT);
            t.texto(343, 150, &f.jogador, 30, WHITE);
            t.caixa(195, 189, 887, 2, 0, 0x416481, 256);
            retrato(t, a, 0, 0, j.tempo, 0.43, 369., 411., 365.);
            for (i, (n, v)) in [
                ("Nível", match f.campanha.nivel_treinador() {
                    n => format!("{n}    •    {}", ["Amador", "Novato", "Iniciante", "Intermediário", "Avançado", "Veterano", "Primeira classe", "Super", "Mestre", "Gênio", "Lenda"][n as usize]),
                }),
                ("Parceiro", f.parceiro.clone()),
                ("Bits", f.dinheiro.to_string()),
                (
                    "Horário",
                    format!("{:02}:{:02}", f.minutos as i32 / 60, f.minutos as i32 % 60),
                ),
                ("Prosperidade", f.campanha.prosperidade().to_string()),
                ("Medalhas", f.campanha.medalhas().count().to_string()),
            ]
            .iter()
            .enumerate()
            {
                let y = 254 + 62 * i as i32;
                t.texto(589, y, n, 22, LIGHT);
                t.texto(825, y, v, 23, WHITE);
            }
        }
        (false, 1) => {
            let n = f.criados.len().min(4);
            if n > 0 {
                let w = 880 / n as i32;
                for (i, &id) in f.criados.iter().rev().take(n).rev().enumerate() {
                    let x = 640 - w * (n as i32 - 1) / 2 + i as i32 * w;
                    let atual = id == f.amigo;
                    if i > 0 {
                        t.centro(x - w / 2, 346, ">", 26, MINT)
                    }
                    retrato(
                        t,
                        a,
                        id,
                        0,
                        j.tempo,
                        0.42,
                        x as f32,
                        340.,
                        (w as f32 - 32.).min(286.),
                    );
                    t.centro(x, 532, j.nome(id), 21, if atual { MINT } else { WHITE })
                }
            }
        }
        (false, 3) => return crate::campanha::comercio::album(t, j),
        (false, _) => {
            let (nx, ny, w, h) = (5, 3, 156, 124);
            for y in 0..ny {
                for x in 0..nx {
                    let (u, v) = (640 - nx * w / 2 + x * w, 364 - ny * h / 2 + y * h);
                    t.caixa(u, v, w - 9, h - 9, 9, NAVY, 256);
                    let indice = (y * nx + x) as usize;
                    if let Some((_,nome)) = f.campanha.medalhas().find(|&(i,_)| i==indice) {
                        let cx=u+w/2-4;
                        t.caixa(u+2,v+2,w-13,h-13,8,0x254263,256);
                        crate::medalha::desenhar(t,cx,v+46,82,j.tempo,indice);
                        t.centro(cx,v+97,nome,16,SUN);
                    } else {
                        t.centro(u + w / 2 - 4, v + h / 2 - 4, "?", 22, 0x527493);
                    }
                }
            }
        }
    }
    t.caixa(388, 653, 504, 47, 15, INK, 235);
    t.centro(
        640,
        678,
        "Esquerda e direita    Trocar de aba       Esc    Voltar",
        18,
        WHITE,
    )
}
