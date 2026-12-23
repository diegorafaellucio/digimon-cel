"""Confere a duração dos dois episódios na gravação de controle do disco."""
from pathlib import Path
import csv

origem = Path(__file__).resolve().parents[1] / "local/pc/referencia-luta/trajetoria.tsv"
with origem.open(encoding="utf-8-sig") as f:
    ultimo = {int(r["tick"]): r for r in csv.DictReader(f, delimiter="\t")}
for lado, inicio, livre, fim, inteligencia in [("r", 520, 546, 617, 50), ("p", 720, 727, 761, 70)]:
    assert inicio == (inteligencia // 2 + 1) * 20
    ativo = [t for t, r in ultimo.items() if int(r[lado+"_estado"]) & 0x2000]
    assert ativo == list(range(inicio, fim+1)), (lado, ativo)
    anim = lambda t: int(ultimo[t][lado+"_anim"])
    assert all(anim(t) != 19 for t in range(inicio, livre))
    assert all(anim(t) == 19 for t in range(livre, fim))
    assert anim(fim) == 40
    print(lado, "gatilho", inicio, "animação", livre, "dano", fim, "retomada", fim+1)

    # O índice visível do clipe em Agumon avança de 2 até 11 e então para.
    assert all(int(ultimo[t][lado+"_quadro_anim"]) == min(11, t-livre+2) for t in range(livre,fim))

if __name__ == "__main__":
    from argparse import ArgumentParser
    from collections import defaultdict

    def ler(f):
        with f.open(encoding="utf-8-sig") as arquivo:
            return list(csv.DictReader(arquivo, delimiter="\t"))

    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--pausas",type=Path,help="TSV de ciclos de DW_PAUSAS_MAYO00")
    parser.add_argument("--resumo",type=Path,help="TSV da mesma execução de DW_SEMENTES_MAYO00")
    args=parser.parse_args()
    if not args.pausas and not args.resumo:
        raise SystemExit()
    if not args.pausas or not args.resumo:
        parser.error("Informe os dois arquivos da execução do PC.")
    ps=ler(origem.with_name("distracoes.tsv"))
    pc=ler(args.pausas)
    res=ler(args.resumo)
    assert len(res)==len({r["semente"] for r in res})==32
    assert all(r["ator"] in ("0","1") for r in pc)
    for idx,autor,periodo in (("0","parceiro",720),("1","rival",520)):
        eventos=defaultdict(list)
        for r in pc:
            if r["ator"]!=idx:
                continue
            caso,t=int(r["caso"]),int(r["ciclo"])
            assert 1<=caso<=32 and periodo<=t<=int(res[caso-1]["ciclos"])
            assert res[caso-1]["semente"]==r["semente"]
            eventos[caso, t//periodo*periodo].append(r)
        total=sum(int(r["ciclos"])//periodo for r in res)
        validos=[r for r in ps if r["controle"]=="0" and r["ator"]==autor]
        assert all(int(r["gatilho"])%periodo==0 for r in validos)
        assert all(int(r["ativou"])==int(int(r["primeiro_rand100"])<int(r["chance"])) for r in validos)
        print(autor,"PS1",sum(int(r["ativou"]) for r in validos),"/",len(validos),
              "PC",len(eventos),"/",total,"pausas de 100 ciclos no PC",
              sum(int(g[-1]["quadro"])==101 for g in eventos.values()))
        for (caso,inicio),g in eventos.items():
            assert [int(r["ciclo"]) for r in g]==list(range(inicio,inicio+len(g)))
            q=[int(r["quadro"]) for r in g if int(r["quadro"])]
            assert len(q)<=100 and q==list(range(2,len(q)+2)),(caso,inicio,q)
            assert len({r["ritmo"] for r in g})==1,(caso,inicio)
