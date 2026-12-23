"""Resume sete controles reais de Agumon em MAYO00.
Grava o resumo com --gerar. Para renovar os dados de entrada use antes
python -B simultaneos.py em local/pc/referencia-luta. As colunas mostram
o que foi observado no disco. Os testes de PC ficam em testes_movimento.rs.
"""
from pathlib import Path
from argparse import ArgumentParser
import csv
import io

base = Path(__file__).resolve().parent
origem = base.parent / "local/pc/referencia-luta"
destino = base / "testes/interrupcoes-ps1.tsv"

def primeiro(linhas, coluna, valor, inicio=1):
    return next((int(r["tick"]) for r in linhas if int(r["tick"])>=inicio and r[coluna]==str(valor)), None)

def analisar(nome):
    with (origem/(nome+".tsv")).open(encoding="utf8",newline="") as f:
        registros=list(csv.DictReader(f,delimiter="\t"))
    assert [int(r["tick"]) for r in registros]==list(range(1,len(registros)+1))
    def hp(lado):
        return [int(r[lado+"hp"])-int(r[lado+"buffer"]) for r in registros]
    def perda(lado, vida):
        return next((n for n,v in enumerate(hp(lado),1) if v<vida),None)
    def contato(golpe,desde):
        return next((int(r["tick"]) for r in registros if int(r["tick"])>=desde and golpe in r["contatos"].split(",")),None)
    # Na defesa do soco já ocorreu uma troca. O último ataque do rival
    # começa no ciclo 79 e é o objeto desta observação.
    inicio=79 if nome=="defesa-jab" else 1
    fogo=primeiro(registros,"panim",46,inicio)
    soco=primeiro(registros,"ranim",51,inicio)
    rp=primeiro(registros,"panim",37,inicio) or perda("p",800)
    rr=primeiro(registros,"ranim",37,inicio) or (perda("r",400) if inicio==1 else None)
    c1,c2=contato("1>4",inicio),contato("4>1",inicio)
    if c1: assert rr==c1+1
    if c2: assert rp==c2+1
    assert int(registros[-1]["ppm"])==570
    return [nome,fogo,soco,c1,c2,rp,rr,800-hp("p")[-1],400-hp("r")[-1] if inicio==1 else None]

def dados():
    casos=["corte-t1","corte-t2","corte-t3","sim-2","voo-400","defesa-fogo","defesa-jab"]
    linhas=[analisar(nome) for nome in casos]
    assert [r[1:4] for r in linhas[:3]]==[[1,3,14],[2,3,None],[3,3,None]]
    assert [r[4:6] for r in linhas[:3]]==[[11,12]]*3
    assert linhas[3][3:7]==[11,11,12,12]
    assert linhas[4][5:7]==[12,15]
    assert linhas[5][6:]==[17,0,0] and linhas[6][5:]==[88,None,4,None]
    tabela=io.StringIO()
    w=csv.writer(tabela,delimiter="\t",lineterminator="\n")
    w.writerow(["Amostra","Início Spit Fire","Início Sonic Jab","Contato fogo","Contato soco","Reação parceiro","Reação adversário","PV perdidos parceiro","PV perdidos adversário"])
    w.writerows(linhas)
    return tabela.getvalue()

if __name__=="__main__":
    parser=ArgumentParser(description=__doc__)
    parser.add_argument("--gerar",action="store_true")
    resultado=dados()
    if parser.parse_args().gerar:
        destino.write_text(resultado,encoding="utf8",newline="\n")
    assert resultado==destino.read_text(encoding="utf8")
    print("Sete controles do PS1 conferidos. Reação no ciclo seguinte em todos os contatos iniciais.")
