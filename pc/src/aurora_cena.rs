//! Aurora Freeze. A posição medida em q56 decide a área do golpe em q64.
//! O ponto de contato usa o autor na posição de q64, mesmo se ele recuou.
use super::{aurora::Aurora, delta, origem_aurora, reacao, Corpo, Duelo, EfeitoFisico, Pista};

fn pe(c: Corpo) -> [i32;3] {
    let [x,z] = Pista::mundo_praca(c.p);
    [x,0,z]
}

pub(super) fn lateral(autor: [i32;3], alvo: [i32;3], raio: i32, altura: i32) -> [i32;3] {
    let rumo = reacao::angulo((autor[0]-alvo[0]) as f32,(autor[2]-alvo[2]) as f32);
    let [dx,dz] = reacao::girar(0,-raio,rumo);
    [alvo[0]+(dx>>12), -altura/2, alvo[2]+(dz>>12)]
}

impl EfeitoFisico {
    pub(super) fn avancar_aurora(&mut self, corpos: &[Corpo;4], i: usize, vivos: u8, rumo: i32) -> u8 {
        let c = corpos[i];
        let autor = pe(c);
        let junta = if self.idade <= 56 && !self.interrompido {
            let (x,y,z) = origem_aurora::origem(c.especie as usize,self.idade,rumo)
                .expect("Peça 1 de Aurora Freeze");
            [autor[0]+x,y,autor[2]+z]
        } else { [0;3] };
        let mut marcas = 0;
        if self.idade == 64 {
            for (k,o) in corpos.iter().enumerate() {
                if o.invulneravel>0 || o.reacao>0 {marcas |= 1<<k;}
            }
        }
        let fila = self.aurora.passo(self.idade,self.interrompido,junta,marcas,|centro| {
            let mut mask = 0;
            for (k,&o) in corpos.iter().enumerate() {
                if k != i && vivos & (1<<k) != 0 && Aurora::toca(centro,pe(o),o.raio) {
                    mask |= 1<<k;
                }
            }
            mask
        });
        self.cobertura = self.aurora.cobertura;
        self.contatos_area = fila;
        if fila != 0 {
            let [ax,az] = Pista::mundo_praca((0.,0.));
            for (k,&o) in corpos.iter().enumerate() {
                if fila & (1<<k) == 0 {continue;}
                let p = lateral(autor,pe(o),o.raio,o.altura);
                self.geada[k] = Some(p);
                self.impacto[k] = Some(((p[0]-ax) as f32,(p[2]-az) as f32));
            }
        }
        fila
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_aurora(&mut self) {
        let i = self.atacante();
        let d = self.pista.disparo.unwrap();
        let (dx,dz) = delta(d.origem,d.destino);
        self.pista.efeito.avancar_aurora(&self.pista.corpos,i,0,reacao::angulo(dx,dz));
    }
    pub(crate) fn quadro_aurora(&self,i:usize) -> Option<([i32;3],i32,i32,[Option<[i32;3]>;4])> {
        let (g,f) = self.efeito_clipe(i)?;
        if g!=22 || f.aurora.fim.is_some() {return None;}
        let fim = f.aurora.fim_raiz.unwrap_or(56);
        Some((f.aurora.centro?,f.idade,fim,f.geada))
    }
}
#[cfg(test)]
mod testes {
    #[test]
    fn aurora_pontos_laterais_e_altura() {
        for (autor,alvo,raio,h,ponto) in [
            ([1410,0,1299],[800,0,1300],120,250,[920,-125,1299]),
            ([-176,0,-1007],[-16,0,-31],105,310,[-33,-155,-135]),
            ([-176,0,-1007],[-517,0,-216],180,390,[-446,-195,-382]),
            ([-176,0,-1007],[132,0,-329],180,390,[57,-195,-494]),
            ([1690,0,1300],[1150,0,1300],120,250,[1270,-125,1300]),
            ([1700,0,1298],[1150,0,1300],120,250,[1270,-125,1299]),
            ([1640,0,1298],[1150,0,1300],120,250,[1270,-125,1299]),
            ([2030,0,1337],[800,0,1300],120,250,[919,-125,1303]),
            ([1410,0,1299],[-587,0,1418],120,250,[-468,-125,1410]),
            ([1410,0,1299],[-590,1000,1298],120,250,[-470,-125,1298]),
            ([1390,0,1299],[800,0,1300],120,250,[920,-125,1299]),
            ([1370,0,1299],[800,0,1300],120,250,[920,-125,1299]),
            ([1378,0,1299],[799,0,1300],120,250,[919,-125,1299])
        ] {
            assert_eq!(super::lateral(autor,alvo,raio,h),ponto);
        }
    }
}
