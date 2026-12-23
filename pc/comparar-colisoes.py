"""Compara tempos desde a animação, não os quadros de vídeo de duas máquinas."""
import csv
from pathlib import Path
from collections import Counter

D = Path(__file__).resolve().parent / 'testes'
def ler(nome):
    with (D / nome).open(encoding='utf-8-sig', newline='') as f:
        return list(csv.DictReader(f, delimiter='\t'))

ps = {r['caso']:r for n in ('1x1','1x3') for r in ler('colisoes-ps1-'+n+'.tsv')}
pc = {r['Caso']:r for r in ler('colisoes-pc.tsv')}
plano = ler('plano-colisoes.tsv')
assert len(plano)==len(pc)==len(ps)==18 and set(pc)==set(ps)==set(r['Caso'] for r in plano)
cabecalho = list(plano[0])[:6]+['Contato PS1 (ciclos)','Contato PC (ciclos)','Diferença PC menos PS1 (ms)','Contatos PS1','Contatos PC','PM PS1','PM PC','Débitos PS1','Débitos PC','Distância no disparo PS1','Distância no disparo PC','Estado']
linhas = []
for r in plano:
    a,b = ps[r['Caso']],pc[r['Caso']]
    assert abs(float(a['distancia_inicial'])-float(b['Distância inicial']))<1
    assert r['PM da tabela']==b['PM debitados'] and b['Execuções']=='1'
    t,u = a['delta_contato'],b['Ciclos até contato geométrico']
    contatos = ''
    if t:
        tempos = [0]*int(r['Rivais'])
        for k,x in zip(a['alvos_contato'].split(','),a['ticks_por_alvo'].split(','),strict=True):
            tempos[int(k)-1]=int(x)-int(a['tick_anim'])
        contatos=','.join(map(str,tempos))
        assert int(t)==min(q for q in tempos if q)
    medidos=b['Ciclos por rival (0 indica sem contato)']
    if not t: estado='PS1 sem ataque em 490 quadros'
    elif a['custo_pm']!=b['PM debitados'] or a['debitos']!=b['Execuções']: estado='Gasto de PM diferente'
    elif a['alvos_contato']!=b['Alvos em contato']:estado='Alvos diferentes'
    elif t!=u:estado='Primeiro contato diferente'
    elif contatos!=medidos:estado='Tempos secundários diferentes'
    else:estado='Contatos e PM iguais'
    linhas.append(list(r.values())[:6]+[t,u,50*(int(u)-int(t)) if t else '',contatos,medidos,
        a['custo_pm'],b['PM debitados'],a['debitos'],b['Execuções'],a['distancia_anim'],b['Distância ao atacar'],estado])
with (D / 'plano-colisoes.tsv').open('w',encoding='utf-8',newline='') as f:
    writer=csv.writer(f,delimiter='\t',lineterminator='\n')
    writer.writerow(cabecalho)
    writer.writerows(linhas)
print(Counter(r[-1] for r in linhas))
print('Primeiro contato igual',sum(r[6]==r[7] for r in linhas),'de',sum(bool(r[6]) for r in linhas),'comparáveis')
