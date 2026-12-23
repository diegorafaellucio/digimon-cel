// Edição USA. O relógio da geração não se confunde com a idade da
// forma atual nem com o tempo da campanha (SLUS 800DD170..800DD1C4).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum Cena {
    Natural,
    Doenca,
    Derrota,
    Ultima,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Ciclo {
    horas: i32,
    vidas: u8,
    geracao: u8,
    nascimento: u32,
    pendente: Option<Cena>,
    rebaixado: bool,
    pub(crate) por_derrota: bool,
    ovo_sorteado: Option<usize>,
}

impl Default for Ciclo {
    fn default() -> Self {
        // Um cartão antigo não informa quantos dias foram passados como
        // cada forma. Conceder o prazo de entrada uma vez na leitura e
        // manter a idade aparente é a conversão conservadora do PC.
        Self {
            horas: 360,
            vidas: 3,
            geracao: 1,
            nascimento: 1,
            pendente: None,
            rebaixado: false,
            por_derrota: false,
            ovo_sorteado: None,
        }
    }
}

impl Ciclo {
    fn passar(&mut self, horas: u16, pulso: bool, c: &mut Criacao) {
        let extra = if pulso && c.felicidade < 80 {
            // 800A9044..800A90C4, a cada 4 horas civis no campo.
            1 + (80 - c.felicidade) / 50
        } else {
            0
        };
        self.horas = self.horas.saturating_sub(i32::from(horas) + extra).max(0);
        if c.saude.doente {
            c.saude.horas_doente = c.saude.horas_doente.saturating_add(horas);
        }
    }

    fn perder_vida(&mut self, motivo: Cena) {
        self.por_derrota = motivo == Cena::Derrota;
        self.vidas = self.vidas.saturating_sub(1);
        self.pendente = Some(if self.vidas == 0 {
            self.horas = 0;
            Cena::Ultima
        } else {
            motivo
        });
    }
}

// gp-6F80, 800A5198 e 800A5444. PV/PM máximos, ATQ, DEF, VEL, INT.
pub(crate) const OVOS: [u32; 4] = [1, 15, 29, 43];
const ATRIBUTOS_OVOS: [[i32; 6]; 4] = [
    [90, 110, 10, 11, 9, 10],
    [120, 100, 16, 8, 8, 6],
    [100, 140, 12, 6, 6, 8],
    [100, 120, 8, 8, 8, 8],
];

impl Ficha {
    pub(crate) fn somar_longevidade(&mut self, delta: i32) {
        if self.original && self.ciclo.pendente.is_none() {
            self.ciclo.horas = self
                .ciclo
                .horas
                .saturating_add(delta)
                .clamp(0, i16::MAX as i32);
        }
    }
    pub(crate) fn longevidade(&self) -> i32 {
        self.ciclo.horas.max(0)
    }
    pub(crate) fn geracao(&self) -> u8 {
        self.ciclo.geracao.clamp(1, 99)
    }
    pub(crate) fn vidas(&self) -> u8 {
        self.ciclo.vidas.min(3)
    }

    // 800ABA50..800ABB80, 80104634..80104698. Sem remoção de pilhas
    // enquanto a recuperação de objetos roubados não existir no PC.
    pub(crate) fn fim_de_batalha(&mut self, perdeu: bool) {
        if !self.original || self.ciclo.pendente.is_some() {
            return;
        }
        let c = &mut self.criacao;
        if perdeu {
            c.felicidade -= 30;
            c.disciplina -= 20;
            self.ciclo.perder_vida(Cena::Derrota);
        } else {
            c.felicidade -= 10;
            c.disciplina -= 6;
            // 800ABB68 soma dois e 800ABB74 chama 800A8E78, que
            // também acrescenta o custo comum à vitória e à fuga.
            c.cansaco += 2 + custo_de_batalha(self.pm);
        }
        c.normalizar();
    }

    // Só chamar com o controle de campo livre. 800A8F98 avalia o fim
    // natural antes da doença. A supressão na hora de acordar não pode
    // adiar uma derrota já registrada, nem criar duas mortes no retorno.
    pub(crate) fn verificar_ciclo(&mut self) -> Option<Cena> {
        if !self.original {
            return None;
        }
        if let Some(cena) = self.ciclo.pendente {
            return Some(cena);
        }
        if self.vidas() == 0 {
            self.ciclo.pendente = Some(Cena::Ultima);
        } else if self.criacao.hora_do_despertar == Some((self.minutos as u32 / 60) as u8) {
            // 800A8854..8870 e 800A8A3C..8A64. Ainda dá tempo de
            // oferecer um remédio durante a hora em que despertou.
            return None;
        } else if self.longevidade() == 0 {
            self.ciclo.pendente = Some(Cena::Natural);
        } else if self.doente() && self.criacao.saude.horas_doente >= 12 {
            self.criacao.saude.horas_doente = 0;
            self.ciclo.perder_vida(Cena::Doenca);
        }
        self.ciclo.pendente
    }

    pub(crate) fn sobreviver(&mut self) -> bool {
        let Some(Cena::Derrota | Cena::Doenca) = self.ciclo.pendente else {
            return false;
        };
        // DG.SCN 731792/732024 adiciona 9999 aos medidores, limitados
        // pelos máximos. O episódio de doença não consome uma 2ª vida.
        self.pv = self.max;
        self.pm = self.criacao.atributos[1];
        self.criacao.saude = Saude::default();
        if let Some(r) = rotina(self.amigo) {
            self.criacao.saude.ciclo(r, self.minutos as u32);
        }
        self.ciclo.pendente = None;
        self.ciclo.por_derrota = false;
        true
    }

    pub(crate) fn reduzir_nivel(&mut self) -> bool {
        if self.ciclo.pendente != Some(Cena::Ultima) {
            return false;
        }
        if !self.ciclo.rebaixado && self.campanha.nivel_treinador() > 0 {
            self.campanha.alterar_nivel(-1);
            self.ciclo.rebaixado = true;
        }
        self.ciclo.rebaixado
    }

    pub(crate) fn ovo_ultima_vida(&mut self) -> Option<usize> {
        if self.ciclo.pendente != Some(Cena::Ultima) {
            return None;
        }
        // 212/73 omite 1D64 (seletor). DOOA_REL 483C..4864 chama
        // rand() % 4 ao encontrar o ovo ainda não escolhido.
        if self.ciclo.ovo_sorteado.is_none() {
            self.ciclo.ovo_sorteado = Some(self.criacao.sortear(4) as usize);
        }
        self.ciclo.ovo_sorteado
    }

    pub(crate) fn nascer(&mut self, ovo: usize, nome: String) -> bool {
        let Some(cena @ (Cena::Natural | Cena::Ultima)) = self.ciclo.pendente else {
            return false;
        };
        let Some(&id) = OVOS.get(ovo) else {
            return false;
        };
        if cena == Cena::Ultima && self.ciclo.ovo_sorteado != Some(ovo) {
            return false;
        }
        let nivel = self.campanha.nivel_treinador();
        let mut atributos = ATRIBUTOS_OVOS[ovo];
        if cena == Cena::Natural {
            for (a, antigo) in atributos.iter_mut().zip(self.criacao.atributos) {
                *a += antigo * i32::from(nivel) / 100;
            }
        } else {
            self.criacao.esquecer_tecnicas(nivel);
        }

        let mut bebe = Criacao {
            atributos,
            treinos_infantis: self.criacao.treinos_infantis,
            aprendidos: self.criacao.aprendidos,
            sorte: self.criacao.sorte,
            ..Default::default()
        };
        bebe.associar(id, self.minutos as u32);
        self.ciclo = Ciclo {
            nascimento: self.dia,
            geracao: (self.geracao() + 1).min(99),
            ..Default::default()
        };
        self.amigo = id;
        self.parceiro = nome;
        self.campanha.parceiro(id);
        self.max = bebe.atributos[0];
        self.pv = self.max;
        self.pm = bebe.atributos[1];
        self.criacao = bebe;
        self.treino = [0; 6];
        self.fome = 83.;
        self.equipados.clear();
        if !self.criados.contains(&id) {
            self.criados.push(id);
        }
        true
    }
}

// SLUS 800A8E78..8F18. Para PM no intervalo válido, o quociente
// inteiro (máximo - atual) / máximo só chega a 1 com o medidor vazio.
fn custo_de_batalha(pm: i32) -> i32 {
    if pm == 0 { 15 } else { 5 }
}

impl Criacao {
    fn esquecer_tecnicas(&mut self, nivel: u8) {
        // DG.SCN 732952, 800FE438..800FE5AC. O nível já foi reduzido.
        // A rotina lê apenas 0..57. Preservamos os bits não sorteados,
        // inclusive vizinhos altos que a máscara de 16 bits aplicada
        // inadvertidamente à palavra de 32 em 800E67CC apagaria.
        let mut disponiveis: Vec<u8> = (0..58)
            .filter(|&k| self.aprendidos & (1u64 << k) != 0)
            .collect();
        let quantidade = (2 * usize::from(10 - nivel) * disponiveis.len() + 50) / 100;
        for _ in 0..quantidade {
            let i = self.sortear(disponiveis.len() as u32) as usize;
            let k = disponiveis.remove(i);
            self.aprendidos &= !(1u64 << k);
        }
        self.normalizar();
    }
}

#[cfg(test)]
mod testes_ciclo {
    use super::*;

    fn classica() -> Ficha {
        let mut f = Ficha {
            original: true,
            ..Default::default()
        };
        f.preparar_criacao();
        f.max = f.criacao.atributos[0];
        f.pv = f.max;
        f
    }

    #[test]
    fn migracao_sem_ciclo_e_gravacao_sem_renovar_vidas_ou_prazo() {
        let mut antigo = serde_json::to_value(classica()).unwrap();
        antigo.as_object_mut().unwrap().remove("ciclo");
        antigo["dia"] = 27.into();
        let mut f: Ficha = serde_json::from_value(antigo).unwrap();
        f.preparar_criacao();
        assert_eq!(
            (f.idade(), f.geracao(), f.vidas(), f.longevidade()),
            (26, 1, 3, 360)
        );
        f.fim_de_batalha(true);
        assert!(f.sobreviver());
        f.somar_longevidade(-221);
        f.fim_de_batalha(true);
        // Cartão temporário exclusivo do teste. Nenhum slot de jogo.
        let p = std::env::temp_dir().join(format!(
            "dw-ciclo-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        f.salvar(&p).unwrap();
        let mut relida = Ficha::ler(&p).unwrap();
        std::fs::remove_file(p).unwrap();
        relida.preparar_criacao();
        assert_eq!(relida.verificar_ciclo(), Some(Cena::Derrota));
        assert_eq!((relida.vidas(), relida.longevidade()), (1, 139));
        assert!(relida.sobreviver());
        assert!(!relida.sobreviver());
        assert!(relida.verificar_ciclo().is_none());
        assert_eq!((relida.vidas(), relida.longevidade()), (1, 139));
    }

    #[test]
    fn pulso_de_quatro_horas_e_hora_de_treino() {
        for (felicidade, custo) in [(80, 1), (79, 2), (31, 2), (30, 3), (-20, 4), (-100, 5)] {
            let mut f = classica();
            f.criacao.felicidade = felicidade;
            f.minutos = 719.95;
            f.tempo_criacao(1.);
            assert_eq!(f.longevidade(), 360);
            f.minutos = 720.1;
            f.tempo_criacao(1.);
            assert_eq!(f.longevidade(), 360 - custo);
            f.minutos = 960.;
            f.avancar_criacao(60., false);
            assert_eq!(f.longevidade(), 359 - custo);
        }
    }

    #[test]
    fn turno_copa_e_sono_nao_repetem_pulsos_de_campo() {
        for (inicio, custo) in [(15, 10), (60, 8), (11 * 60, 8), (23 * 60, 8)] {
            let mut f = classica();
            f.criacao.felicidade = 30;
            f.minutos = inicio as f32;
            f.turno_balcao();
            assert_eq!(f.longevidade(), 360 - custo);
            f.tempo_copa();
            assert_eq!(f.longevidade(), 354 - custo);
            assert_eq!(f.vidas(), 3);
        }
        let mut f = classica();
        f.minutos = 1438.;
        f.dormir(422, 600, 420);
        assert_eq!(f.longevidade(), 352);
    }

    #[test]
    fn doenca_em_doze_horas_cura_e_prioridade_do_fim_natural() {
        let mut f = classica();
        f.minutos = 60.;
        f.ingerir(68);
        assert_eq!(f.criacao.saude.horas_doente, 1);
        f.turno_balcao();
        for _ in 0..2 {
            f.repouso_clinica()
        }
        assert_eq!(f.criacao.saude.horas_doente, 11);
        assert_eq!(f.verificar_ciclo(), None);
        let mut curada = f.clone();
        curada.tratar(true).unwrap();
        curada.repouso_clinica();
        assert_eq!(curada.verificar_ciclo(), None);
        f.repouso_clinica();
        let mut natural = f.clone();
        natural.somar_longevidade(-500);
        natural.criacao.hora_do_despertar = Some(12);
        assert_eq!(natural.verificar_ciclo(), None);
        natural.minutos = 780.;
        assert_eq!(natural.verificar_ciclo(), Some(Cena::Natural));
        assert_eq!(natural.vidas(), 3);
        assert_eq!(f.verificar_ciclo(), Some(Cena::Doenca));
        assert_eq!(f.verificar_ciclo(), Some(Cena::Doenca));
        assert_eq!(f.vidas(), 2);
        assert!(f.sobreviver());
        assert!(!f.doente());
        assert_eq!((f.pv, f.pm), (800, 600));
    }

    #[test]
    fn sono_conta_a_doenca_e_garante_a_hora_do_despertar() {
        let mut f = classica();
        f.minutos = 17. * 60. + 55.;
        f.ingerir(68);
        f.repouso_clinica();
        f.repouso_clinica();
        assert_eq!(f.criacao.saude.horas_doente, 3);
        assert!(f.sono());
        f.repousar();
        // 19h55 a 4h soma nove viradas de hora, não oito horas completas.
        assert_eq!((f.minutos, f.longevidade()), (240., 349));
        assert_eq!(f.criacao.saude.horas_doente, 12);
        assert_eq!(f.verificar_ciclo(), None);
        assert_eq!(f.vidas(), 3);
        let mut curada = f.clone();
        curada.tratar(true).unwrap();
        curada.repouso_clinica();
        assert_eq!(curada.verificar_ciclo(), None);
        assert_eq!(curada.vidas(), 3);
        f.repouso_clinica();
        assert_eq!(f.verificar_ciclo(), Some(Cena::Doenca));
        assert_eq!(f.vidas(), 2);
    }

    #[test]
    fn derrota_na_hora_do_despertar_mantem_prioridade() {
        let mut f = classica();
        f.minutos = 19. * 60.;
        f.repousar();
        assert_eq!(f.criacao.hora_do_despertar, Some(4));
        f.fim_de_batalha(true);
        assert_eq!(f.verificar_ciclo(), Some(Cena::Derrota));
        assert_eq!(f.vidas(), 2);
    }

    #[test]
    fn quatro_ovos_herdam_maximos_sem_repetir_a_troca() {
        for (ovo, id) in [1, 15, 29, 43].into_iter().enumerate() {
            let mut f = classica();
            f.dia = 30;
            f.pv = 1;
            f.pm = 1;
            f.criacao.atributos = [1499, 5001, 233, 177, 633, 799];
            f.campanha.alterar_nivel(10);
            f.criacao.treinos_infantis = [6, 4, 1, 1, 2, 8];
            f.criacao.aprendidos = 0x1ffff_ffff;
            f.criacao.erros = 12;
            f.criacao.lutas = 99;
            f.criacao.cansaco = 85;
            f.ciclo.geracao = 99;
            f.somar_longevidade(-360);
            assert_eq!(f.verificar_ciclo(), Some(Cena::Natural));
            assert!(!f.nascer(4, "Erro".into()));
            assert!(f.nascer(ovo, "Bebe".into()));
            assert!(!f.nascer(ovo, "Erro".into()));
            let a = [149, 500, 23, 17, 63, 79];
            for (k, b) in a.into_iter().enumerate() {
                assert_eq!(f.criacao.atributos[k], ATRIBUTOS_OVOS[ovo][k] + b);
            }
            assert_eq!((f.pv, f.pm), (f.max, ATRIBUTOS_OVOS[ovo][1] + 500));
            assert_eq!(f.amigo, id);
            assert_eq!(f.parceiro, "Bebe");
            assert_eq!(f.criacao.treinos_infantis, [6, 4, 1, 1, 2, 8]);
            assert_eq!(f.criacao.aprendidos, 0x1ffff_ffff);
            assert_eq!(
                (f.criacao.cansaco, f.criacao.erros, f.criacao.lutas),
                (0, 0, 0)
            );
            assert_eq!(
                (f.geracao(), f.vidas(), f.longevidade(), f.idade()),
                (99, 3, 360, 0)
            );
            f.dia += 1;
            assert_eq!(f.idade(), 1);
        }
    }

    #[test]
    fn fuga_e_ultima_vida_preservam_a_bolsa_sem_herdar_atributos() {
        for (nivel, perda) in [(0, 12), (1, 12), (10, 1)] {
            let mut f = classica();
            let antes = serde_json::to_vec(&f.bolsa).unwrap();
            f.criacao.aprendidos = (1u64 << 58) - 1;
            f.campanha.alterar_nivel(nivel);
            f.fim_de_batalha(false);
            assert_eq!(
                (
                    f.vidas(),
                    f.criacao.felicidade,
                    f.criacao.disciplina,
                    f.criacao.cansaco
                ),
                (3, 40, 44, 7)
            );
            for _ in 0..2 {
                f.fim_de_batalha(true);
                f.fim_de_batalha(true);
                assert!(f.sobreviver());
            }
            f.fim_de_batalha(true);
            assert_eq!(f.verificar_ciclo(), Some(Cena::Ultima));
            assert_eq!(f.reduzir_nivel(), nivel > 0);
            f.reduzir_nivel();
            assert_eq!(i32::from(f.campanha.nivel_treinador()), (nivel - 1).max(0));
            let ovo = f.ovo_ultima_vida().unwrap();
            assert_eq!(Some(ovo), f.ovo_ultima_vida());
            assert!(f.nascer(ovo, "Novo".into()));
            assert_eq!(f.criacao.atributos, ATRIBUTOS_OVOS[ovo]);
            assert_eq!(f.criacao.tecnicas, 58 - perda);
            assert_eq!(serde_json::to_vec(&f.bolsa).unwrap(), antes);
            assert_eq!((f.geracao(), f.vidas()), (2, 3));
        }
    }
}
