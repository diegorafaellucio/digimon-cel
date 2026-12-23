//! Static Elect (12, EFE 268). A primeira colisão encerra a busca.
use super::mergulho::Mergulho;

type Ponto = [i32; 3];
type Alvo = Option<(Ponto, i32, i32)>;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Estatica {
    /// Impacto na superfície do alvo, na altura da junta do autor.
    pub pos: Ponto,
    /// Origem fixa do efeito visual +1AC no ciclo de contato.
    pub centro: Ponto,
    /// Um único bit no ciclo da colisão, mesmo se a vítima se defender.
    pub vitima: u8,
    pub fim: Option<i32>,
}

impl Estatica {
    /// q1 inicia o clipe. Em q12..14 a origem traz pé e junta em coordenadas
    /// mundiais, após o avanço do autor. None indica interrupção. Os alvos
    /// devem seguir a ordem das entidades, excluídos o autor e os inativos.
    pub(super) fn passo(
        &mut self,
        q: i32,
        origem: Option<(Ponto, Ponto)>,
        marcados: u8,
        alvos: [Alvo; 4],
    ) -> u8 {
        self.vitima = 0;
        if self.fim.is_some() || q < 12 {
            return 0;
        }
        let Some((pe, junta)) = origem.filter(|_| q <= 14) else {
            self.fim = Some(q);
            return 0;
        };
        // API 59, BTL_REL +13EDC. O volume da seção +3C é [100,700,100].
        // Só o campo do meio afeta a seleção pelo segmento horizontal.
        for (k, alvo) in alvos.into_iter().enumerate() {
            let Some((p, r, h)) = alvo else { continue };
            let bit = 1u8 << k;
            if marcados & bit == 0 && Mergulho::toca_com_margem(pe, junta, p, r, h, 700) {
                self.vitima = bit;
                self.pos = Mergulho::ponto(pe, junta, p, r);
                self.centro = junta;
                self.fim = Some(q);
                break;
            }
        }
        self.vitima
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const ORIGEM: Option<(Ponto, Ponto)> = Some(([1065, 0, 1300], [665, -110, 1300]));
    const ALVO: Alvo = Some(([800, 0, 1300], 120, 250));

    #[test]
    fn encerra_no_contato_mesmo_com_defesa() {
        let mut e = Estatica::default();
        let alvos = [None, ALVO, ALVO, ALVO];
        assert_eq!(e.passo(11, ORIGEM, 0, alvos), 0);
        assert_eq!(e.passo(12, ORIGEM, 2, alvos), 4);
        assert_eq!(e.pos, [920, -110, 1300]);
        assert_eq!(e.centro, [665, -110, 1300]);
        assert_eq!(e.passo(13, ORIGEM, 0, alvos), 0);
        assert_eq!(e.fim, Some(12));
    }

    #[test]
    fn marca_atrasa_e_janela_fecha() {
        let alvos = [None, ALVO, None, None];
        for primeiro in 12..=15 {
            let mut e = Estatica::default();
            for q in 12..primeiro {
                assert_eq!(e.passo(q, ORIGEM, 2, alvos), 0);
                assert_eq!(e.fim, None);
            }
            assert_eq!(
                e.passo(primeiro, ORIGEM, 0, alvos),
                if primeiro == 15 { 0 } else { 2 }
            );
            assert_eq!(e.fim, Some(primeiro));
        }
    }

    #[test]
    fn interrupcao_bloqueia_segunda_tentativa() {
        let mut e = Estatica::default();
        let alvos = [None, ALVO, None, None];
        assert_eq!(e.passo(12, ORIGEM, 2, alvos), 0);
        assert_eq!(e.passo(13, None, 0, alvos), 0);
        assert_eq!(e.passo(14, ORIGEM, 0, alvos), 0);
        assert_eq!(e.fim, Some(13));
    }

    #[test]
    fn margens_dos_dois_golpes() {
        let pe = [1065, 0, 1300];
        let testa = |x, z, y| {
            let alvos = [None, Some(([x, 0, z], 120, 250)), None, None];
            Estatica::default().passo(12, Some((pe, [665, y, 1300])), 0, alvos)
        };
        assert_eq!(testa(545, 1420, -950), 2);
        assert_eq!(testa(544, 1420, -950), 0);
        assert_eq!(testa(545, 1421, -950), 0);
        assert_eq!(testa(545, 1420, -951), 0);
        assert!(Mergulho::toca(
            pe,
            [665, -951, 1300],
            [545, 0, 1420],
            120,
            250
        ));
    }
}

use super::{Pista, Corpo, Duelo, EfeitoFisico, P, S, delta, origem_estatica, reacao::angulo, aleatorio_efeito};

struct Faisca {
    quadro: u32,
    // A seção 1B troca de peça e de imagem a cada quatro ciclos.
    fases: [(i32,i32);3],
}

#[derive(Default)]
pub(super) struct Descarga {
    pub(super) golpe: Estatica,
    pub(super) rumo: i32,
    inicio: u32,
    interrompida: Option<i32>,
    sorte: u32,
    pecas: i32,
    faiscas: Vec<Faisca>,
    contato: Option<(u32,Ponto,usize)>,
}

fn pe(c: Corpo) -> Ponto {
    let [x,z]=Pista::mundo_praca(c.p);
    [x,0,z]
}
fn tela(pista:&Pista, [x,y,z]:Ponto) -> P {
    let [x0,z0]=Pista::mundo_praca((0.,0.));
    let (a,b)=pista.apresentar(((x-x0) as f32,(z-z0) as f32));
    (a,b+y as f32*S*0.8)
}
fn ciclos(q:u32, inicio:u32) -> i32 {
    (q-q/3).saturating_sub(inicio-inicio/3) as i32
}

impl Descarga {
    // Uma das 20 vagas fica livre no ciclo seguinte à última idade.
    // A primeira faísca usa a vaga 0 e a décima quarta reaproveita a 0.
    fn atualizar(&mut self,q:i32,arcos:bool) {
        if arcos { for _ in 0..6 {aleatorio_efeito(&mut self.sorte,32768);} }
        for i in (13..14).chain(0..13) {
            let Some(e)=self.faiscas.get_mut(i) else {continue;};
            let idade=q-i as i32;
            if matches!(idade,1|5|9) {
                e.fases[idade as usize/4]=(1+aleatorio_efeito(&mut self.sorte,self.pecas-1),
                    aleatorio_efeito(&mut self.sorte,9));
            }
        }
    }
    fn finalizar(&mut self,q:i32,contato:bool) {
        // Já não se criam faíscas. As próximas escolhas ficam prontas
        // para os quadros em que a ação principal já terminou.
        for t in q..=22 {self.atualizar(t,contato && t<q+11);}
    }
    pub(super) fn interromper(&mut self,q:i32) {
        self.interrompida=Some((q-1).max(1));
        if self.golpe.fim.is_none() {
            self.golpe.fim=Some(q);
            self.finalizar(q,false);
        }
    }
    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, alvo:usize, vivos:u8) -> (u8,bool) {
        let q=f.idade;
        if self.golpe.fim.is_some() {return (0,true);}
        if f.interrompido || q>14 {
            self.golpe.fim=Some(q);
            self.finalizar(q,false);
            return (0,true);
        }
        if q==1 {self.inicio=quadro;self.sorte=f.sorte;}
        let c=corpos[autor];
        let id=c.especie as usize;
        let [x,_,z]=pe(c);
        // O último ajuste de mira acontece depois do passo de q10.
        if q<=10 {
            let [a,_,b]=pe(corpos[alvo]);
            self.rumo=angulo((a-x) as f32,(b-z) as f32);
        }
        if q>=12 {
            let (a,b,d)=origem_estatica::origem(id,self.rumo).unwrap();
            let junta=[x+a,b,z+d];
            let mut ids=[0,1,2,3];
            ids.sort_unstable_by_key(|&k|(vivos&(1<<k)==0,corpos[k].indice_mapa,k));
            let mut alvos=[None;4];
            let mut marcas=0;
            for (n,&k) in ids.iter().take(vivos.count_ones() as usize).enumerate() {
                let outro=corpos[k];
                alvos[n]=Some((pe(outro),outro.raio,outro.altura));
                if outro.invulneravel>0 || outro.reacao>0 {marcas|=1<<n;}
            }
            let bit=self.golpe.passo(q,Some((pe(c),junta)),marcas,alvos);
            if bit!=0 {
                let k=ids[bit.trailing_zeros() as usize];
                let [x0,z0]=Pista::mundo_praca((0.,0.));
                let [x,_,z]=self.golpe.pos;
                f.impacto[k]=Some(((x-x0) as f32,(z-z0) as f32));
                self.contato=Some((quadro,self.golpe.centro,k));
                self.finalizar(q,true);
                return (1<<k,true);
            }
        }
        // A emissão sorteia uma peça antes da atualização da vaga.
        self.pecas=origem_estatica::pecas(id).unwrap();
        aleatorio_efeito(&mut self.sorte,self.pecas-1);
        self.faiscas.push(Faisca{quadro,fases:[(0,0);3]});
        self.atualizar(q,false);
        (0,false)
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_estatica(&mut self) {
        let i=self.atacante();
        let d=self.pista.disparo.unwrap();
        let (x,z)=delta(d.origem,d.destino);
        let mut descarga=Descarga{rumo:angulo(x,z),
            inicio:self.quadro,faiscas:Vec::with_capacity(14),..Default::default()};
        // A abertura já entra na idade 1, inclusive no contra-ataque.
        descarga.passo(self.quadro,&mut self.pista.efeito,&self.pista.corpos,i,d.alvo,0);
        self.pista.estaticas[i]=Some(descarga);
    }
    pub(crate) fn faiscas_estatica(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        self.pista.estaticas[i].iter().flat_map(move |r|{
            r.faiscas.iter().filter_map(move |e|{
                let n=ciclos(self.quadro,e.quadro);
                if n>=12 {return None;}
                let c=self.pista.corpos[i];
                let (peca,tipo)=e.fases[n as usize/4];
                let q=r.interrompida.unwrap_or_else(||ciclos(self.quadro,r.inicio)+1);
                let (a,b,d)=origem_estatica::junta(c.especie as usize,q,peca,r.rumo)?;
                let [x,_,z]=pe(c);
                Some((tela(&self.pista,[x+a,b,z+d]),n+1,tipo))
            })
        })
    }
    pub(crate) fn impacto_estatica(&self,i:usize)->Option<(P,i32)> {
        let (t,p,_)=self.pista.estaticas[i].as_ref()?.contato?;
        let n=ciclos(self.quadro,t)+1;
        (n<=11).then(||(tela(&self.pista,p),n))
    }
    pub(crate) fn placa_estatica(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=12 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let (t,_,k)=self.pista.estaticas[autor].as_ref()?.contato?;
        let n=ciclos(self.quadro,t);
        (k==i && (1..=12).contains(&n)).then_some(0.4+(n-1) as f32*0.035)
    }
}

#[test]
fn estatica_renova_as_pecas_na_ordem_de_vagas_do_disco() {
    // 07sem+ não tem contato. O estado foi retrocedido três sorteios
    // a partir do fim do primeiro ciclo, sem alterar a sorte da luta.
    let mut r=Descarga{sorte:0x632ee057,pecas:20,..Default::default()};
    for q in 1..=14 {
        aleatorio_efeito(&mut r.sorte,19);
        r.faiscas.push(Faisca{quadro:q as u32,fases:[(0,0);3]});
        r.atualizar(q,false);
    }
    r.finalizar(15,false);
    assert_eq!(r.faiscas[0].fases,[(12,5),(8,4),(5,3)]);
    assert_eq!(r.faiscas[5].fases[2],(5,6));
    assert_eq!(r.faiscas[9].fases[1],(6,3));
    assert_eq!(r.faiscas[12].fases[2],(18,0));
    assert_eq!(r.faiscas[13].fases[0],(16,7));
    assert_eq!(r.faiscas[13].fases[2],(14,4));
}
