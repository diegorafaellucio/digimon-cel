"""ICSA03, pista de treino. Gerar com python -B pc/santuario3.py.

As placas do coração (81) e do sol (84) ficam no limite nordeste.
O poço acompanha a área escura e não caminhável da planta original.
"""
from santuario import *


def estacao(x,y,coracao):
    # Molduras de prata com laterais em ouro e emblemas lapidados.
    def v(t,z,d=0):return x+t-.3*d,y+.42*t+d,z
    for t in (-27,27):
        cylinder(*v(t,0),6,56,ferro,8)
        for z in (4,49):cylinder(*v(t,z),7,3,ouro,8)
    for d,c in [(0,ferro),(3,prata),(4,bruma)]:
        w=31-d*2
        quad(v(-w,d+3,d),v(w,d+3,d),v(w,54-d,d),v(-w,54-d,d),c)
    for z in (4,51):
        beam(v(-35,z,2),v(35,z,2),5,prata,6)
        beam(v(-34,z+1,5),v(34,z+1,5),1,neve,5)
    if coracao:
        def ponto(i,d):
            a=tau*i/40
            b=13*cos(a)-5*cos(2*a)-2*cos(3*a)-cos(4*a)
            return v(17.4*sin(a)**3,29+b*1.14,d)
        for i in range(40):
            a,b=ponto(i,9),ponto(i+1,9)
            tri(a,b,v(0,30,16),0xff6386 if i<20 else 0xda3f69)
            quad(ponto(i,5),ponto(i+1,5),b,a,0x952f5b)
            beam(a,b,.87,mel)
        tri(v(-13,37,12),v(-9,39,13),v(-14,32,12),neve)
    else:
        for j in range(10):
            a=tau*j/10
            def raio(t,r):return v(r*cos(t),28+r*sin(t),8)
            tri(raio(a-.31,12),raio(a+.31,12),raio(a,21),ouro)
        beam(v(0,28,5),v(0,28,10),14,mel,14)
        beam(v(0,28,10),v(0,28,13),11,placa,14)
        for j in range(12):
            a=tau*j/12
            tri(v(10*cos(a),28+10*sin(a),13),v(10*cos(a+pi/6),28+10*sin(a+pi/6),13),
                v(0,28,17),mix(0x2667c2,0x4bcbea,.5+.39*cos(a)))
        ball(*v(-3,33,16),1.69,1,1.46,neve)
    shadow(x,y,.5,36,12,.38)


def abertura():
    for j in range(13):
        disco(413,145,.32+j*.023,58-j*3,25-j*1.46,mix(0x5686a6,0x0e1d43,(j/10)**.56),24)
    for j in range(24):
        a=tau*j/24
        def pt(t,r,z):return (413+r*cos(t),145+.43*r*sin(t),z)
        quad(pt(a,54,1.3),pt(a+.27,54,1.3),pt(a+.27,62,.77),pt(a,62,.77),
             pick([0x6d99c4,0x59759f,0x50729b]))
        if j%5==0:faixa(pt(a,58,0)[:2],pt(a+.09,68,0)[:2],1.2,1.3,placa)


def pista():
    abismo(768,640)
    q=[(209,115),(451,46),(752,222),(662,260),(747,343),
       (172,670),(101,585),(212,534),(158,466),(25,517),
       (-3,406),(288,309),(250,265),(336,229)]
    laje(q,0x79b5d3,0,510,passo=18)
    laje([(-40,-61),(810,-61),(788,216),(717,195),(454,43),
          (194,112),(318,227),(217,264),(278,308),(-41,410)],lago,7,503,.97)
    # O grande circuito sob o parapeito acompanha a parede diagonal.
    for a,b in [((218,115),(448,49)),((454,48),(721,201)),((11,401),(270,312))]:
        for j in range(3):
            x,y=entre(a,b,j/3)
            m,n=entre(a,b,(j+1)/3)
            for z,c in [(3,placa),(13,ferro),(19,gelo)]:
                beam((x,y,z),(m,n,z),4,c,6)
            if j==0 or j==2:geodo(x,y,10,.88)
    laje([(16,343),(197,271),(233,297),(16,370)],0x749ac8,46,47,.73)
    farol(153,306,.82,46)
    farol(494,46,.69,7)
    farol(286,78,.68,7)
    with reflexo(0,0x79b5d3,78):
        estacao(583,122,True)
        estacao(657,268,False)
    abertura()
    # Degraus oblíquos à esquerda. Os últimos se nivelam na entrada.
    for j in range(9):
        a=(143-15*j,407+4*j)
        b=(171-15*j,452+4*j)
        z=j*6+4
        quad((*a,0),(*b,0),(*b,z),(*a,z),placa)
        d=(b[0]-15,b[1]+4,z)
        quad((*a,z),(*b,z),d,(a[0]-15,a[1]+4,z),bruma)
        beam((*a,z),(*b,z),.82,neve)
        quad((*b,0),(*b,z),d,(d[0],d[1],0),fundo)
    for x,y,c in [(563,159,0xf3bacc),(627,314,mel),(224,468,bruma)]:
        anel(x,y,.52,20,1.8,c)
        for d in (-1,1):disco(x+20*d,y,.74,2.7,1.6,c,8)
    # Marcas finas de patinação no gelo.
    for _ in range(11):
        x,y=u(272,552),u(274,402)
        a=u(0,tau)
        rx,ry=u(26,86),u(14,33)
        for j in range(14):
            def v(k):return x+rx*cos(a+k*.13),y+ry*sin(a+k*.13)
            faixa(v(j),v(j+1),.29,.65,pick([gelo,bruma]))
    salvar("santuario3",768,640)


if __name__=="__main__":
    pista()

