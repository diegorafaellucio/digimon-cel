//! Poison Powder, EFE 288. A raiz cuida do gesto e solta três nuvens.
//! O filho único de q11 espera até q60 para escolher todos os alvos.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Veneno {
    /// Filho físico vivo em q11..59, se a primeira emissão aconteceu.
    pub liberado: bool,
    cortado: bool,
    /// Pedido de 11 partículas na junta atual, independente dos contatos.
    pub emissao: bool,
    /// Último ciclo inclusive. Processar a fila antes de remover o golpe.
    pub fim: Option<i32>,
    pub impactos: [[i32; 3]; 4],
}

impl Veneno {
    /// Um passo por ciclo desde q1. Interrupção significa reação do autor,
    /// não a simples troca para a pose de repouso no fim do clipe.
    /// Cada alvo elegível traz a junta 1 mundial fechada em q59 e o rumo
    /// lido em q60. Incluir aliados, excluir o autor e entidades inativas.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        marcados: u8,
        alvos: [Option<([i32; 3], i32)>; 4],
    ) -> u8 {
        self.emissao = false;
        self.impactos = [[0; 3]; 4];
        if self.fim.is_some() {
            return 0;
        }
        self.cortado |= interrompido;
        if q <= 11 && self.cortado {
            self.fim = Some(q);
            return 0;
        }
        if q == 11 {
            self.liberado = true;
        }
        self.emissao = self.liberado && !self.cortado && matches!(q, 11 | 21 | 31);
        if q < 60 {
            return 0;
        }
        self.fim = Some(q);
        if !self.liberado || q > 60 {
            return 0;
        }
        self.liberado = false;
        let mut fila = 0;
        for (i, alvo) in alvos.into_iter().enumerate() {
            if marcados & (1 << i) == 0 {
                if let Some((osso, rumo)) = alvo {
                    self.impactos[i] = super::Perfume::ponto(osso, rumo);
                    fila |= 1 << i;
                }
            }
        }
        fila
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const ALVO: Option<([i32; 3], i32)> = Some(([800, -98, 1300], 2986));
    #[test]
    fn janela_da_primeira_nuvem_e_ultimos_lotes() {
        for (corte, lotes) in [
            (10, 0),
            (11, 0),
            (12, 1),
            (21, 1),
            (22, 2),
            (31, 2),
            (32, 3),
            (61, 3),
        ] {
            let mut f = Veneno::default();
            let mut vistos = 0;
            for q in 1..=61 {
                let fila = f.passo(q, q == corte, 0, [None, ALVO, None, None]);
                vistos += i32::from(f.emissao);
                assert_eq!(f.liberado, corte > 11 && (11..60).contains(&q));
                assert_eq!(fila, if q == 60 && corte > 11 { 2 } else { 0 });
                if fila > 0 {
                    assert_eq!(f.impactos[1], [824, -98, 1303]);
                }
            }
            assert_eq!(vistos, lotes);
            assert_eq!(f.fim, Some(if corte <= 11 { corte } else { 60 }));
        }
    }

    #[test]
    fn marcas_so_valem_na_selecao_e_nao_ha_segunda_tentativa() {
        for marcados in [0, 2, 4, 6, 8, 14] {
            let mut f = Veneno::default();
            let a = [None, ALVO, ALVO, ALVO];
            for q in 1..60 {
                assert_eq!(f.passo(q, false, 14, a), 0);
            }
            assert_eq!(f.passo(60, false, marcados, a), 14 & !marcados);
            assert_eq!(f.passo(61, false, 0, a), 0);
        }
    }
}

use super::{Duelo, Pista, P, S, po_veneno::PoVeneno};

impl Duelo {
    // Mesmo que a ação desapareça, as partículas já emitidas continuam
    // em coordenadas de campo até perderem a luz ou chegarem ao solo.
    pub(in crate::combate) fn avancar_po(&mut self) {
        if self.quadro%3!=0 {
            for nuvem in &mut self.pista.po {
                nuvem.retain_mut(PoVeneno::passo);
            }
        }
    }
    pub(crate) fn nuvem_veneno(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        let [ax,az]=Pista::mundo_praca((0.,0.));
        self.pista.po[i].iter().map(move |e|{
            let [x,y,z]=e.pos;
            let (u,v)=self.pista.apresentar(((x-ax) as f32,(z-az) as f32));
            ((u,v+y as f32*S*0.8),e.idade,e.luz)
        })
    }
    pub(crate) fn placa_veneno(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=32 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let t=self.pista.contato_po[autor]?;
        let n=(self.quadro-self.quadro/3).checked_sub(t-t/3)? as i32;
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
