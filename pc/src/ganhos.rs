// Edição americana, battleStatsGainsAndDrops e resetStatsAfterCombat.
// https://github.com/jype0/dw_decomp/blob/main/src/main/battle_ui.c#L127-L191
// https://github.com/jype0/dw_decomp/blob/main/src/main/battle_ui.c#L488-L496
// Ordem das seis colunas: PV, PM, ataque, defesa, velocidade, inteligência.
#[derive(Default, Clone, Copy)]
struct RegistroGanhos {
    pv_inicial: i32,
    ataques: i32,
    fortes: i32,
    bloqueios: i32,
    aplicado: bool,
}

impl RegistroGanhos {
    fn novo(pv_inicial: i32) -> Self {
        Self {
            pv_inicial,
            ..Self::default()
        }
    }

    fn calcular(
        self,
        parceiro: [i32; 6],
        pv: i32,
        rivais: &[[i32; 6]],
        mut sorteio: impl FnMut(i32) -> i32,
    ) -> [i32; 6] {
        let fator = match rivais.len() {
            1 => 10,
            2 => 12,
            3 => 16,
            _ => return [0; 6],
        };
        let mut ganhos = [0; 6];
        // O adversário de referência pode mudar a cada atributo. Nenhum
        // reforço temporário do combate entra nos valores de comparação.
        for i in 0..6 {
            let maior = rivais.iter().map(|r| r[i]).max().unwrap_or(0);
            let den = parceiro[i].max(1) * 10;
            let peso = maior * fator;
            if maior >= parceiro[i] {
                ganhos[i] = (peso + den - 1) / den;
            } else if sorteio(100) < peso * 100 / den {
                ganhos[i] = 1;
            }
        }

        // Segunda rodada, só para colunas ainda em zero. Um ataque concluído
        // conta uma vez mesmo se atingir os três oponentes. A perda é líquida
        // de curas, inclusive se o parceiro encerrar com mais PV do que entrou.
        let perda = self.pv_inicial - pv;
        let vida = parceiro[0].max(1);
        let chances = [
            perda * 100 / vida,
            self.ataques * 10,
            self.ataques * 10,
            self.fortes * 10,
            self.bloqueios * 10 + perda * 50 / vida,
            (self.ataques + self.fortes) * 5,
        ];
        for i in 0..6 {
            if ganhos[i] == 0 && sorteio(100) < chances[i] {
                ganhos[i] = 1;
            }
            // A barra do PS1 limita ao somar. No PC devolvemos diretamente o
            // delta efetivo, sem animar incrementos que excederiam o teto.
            let teto = if i < 2 { 9999 } else { 999 };
            ganhos[i] = ganhos[i].min((teto - parceiro[i]).max(0));
        }
        ganhos
    }
}

impl Duelo {
    fn ganhar_atributos(&mut self, j: &mut Jogo) -> [i32; 6] {
        if !j.f.original
            || j.f.pv <= 0
            || self.ganhos.aplicado
            || !(1..=3).contains(&self.rivais.len())
            || self.lados.len() != self.rivais.len() + 1
            || self.rivais.iter().any(|r| r.pv > 0)
        {
            return [0; 6];
        }
        let mut rivais = [[0; 6]; 3];
        for (i, rival) in self.rivais.iter().enumerate() {
            let lado = &self.lados[i + 1];
            let [atq, def, vel] = lado.base;
            rivais[i] = [rival.max, rival.mpmax, atq, def, vel, lado.int];
        }
        let ganhos = self.ganhos.calcular(
            j.f.criacao.atributos,
            j.f.pv,
            &rivais[..self.rivais.len()],
            |n| self.aleatorio(n),
        );
        self.ganhos.aplicado = true;
        // Somar à ficha sem reinicializar a criação, curar PV ou repor PM.
        for (valor, delta) in j.f.criacao.atributos.iter_mut().zip(ganhos) {
            *valor += delta;
        }
        j.f.max = j.f.criacao.atributos[0];
        ganhos
    }
}

#[cfg(test)]
mod testes_ganhos {
    use super::*;

    #[test]
    fn escolhe_o_maior_por_coluna_e_aplica_fator_do_grupo() {
        let inimigos = [
            [100; 6],
            [200, 50, 70, 400, 30, 200],
            [10, 40, 300, 40, 80, 50],
        ];
        let resultado = |n: usize| {
            RegistroGanhos::novo(100).calcular([100; 6], 100, &inimigos[..n], |_| {
                panic!("A comparação direta não sorteia")
            })
        };
        assert_eq!(resultado(1), [1; 6]);
        assert_eq!(resultado(2), [3, 2, 2, 5, 2, 3]);
        assert_eq!(resultado(3), [4, 2, 5, 7, 2, 4]);
    }

    #[test]
    fn sorteia_primeiro_as_comparacoes_e_depois_o_desempenho() {
        let registro = RegistroGanhos {
            ataques: 3,
            fortes: 2,
            bloqueios: 1,
            ..RegistroGanhos::novo(100)
        };
        let mut rolagens = [19, 20, 21, 22, 23, 24, 29, 30, 19, 34, 25].into_iter();
        let ganhos = registro.calcular([100; 6], 50, &[[20; 6]], |n| {
            assert_eq!(n, 100);
            rolagens.next().unwrap()
        });
        assert_eq!(ganhos, [1, 1, 0, 1, 1, 0]);
        assert_eq!(rolagens.next(), None);
    }

    #[test]
    fn considera_curas_e_limita_somente_o_aumento_efetivo() {
        let registro = RegistroGanhos::novo(40);
        let teto = [9999, 9999, 999, 999, 999, 999];
        let antes = [9999, 9998, 999, 998, 997, 996];
        assert_eq!(
            registro.calcular(antes, 30, &[teto; 3], |_| 0),
            [0, 1, 0, 1, 2, 2]
        );
        assert_eq!(registro.calcular([100; 6], 90, &[[0; 6]], |_| 0), [0; 6]);
    }

    #[test]
    fn so_paga_uma_vez_na_vitoria_classica_e_preserva_o_restante_da_ficha() {
        let mut j = testes::batalha(100);
        let mut luta = j.luta.take().unwrap();
        j.f.original = true;
        j.f.criacao.atributos = [100; 6];
        j.f.max = 100;
        j.f.pv = 42;
        j.f.pm = 17;
        luta.rivais[0].max = 100;
        luta.rivais[0].mpmax = 100;
        luta.lados[1].base = [100; 3];
        luta.lados[1].int = 100;
        let mut esperado = j.f.clone();
        assert_eq!(luta.ganhar_atributos(&mut j), [0; 6]);
        luta.rivais[0].pv = 0;
        j.f.original = false;
        assert_eq!(luta.ganhar_atributos(&mut j), [0; 6]);
        j.f.original = true;
        j.f.pv = 0;
        assert_eq!(luta.ganhar_atributos(&mut j), [0; 6]);
        j.f.pv = 42;
        assert_eq!(luta.ganhar_atributos(&mut j), [1; 6]);
        assert_eq!(luta.ganhar_atributos(&mut j), [0; 6]);
        esperado.criacao.atributos = [101; 6];
        esperado.max = 101;
        assert_eq!(
            serde_json::to_value(&j.f).unwrap(),
            serde_json::to_value(&esperado).unwrap()
        );
    }
}
