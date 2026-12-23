//! Aurora Freeze (22), EFE 278. A posição da peça 1 e os pés dos
//! adversários são coordenadas inteiras do mundo, no ciclo de 20 Hz.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Aurora {
    pub centro: Option<[i32; 3]>,
    pub fim_raiz: Option<i32>,
    pub fim: Option<i32>,
    pub som: Option<u8>,
    pub parar_voz: bool,
    pub cobertura: u8,
    anterior: i32,
}

impl Aurora {
    // API5A compara quadrados no plano. O alvo pode estar acima da neve.
    pub(super) fn toca(centro: [i32; 3], pe: [i32; 3], raio: i32) -> bool {
        let dx = i64::from(centro[0]) - i64::from(pe[0]);
        let dz = i64::from(centro[2]) - i64::from(pe[2]);
        let r = i64::from(raio);
        dx * dx + dz * dz <= 4_000_000 + r * r
    }

    // O chamador fornece a peça 1 já rotacionada e exclui o autor e os
    // inativos da máscara. O cálculo de dano e defesa ocorre na fila.
    pub(super) fn passo(&mut self, q: i32, corte: bool, junta: [i32; 3],
        marcados: u8, candidatos: impl FnOnce([i32; 3]) -> u8) -> u8 {
        self.som = None;
        self.parar_voz = false;
        self.cobertura = 0;
        if self.fim.is_some() || q <= self.anterior { return 0; }
        debug_assert_eq!(q, self.anterior + 1);
        self.anterior = q;
        if self.fim_raiz.is_none() {
            if !corte {
                self.centro = Some(junta);
                self.som = match q { 1 => Some(33), 30 => Some(30), _ => None };
            }
            if corte || q == 56 {
                self.fim_raiz = Some(q);
                self.parar_voz = q > 1;
                if corte && q <= 36 {
                    self.fim = Some(q);
                    return 0;
                }
            }
        }
        // A partir de q37, o filho sobrevive ao cancelamento da raiz.
        if q == 64 {
            self.cobertura = candidatos(self.centro.expect("centro de Aurora Freeze"));
            let fila = self.cobertura & !marcados;
            if fila != 0 { self.som = Some(7); }
            return fila;
        }
        if q == 93 { self.fim = Some(q); }
        0
    }
}

#[cfg(test)]
mod testes {
    use super::Aurora;
    #[test]
    fn aurora_limites_no_plano() {
        for (p, esperado) in [([2000, 0, 120],true), ([2000, 0, 121],false),
            ([-2003, 1000, 0],true), ([-2004, 0, 0],false)] {
            assert_eq!(Aurora::toca([0;3],p,120),esperado);
        }
    }
    #[test]
    fn aurora_janela_de_corte_e_fila_unica() {
        for corte in 2..=95 {
            let mut a = Aurora::default();
            let mut sons = Vec::new();
            let mut voz = Vec::new();
            let mut fila = Vec::new();
            for q in 1..=99 {
                let bits = a.passo(q, corte == q, [q;3], 2, |_| 7);
                if let Some(som) = a.som { sons.push((q,som)); }
                if a.parar_voz { voz.push(q); }
                if bits != 0 { fila.push((q,bits)); }
            }
            assert_eq!(a.centro,Some([(corte-1).min(56);3]));
            assert_eq!(voz,[corte.min(56)]);
            assert_eq!(a.fim,Some(if corte<=36 {corte} else {93}));
            let mut esperado = vec![(1,33)];
            if corte>30 {esperado.push((30,30));}
            if corte>36 {esperado.push((64,7));}
            assert_eq!(sons,esperado);
            if corte>36 {assert_eq!(fila,[(64,5)]);} else {assert!(fila.is_empty());}
        }
    }
}
