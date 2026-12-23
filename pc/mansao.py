"""Mansão, cripta e laboratório. Extrai destinos, baús, personagens e técnicas do disco USA."""
def encontro(g):
    # A recompensa vem do diálogo final na cela, não da luta em SAIB03.
    n, _ = g["npc"](67, 0)
    s = g["eventos"](67)[5]
    base = g["inicio"](67, 5)
    marco = next(m for m in g["MARCOS"] if m["flags"] == [226])
    assert s[707:715] == (28,129,28,266,28,226,31,769)
    assert base + 713 * 2 in marco["offsets"] and marco["pontos"] == 3
    falas = []
    for i, ator, texto in [
        (189,0,"Myotismon! Você está bem?"),
        (234,177,"É você! Salvou minha vida mais uma vez."),
        (281,0,"O que aconteceu aqui?"),
        (299,177,"Você viu Devimon?"),
        (325,0,"Sim. Ele estava na mansão."),
        (347,177,"Ele usou o mal para corromper minha pesquisa."),
        (387,0,"A pesquisa sobre SkullGreymon?"),
        (423,177,"Eu estava juntando os ossos. Da próxima vez vou tomar mais cuidado."),
        (498,0,"Que crueldade de Devimon!"),
        (524,177,"Eu o conheço bem."),
        (544,0,"Como assim?"),
        (554,177,"Sempre foi astuto, mas nunca tinha chegado a esse ponto."),
        (598,0,"Será que alguém controla a mente dele?"),
        (642,177,"É possível."),
        (652,177,"Se voltasse a ser ele mesmo, poderia até se juntar a vocês."),
    ]:
        falas.append(dict(ator=ator, texto=texto, original=g["fala"](s,i),
                          offset=base+2*i, **{"final": True}))
    return dict(n, especie=26, nome=marco["nomes"][0], flag=226, pontos=3, exclusivo=False,
                maphead=g["ativar"](67)[0]+26, inicio=base, prosperidade=base+1426,
                vitorias=0, batalhas=[], falas=falas)


def carregar(g):
    ev, ind, npc, r = (g[k] for k in ("eventos","indices","npc","r"))
    assert ind(ev(35)[51], (25,8,877)) and ind(ev(35)[254], (25,0,348,129,128))
    assert ev(52)[57][:7] == (25,0,358,128,359,129,360)
    assert ind(ev(55)[81], (40,375)) and ind(ev(55)[81], (28,110))
    assert ind(ev(56)[83], (41,379)) and ind(ev(56)[83], (28,348))
    assert ind(ev(66)[5], (40,379)) and ind(ev(66)[5], (41,378))
    assert ind(ev(66)[5], (28,128)) and ind(ev(66)[5], (57419,15360))
    assert ind(ev(224)[60], (13387,65284)) and ind(ev(55)[254], (28,358))
    assert ind(ev(66)[254], (28,359)) and ind(ev(68)[51], (28,130,28,290))
    assert ind(ev(221)[51], (28,345))
    i = ind(ev(35)[254], (31348,48,32))[0]
    _, x, y = ev(35)[254][i:i+3]
    bife = [round(float(z),3) for z in r["uv"](r["terrenos"][35].hom,x+.5,y+.5)]
    portas, baus = [], []
    for a in [51,52,53,54,55,56,57,58,59,60,62,63,64,232]:
        area = 65 if a == 232 else a
        eventos = ev(a)
        for k, s in eventos.items():
            if k < 81 or k > 85 or (area,k) in [(55,81),(56,83),(64,81)]:
                continue
            if (area,k)==(53,81):
                # Há dois registros 81 na tabela, o segundo é vazio.
                s=s[ind(s,(25,36,631,1,129,127))[0]:]
            i=next(i for i in range(len(s)-1) if s[i]&255==75 and s[i+1]>>8==255)
            dest, entrada = s[i]>>8, s[i+1]&255
            chave = s[5] if s[:5]==(25,36,631,1,129) else 0
            if chave:
                assert ind(s, (28,chave))
            assert k in r["mapas"][area][1]
            portas.append((area,k,65 if dest==232 else dest,entrada,chave))
        s = eventos[254]
        for i in range(0,len(s)-5,6):
            if s[i]&255 != 117:
                break
            item = s[i]>>8
            x, z = (v-65536 if v>=32768 else v for v in (s[i+1],s[i+3]))
            baus.append(dict(area=area,item=item,flag=s[i+5],p=g["ponto"](area,x,z)))
    assert len(portas)==28 and len(baus)==13, (len(portas), len(baus))
    lutas = []
    for area in (68,221):
        n, h = npc(area,0)
        assert ind(ev(area)[51],(39,103,1,102))
        tab = g["un"]("16B",g["exe"],0x9CEB4+52*h[0]+35)
        golpes = [tab[x-46] for x in h[22:26]]
        assert max(golpes)<121 and sum(h[26:30])==100
        lutas.append(dict(n,pv=h[11],pm=h[12],atq=h[15],**{"def":h[16]},
                          vel=h[17],int=h[18],bits=h[19],golpes=golpes,pesos=h[26:30]))
    atores = [npc(a,k)[0] for a,k in [(55,0),(66,0),(67,0),(67,1),(224,0)]]
    return dict(portas=portas,baus=baus,bife=bife,lutas=lutas,atores=atores)
