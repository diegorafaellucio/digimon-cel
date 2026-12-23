"""Cidade dos Brinquedos. Predicados, posições, falas e fichas do DG.SCN USA."""
AVISOS=[(14,[8052,8198],["Monzaemon veio para a cidade. Ou melhor, sua fantasia apareceu de repente.","Ele decidiu deixá-la em casa."])]
TEXTOS={146:(1336,1876,"""O que é isso?!
Hagurumon, você voltou!
Hagurumon?!
O que está acontecendo?!
É uma história antiga. Um vilão veio de muito longe para esta ilha.
Os vilões disseram aos Digimon que a ilha pertencia a eles.
Os Digimon responderam que a ilha era de todos.
Os Digimon se uniram e deram uma lição nos vilões.
Os vilões prometeram voltar um dia e desapareceram.
É uma história antiga.
Que alegria... Espere um pouco.
Essa música conta a história da ilha, não é?
A história dos Digimon que derrotaram os vilões...
Quem seriam esses vilões?
Obrigado por me ajudar. Aceite isto em agradecimento.
A fantasia de Monzaemon foi para a cidade!
Espere, WaruMonzaemon deixou cair alguma coisa?
Boa sorte! É a casa ao lado!
...
Quer ouvir o coral outra vez?
Sim ou não?
Monzaemon! Você voltou com vida!
O que houve?
Vá enfrentar WaruMonzaemon! Vamos, pessoal, depressa!
Espere! Ele não é o Monzaemon que vocês conhecem.
Como assim? Ele é um Monzaemon, certo?
Sim, ele é um Monzaemon.
Um vilão chamado WaruMonzaemon sequestrou nosso amigo.
Só Monzaemon pode derrotá-lo!
Então precisamos encontrá-lo. Onde ele está?
Na casa ao lado. Vou tirar o selo da porta.
Por favor, veja o que pode fazer por nós.
Entendi. Vou ajudar!""")}


def carregar(g):
    ev, npc, ind, un, exe = (g[n] for n in ("eventos", "npc", "indices", "un", "exe"))
    assert ind(ev(145)[81], (25, 8, 2919)) and ind(ev(145)[81], (30, 3838))
    assert ind(ev(146)[5], (41, 376)) and ind(ev(146)[5], (28, 349))
    assert ind(ev(147)[81], (37963, 65280))
    assert ind(ev(151)[5], (40, 376)) and ind(ev(151)[5], (28, 270))
    assert ev(151)[254][:6] == (7029, 64679, 0, 483, 0, 668)
    assert ind(ev(144)[5], (531, 1, 161, 536, 1, 161, 569, 1))
    assert ind(ev(144)[5], (40, 363))

    atores, lutas = [], []
    for a, qtd in enumerate([3, 1, 4, 0, 3, 2, 3, 1], start=144):
        registros = [npc(a, k) for k in range(qtd)]
        atores.extend(n for n, _ in registros)
        if a < 148:
            continue

        # Uma ficha por sala só é válida se todos os guardas tiverem os
        # mesmos atributos, técnicas e probabilidades no MAP.
        v = registros[0][1]
        for n, r in registros:
            assert r[0] == v[0] and r[11:20] == v[11:20] and r[22:30] == v[22:30]
            seq = ev(a)[n["evento"]]
            luta = bool(ind(seq, (39, 103, 1, 102)))
            # O último ClearAgumon marca o encontro sem iniciar combate.
            assert luta == ((a, n["evento"]) != (150, 7))
            if a < 151:
                assert ind(seq, (28, 200 + n["id"], 254))
        tab = un("16B", exe, 0x9CEB4 + 52 * v[0] + 35)
        assert all(46 <= z < 62 for z in v[22:26])
        golpes = [tab[z - 46] for z in v[22:26]]
        assert max(golpes) < 121 and sum(v[26:30]) == 100
        lutas.append({
            "area": a, "id": v[0], "pv": v[11], "pm": v[12],
            "atq": v[15], "vel": v[17], "int": v[18], "bits": v[19],
            "golpes": golpes, "pesos": v[26:30], "def": v[16],
        })

    for a in range(148, 151):
        assert ind(ev(a)[254], (36, 622)) and ind(ev(a)[254], (30, 878))
        for porta in range(3):
            s = ev(a)[81 + porta]
            assert s[7] == 110 + porta * 256 and s[25] == (a + 1) * 256 + 75
    return dict(atores=atores, lutas=lutas, bau=g["ponto"](151, -857, 483))
