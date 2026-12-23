"""Compara as amostras de MAYO00 sem comandos do jogador.

O argumento opcional substitui apenas a tabela do PC atual. As sementes
dos dois motores são independentes. O caso 0 do PS1 é um controle separado.
"""
import csv
from argparse import ArgumentParser
from collections import Counter
from hashlib import sha256
from math import hypot, isfinite
from pathlib import Path
from statistics import median

TESTES = Path(__file__).resolve().parent / "testes"


def ler(arquivo, resumo=None):
    texto = arquivo.read_text(encoding="utf-8-sig")
    if resumo and sha256(texto.encode()).hexdigest() != resumo:
        raise ValueError(f"Referência alterada em {arquivo}")
    leitor = csv.DictReader(texto.splitlines(), delimiter="\t")
    return [{k: v if k in ("autor", "sha256", "sha256_ram") else int(v)
             for k, v in r.items() if k != "segundos_20hz"} for r in leitor]


def referencia():
    duelos = ler(TESTES / "sementes-ps1-mayo00.tsv",
                 "76ac3b20ffed1e5a9ffd7047d018dd89d7a4219bd1857848ce8714650823f3e1")
    inicios = ler(TESTES / "sementes-ps1-golpes.tsv",
                  "9ba9e63fa9eff276ae596895428548f60405b67ccd55d598b295eb9444df242b")
    assert [d["caso"] for d in duelos] == list(range(33))
    assert len({d["sha256"] for d in duelos}) == len({d["sha256_ram"] for d in duelos}) == 33
    assert sum(d["golpes_parceiro"] + d["golpes_rival"] for d in duelos) == len(inicios)
    linhas, cortes = [], Counter()
    for d in duelos:
        eventos = [e for e in inicios if e["caso"] == d["caso"]]
        assert d["controle"] == int(d["caso"] == 0)
        assert d["vitoria"] == int(d["pv_rival"] == 0) and d["pm_rival"] == 300
        assert d["ciclo_contato_final"] + 1 == d["ciclo_golpe_final"] <= d["ciclo_pv_zero"] <= d["duracao_ciclos"]
        assert all(e["semente"] == d["semente"] and 0 < e["ciclo"] <= d["duracao_ciclos"] for e in eventos)
        assert len({(e["autor"], e["ciclo"]) for e in eventos}) == len(eventos)
        for lado in ("parceiro", "rival"):
            acoes = [e for e in eventos if e["autor"] == lado]
            assert len(acoes) == d["golpes_" + lado]
            assert sum(e["interrompido_no_inicio"] for e in acoes) == d["interrupcao_inicial_" + lado]
            if not d["controle"]:
                cortes[lado] += d["interrupcao_inicial_" + lado]
        rival = Counter(e["tecnica"] for e in eventos if e["autor"] == "rival")
        assert set(rival) <= {43, 2} and rival[43] == d["sonic_jab_rival"] and rival[2] == d["spit_fire_rival"]
        if not d["controle"]:
            linhas.append(dict(semente=d["semente"], ciclos=d["ciclo_golpe_final"],
                parceiro=d["golpes_parceiro"], rival=d["golpes_rival"], socos_rival=rival[43],
                p_pv=d["pv_parceiro"], r_pv=d["pv_rival"], p_pm=d["pm_parceiro"]))
    print("No PS1, o ponteiro de ataque registra a operação mesmo se o dano substitui a animação no mesmo ciclo.")
    for lado in ("parceiro", "rival"):
        n = sum(r[lado] for r in linhas)
        print(f"  {lado}  {n} operações, {n - cortes[lado]} animações visíveis, {cortes[lado]} interrupções imediatas")
    return linhas


def comparar(nome, linhas, tamanho):
    if len(linhas) != tamanho or len({r["semente"] for r in linhas}) != tamanho:
        raise ValueError(f"{nome} exige {tamanho} sementes distintas")
    for r in linhas:
        # Abertura sem itens. O parceiro só conhece Spit Fire, a 30 PM.
        if not (r["ciclos"] > 0 and 0 < r["parceiro"] and 0 < r["rival"]
                and 0 <= r["socos_rival"] <= r["rival"]
                and 0 <= r["p_pv"] <= 800 and 0 <= r["r_pv"] <= 400
                and min(r["p_pv"], r["r_pv"]) == 0 and 0 <= r["p_pm"] == 600 - 30 * r["parceiro"]):
            raise ValueError(f"Contagens ou atributos inconsistentes em {nome}, semente {r['semente']}")
    vitorias = sum(r["p_pv"] > 0 for r in linhas)
    p, r, socos = (sum(d[k] for d in linhas) for k in ("parceiro", "rival", "socos_rival"))
    med = [median(d[k] for d in linhas) for k in ("ciclos", "p_pv", "p_pm", "parceiro", "rival", "socos_rival")]
    print(f"{nome:<16} {vitorias:>2}/{tamanho} " + "".join(f"{v:>8g}" for v in med)
          + f" {p:>6} {r:>6} {socos:>6} {r-socos:>6} {socos/r:>7.1%}")


def distancias(nome, caminho, resumo):
    with caminho.open(encoding="utf-8-sig") as f:
        dados = [e for e in csv.DictReader(f, delimiter="\t") if int(e["caso"])]
    if {int(e["caso"]) for e in dados} != set(range(1, len(resumo)+1)):
        raise ValueError(f"Casos de posição incompletos em {nome}")
    for caso, linha in enumerate(resumo, 1):
        acoes = [e for e in dados if int(e["caso"]) == caso]
        chaves = {(e["autor"], int(e["ciclo"])) for e in acoes}
        contagens = Counter((e["autor"], int(e["tecnica"])) for e in acoes)
        if (len(chaves) != len(acoes) or
                any(int(e["semente"]) != linha["semente"] or not 0 < int(e["ciclo"]) <= linha["ciclos"] for e in acoes) or
                contagens != Counter({("parceiro",2):linha["parceiro"],("rival",43):linha["socos_rival"],
                                       ("rival",2):linha["rival"]-linha["socos_rival"]})):
            raise ValueError(f"Posições incompatíveis com o resumo em {nome}, caso {caso}")
    for ator, golpe in (("parceiro",2),("rival",2),("rival",43)):
        ds = [hypot(float(e["x"])-float(e["alvo_x"]), float(e["z"])-float(e["alvo_z"]))
              for e in dados if e["autor"] == ator and int(e["tecnica"]) == golpe]
        if not all(isfinite(d) for d in ds):
            raise ValueError(f"Posição inválida em {nome}")
        if ds:
            print(f"{nome:<5} {ator:<9} {golpe:>2}   {len(ds):3} inícios   {min(ds):7.2f}   {median(ds):7.2f}   {max(ds):7.2f}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("pc", type=Path, nargs="?", default=TESTES / "sementes-mayo00.tsv")
    parser.add_argument("--acoes", type=Path, help="Arquivo TSV gerado com DW_ACOES_MAYO00 para as mesmas sementes")
    args = parser.parse_args()
    ps1 = referencia()
    print("Sem comandos do jogador. Medianas do ciclo fatal, PV e PM do parceiro e inícios por duelo. Totais à direita.")
    print("Amostra           Vit.   Ciclo      PV      PM   Parc.   Rival   Socos   Parc.  Rival  Socos   Fogo  %Socos")
    comparar("PS1", ps1, len(ps1))
    comparar("PC 75DC99EB", ler(TESTES / "sementes-75DC99EB.tsv"), len(ps1))
    avaliado = ler(args.pc)
    comparar("PC avaliado", avaliado, len(ps1))
    if args.acoes:
        print("Distância XZ no início do golpe em unidades do mapa. Mínimo, mediana e máximo.")
        distancias("PS1", TESTES / "sementes-ps1-golpes.tsv", ps1)
        distancias("PC", args.acoes, avaliado)
