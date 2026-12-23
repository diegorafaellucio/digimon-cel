//! Tremar, EFE 296. As mesmas pedras alimentam o desenho e o teste de contato.
use super::{origem_tremar, pedras, tremar::Tremar, Corpo, Duelo, EfeitoFisico, Pista, P};

fn pes(c: Corpo) -> [i32; 3] {
    let [x,z] = Pista::mundo_praca(c.p);
    [x,0,z]
}

impl EfeitoFisico {
    pub(super) fn avancar_tremar(
        &mut self, corpos: &[Corpo; 4], autor: usize, vivos: u8, rumo: i32,
    ) -> u8 {
        let q = self.idade;
        let mut centro = [0;3];
        if q == 23 && !self.interrompido {
            let c = corpos[autor];
            let [x,_,z] = pes(c);
            let (dx,y,dz) = origem_tremar::origem(c.especie as usize,rumo)
                .expect("Junta de Tremar ausente");
            self.rumo_tremar = rumo;
            centro = [x + dx,y,z + dz];
        }
        // A fila segue o índice original do cenário. O espaço de quem caiu
        // precisa continuar reservado até a última pedra parar de rolar.
        let mut ordem = [0,1,2,3];
        ordem.sort_unstable_by_key(|&k| (corpos[k].indice_mapa,k));
        let mut alvos = [None;4];
        let mut marcas = 0;
        for (bit,&k) in ordem.iter().enumerate() {
            if vivos & (1<<k) == 0 {continue;}
            let c = corpos[k];
            alvos[bit] = Some(pes(c));
            if c.invulneravel > 0 || c.reacao > 0 {
                marcas |= 1<<bit;
            }
        }
        let mira = std::array::from_fn(|bit| alvos[bit].map(|p| {
            let c=corpos[ordem[bit]];
            let [x,z]=Pista::mundo_praca(c.anterior.unwrap_or(c.p));
            [x,p[1],z]
        }));
        let contatos = self.tremar.passo(
            q, self.interrompido, centro, mira, &mut self.sorte, marcas,
            |p| {
                let mut m = 0;
                for (bit,&k) in ordem.iter().enumerate() {
                    let Some(pe) = alvos[bit] else {continue;};
                    let c = corpos[k];
                    if Tremar::toca(p,pe,c.raio,c.altura) {m |= 1<<bit;}
                }
                m
            },
        );
        let [ax,az] = Pista::mundo_praca((0.,0.));
        let mut novos = 0u8;
        self.cobertura = 0;
        for (bit,&k) in ordem.iter().enumerate() {
            if self.tremar.cobertura & (1<<bit) != 0 {self.cobertura |= 1<<k;}
            if contatos & (1<<bit) == 0 {continue;}
            let [x,_,z] = self.tremar.impactos[bit];
            self.impacto[k] = Some(((x-ax) as f32,(z-az) as f32));
            novos |= 1<<k;
        }
        for (n,&bit) in self.tremar.ordem.iter().take(novos.count_ones() as usize).enumerate() {
            self.fila_tremar[n] = Some(ordem[bit]);
        }
        self.contatos_area = novos;
        novos
    }
}

impl Duelo {
    pub(crate) fn anel_tremar(&self, i: usize) -> Option<(P,i32,i32)> {
        let (40,f) = self.efeito_clipe(i)? else {return None;};
        let idade = f.idade - 22;
        if !(1..=20).contains(&idade) {return None;}
        let [x,_,z] = f.tremar.centro?;
        Some((self.projetar_tempestade([x,0,z]),idade,f.rumo_tremar))
    }
    pub(crate) fn pedras_tremar(&self, i: usize) -> Option<&pedras::Pedras> {
        let (40,f) = self.efeito_clipe(i)? else {return None;};
        Some(&f.tremar.pedras)
    }
    pub(crate) fn placa_tremar(&self,i:usize) -> Option<f32> {
        if self.atual != 40 || self.dano(i)<=0 {return None;}
        let t = self.pista.contatos_tremar[i]?;
        let n = (self.quadro-self.quadro/3).checked_sub(t-t/3)? as i32;
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
