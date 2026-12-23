//! Efeitos transitórios da batalha americana, com os índices e chances dos
//! MOVE_DATA do disco. Cada participante mantém temporizadores independentes.
//! Referências: BTL_applyMoveStatus, BTL_tickStatusEffects, BTL_applyBuffMove
//! e BTL_selectConfusedMove em src/btl/battle_main.c de jype0/dw_decomp.
//! Durações em segundos conferidas em https://w.atwiki.jp/digimon_world/pages/73.html.
//! Só o relógio dos efeitos corre a 20 Hz. O duelo de PC continua a 30 Hz.

use super::*;
pub(super) const BOLHA: usize = 121;
const TRANSICAO: u16 = 65;

#[derive(Default, Clone, Copy)]
pub(super) struct Estado {
    veneno: u16,
    intervalo_arremesso: u8,
    bolhas_arremesso: [Option<(i32,i32,u8)>;2],
    confusao: u16,
    paralisia: u16,
    entrando: u16,
    plano: u16,
    // EFE 279 marca o estado no dano e aguarda a saída da reação.
    gota: bool,
    aguarda_reacao: bool,
    protegido: bool,
}

impl Estado {
    fn principal(self) -> u8 {
        if self.plano > 0 || self.gota {
            4
        } else if self.paralisia > 0 {
            3
        } else if self.confusao > 0 {
            2
        } else {
            u8::from(self.veneno > 0)
        }
    }
    pub(super) fn transformando(self) -> bool {
        !self.aguarda_reacao && (self.entrando > 0 ||
            (1..=TRANSICAO).contains(&self.plano) && !(self.gota && self.plano==TRANSICAO))
    }
    pub(super) fn obedece(self) -> bool {
        self.principal() < 2
    }
    pub(super) fn confuso(self) -> bool {
        self.principal() == 2
    }

    fn curar(&mut self) {
        // O escudo só impede a aplicação de novos estados. Não é consumido
        // pela cura. No PC a destransformação pelo disco é imediata.
        *self = Self {
            protegido: self.protegido,
            ..Self::default()
        };
    }

    fn tique(&mut self, atacando: bool) -> bool {
        self.paralisia = self.paralisia.saturating_sub(1);
        if self.confusao > 1 || !atacando {
            self.confusao = self.confusao.saturating_sub(1)
        }
        if self.entrando > 0 && !self.aguarda_reacao {
            self.entrando -= 1;
        } else if self.plano > 0 && !(self.plano == TRANSICAO + u16::from(!self.gota) && atacando) {
            self.plano -= 1;
            if self.plano==0 {self.gota=false;}
        }
        if self.veneno > 0 {
            self.veneno -= 1;
            if self.veneno == 0 {
                self.veneno = 100;
                return true;
            }
        }
        false
    }
}

pub(super) fn bonus(g: usize) -> Option<[i32; 3]> {
    // Ganhos percentuais de ATQ, DEF, VEL, sobre os atributos do duelo.
    match g {
        21 => Some([7, 8, 7]),
        30 => Some([25, 15, 15]),
        34 => Some([0, 20, 10]),
        41 => Some([30, 0, 0]),
        42 => Some([10, 5, 10]),
        _ => None,
    }
}

impl Combatente {
    pub(super) fn reforcar(&mut self, pct: [i32; 3]) {
        for (stat, valor) in [&mut self.atq, &mut self.def, &mut self.vel]
            .into_iter()
            .zip(pct)
        {
            *stat = (*stat + *stat * valor / 100).min(999);
        }
    }
}

impl Duelo {
    /// Ordem visual do jogo: achatamento, paralisia, confusão e veneno.
    pub fn condicao(&self, lado: usize) -> u8 {
        self.lados[lado].estado.principal()
    }
    pub fn achatamento(&self, lado: usize) -> f32 {
        let e = self.lados[lado].estado;
        let t = if e.entrando>0 {TRANSICAO-e.entrando} else {e.plano.min(TRANSICAO)};
        let t=t as f32 / TRANSICAO as f32;
        t * t * (3. - 2. * t)
    }
    pub fn reforco(&self) -> bool {
        bonus(self.atual).is_some() && matches!(self.fase, 1 | 2)
    }

    // SLUS 800A36D4. O cálculo de porcentagem usa a parte alta do produto.
    // Poop Spd Toss mantém o gerador do veneno também nos pulsos de dano.
    fn sorteio_estado_disco(&mut self,n:i32)->i32 {
        self.semente=self.semente.wrapping_mul(1103515245).wrapping_add(12345);
        (((self.semente >> 16) & 32767) as i32 * n) >> 15
    }

    // Em 53durlongo305+ a aplicação e os ciclos 54, 84, 114, ...
    // avançam a semente duas vezes além dos pulsos de dano. A simulação
    // independe da frequência com que o PC redesenha os sinais de veneno.
    fn bolha_arremesso(&mut self)->(i32,i32,u8) {
        // BTL +1C2DC e +1C2F8. Duas vagas por vítima bastam com
        // emissão a cada 30 ciclos e duração de 40.
        let mut eixo=||super::movimento::aleatorio_efeito(&mut self.semente,100)-50;
        (eixo(),eixo(),1)
    }
    pub(super) fn iniciar_bolhas_arremesso(&mut self) {
        for i in 0..self.lados.len() {
            let e=self.lados[i].estado;
            if e.intervalo_arremesso>0 && e.bolhas_arremesso[0].is_none() {
                self.lados[i].estado.bolhas_arremesso[0]=Some(self.bolha_arremesso());
            }
        }
    }
    pub(crate) fn bolhas_arremesso(&self,i:usize)->[Option<(i32,i32,u8)>;2] {
        self.lados[i].estado.bolhas_arremesso
    }

    pub(super) fn aplicar_estado(&mut self, lado: usize, g: &Golpe) -> Option<&'static str> {
        let mut e = self.lados[lado].estado;
        if e.protegido || g.chance==0 { return None; }
        let sorteio=if matches!(self.atual,7|22|23|50) {self.sorteio_estado_disco(100)} else {self.aleatorio(100)};
        if sorteio >= g.chance {
            return None;
        }
        // Um novo acerto não prolonga o efeito que já estava ativo.
        let texto = match g.efeito {
            1 if e.veneno == 0 => {
                // Em 32dur+ a aplicação acontece depois do tique do PC.
                // O disco já mostra 99 no ciclo do dano e pulsa em q160.
                // Poop Spd Toss tem o mesmo primeiro desconto (53jab9+).
                if self.atual==50 {
                    e.intervalo_arremesso=30;
                    // A primeira bolha é criada depois da fumaça do próprio ciclo.
                }
                e.veneno = if matches!(self.atual,32|50) {99} else {100};
                "Veneno"
            }
            2 if e.confusao == 0 => {
                // 31dur+ instala 222 e já mostra 221 no ciclo da reação.
                // O contador em movimento já descontou um ciclo. A pausa
                // da simulação suspende o relógio também em passar_efeitos.
                let base = if self.atual==14 {199} else {200};
                e.confusao = base + self.aleatorio(101) as u16;
                "Confusão"
            }
            3 if e.paralisia == 0 => {
                e.paralisia = if self.atual==7 {
                    199 + self.sorteio_estado_disco(41) as u16
                } else {200 + self.aleatorio(41) as u16};
                "Paralisia"
            }
            4 if e.plano == 0 && !e.gota => {
                // A entrada dura 65 tiques. A saída ocupa os últimos 65 dos
                // 224 a 304 tiques da segunda fase.
                e.entrando = TRANSICAO;
                e.gota=matches!(self.atual,22|23);
                e.aguarda_reacao=e.gota;
                if !e.gota {e.plano = 224 + self.aleatorio(81) as u16;}
                "Achatamento"
            }
            _ => return None,
        };
        self.lados[lado].estado = e;
        if g.efeito != 1 {
            self.lados[lado].distracao.limpar();
            self.lados[lado].espera = 0;
            if lado == 0 {
                self.armado = false;
                self.defesa = false
            }
        }
        Some(texto)
    }

    pub(super) fn passar_efeitos(&mut self, j: &mut Jogo) {
        // Dois tiques para cada três quadros. A animação do golpe final
        // suspende os relógios das condições.
        if self.quadro % 3 == 0 || self.especial {
            return;
        }
        for i in 0..self.lados.len() {
            if !self.vivo(i) {
                continue;
            }
            let atacando = self.fase != 0 && self.atacante() == i;
            let antes = self.lados[i].estado;
            // 49durlongo+ mostra 64 no último ciclo da reação (q66).
            // A duração aleatória só é sorteada ao completar a entrada (q130).
            if antes.aguarda_reacao && self.reacao_restante(i)<=1 {
                self.lados[i].estado.aguarda_reacao=false;
            }
            let em_acao=if antes.gota && antes.plano==TRANSICAO {
                self.acao_em_curso(i) || self.reacao_restante(i)>1
            } else {atacando};
            if antes.intervalo_arremesso>0 {
                for b in &mut self.lados[i].estado.bolhas_arremesso {
                    *b=b.and_then(|(x,z,n)|(n<40).then_some((x,z,n+1)));
                }
                self.lados[i].estado.intervalo_arremesso-=1;
                if antes.intervalo_arremesso==1 {
                    let anterior=self.lados[i].estado.bolhas_arremesso[0];
                    self.lados[i].estado.bolhas_arremesso=[Some(self.bolha_arremesso()),anterior];
                    self.lados[i].estado.intervalo_arremesso=30;
                }
            }
            let pulso=self.lados[i].estado.tique(em_acao);
            if antes.gota && antes.entrando==1 && self.lados[i].estado.entrando==0 {
                self.lados[i].estado.plano=224+self.sorteio_estado_disco(81) as u16;
            }
            if pulso {
                let perda = 1 + if antes.intervalo_arremesso>0 {
                    self.sorteio_estado_disco(3)
                } else {self.aleatorio(3)};
                let (vida, max, id) = if i == 0 {
                    (&mut j.f.pv, j.f.max, j.f.amigo)
                } else {
                    let n = &mut self.rivais[i - 1];
                    (&mut n.pv, n.max, n.id)
                };
                let dano = max * perda / 100;
                *vida = (*vida - dano).max(0);
                if self.fase == 0 {
                    self.msg = format!("Veneno   •   {} perdeu {dano} PV", j.nome(id));
                }
            }
            if antes.principal() >= 2 && self.lados[i].estado.principal() != antes.principal() {
                self.lados[i].distracao.limpar();
            }
            if antes.plano == 1 {
                self.lados[i].espera = 0
            }
        }
        self.defesa = self.ordem == Ordem::Defender && self.lados[0].estado.obedece();
    }
}

impl Duelo {
    /// O chamador já conferiu a posse e só consome o disco em caso de sucesso.
    pub(crate) fn disco(
        &mut self,
        f: &mut crate::jogo::Ficha,
        id: u8,
    ) -> Result<&'static str, &'static str> {
        let a = &mut self.lados[0];
        let e = &mut a.estado;
        if f.pv == 0 && !matches!(id, 11 | 12) {
            return Err("Use um disco de restauração.");
        }
        let msg = match id {
            8 | 9 => {
                let recupera = id == 9 && (f.pv < f.max || f.pm < f.criacao.atributos[1]);
                if e.principal() == 0 && !recupera {
                    return Err("Seu parceiro não precisa desse disco.");
                }
                if e.principal() >= 2 {
                    a.distracao.limpar();
                }
                e.curar();
                if id == 9 {
                    f.pv = (f.pv + 1500).min(f.max);
                    f.pm = (f.pm + 1500).min(f.criacao.atributos[1]);
                    "Condições removidas. PV e PM recuperados."
                } else {
                    "Condições de batalha removidas."
                }
            }
            10 => {
                if e.protegido {
                    return Err("A proteção já está ativa.");
                }
                e.protegido = true;
                "Proteção contra novas condições até o fim da luta."
            }
            11 | 12 => {
                if id == 11 && f.pv > 0 {
                    return Err("Use este disco quando os PV chegarem a zero.");
                }
                if id == 12 && f.pv == f.max && e.principal() == 0 {
                    return Err("Seu parceiro não precisa desse disco.");
                }
                if id == 12 {
                    e.curar()
                }
                f.pv = if id == 11 { (f.max / 2).max(1) } else { f.max };
                a.distracao.limpar();
                self.socorro = 0;
                self.acao = 0;
                "Seu parceiro recuperou os PV!"
            }
            15..=21 => {
                let mut mudou = false;
                // Discos individuais param a 130% do atributo de entrada.
                // No PC não se perde o excedente de um reforço anterior.
                for (k, stat) in [&mut a.atq, &mut a.def, &mut a.vel].into_iter().enumerate() {
                    if id != 18 && (id - 15) % 4 != k as u8 {
                        continue;
                    }
                    let teto = if id == 18 {
                        999
                    } else {
                        (a.base[k] * 13 / 10).min(999)
                    };
                    let novo = (*stat + if id >= 19 { 50 } else { 20 }).min(teto);
                    if novo > *stat {
                        *stat = novo;
                        mudou = true
                    }
                }
                if !mudou {
                    return Err("Esse atributo já alcançou o limite do disco.");
                }
                "Reforço ativo até o fim da batalha."
            }
            _ => return Err("Disco incompatível."),
        };
        self.defesa = self.ordem == Ordem::Defender && a.estado.obedece();
        Ok(msg)
    }

    // A prioridade visual da transformação é distinta da dos indicadores.
    // Todas as condições presentes ficam visíveis no painel ao mesmo tempo.
    pub(super) fn indicadores(&self, t: &mut Tela, lado: usize, x: i32) {
        let c = self.lados[lado];
        let e = c.estado;
        let mut dx = x;
        let mut etiqueta = |texto: &str, cor: u32, w: i32, fracao: f32| {
            t.caixa(dx, 134, w, 28, 9, INK, 242);
            t.centro(dx + w / 2, 147, texto, 14, cor);
            t.caixa(
                dx + 7,
                158,
                ((w - 14) as f32 * fracao.clamp(0., 1.)) as i32,
                2,
                1,
                cor,
                240,
            );
            dx += w + 4;
        };
        if e.veneno > 0 {
            etiqueta("Veneno", 0xdba2ff, 69, e.veneno as f32 / 100.)
        }
        if e.confusao > 0 {
            etiqueta("Confusão", 0xffacd4, 83, e.confusao as f32 / 300.)
        }
        if e.paralisia > 0 {
            etiqueta("Paralisia", SUN, 75, e.paralisia as f32 / 240.)
        }
        if e.plano > 0 || e.gota {
            etiqueta(
                "Achatado",
                0x91ccff,
                82,
                if e.gota && e.entrando>0 {1.} else {(e.plano + e.entrando) as f32 / 369.},
            )
        }
        if e.protegido {
            etiqueta("Proteção", MINT, 81, 1.)
        }
        let mut dx = x + 412;
        for (nome, valor) in [
            ("VEL", c.vel - c.base[2]),
            ("DEF", c.def - c.base[1]),
            ("ATQ", c.atq - c.base[0]),
        ] {
            if valor > 0 {
                let y = if e.principal() > 0 || e.protegido {
                    166
                } else {
                    134
                };
                t.caixa(dx - 85, y, 94, 28, 9, INK, 242);
                t.centro(dx - 38, y + 14, &format!("{nome} +{valor}"), 14, MINT);
                dx -= 98;
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::super::testes::{batalha, quadro};
    use super::*;

    fn aplicar(j: &mut Jogo, lado: usize, id: usize) {
        let l = j.luta.as_mut().unwrap();
        l.semente = 6; // A primeira rolagem é 2, inferior a todas as chances positivas.
        assert!(l.aplicar_estado(lado, &j.regras.golpes[id]).is_some());
    }

    fn mochila(j: &mut Jogo, itens: serde_json::Value) {
        j.f.bolsa = serde_json::from_value(itens).unwrap();
    }

    #[test]
    fn identificadores_e_chances_do_disco() {
        let j = batalha(100);
        let mut contagem = [0; 5];
        for (id, g) in j.regras.golpes.iter().enumerate() {
            contagem[g.efeito as usize] += 1;
            assert_eq!(g.chance != 0, g.efeito != 0);
            assert_eq!(g.alcance == 4, bonus(id).is_some());
        }
        assert_eq!(contagem, [84, 6, 8, 15, 9]);
        assert_eq!(j.regras.golpes[37].chance, 40);
        assert_eq!(j.regras.golpes[BOLHA].pm, 0);
    }

    #[test]
    fn veneno_por_golpe_e_dano_periodico() {
        let mut j = batalha(70);
        j.f.amigo = 32;
        j.f.aprender(37);
        let mut l = Duelo::novo(&j, 3, (288., 211.), 0, None);
        l.semente = 0;
        l.fase = 1;
        l.atual = 37; // Poison Claw
        l.lados[1].ritmo = 0;
        let mut som = Som::silencioso();
        l.acertar(&mut j, &mut som);
        assert!(l.acertou);
        assert_eq!(l.condicao(1), 1);
        let antes = l.ativo().pv;
        l.fase = 0;
        l.ordem = Ordem::Defender;
        l.lados[1].espera = 500;
        for _ in 0..148 {
            l.tick(&mut j, &mut som);
        }
        assert_eq!(l.ativo().pv, antes);
        l.tick(&mut j, &mut som);
        assert!([1, 2, 3]
            .iter()
            .any(|n| antes - l.ativo().pv == l.ativo().max * n / 100));
        assert_eq!(l.lados[1].estado.veneno, 100);
        let mut bloqueado = Duelo::novo(&j, 3, (288., 211.), 0, None);
        bloqueado.defesa = true;
        bloqueado.fase = 2;
        bloqueado.atual = 37;
        bloqueado.acertar(&mut j, &mut som);
        assert!(!bloqueado.acertou);
        assert_eq!(bloqueado.condicao(0), 0);
    }

    #[test]
    fn nocaute_por_veneno_credita_uma_unica_vitoria_na_ilha() {
        let mut j = batalha(70);
        j.luta = Some(Duelo::novo(&j, 3, (288., 211.), 0, Some(109)));
        let mut som = Som::silencioso();
        aplicar(&mut j, 1, 35);
        let l = j.luta.as_mut().unwrap();
        l.rivais[0].pv = 1;
        l.lados[1].estado.veneno = 1;
        let xp = j.f.xp;
        quadro(&mut j, &mut som, 0);
        assert_eq!(j.luta.as_ref().unwrap().fase, 3);
        assert_eq!(j.f.derrotou.len(), 1);
        for _ in 0..55 {
            if j.luta.is_none() {
                break;
            }
            quadro(&mut j, &mut som, 0);
        }
        assert_eq!(j.f.xp, xp + 32);
        assert_eq!(j.f.criacao.lutas, 1);
        assert_eq!(j.modo, Modo::Atlas);
        assert!(j.luta.is_none());
    }

    #[test]
    fn veneno_em_reserva_continua_e_nao_encerra_o_grupo() {
        let mut j = batalha(300);
        j.f.original = true;
        let n = j.elenco.em(102, 8);
        let mut l = Duelo::novo(&j, 94, n[0].p, 0, Some(102));
        l.reunir(&j, &n[1..], n[0].p);
        l.lados[3].estado.veneno = 1;
        l.rivais[2].pv = 1;
        let mut s = Som::silencioso();
        l.tick(&mut j, &mut s);
        assert_eq!(l.rivais[2].pv, 0);
        assert_eq!(l.sobreviventes(), 2);
        assert!(j.f.derrotou.is_empty());
        l.lados[2].estado.paralisia = 20;
        l.selecionar_alvo(&j);
        assert_eq!(l.foco, 2);
        l.lados[0].estado.paralisia = 1;
        l.mudar_alvo();
        assert_eq!(l.foco, 2);
        l.lados[0].estado.tique(false);
        l.mudar_alvo();
        l.selecionar_alvo(&j);
        assert_eq!(l.foco, 1);
    }

    #[test]
    fn estados_sobrepostos_e_bolha_sem_pm() {
        let mut j = batalha(70);
        for (id, estado) in [(35, 1), (14, 2), (8, 3), (28, 4)] {
            aplicar(&mut j, 0, id);
            assert_eq!(j.luta.as_ref().unwrap().condicao(0), estado);
        }
        let mut l = j.luta.take().unwrap();
        let e = &l.lados[0].estado;
        assert!((200..=300).contains(&e.confusao));
        assert!((200..=240).contains(&e.paralisia));
        assert!((224..=304).contains(&e.plano));
        j.f.pm = 0;
        assert_eq!(l.tecnica(&j, 0), None);
        for _ in 0..65 {
            l.lados[0].estado.tique(false);
        }
        assert_eq!(l.achatamento(0), 1.);
        assert_eq!(l.tecnica(&j, 0), Some(BOLHA));
        let t = l.lados[0].estado.plano;
        for _ in 0..t - TRANSICAO {
            l.lados[0].estado.tique(false);
        }
        assert_eq!(l.tecnica(&j, 0), None);
        for _ in 0..TRANSICAO + 40 {
            l.lados[0].estado.tique(false);
        }
        assert_eq!(l.condicao(0), 1);
        assert_eq!(l.achatamento(0), 0.);
    }

    #[test]
    fn arremesso_veneno_dez_onze_protecao_quatro_pulsos() {
        let dados=batalha(400);
        let g=&dados.regras.golpes[50];
        assert_eq!((g.efeito,g.chance,g.poder,g.pm),(1,11,122,96));
        let mut j=batalha(400);
        j.f.max=400;
        j.f.pv=400;
        let mut l=j.luta.take().unwrap();
        l.atual=50;
        // 53peso9+ e 53durlongo305+ imediatamente antes do sorteio.
        l.semente=3484650263;
        assert_eq!(l.aplicar_estado(0,g),None);
        assert_eq!(l.semente,2392681220);
        l.semente=3703915391;
        assert_eq!(l.aplicar_estado(0,g),Some("Veneno"));
        // Depois da chance, duas chamadas extras no ciclo do estado.
        assert_eq!(l.semente,2378735436);
        for _ in 0..8 {super::super::movimento::aleatorio_efeito(&mut l.semente,8);}
        l.iniciar_bolhas_arremesso();
        assert_eq!(l.bolhas_arremesso(0)[0],Some((14,27,1)));
        assert_eq!(l.lados[0].estado.intervalo_arremesso,30);
        assert_eq!(l.lados[0].estado.veneno,99);
        let mut pv=400;
        let mut q=24;
        for (ciclo,entrada,saida,perda) in [(123,1928819935,1551033644,12),
            (223,4019320918,1666523351,12),(323,3151568553,3263151150,8),
            (423,3392611078,2194271687,4)] {
            // O ciclo zero de cada trio de quadros da tela não avança o relógio.
            l.quadro=3;
            l.passar_efeitos(&mut j);
            l.quadro=1;
            while q<ciclo-1 {
                let anterior=l.semente;
                l.passar_efeitos(&mut j);
                q+=1;
                let mut esperado=anterior;
                if (q-24)%30==0 {
                    for _ in 0..2 {esperado=esperado.wrapping_mul(1103515245).wrapping_add(12345);}
                }
                assert_eq!(l.semente,esperado,"ciclo {q}");
                let n=l.bolhas_arremesso(0).into_iter().flatten().count();
                assert_eq!(n,if q>=54 && (q-24)%30<10 {2} else {1},"q{q}");
                assert_eq!(j.f.pv,pv);
            }
            assert_eq!(l.lados[0].estado.veneno,1);
            l.semente=entrada;
            l.passar_efeitos(&mut j);
            q+=1;
            pv-=perda;
            assert_eq!(l.semente,saida);
            assert_eq!(l.lados[0].estado.veneno,100);
            assert_eq!(j.f.pv,pv);
        }
        assert_eq!(l.condicao(0),1);
        l.disco(&mut j.f,8).unwrap();
        assert_eq!(l.condicao(0),0);
        l.disco(&mut j.f,10).unwrap();
        l.semente=3703915391;
        assert_eq!(l.aplicar_estado(0,g),None);
        assert_eq!(l.semente,3703915391);
    }

    #[test]
    fn meltdown_paralisia_primeiro_desconto_e_protecao() {
        let j=batalha(400);
        let g=&j.regras.golpes[7];
        assert_eq!((g.acerto,g.chance,g.pm,g.poder,g.efeito),(86,24,318,400,3));
        // Semente antes do teste de estado em q48. As quatro durações
        // positivas são dos duelos com 5, 12, 47 e 56. Centarumon falha.
        for (semente,duracao) in [(9272436,225),(2539337804,199),
            (1349125217,228),(3094877357,232),(694190955,0),(18,0)] {
            let mut l=batalha(400).luta.take().unwrap();
            l.atual=7;
            l.semente=semente;
            assert_eq!(l.aplicar_estado(0,g).is_some(),duracao>0);
            assert_eq!(l.lados[0].estado.paralisia,duracao);
            if duracao==0 {continue;}
            for _ in 1..duracao {l.lados[0].estado.tique(false);}
            assert_eq!(l.condicao(0),3);
            l.semente=53; // 23 passa na probabilidade, mas não renova o contador.
            assert_eq!(l.aplicar_estado(0,g),None);
            l.lados[0].estado.tique(true);
            assert_eq!(l.condicao(0),0);
            l.lados[0].estado.protegido=true;
            l.semente=53;
            assert_eq!(l.aplicar_estado(0,g),None);
            assert_eq!(l.semente,53);
            l.lados[0].estado.protegido=false;
            assert_eq!(l.aplicar_estado(0,g),Some("Paralisia"));
        }
    }
    #[test]
    fn aurora_achatamento_limite_e_duracao() {
        let mut j=batalha(400);
        let mut l=j.luta.take().unwrap();
        let dados=batalha(400);
        let g=&dados.regras.golpes[22];
        assert_eq!((g.acerto,g.chance,g.pm,g.poder,g.efeito),(81,24,258,430,4));
        l.atual=22;
        l.semente=1842054075;
        assert_eq!(l.aplicar_estado(0,g),None);
        l.semente=1333823404;
        assert_eq!(l.aplicar_estado(0,g),Some("Achatamento"));
        assert_eq!(l.semente,2652396661);
        l.semente=3238403228;
        l.quadro=1;
        for _ in 0..64 {l.passar_efeitos(&mut j);}
        assert_eq!(l.semente,3238403228);
        assert_eq!(l.lados[0].estado.entrando,1);
        l.passar_efeitos(&mut j);
        assert_eq!(l.lados[0].estado.plano,270);
        assert_eq!(l.semente,3371820709);
        for _ in 0..205 {l.lados[0].estado.tique(false);}
        for _ in 0..11 {l.lados[0].estado.tique(true);}
        assert_eq!(l.lados[0].estado.plano,65);
        for _ in 0..65 {l.lados[0].estado.tique(false);}
        assert_eq!(l.condicao(0),0);
        l.disco(&mut j.f,10).unwrap();
        l.semente=1333823404;
        assert_eq!(l.aplicar_estado(0,g),None);
        assert_eq!(l.semente,1333823404);
    }
    #[test]
    fn lagrima_limite_protecao_duracao_e_cura() {
        let mut j=batalha(400);
        let mut l=j.luta.take().unwrap();
        let dados=batalha(400);
        let g=&dados.regras.golpes[23];
        assert_eq!((g.acerto,g.chance),(44,46));
        l.atual=23;
        l.semente=106; // 46, fora da chance
        assert_eq!(l.aplicar_estado(0,g),None);
        for (semente,total) in [(109,224),(72,304),(3298309937,258)] {
            l.semente=69; // 45, último caso incluído
            assert!(l.aplicar_estado(0,g).is_some());
            assert_eq!(l.condicao(0),4);
            l.semente=69;
            assert_eq!(l.aplicar_estado(0,g),None);
            l.semente=semente;
            l.quadro=1;
            for _ in 0..64 {l.passar_efeitos(&mut j);}
            assert_eq!(l.semente,semente);
            assert_eq!(l.lados[0].estado.entrando,1);
            l.passar_efeitos(&mut j);
            assert_eq!(l.lados[0].estado.plano,total);
            if total==258 {assert_eq!(l.semente,914791958);}
            for _ in 0..total-65 {l.lados[0].estado.tique(false);}
            for _ in 0..27 {l.lados[0].estado.tique(true);}
            assert_eq!(l.lados[0].estado.plano,65);
            for _ in 0..65 {l.lados[0].estado.tique(false);}
            assert_eq!(l.condicao(0),0);
        }
        l.semente=69;
        assert!(l.aplicar_estado(0,g).is_some());
        l.disco(&mut j.f,8).unwrap();
        assert_eq!(l.condicao(0),0);
        l.disco(&mut j.f,10).unwrap();
        l.semente=69;
        assert_eq!(l.aplicar_estado(0,g),None);
        assert_eq!(l.semente,69);
    }

    #[test]
    fn tempestade_confusao_duracao_limites_e_sem_renovacao() {
        // Sementes locais que reproduzem os valores sorteados nas lutas
        // 31rng8817+, 31rng2477+, 31rng6587+, 31dur+ e 33dur+.
        for (semente, restante) in [(403,199), (3044,299), (13,0), (11926,221), (23659,288)] {
            let mut j=batalha(400);
            let mut l=j.luta.take().unwrap();
            let g=&j.regras.golpes[14];
            assert_eq!(g.chance,60);
            l.atual=14;
            l.semente=semente;
            assert_eq!(l.aplicar_estado(0,g).is_some(),restante!=0);
            assert_eq!(l.lados[0].estado.confusao,restante);
            if restante==0 {continue;}
            l.lados[0].estado.tique(false);
            l.semente=3044;
            assert_eq!(l.aplicar_estado(0,g),None);
            assert_eq!(l.lados[0].estado.confusao,restante-1);
            for _ in 1..restante {l.lados[0].estado.tique(false);}
            assert!(!l.lados[0].estado.confuso());
        }
    }

    #[test]
    fn confusao_ignora_comando_e_paralisia_bloqueia_o_final() {
        let mut j = batalha(400);
        aplicar(&mut j, 0, 14);
        let mut l = j.luta.take().unwrap();
        l.ordem = Ordem::Defender;
        assert_eq!(l.tecnica(&j, 0), Some(2));
        l.lados[0].carga = l.lados[0].meta;
        l.armado = true;
        j.luta = Some(l);
        aplicar(&mut j, 0, 8);
        let mut l = j.luta.take().unwrap();
        assert!(!l.armado);
        assert_eq!(l.tecnica(&j, 0), None);
        let duracao = l.lados[0].estado.paralisia;
        l.semente = 6;
        l.lados[0].estado.tique(false);
        assert!(l.aplicar_estado(0, &j.regras.golpes[8]).is_none());
        assert_eq!(l.lados[0].estado.paralisia, duracao - 1);
    }

    #[test]
    fn multiuso_protecao_e_onipotente_por_teclas() {
        let mut j = batalha(70);
        let mut som = Som::silencioso();
        mochila(&mut j, serde_json::json!({"8":1,"10":1}));
        for tecla in [MENU, OK] {
            quadro(&mut j, &mut som, tecla)
        }
        assert_eq!(bolsa::quantidade(&j.f, 8), 1);
        aplicar(&mut j, 0, 35);
        aplicar(&mut j, 0, 8);
        for tecla in [MENU, OK, MENU, OK] {
            quadro(&mut j, &mut som, tecla)
        }
        assert_eq!(bolsa::quantidade(&j.f, 8), 0);
        assert_eq!(bolsa::quantidade(&j.f, 10), 0);
        let l = j.luta.as_mut().unwrap();
        assert_eq!(l.condicao(0), 0);
        l.semente = 6;
        assert!(l.aplicar_estado(0, &j.regras.golpes[35]).is_none());
        j.luta = Some(Duelo::novo(&j, 3, (288., 211.), 0, None));
        aplicar(&mut j, 0, 28);
        mochila(&mut j, serde_json::json!({"9":1}));
        j.f.max = 3200;
        j.f.criacao.atributos[1] = 3200;
        j.f.pv = 200;
        j.f.pm = 100;
        for tecla in [MENU, OK] {
            quadro(&mut j, &mut som, tecla)
        }
        assert_eq!((j.f.pv, j.f.pm), (1700, 1600));
        assert_eq!(j.luta.as_ref().unwrap().condicao(0), 0);
        assert_eq!(bolsa::quantidade(&j.f, 9), 0);
    }

    #[test]
    fn restauracao_durante_a_contagem() {
        for (id, pv) in [(11, 400), (12, 800)] {
            let mut j = batalha(70);
            let mut som = Som::silencioso();
            mochila(&mut j, serde_json::json!({(id.to_string()):1}));
            j.f.pv = 0;
            quadro(&mut j, &mut som, 0);
            assert_eq!(j.luta.as_ref().unwrap().socorro, 150);
            quadro(&mut j, &mut som, OK);
            assert_eq!(j.f.pv, pv);
            assert_eq!(j.f.criacao.lutas, 0);
            assert_eq!(j.luta.as_ref().unwrap().socorro, 0);
            assert_eq!(bolsa::quantidade(&j.f, id), 0);
        }
    }

    #[test]
    fn reforco_nao_acerta_o_inimigo_nem_altera_a_ficha() {
        let mut j = batalha(70);
        j.f.aprender(41);
        let mut l = Duelo::novo(&j, 3, (288., 211.), 0, None);
        let inicial = j.f.criacao.atributos;
        let pv = l.ativo().pv;
        l.fase = 1;
        l.atual = 41;
        let pm = j.f.pm;
        l.acertar(&mut j, &mut Som::silencioso());
        assert_eq!(l.lados[0].atq, 104);
        assert_eq!(l.lados[0].reforcos, 0);
        assert_eq!(l.ativo().pv, pv);
        assert_eq!(pm - j.f.pm, 66);
        l.ordem = Ordem::Tecnica(1);
        assert_eq!(l.tecnica(&j, 0), Some(2));
        assert!(l.disco(&mut j.f, 15).is_err());
        l.disco(&mut j.f, 18).unwrap();
        assert_eq!(l.lados[0].atq, 124);
        assert_eq!(j.f.criacao.atributos, inicial);
    }
}
