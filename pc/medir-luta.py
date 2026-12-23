"""Referência do PS1 para os ensaios de colisão da campanha.

Sem argumentos mede o duelo original Agumon × Agumon em MAYO00, sem comandos
do jogador nem escritas de RAM. Os modos opcionais --controle rodam em outro
processo por caso usando somente RAM transitória, sem mudar o disco ou o
programa do jogo. Nenhum modo usa arquivo de cartão ou grava estados.

Requer em local/pc/referencia-luta o ref-cli.exe (cópia de local/test/baseline.exe)
e states/slot{15,26,29,30,31,32,34}.state copiados de local/test/reference/states.

    python -B pc/medir-luta.py
    python -B pc/medir-luta.py --controle livre-1x1
    python -B pc/medir-luta.py --controle parado-1x1
    python -B pc/medir-luta.py --controle parado-1x3

Os quadros contam desde o preparo da luta. Os ticks vêm de BATTLE_FRAME_COUNT.
Contatos incluem defesas e são contados por alvo distinto na primeira animação
da técnica. Danos registram a primeira reação, sem somar o veneno posterior.
Os índices de alvo começam em 1, na ordem das espécies após o parceiro.
"""

import argparse
import csv
import hashlib
import json
import math
from pathlib import Path
import struct
import subprocess


LOCAL = Path(__file__).resolve().parents[1] / "local"
PASTA = LOCAL / "pc" / "referencia-luta"
CLI = PASTA / "ref-cli.exe"
QUADROS = 3712
# src/check_play.py. A captura avança seis frames em gpulog. A do slot 34
# recarrega o 32, portanto não soma os seis frames da última captura.
MARCOS = {29: 0, 30: 96, 31: 162, 32: 228, 34: 568}
# Endereços de config/us/symbols.txt da revisão USA. Dados coletados em cada
# quadro NTSC. O contador BATTLE_FRAME_COUNT mede os ticks de simulação.
ENTIDADES = (0x801557A8, 0x801558F8)
POSICOES = (0x801866CC, 0x801DD340)
CAMPOS = (
    (0x80134D66, 2),                      # BATTLE_FRAME_COUNT
    (0x80134EF4, 8),                      # TARGETED e ATTACKING_DIGIMON
    *((e, 84) for e in ENTIDADES),        # PARTNER_ENTITY e NPC de índice 4
    *((p + 40, 12) for p in POSICOES),    # location XYZ
    (0x8013D640, 60), (0x8013D7A8, 60),   # COMBAT_DATA.fighter[0,1]
    (0x80137A24, 28 * 16),                # ATTACK_OBJECTS
)


def sha(dados):
    return hashlib.sha256(dados).hexdigest()


def executar(comandos):
    if sha(CLI.read_bytes()) != "d872eddb6a4772950d4cc9a13cd2c84e65c2c3eca9d434ad04dd1863ffe8d670":
        raise ValueError("Use a cópia do CLI original baseline.exe.")
    disco, = (LOCAL / "disc").glob("*.cue")
    processo = subprocess.run(
        [str(CLI), "run", str(disco), "--states", "states", "--engine", "interp", "--serve"],
        input="\n".join([*comandos, "quit"]) + "\n", text=True, capture_output=True, cwd=PASTA, check=True,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0), timeout=180,
    )
    linhas = iter(processo.stdout.splitlines())
    if "SLUS-01032" not in next(linhas):
        raise ValueError("A referência requer o disco USA.")
    for c in comandos:
        linha = next(linhas)
        if not linha.startswith("ok ") or (c.startswith("loadstate") and "loaded slot" not in linha):
            raise ValueError(c + " : " + linha)
        yield linha[3:]


def capturar():
    leituras = [f"peek 0x{a:x} {n}" for a, n in CAMPOS]
    comandos = []
    for slot in MARCOS:
        comandos.extend([f"loadstate {slot}", *leituras])
    comandos.extend(["loadstate 29", "peek 0x8012f344 40", "peek 0x80134d4c 4",
                     f"peek 0x{0x8012ceb4 + 52 * 3 + 35:x} 16"])
    comandos.extend((leituras + ["wait 1"]) * QUADROS)
    linhas = executar(comandos[:-1])
    def resposta():
        return next(linhas)

    def ler():
        bloco = tuple(bytes.fromhex(resposta()) for _ in CAMPOS)
        assert all(len(d) == n for d, (_, n) in zip(bloco, CAMPOS))
        return bloco

    def carregar(slot):
        if resposta() != f"loaded slot {slot}":
            raise ValueError(f"Falha com a cópia do slot {slot}")
        return ler()

    ancoras = {fr: carregar(slot) for slot, fr in MARCOS.items()}
    if resposta() != "loaded slot 29":
        raise ValueError("O CLI não carregou o estado 29.")
    tabela = struct.unpack("<10I", bytes.fromhex(resposta()))
    assert (tabela[1], tabela[4]) == ENTIDADES
    assert struct.unpack("<I", bytes.fromhex(resposta()))[0] == 0x8013D640
    golpes = bytes.fromhex(resposta())  # slots de Agumon na própria RAM
    quadros = []
    for i in range(QUADROS):
        if i:
            assert resposta() == f"frame {i}"
        bloco = ler()
        if i in ancoras and ancoras[i] != bloco:
            raise ValueError(f"Divergência com o estado de referência no quadro {i}")
        quadros.append(bloco)
    return golpes, quadros


def amostra(ent, pos, luta, lado, golpes):
    def u16(blob, offset):
        return struct.unpack_from("<H", blob, offset)[0]

    assert struct.unpack_from("<II", ent) == (3, POSICOES[lado])
    x, _, z = struct.unpack("<iii", pos)
    # Segunda leitura independente nas coordenadas de ponto fixo da entidade.
    assert x == struct.unpack_from("<i", ent, 16)[0] >> 15
    assert z == struct.unpack_from("<i", ent, 24)[0] >> 15
    anim = ent[0x2e]
    tecnica = golpes[anim - 0x2e] if 0x2e <= anim < 0x3e else None
    if tecnica is not None:
        assert luta[0x38] == anim and tecnica in (2, 43)
    return dict(x=x, z=z, anim=anim, quadro_anim=u16(ent, 28), tecnica=tecnica,
                pv=u16(ent, 0x4c), pm=u16(ent, 0x4e), dano_pendente=u16(luta, 0x2e),
                custo_pendente=u16(luta, 0x30), estado=u16(luta, 0x34))


def analisar(golpes, quadros):
    trilha, eventos = [], []
    ativos = [None, None]
    anterior = [None, None]
    fila = None
    for fr, (tempo, atores, a, b, pa, pb, ca, cb, objetos) in enumerate(quadros):
        tick, = struct.unpack("<H", tempo)
        lados = [amostra(a, pa, ca, 0, golpes), amostra(b, pb, cb, 1, golpes)]
        p, r = lados
        distancia2 = (p["x"] - r["x"]) ** 2 + (p["z"] - r["z"]) ** 2
        distancia = round(math.sqrt(distancia2), 3)
        linha = dict(frame=fr, tick=tick, distancia2=distancia2, distancia=distancia)
        for prefixo, dados in zip(("p", "r"), lados):
            linha.update({prefixo + "_" + k: v for k, v in dados.items()})
        contatos = [objetos[i:i+28] for i in range(0, len(objetos), 28)
                    if objetos[i:i+4] != b"\xff" * 4]
        assert len(contatos) <= 1  # evita associar colisões ambíguas
        linha["contato_hex"] = contatos[0].hex() if contatos else ""
        trilha.append(linha)
        if contatos and not fila:
            alvo, _, x, y, z, _, _, _, autor = struct.unpack("<ii4hiii", contatos[0])
            i = (1, 4).index(autor)
            assert alvo == (4, 1)[i]
            fila = ativos[i]
            assert fila and fila["frame_contato"] is None
            fila.update(frame_contato=fr, tick_contato=tick, x_contato=x, y_contato=y, z_contato=z,
                        ate_contato=tick - fila["tick_inicio"])
        elif not contatos and fila:
            # No primeiro quadro da reação, parte do dano pode ter sido
            # descontada e o restante ainda estar em hpDamageBuffer.
            j = 1 if fila["autor"] == "parceiro" else 0
            alvo = lados[j]
            bruto = anterior[j]["pv"] - alvo["pv"] + alvo["dano_pendente"]
            assert not anterior[j]["dano_pendente"]
            if alvo["anim"] == 0x25 and not bruto:
                resultado = "defesa"
            else:
                assert alvo["anim"] == 0x28 and bruto > 0
                resultado = "dano"
            fila.update(frame_reacao=fr, tick_reacao=tick, ate_reacao=tick - fila["tick_inicio"],
                        resultado=resultado, dano_bruto=bruto, pv_antes=anterior[j]["pv"],
                        distancia_reacao=distancia)
            fila = None
        for i, atual in enumerate(lados):
            if anterior[i] and anterior[i]["anim"] == atual["anim"]:
                continue
            if ativos[i]:
                mov = ativos[i]
                mov.update(frame_fim_anim=fr, ticks_anim=tick - mov["tick_inicio"],
                           custo_pm=mov["pm_antes"] - atual["pm"])
                if atual["anim"] == 0x28 and mov["frame_contato"] is None:
                    mov["resultado"] = "interrompido"
                ativos[i] = None
            if atual["tecnica"] is not None:
                assert struct.unpack("<II", atores) == (ENTIDADES[1-i], ENTIDADES[i])
                alvo = lados[1-i]
                mov = dict(autor=("parceiro", "rival")[i], tecnica=atual["tecnica"],
                           nome={2: "Spit Fire", 43: "Sonic Jab"}[atual["tecnica"]],
                           frame_inicio=fr, tick_inicio=tick, x=atual["x"], z=atual["z"],
                           alvo_x=alvo["x"], alvo_z=alvo["z"], distancia_inicio=distancia,
                           pm_antes=anterior[i]["pm"], custo_pm=None, resultado="sem contato observado",
                           frame_contato=None, tick_contato=None, ate_contato=None,
                           x_contato=None, y_contato=None, z_contato=None, frame_reacao=None,
                           tick_reacao=None, ate_reacao=None, distancia_reacao=None,
                           dano_bruto=0, pv_antes=None, pv_retirados=0, frame_fim_anim=None, ticks_anim=None)
                ativos[i] = mov
                eventos.append(mov)
        anterior = lados
    assert not any(ativos) and not fila
    for evento in eventos:
        if evento["resultado"] == "dano":
            alvo = "r" if evento["autor"] == "parceiro" else "p"
            fim = next(q for q in trilha[evento["frame_reacao"]:] if not q[alvo + "_dano_pendente"])
            evento["pv_retirados"] = evento["pv_antes"] - fim[alvo + "_pv"]
            assert evento["pv_retirados"] == min(evento["dano_bruto"], evento["pv_antes"])
    return trilha, eventos


def resumir(chave, quadros, especie, tecnicas, ids, parado):
    # Cada quadro traz as entidades, as posições e os combatentes na
    # ordem de formação. Os contatos são atribuídos pelo casterId, pois a
    # última animação iniciada pode pertencer ao outro lado.
    esperado = int(chave.split("-")[0])
    slot = tecnicas.index(esperado) + 46
    amostras = []
    for tempo, atores, *dados in quadros:
        n = len(ids)
        ent = dados[:n]
        pos = [struct.unpack("<iii", loc)[::2] for loc in dados[n:n+n]]
        combat = dados[n+n:n*3]
        for i, ator in enumerate(ent):
            assert (struct.unpack_from("<i", ator, 16)[0] >> 15, struct.unpack_from("<i", ator, 24)[0] >> 15) == pos[i]
        assert [ator[0] for ator in ent] == especie
        objetos = dados[-1]
        contato = set()
        for i in range(0, len(objetos), 28):
            alvo, _, _, _, _, _, _, _, autor = struct.unpack_from("<ii4hiii", objetos, i)
            if alvo >= 0 and autor == ids[0]:
                contato.add(ids.index(alvo))
        amostras.append((struct.unpack("<H", tempo)[0], ent, pos, combat, contato, atores))
    ini = next((i for i, (_, e, *_) in enumerate(amostras) if e[0][46] == slot), None)
    if ini is None:
        # Observação negativa no corredor entre Icemon e os dois Hyogamon.
        # Conservar o caso original. A medição de controle com outra
        # disposição fica numa tabela separada, sem substituir o bloqueio.
        assert chave == "37-3-3" and parado
        assert all(q[1:] == amostras[0][2][1:] and c[0][56] in (0, slot)
                   and not objetos and e[0][78:80] == amostras[0][1][0][78:80]
                   for _,e,q,c,objetos,_ in amostras)
        pos0 = amostras[0][2]
        return dict(caso=chave, modo="parado", especie=",".join(map(str, especie)),
                    pos_iniciais_xz=" / ".join(f"({x},{z})" for x,z in pos0),
                    distancia_inicial=math.dist(pos0[0],pos0[1]),
                    resultado=f"sem início em {len(amostras)} quadros",
                    n_contatos=0, danos_por_alvo="0,0,0", custo_pm=0, debitos=0,
                    sha256=sha(b"".join(v for q in quadros for v in q)))
    fim = next(i for i in range(ini+1, len(amostras)) if amostras[i][1][0][46] != slot)
    ti, e, z, c, _, atores = amostras[ini]
    assert c[0][56] == slot
    # Atores simultâneos podem atualizar BATTLE_ATTACKING_DIGIMON no mesmo tick.
    def pm(i):
        return struct.unpack_from("<H", amostras[i][1][0], 78)[0]
    contatos, respostas, danos, bloqueios = {}, {}, {}, set()
    # A onda de Red Inferno continua viajando depois do fim do clipe.
    # Parar na próxima ação do parceiro evita atribuir um segundo golpe.
    for i in range(ini, min(fim+(90 if esperado == 3 else 6), len(amostras))):
        t, e, q, f, tocados, _ = amostras[i]
        if i >= fim and e[0][46] >= 46:
            break
        for alvo in sorted(tocados):
            contatos.setdefault(alvo, i)
        for alvo in contatos:
            if alvo in respostas or e[alvo][46] not in (37,40,41):
                continue
            if e[alvo][46] == 37:
                bloqueios.add(alvo)
            pv_antes = struct.unpack_from("<H", amostras[i-1][1][alvo], 76)[0]
            pv_apos = struct.unpack_from("<H", e[alvo], 76)[0]
            pendente = struct.unpack_from("<H", f[alvo], 46)[0]
            danos[alvo] = pv_antes - pv_apos + pendente
            respostas[alvo] = i
    primeiro = min(contatos.values(), default=None)
    reacao = min(respostas.values(), default=None)
    if parado:
        for _,e,q,*_ in amostras[:(primeiro or fim)+1]:
            assert q[1:] == amostras[0][2][1:] and all(v[46] == 33 for v in e[1:])
    def tick(frame):
        return amostras[frame][0] if frame is not None else None
    def diferenca(frame):
        return tick(frame)-ti if frame is not None else None
    def seq(seq):
        return ",".join(str(v) for v in seq)
    def coord(seq):
        return " / ".join(f"({x},{z})" for x,z in seq)
    resultado = "sem contato observado"
    if danos:
        resultado = "defesa" if not sum(danos.values()) else ("dano e defesa" if bloqueios else "dano")
    elif amostras[fim][1][0][46] in (40,41):
        resultado = "interrompido"
    q0 = amostras[0][2]
    return dict(caso=chave, modo="parado" if parado else "livre", especie=seq(especie),
                pos_iniciais_xz=coord(q0), distancia_inicial=math.dist(q0[0], q0[1]),
                distancia_anim=round(math.dist(z[0],z[1]),3), pos_anim_xz=coord(z),
                frame_anim=ini, tick_anim=ti, frame_contato=primeiro, tick_contato=tick(primeiro),
                delta_contato=diferenca(primeiro), frame_reacao=reacao, tick_reacao=tick(reacao),
                delta_reacao=diferenca(reacao), resultado=resultado, n_contatos=len(contatos),
                alvos_contato=seq(sorted(contatos)), ticks_por_alvo=seq(tick(contatos[i]) for i in sorted(contatos)),
                alvos_defesa=seq(sorted(bloqueios)), alvos_dano=seq(i for i in danos if danos[i]),
                danos_por_alvo=seq(danos.get(i,0) for i in range(1,len(ids))),
                custo_pm=pm(ini-1)-pm(fim), debitos=sum(pm(i)<pm(i-1) for i in range(ini,fim+1)),
                ticks_anim=diferenca(fim), sha256=sha(b"".join(v for q in quadros for v in q)))


def exportar(nome, linhas):
    with (PASTA / nome).open("w", encoding="utf-8", newline="") as f:
        t = csv.DictWriter(f, fieldnames=list(linhas[0]), delimiter="\t", lineterminator="\n")
        t.writeheader()
        t.writerows(linhas)


def rota_controle(tec, grupo):
    # O item de evolução é oferecido pelo próprio menu. Assim o motor
    # carrega o Kabuterimon completo e escolhe Poison Claw após a evolução.
    evoluir = ["loadstate 15", "poke8 0x8013d474 87", "poke8 0x8013d492 1",
               "press t 6", "wait 45", "press x 6", "wait 100", "press x 6",
               "wait 38", "press x 6", "wait 3100"]
    equipar = ["poke8 0x801557ec 50"] if tec == 3 else []  # Red Inferno antes de carregar o EFE
    if grupo:
        # Temporários SCRIPT_PARAM_1 e SCRIPT_STATE_2 da transição já em
        # andamento na saída da praça. Destino ICSA06/0. Sino 36 na mochila.
        # O jogo lê o mapa, forma o grupo e carrega os 3 NPCs sem intervenção.
        inicio = evoluir if tec == 37 else ["loadstate 15", *equipar]
        return inicio + [
            "poke8 0x8013d474 36", "poke8 0x8013d492 1", "press down 170", "press left 225",
            "poke8 0x80134ff8 102", "poke8 0x80134ffa 0", "wait 740",
            "press down 65", "wait 180",
        ] + ["press x 6", "wait 18"] * 4 + ["wait 680"]
    if tec == 2:
        return ["loadstate 29"]
    inicio = (evoluir + ["press down 170", "press left 285", "wait 510"]
              if tec == 37 else ["loadstate 26", *equipar])
    return inicio + ["press x 6", "wait 12"] * 16 + ["wait 380"]


def geometria(tec, faixa, grupo):
    extra = [0, 200, 650][faixa-1]
    raio = 240 if tec == 37 else 120
    if grupo:
        d = raio + 105 + extra
        a = 140 - d//2
        return [(a, -970), (a + d, -970), (620, -1370), (640, -545)]
    d = raio + 120 + extra
    return [(1050 + d//2, 1300), (1050 - d//2, 1300)]


def medir_caso(tec, faixa, grupo, parado, afastados=False):
    ids = [1, 2, 3, 4] if grupo else [1, 4]
    n = len(ids)
    especies = [19 if tec == 37 else 3] + ([94, 72, 72] if grupo else [3])
    entidades = (0x801557A8, 0x80155828, 0x80155890, 0x801558F8) if grupo else ENTIDADES
    locais = (0x801866CC, 0x801D9338, 0x801D8288, 0x801D7320) if grupo else POSICOES
    ficha = [0x8013D640 + 0x168*i for i in range(n)]
    campos = [CAMPOS[0], CAMPOS[1], *((e,84) for e in entidades),
              *((p+40,12) for p in locais), *((c,60) for c in ficha), CAMPOS[-1]]
    pos = geometria(tec, faixa, grupo)
    if afastados:
        assert grupo and parado and tec == 37 and faixa == 3
        pos[2:] = [(840,-1470), (840,-460)]
    preparacao = rota_controle(tec, grupo)
    conferir = ["peek 0x80134d6c 1", f"peek 0x8013dcac {n}", "peek 0x80139a0c 28",
                f"peek 0x{0x8012ceb4 + 52 * especies[0] + 35:x} 16"]
    alteracoes = []
    for i, (x, z) in enumerate(pos):
        # Coordenadas inteiras XYZ e acumuladores Q15 precisam concordar.
        for off, v in [(0,x),(8,z)]:
            alteracoes += [f"poke32 0x{entidades[i]+16+off:x} {(v<<15) & 0xffffffff}",
                           f"poke32 0x{locais[i]+40+off:x} {v & 0xffffffff}"]
        if i and parado:
            # FIGHTER_FLAG_ON_COOLDOWN, nenhuma técnica na fila e 120 ticks
            # de espera. Preserva atributos, PM, acerto, defesa e colisões.
            alteracoes += [f"poke8 0x{ficha[i]+0x35:x} 16", f"poke8 0x{ficha[i]+0x36:x} 255",
                           f"poke8 0x{ficha[i]+0x28:x} 120"]
    leituras = [f"peek 0x{a:x} {t}" for a, t in campos]
    qt = (300 if grupo and tec == 3 else 195) if parado else 420
    if grupo and tec == 37 and faixa == 3 and not afastados:
        qt = 490
    comandos = preparacao + conferir + alteracoes + (leituras + ["wait 1"])*qt
    saidas = executar(comandos)
    for _ in preparacao:
        next(saidas)
    total, ordem, efeitos, slots = [bytes.fromhex(next(saidas)) for _ in conferir]
    assert total[0] == n-1 and list(ordem) == ids and efeitos[:2] == bytes([tec,1])
    for _ in alteracoes:
        next(saidas)
    quadros = []
    for _ in range(qt):
        bloco = tuple(bytes.fromhex(next(saidas)) for _ in leituras)
        assert all(len(d) == t for d, (_,t) in zip(bloco,campos))
        quadros.append(bloco)
        next(saidas)  # wait
    assert all(struct.unpack_from("<I", e, 4)[0] == l for e,l in zip(quadros[0][2:],locais))
    assert pos == [struct.unpack("<iii", v)[::2] for v in quadros[0][2+n:2+n*2]]
    chave = f"{tec:02}-{faixa}-{n-1}"
    return resumir(chave, quadros, especies, slots, ids, parado)


def controlados(modo):
    grupo = modo == "parado-1x3"
    linhas = []
    for tec in (2,3,37):
        for faixa in (1,2,3):
            dado = medir_caso(tec, faixa, grupo, modo != "livre-1x1")
            print(dado["caso"], dado.get("tick_anim"), dado.get("tick_contato"), dado["resultado"], flush=True)
            linhas.append(dado)
    exportar(modo+".tsv",linhas)
    if grupo:
        variante = medir_caso(37, 3, True, True, afastados=True)
        variante["modo"] = "parado, laterais afastados"
        exportar("37-3-3-afastados.tsv", [variante])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--controle", choices=["livre-1x1", "parado-1x1", "parado-1x3"])
    args = parser.parse_args()
    if args.controle:
        return controlados(args.controle)
    golpes, quadros = capturar()
    trilha, ataques = analisar(golpes, quadros)
    exportar("trajetoria.tsv", trilha)
    exportar("ataques.tsv", ataques)
    resultado = dict(
        origem="SLUS-01032 NTSC-U, MAYO00, dois Agumon, slot29 sem comandos",
        quadros=QUADROS, sha256_leituras=sha(b"".join(b for q in quadros for b in q)),
        marcos_verificados=MARCOS, ataques=len(ataques), pv_parceiro=trilha[-1]["p_pv"],
        pv_rival=trilha[-1]["r_pv"], nocaute=next(l["frame"] for l in trilha if not l["r_pv"]),
        resultados={k: sum(a["resultado"] == k for a in ataques)
                    for k in sorted({a["resultado"] for a in ataques})},
        unidades="frame = quadro NTSC relativo ao slot 29. tick = BATTLE_FRAME_COUNT. "
                 "ate_contato e ate_reacao em ticks. Posições X/Z do mundo PS1. "
                 "p = parceiro, r = rival. O contato é observado em ATTACK_OBJECTS, "
                 "a reação é a mudança de animação e/ou de PV após a leitura do contato.",
    )
    texto = json.dumps(resultado, ensure_ascii=False, indent=2)
    (PASTA / "referencia.json").write_text(texto + "\n", encoding="utf-8")
    print(texto)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Execute sem -O para verificar as leituras da batalha.")
    main()
