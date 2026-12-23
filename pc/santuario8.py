"""ICSA08, arena de cristal. Gerar com python -B pc/santuario8.py.

O polígono central é contínuo e deixa livres as marcas do evento 60.
"""
from santuario import *


def friso():
    # Friso de fundo com lâminas de gelo em leque e medalhão da arena.
    box(384,38,52,640,26,118,placa)
    for d in (-1,1):
        for i in range(7):
            x=384+d*(56+31*i)
            h=92-3*i
            cristal(x,56,2,19,h,d*(26+2*i),pick([aura,bruma,gelo,lago]))
            cristal(x-16*d,59,1,12,h*.51,d*12,violeta)
        for j in range(3):
            a=(384+d*24,60,20+j*13)
            b=(384+d*(175+23*j),60,43+j*13)
            beam(a,b,1.3,prata,6)
    beam((384,50,41),(384,61,41),42,ferro,12)
    for r,w,c in [(41,1.55,ouro),(35,2.63,prata),(25,1.73,aura)]:
        for i in range(12):
            def v(j):return 384+r*cos(tau*j/12),62,41+r*sin(tau*j/12)
            beam(v(i),v(i+1),w,c)
    for d in (-1,1):tri((384,71,69),(384+19*d,66,41),(384,72,15),aura if d<0 else lago)
    brilho(384,21,74,5)


def arena():
    abismo(768,640)
    q=[(109,73),(647,73),(754,624),(14,624)]
    via(q,c=0x486497)
    # Faixas lapidadas grandes e estreitas.
    for d in (-1,1):
        for w,z,c in [(21,3,gelo),(15,9,bruma),(4,12,aura)]:
            a=384+273*d
            b=384+374*d
            laje([(a,70),(a+d*w,70),(b+d*w,625),(b,625)],c,z,418,passo=23)
        for i in range(5):
            x=384+d*(294+20*i)
            y=110+i*119
            if i%2==0:farol(x,y,.72+.095*i,4,violeta if i==2 else aura)
            else:geodo(x,y,2,1.2)
        for a,b in [(1,11),(1.5,6)]:
            faixa((384+d*(273-b),79),(384+d*(374-1.45*b),619),.63,a,aura)
    laje(ret(58,-17,710,77),lago,2,334,.87)
    with reflexo(0,placa,114):friso()
    for x in [93,673]:
        geodo(x,70,2,1.36)
    # Mandala de duelo, com seis pontas de gelo e cantos de latão.
    disco(384,331,.31,190,128,0x4b70a1,68)
    floco(384,331,161,0x94cce3,.43)
    for w,c,r in [(3,prata,189),(1,mel,180),(1,aura,177)]:
        anel(384,331,.51,r,w,c,.68,80)
    for j in range(36):
        a=j*tau/36
        def v(r,d):return 384+r*cos(a+d),331+.68*r*sin(a+d),.55
        tri(v(176,-.02),v(176,.02),v(152 if j%3==0 else 166,0),mel if j%3==0 else bruma)
    for j in range(6):
        a=j*pi/3+pi/6
        for d in (-1,1):faixa(v(199,.08*d)[:2],v(208,0)[:2],.61,2.56,prata)
    salvar("santuario8",768,640)


if __name__=="__main__":
    arena()

