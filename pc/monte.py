"""Monte Infinito. Dados dos quatro duelos anteriores à sala de Analogman.

Importado por exportar-campanha.py. Os endereços das falas e dos eventos
são offsets absolutos em DG.SCN. 'maphead' indexa MAPHEAD.SCN.
"""
from math import pi


def _falas(g, base, script, quadros, depois=None):
    """No disco, FD é o treinador e os NPCs usam índices locais da sala."""
    resultado = []
    for i, ator in quadros:
        assert script[i] == 26
        resultado.append(dict(ator=ator, offset=base+2*i, original=g["fala"](script,i),
                              **{"final": depois is not None and i > depois}))
    return resultado


def _celulas(g, area, evento, quantidade):
    grade = g["r"]["mapas"][area][1]
    pts = [[int(x),int(y)] for y,x in zip(*(grade == evento).nonzero())]
    assert len(pts) == quantidade
    return pts


def _duelo(g, area, indice, uid, flag, fim, quadros):
    ev, ind = g["eventos"], g["indices"]
    n, h = g["npc"](area,indice)
    assert n["id"] == uid and n["evento"] == indice+5
    ator = n["evento"]
    evento = 57 if area == 168 else 53
    base = g["inicio"](area,evento)
    # Nos eventos finais de cada tabela, depois do terminador pode haver
    # outra cópia do script. O recorte impede a duplicação dos combates.
    s = ev(area)[evento][:fim]
    assert s[-1] == 254
    inicio = 0
    de, mapa = g["ativar"](area)
    if area == 168:
        # O evento 57 primeiro verifica o desafio de Greymon. Airdramon
        # aparece por ordem do script e voa até a posição da emboscada.
        assert s[:21] == (25,0,87,129,205,24,6938,25,22,6960,
                          25,0,354,129,88,24,6958,25,22,8094,254)
        inicio = (g["un"]("I",g["scn"],4*mapa[1])[0]+s[19]-base)//2
        assert s[inicio:inicio+5] == (29,354,0x8346,0x8347,5)
        passos = ind(s,(0x0a4e,432,63300,1))
        assert len(passos) == 2 and passos[0] > inicio
        x,z = s[passos[0]+1:passos[0]+3]
        n.update(area=204, origem_mapa=area, origem_p=n["p"],
                 p=g["ponto"](204,x,z-65536),ang=round(pi,5))
        assert s[-9:] == (28,88,28,355,28,354,0xce4b,0x3c01,254)
    else:
        # As salas 06 e 10 só mostram os adversários comuns após a
        # vitória. O chefe é o único ator da primeira ramificação.
        assert mapa[6:10] == (25,1,flag,24)
        assert mapa[11:16] == (25,uid*256+70,uid*256+71,indice+256,254)
        assert s[:4] == (25,0,flag,24) and s[5:7] == (25,254)
        if area != 254:
            assert s[-3:] == (28,flag,254)
    if area == 247:
        assert ev(area)[254][6:15] == (25,1,321,24,70,25,86,0x1c0a,254)
        n.update(piso=g["ponto"](area,h[2],h[4]))
    if area == 254:
        # Escolha 1 retorna ao corredor. Escolha 2 chama o duelo.
        assert s[119:124] == (0xfd1b,0x0210,0x040a,0x0346,26)
        assert s[180:185] == (18,22,0x0346,0xfd1b,26)
        assert s[-6:] == (0xfd52,43,1754,1,0xfd4a,254)
        n.update(recuo=g["ponto"](area,s[-5],s[-4]), escolha=base+2*120)
    # pstat 250 define um único oponente. 251 identifica o participante.
    duelo = (28,1,30,506,30,ator*256+251,30,65532,30,65533,39,103,1,102)
    pos, = ind(s[inicio:],duelo)
    batalha = inicio+pos+10
    assert all(s[i-1] == (0xfd1b if dono == 0 else ator*256+27)
               for i,dono in quadros if s[i-1] % 256 == 27)
    tabela = g["un"]("16B",g["exe"],0x9CEB4+52*uid+35)
    assert h[11:13] == h[13:15] and all(46 <= t < 62 for t in h[22:26])
    golpes = [tabela[t-46] for t in h[22:26]]
    assert max(golpes) < 121 and sum(h[26:30]) == 100
    ficha = dict(pv=h[11],pm=h[12],atq=h[15],vel=h[17],int=h[18],bits=h[19],
                 golpes=golpes,pesos=h[26:30],**{"def":h[16]})
    n.update(ficha, evento=evento, flag=flag, maphead=de, inicio=base,
             batalha=base+2*batalha, falas=_falas(g,base,s,quadros,batalha))
    return n, ficha


def carregar(g):
    ev, ind = g["eventos"],g["indices"]
    for casa,desvio in ((218,2000),(205,2004)):
        assert ind(ev(casa)[5],(25,0,203,24,desvio,25,23,210,51))
    base,s = g["script_externo"](210,51)
    # O boletim dos parceiros iniciais precede o teste de prosperidade.
    assert [x>>8 for x in s[:61] if x%256 == 103] == [
        a+b for a in (1,15,29,43) for b in range(4)]
    assert s[61:85] == (25,1,87,129,205,138,3841,24,162,25,28,87,
                        25,1,354,138,50*256+1,128,205,24,952,25,28,354)
    assert s[468:478] == (25,0,354,129,50,128,205,24,1342,25)
    abertura = _falas(g,base,s,[(86,117),(144,0),(162,117),(204,0),(228,117),
                                  (266,0),(290,117),(346,0),(387,117)])
    lembrete = _falas(g,base,s,[(479,117),(564,117),(619,117),(646,117)])
    # O PC usa o mapa 204 com a mesma projeção da cidade desenvolvida.
    assert ev(168)[56] == (0xfd4e,3583,3620,0,0xa64b,0xff00,254)
    for evento,x in ((58,2980),(59,1780)):
        serie = ev(168)[evento]
        assert serie[:4] == (25,0,354,24)
        assert serie[5:12] == (25,0xfd4e,x,3318,1,0xfd4a,254)
    margem = _celulas(g,168,58,15)
    assert all(g["r"]["terrenos"][204].grade[y,x] != 128 for x,y in margem)
    air,_ = _duelo(g,168,5,131,88,905,[
        (643,131),(673,0),(684,131),(711,0),(784,131),(835,0)])
    tratamento = _falas(g,g["inicio"](206,60),ev(206)[60],[
        (10,117),(36,0),(49,117),(97,0)])
    dev,_ = _duelo(g,247,5,130,321,317,[
        (8,130),(28,0),(36,130),(78,130),(124,130),(184,0),(236,130)])
    mega,ficha = _duelo(g,254,6,172,254,287,[
        (12,0),(49,172),(56,0),(85,172),(92,0),(123,0),(184,0),(226,172),(259,0)])
    metal,_ = _duelo(g,222,0,136,326,469,[
        (18,136),(45,0),(68,136),(113,0),(150,136),(201,0),(255,136),
        (305,136),(325,0),(354,136),(370,136)])
    for n,qtd in ((air,30),(dev,54),(mega,64),(metal,24)):
        n["celulas"] = _celulas(g,n.get("origem_mapa",n["area"]),n["evento"],qtd)
    praca = g["npc"](180,6)[0]
    assert praca["id"] == mega["id"]
    praca["falas"] = _falas(g,g["inicio"](180,11),ev(180)[11],[(1,172),(30,172)])
    dados = dict(abertura=abertura,lembrete=lembrete,lutas=[air,dev,mega,metal],
                 tratamento=tratamento,margem=margem,volta=g["ponto"](204,1780,3318),
                 praca=praca)
    # Somente Megadramon rende pontos antes do fim. O bônus dos outros
    # três pertence ao evento 51 em MGEN99, que não é ativado aqui.
    assert ind(ev(225)[51],(28,50,28,212,28,207,28,206,31,1793))
    unidade = next(m for m in g["MARCOS"] if m["flags"] == [254])
    pos, = ind(ev(254)[53][:287],(28,254,31,769))
    bonus = mega["inicio"]+2*(pos+2)
    assert unidade["offsets"] == [bonus] and unidade["pontos"] == 3
    lugar = {k:mega[k] for k in ("id","area","mapa","indice","evento","p","ang",
                                 "flag","maphead","inicio")}
    marco = dict(lugar,especie=54,nome=unidade["nomes"][0],pontos=unidade["pontos"],
                 exclusivo=True,vitorias=1,batalhas=[mega["batalha"]],
                 prosperidade=bonus,ficha=ficha,falas=[])
    return dados,marco
