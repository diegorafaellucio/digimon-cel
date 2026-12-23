// As variantes do vulcão têm ligações diferentes antes e depois da luta.
pub(crate) fn rocha(x: f32, y: f32) -> bool {
    ((x - 262.) / 46.).powi(2) + ((y - 106.) / 35.).powi(2) < 1.
}
impl Passeio {
    fn rota_tunel(&self, a: &Area, j: &Jogo, ilha: &Ilha) -> Option<Saida> {
        let c = &j.f.campanha;
        let cel = a.celula(self.p.0, self.p.1);
        let atalho = c.atalho_aberto();
        let ligar = |destino: usize, k: usize| {
            Some(Saida {
                x: self.p.0,
                y: self.p.1,
                destino,
                chegada: ilha.area(destino)?.spawn(k)?,
                gatilho: cel,
            })
        };
        match (self.id, cel) {
            (7, 53 | 111) => return ligar(24, 0),
            (23, 51 | 112) => return ligar(32, 1),
            _ => {}
        }
        if self.id == 30 && cel == 110 {
            return ligar(29, 1);
        }
        // A fachada do atalho muda em MIHA04B. As coordenadas das duas
        // passagens da face norte são as mesmas da planta MIHA04A.
        if self.id == 23 && matches!(cel, 110 | 111) {
            return ilha
                .area(22)?
                .saidas
                .iter()
                .find(|s| s.gatilho == cel)
                .copied();
        }
        // A rede estática aponta para a escavação já concluída. A galeria
        // em obras usa a mesma passagem oeste, mas não tem saída ao sul.
        if self.id == 26 && cel == 110 {
            return ilha
                .area(126)?
                .saidas
                .iter()
                .find(|s| s.gatilho == 110)
                .copied();
        }
        let mut s = self.saida_proxima(a)?;
        if self.id == 25 && s.destino == 126 && c.galeria_sul() == 26 {
            return ligar(26, 0);
        }
        if self.id == 29 && s.destino == 122 && !c.recrutou(9) {
            return ligar(30, 0);
        }
        if self.id == 31 && s.destino == 30 && c.recrutou(9) {
            return ligar(122, 1);
        }
        if s.destino == 22 && atalho && ilha.area(23)?.livre(s.chegada.0, s.chegada.1) {
            s.destino = 23
        }
        Some(s)
    }
    fn acionar_obra(&mut self, j: &mut Jogo, ns: &[crate::elenco::Npc], cel: u8, ok: bool) -> bool {
        let c = &mut j.f.campanha;
        if ok && matches!((self.id, cel), (7, 53 | 111) | (23, 51 | 112)) {
            return crate::campanha::oferecer_atalho(j, self.id);
        }
        if self.id == 31 && cel != 51 {
            self.aviso_meramon = false;
        }
        if ok || self.id == 24 {
            if let Some(msg) = c.usar_caixa() {
                j.dizer("Túneis", msg);
                return true;
            }
        }
        let id = match (self.id, cel) {
            (31, 51) if !c.recrutou(9) && (!self.aviso_meramon || ok) => {
                self.aviso_meramon = true;
                133
            }
            (28, 51 | 52) | (32, 52) if ok => 158,
            _ => return false,
        };
        ns.iter()
            .find(|n| n.id == id)
            .is_some_and(|n| crate::campanha::falar_tunel(j, self.id, *n))
    }
}
