"""Final de MGEN99, despedida e volta à ilha no disco USA.

Uso a partir de exportar-campanha.py: dados, encontros = extrair(globals()).
Offsets em bytes de DG.SCN, exceto o campo maphead, em MAPHEAD.SCN.
"""
import runpy


def _deslocamento(g, area, s, i, op):
    """Destino em pixels lógicos do comando de movimento de um ator."""
    assert s[i] == op
    x, z = (a if a < 32768 else a-65536 for a in s[i+1:i+3])
    return g["ponto"](area, x, z)


def _combate(g, s, n, h):
    slot = n["evento"]
    # Um só rival, selecionado pelo identificador do ator dentro da sala.
    j, = g["indices"](s, (28,1,30,506,30,slot*256+251,30,65532,30,65533,
                           39,103,1,102,29,1,30,250))
    tabela = g["un"]("16B", g["exe"], 0x9CEB4+52*n["id"]+35)
    assert h[11:13] == h[13:15] and all(46 <= t < 62 for t in h[22:26])
    golpes = [tabela[t-46] for t in h[22:26]]
    assert max(golpes) < 121 and sum(h[26:30]) == 100
    ficha = dict(pv=h[11], pm=h[12], atq=h[15], vel=h[17], int=h[18],
                 bits=h[19], golpes=golpes, pesos=h[26:30], **{"def": h[16]})
    return ficha, j+10


def _luta(g, s, base, n, h, flag, falas, celulas, passo):
    assert (n["evento"], n["id"]) in ((5, 115), (8, 174))
    ficha, combate = _combate(g,s,n,h)
    luta = dict(n, **ficha, evento=51, flag=flag, inicio=base,
                maphead=g["ativar"](225)[0], batalha=base+2*combate,
                treinador=_deslocamento(g,225,s,passo,0xfd52),
                parceiro=_deslocamento(g,225,s,passo+4,0xfc4e),
                celulas=celulas, falas=falas)
    return luta, ficha


def _epilogo(g, ler):
    ev, inicio = g["eventos"], g["inicio"]
    assert inicio(236,51) == inicio(237,51)
    s, base = ev(237)[51][:334], inicio(237,51)
    assert s[0] == 0x3464 and s[285] == 0x3664 and s[-2:] == (0x3564,254)
    plateia = [g["npc"](237,i)[0] for i in range(3)]
    assert [n["id"] for n in plateia] == [117,129,131]
    despedida = ler(g,base,s,[(18,117),(40,0),(84,117),(128,30),
                               (159,131),(217,0),(246,117),(293,0)])
    cena = dict(plateia=plateia, despedida=despedida, salvar=base+2*285,
                treinador=[round(float(t),3) for t in g["r"]["terrenos"][237].spawn[0]],
                parceiro=_deslocamento(g,237,s,7,0xfc4e))
    # Primeira entrada na cidade após concluir. A subida de nível é
    # condicional. A medalha e a carta não dependem dessa subida.
    v, rua = ev(168)[254], inicio(168,254)
    assert v[68:76] == (25,0,50,129,43,24,680,25)
    assert v[174:176] == (28,43)
    assert v[179:188] == (25,32,277,10,24,514,25,0x1535,1)
    assert v[219:223] == (28,374,90,0x0700) and v[270] == 0x412f
    cena.update(volta=ler(g,rua,v,[(86,0),(107,0),(189,255),(224,255),(272,255)]),
                retorno=rua+136, flag_volta=v[175], medalha=v[220], carta=v[270]>>8,
                parceiro_volta=_deslocamento(g,168,v,76,0xfc6c))
    return cena


def _cardapio(g):
    # 218/51 é o script externo de atendimento, não a sala de Jijimon.
    # Extrair os deltas dos opcodes. Há divergências no texto USA.
    base,s = g["script_externo"](218,51)
    assert s[70:75] == (25,0,256,136,1307) and s[1966:1968] == (0xff1b,0x0310)
    pratos = []
    for de,ate in ((2063,2675),(2675,3320),(3320,3986)):
        assert s[de:de+3] == (25,37,512)
        preco = s[de+3]
        assert g["indices"](s[de:ate],(25,1,640,99,4))
        assert g["indices"](s[de:ate],(36,622))
        sorteios = []
        for i in g["indices"](s[de:ate],(43,preco,0)):
            p = de+i-22
            assert s[p:p+22:2] == (53,309,565,821,1077,1333,2102,2357,2613,2869,5173)
            a,d,v,b,pv,pm,c,h,disc,f,extra = s[p+1:p+22:2]
            sorteios.append(dict(offset=base+2*p,ganhos=[pv,pm,a,d,v,b],
                                 cansaco=-c,felicidade=h,disciplina=disc,
                                 fome=f,stat20=extra))
        assert len(sorteios) == 3
        pratos.append(dict(bits=preco,offset=base+2*de,sorteios=sorteios))
    assert [p["bits"] for p in pratos] == [1000,2500,6000]
    return pratos


def _cidade(g, ler, celulas):
    ev, npc, inicio = g["eventos"], g["npc"], g["inicio"]
    # Na arena o registro de MetalGreymon é 179. O ATC da luta é 136.
    air, metal = [npc(223,j)[0] for j in (1,2)]
    assert g["ativar"](223)[1][9:] == (25,0,50,24,13132,25,0x8346,0xb346,
                                       0x8347,1,0xb347,2,254)
    assert ev(223)[83] == ev(223)[6] == (23,215,6,254)
    base,s = g["script_externo"](215,6)
    assert s[:8] == (25,1,93,24,468,25,28,93)
    assert [s[j+1]>>8 for j,t in enumerate(s[:2014]) if t==36] == [11,2,3,3,3,2,9,4]
    air.update(evento=83,flag=50,apresentacao=93,celulas=celulas(g,223,83,6),
               falas=ler(g,base,s,[(i,131) for i,t in enumerate(s[:2014]) if t==26]))
    s = ev(223)[84]
    assert s[92:94] == (36,0x096e)
    metal.update(evento=84,flag=50,celulas=celulas(g,223,84,23),
                 falas=ler(g,inicio(223,84),s,[(i,179) for i,t in enumerate(s) if t==26]))
    assert len(air["falas"]) == 45 and len(metal["falas"]) == 12

    dev = npc(217,3)[0]
    cab, s = g["ativar"](217)[1], ev(217)[5]
    assert cab[57:62] == (25,0,206,129,73) and cab[120:125] == (25,0,73,138,0x126b)
    assert s[290:297] == s[714:721] == (25,0,206,129,73,136,792)
    assert s[450:453] == s[874:877] == (28,73,254)
    assert s[951:962] == (28,413,28,414,28,415,29,3,30,1534,2148)
    dev.update(flag=206,apresentacao=73,hora=cab[124]>>8,celulas=[],
               estoque=list(s[952:957:2]),
               falas=ler(g,inicio(217,5),s,[(301,130),(365,130),(725,130),(789,130)]))

    base,s = g["script_externo"](218,51)
    cozinha = []
    for area,i in ((214,78),(215,81)):
        cab = g["ativar"](area)[1]
        assert cab[i:i+7] == (36,0x636e,25,0,256,139,0x096e)
        assert cab[i+10:i+16] == (0xae46,0xae47,5,30,1307,254)
        assert ev(area)[81][-3:] == (23,218,51)
        chef = npc(area,5)[0]
        textos = [(79,174)] + [(j,174 if s[j-1]==0x051b else 255)
                                for j in range(1966,4001) if s[j]==26]
        chef.update(evento=81,flag=256,celulas=celulas(g,area,81,21),
                    falas=ler(g,base,s,textos))
        cozinha.append(chef)
    cidade = [air,metal,dev]+cozinha
    assert [x["id"] for x in cidade] == [131,179,130,174,174]
    return cidade


def _jijimon(g, area, ler):
    """Duas sedes, uma só recompensa. O texto varia entre ROOM08 e ROOM10."""
    s, base = g["eventos"](area)[5], g["inicio"](area,5)
    npc = g["npc"](area,0)[0]
    assert npc["id"] == 117 and s[:7] == (25,1,202,129,215,137,16)
    assert s[10:15] == (25,0,201,128,243)
    entrega, = g["indices"](s,(25,0,202,129,215))
    primeira, = g["indices"](s,(25,0,50,129,201))
    aceitar, = g["indices"](s,(28,201))
    a,b = g["indices"](s,(40,0x0146))
    assert entrega < a < b < primeira and s[primeira-5:primeira] == (30,28,28,215,254)
    assert s[a+2:a+6] == (25,0,0,24) and s[b-4:b] == (28,3,100,0x0d64)
    quadros = [(i,0 if s[i-1]==0xfd1b else 117) for i,t in enumerate(s[:aceitar]) if t==26]
    falas = ler(g,base,s,quadros)
    assert len(falas) == 19 and quadros[6][0] > entrega and quadros[14][0] > primeira
    return dict(npc, inicio=base, pedido=falas[14:], repeticao=falas[:6],
                entrega=falas[6:14], flag_pedido=201, flag_entrega=215,
                item=s[a+1]&255, quantidade=s[a+1]>>8, premio=base+2*a)


def _passagem(g, area, evento, i, destino, entrada, chegada, celulas, quantidade=64):
    """0x4B especifica mapa, ponto de entrada e evento imediato na chegada."""
    s = g["eventos"](area)[evento]
    assert s[i:i+2] == (destino*256+75,chegada*256+entrada)
    p = g["r"]["terrenos"][destino].spawn[entrada]
    assert min(p) >= 0
    return dict(area=area,evento=evento,offset=g["inicio"](area,evento)+i*2,
                destino=destino,entrada=entrada,chegada=chegada,
                p=[round(float(x),3) for x in p],
                celulas=celulas(g,area,evento,quantidade))


def _rota_copia(g, ler, celulas, valor, origem, qtd, area, entrada, indice, hospede):
    ev, npc = g["eventos"], g["npc"]
    parte = (25,8,valor*256+16,24)
    s = ev(origem)[51]
    assert s[:4] == parte
    ida = _passagem(g,origem,51,10,226,0,60,celulas,qtd)
    ida["passo"] = _deslocamento(g,origem,s,6,0xfd4e)
    i, = g["indices"](ev(226)[51],parte)
    volta = _passagem(g,226,51,i+6,origem,1,255,celulas)
    i, = g["indices"](ev(228)[52],parte)
    fim = _passagem(g,228,52,i+6,area,entrada,60,celulas)

    # Na área final, o script 60 começa no carregamento. Não existe
    # célula 60 no chão. A cena desmonta a ilusão e revela o hospedeiro.
    de,cab = g["ativar"](area)
    if valor != 1:
        assert cab[6:10] == parte
    assert g["indices"](cab,(0x7346,0x7446,0x7347,indice+(256 if area!=66 else 0),
                             0x7447,indice+1+(256 if area!=66 else 0)))
    maquina,h = npc(area,indice)
    analog,liberto = [npc(area,i)[0] for i in (indice+1,indice+2)]
    assert [maquina["id"],analog["id"],liberto["id"]] == [115,116,hospede]
    base,s = g["inicio"](area,60),ev(area)[60]
    s = s[:s.index(254)+1]
    ficha, combate = _combate(g,s,maquina,h)
    assert ficha["golpes"] == [8,25,30,106] and ficha["pv"] == 9999
    vitoria, = g["indices"](s,(28,202,30,16))
    assert s[vitoria+4:vitoria+8] in ((28,243,30,28),(30,28,28,243))
    assert g["indices"](s,(hospede*256+70,hospede*256+71,indice+2))
    assert g["indices"](s,(25,0,220,64,214,74,12801))
    retornos = [s[i-1]>>8 for i,x in enumerate(s) if x==0xff00 and s[i-1]&255==75]
    assert sorted(retornos) == list(range(168,180))
    falantes = [0,116,0,0,0,0,hospede,hospede,0]
    indices = [i for i,x in enumerate(s) if x==26]
    assert len(indices) == len(falantes) and combate < vitoria
    falas = ler(g,base,s,zip(indices,falantes),combate)
    luta = dict(maquina,**ficha,evento=60,inicio=base,maphead=de,
                batalha=base+2*combate, vitoria=base+2*vitoria,falas=falas)
    return dict(valor=valor,ida=ida,volta=volta,fim=fim,luta=luta,analogman=analog,
                hospede=liberto,retornos=retornos)


def _copias(g, ler, celulas):
    # Registros separados do desfecho. Nenhuma dessas rotas recruta
    # Machinedramon nem dá prosperidade, e não levam à arena de 225.
    ev = g["eventos"]
    v = ev(168)[254]
    assert v[:7] == (25,0,202,128,215,138,0x141c)
    assert v[10:24] == (29,202,29,215,36,528,25,8,16,24,152,25,30,784)
    assert v[24:38:2] == (29,)*7 and list(v[25:38:2]) == list(range(707,714))
    pedidos = [_jijimon(g,area,ler) for area in (205,218)]
    abrir = g["inicio"](226,60)
    s = ev(226)[60]
    intro = ler(g,abrir,s,[(5,0),(41,0)])
    passo = _deslocamento(g,226,s,35,0xfd52)
    corredores = [_passagem(g,a,e,4,d,k,255,celulas)
                  for a,e,d,k in [(226,52,227,1),(227,51,226,1),
                                   (227,52,228,0),(228,51,227,0)]]
    rotas = [_rota_copia(g,ler,celulas,*dados)
             for dados in [(1,92,26,104,0,0,71),(2,35,25,66,1,1,107),(3,40,12,47,0,3,93)]]
    return dict(pedido=pedidos,intro=intro,passo=passo,corredores=corredores,rotas=rotas,
                sorteio=g["inicio"](225,51)+2*2204, reinicio=g["inicio"](168,254),
                seletor=16,contador=28,limite=v[6]>>8,flags_limpas=list(v[25:38:2]),
                flag_vitoria=202,flag_historico=243)


def _acesso(g):
    # Na tabela do MAP a célula 110 usa a saída de índice zero.
    rua = g["r"]["mapas"][225][0][0]
    assert tuple(rua[-2:]) == (222,1)
    assert g["r"]["rotas"][(225,110)] == (222,1,52)
    scn = g["scn"]
    op = g["np"].frombuffer(scn,"<u2")
    saltos = [int(i)*2 for i in g["np"].flatnonzero(op==0xe14b)]
    # O disco contém duas cópias de cada trecho. 204/54 inclui o comando
    # de depuração Last Battle, que não pertence à rota de campanha.
    assert len(saltos) == 4
    for (a,b), antes in ((saltos[:2],186),(saltos[2:],8)):
        assert scn[a-antes:a+6] == scn[b-antes:b+6]
    s = g["eventos"](204)[54]
    assert s[11:14] == (25,1,54) and g["fala"](s,25).endswith("Last Battle")
    assert saltos[0] == g["inicio"](204,54)+2*(len(s)-3)
    assert saltos[2] == g["inicio"](222,52)+8
    return dict(entrada=saltos[2],area=222,evento=52,destino=225,
                saida=110,retorno=int(rua[-1]))


def extrair(g):
    monte = runpy.run_path(str(g["PC"] / "monte.py"))
    ler = monte["_falas"]
    ev = g["eventos"]
    de, cab = g["ativar"](225)
    assert cab[6:] == (25,1,50,24,de+34,25,0x7446,0x7447,1,0x7346,254,
                       25,1,256,128,50,24,de+56,25,0xae46,0xae47,3,254)
    assert ev(222)[52][-3:] == (0xe14b,0xff00,254)
    s, base = ev(225)[51], g["inicio"](225,51)
    # 256 encerra o evento. Com 50 ativo, o ovo substitui Analogman.
    assert len(s) == 2233 and s[:15] == (25,0,256,24,32,25,254,25,1,50,24,48,25,22,426)
    assert s[755:757] == (0x7347,0) and s[2045:2048] == (0x8346,0x8347,2)
    assert g["indices"](s,(39,103,1,102)) == [121,821]
    assert s[199:204] == (28,256,31,769,254)
    assert s[2194:2204] == (28,50,28,212,28,207,28,206,31,1793)
    assert s[2204:] == (36,528,25,8,16,24,4446,25,30,784,30,28,
                        25,0,220,64,214,74,12801,24,4478,25,
                        0xed4b,0x3300,22,4482,0xec4b,0x3300,254)
    celulas = monte["_celulas"](g,225,51,112)
    ovo = [(22,0),(45,0),(55,0),(91,0),(166,255)]
    chefe = [
        (211,0),(232,0),(268,0),(288,116),(324,116),(382,116),(435,116),
        (478,0),(536,116),(580,116),(628,0),(691,116),(765,116),
        (835,0),(871,116),(914,0),(944,116),(977,0),(1057,116),(1128,0),
        (1162,116),(1280,0),(1301,116),(1338,0),(1391,255),(1423,0),
        (1442,116),(1539,0),(1590,117),(1646,30),(1685,3),(1726,0),
        (1753,116),(1881,0),(1910,117),(1949,0),(1992,117),(2064,0),
        (2078,131),(2125,255),(2147,255),(2185,255)]
    assert [i for i,_ in ovo+chefe] == [i for i,t in enumerate(s) if t == 26]
    mapa = [g["npc"](225,i) for i in range(4)]
    assert [n["id"] for n,_ in mapa] == [115,116,131,174]
    maquina,_ = _luta(g,s,base,*mapa[0],50,ler(g,base,s,chefe,821),celulas,215)
    digi,ficha = _luta(g,s,base,*mapa[3],256,ler(g,base,s,ovo,121),celulas,28)
    digi["saida"] = _deslocamento(g,225,s,139,0x084e)
    analog, air = mapa[1][0], mapa[2][0]
    analog["passos"] = [_deslocamento(g,225,s,i,0x064e) for i in (746,793,865,938,958,1112)]
    air.update(pouso=_deslocamento(g,225,s,2052,0x076c),
               embarque=_deslocamento(g,225,s,2058,0xfd52))
    dados = dict(lutas=[maquina,digi], atores=[analog,air], fim=base+2*2194,
                 total_trio=s[2203]>>8, flags_trio=list(s[2197:2202:2]),
                 cidade=_cidade(g,ler,monte["_celulas"]),cardapio=_cardapio(g),
                 copias=_copias(g,ler,monte["_celulas"]),acesso=_acesso(g),
                 **_epilogo(g,ler))

    # Um incremento conjunto de 7 no disco. A divisão em três moradores
    # atende à representação da campanha e não cria três recompensas.
    trio, = [m for m in g["MARCOS"] if m["flags"] == dados["flags_trio"]]
    assert trio["offsets"] == [base+2*2202] and trio["pontos"] == dados["total_trio"]
    encontros = []
    origem = [(222,0,136,3),(225,2,131,2),(247,5,130,2)]
    for (area,k,uid,pts),flag,nome in zip(origem,trio["flags"],trio["nomes"]):
        ator = g["npc"](area,k)[0]
        assert ator["id"] == uid
        # Não há instâncias de Devimon e MetalGreymon no cume. Indexar
        # o evento de crédito em 225 e conservar o MAP de origem do ator.
        encontros.append(dict(ator,area=225,mapa=maquina["mapa"],evento=51,
                              origem_mapa=area,flag=flag,especie=flag-200,nome=nome,
                              pontos=pts,exclusivo=True,vitorias=0,batalhas=[],
                              maphead=de,inicio=base,prosperidade=trio["offsets"][0],falas=[]))
    assert sum(n["pontos"] for n in encontros) == dados["total_trio"] == 7
    unico, = [m for m in g["MARCOS"] if m["flags"] == [256]]
    # Também existe uma cópia do começo da seção após o fim do evento 5.
    assert base+2*201 == unico["offsets"][0] and unico["pontos"] == 3
    encontros.append(dict(mapa[3][0],evento=51,flag=256,especie=56,nome=unico["nomes"][0],
                          pontos=unico["pontos"],exclusivo=True,vitorias=1,
                          batalhas=[digi["batalha"]],ficha=ficha,maphead=de,inicio=base,
                          prosperidade=unico["offsets"][0],falas=[]))
    return dados, encontros
