"""TWNB05 • ringue no sudeste da praça. Gerar com python -B pc/arena-externa.py.

Esta malha contém APENAS o anexo. O motor o sobrepõe à geometria da
praça quando a arena abre. A porta 57 fica atrás do edifício, visível
entre os lados do ringue aberto, como no recorte do disco original.
"""
from math import cos,sin,pi,tau
from random import Random
from pathlib import Path
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
from loja2 import scene,salvar,mix
from scene import tri,quad,ball,box,beam,ring,shadow,tint,cylinder

ang=-.352
C,S=cos(ang),sin(ang)
tinta=0x172036
cabos=0x283142
ferro=0x3d4e66
aco=0x5c7288
chapa=0x94acb5
prata=0xd6e8e8
branco=0xfff6d5
laca=0xde3026
rubi=0x9e1d2b
sombra=0x611930
tangerina=0xff7728
ouro=0xffb234
luz=0xffe86b
azul=0x274dc6
marinho=0x192d80
anil=0x486fe9
menta=0x69c949
lima=0xc7ef42
jade=0x187a65


def p(u,v,z):
    return 604.916+u*C-v*S,569.69+.6*(u*S+v*C),z


def bloco(u,v,z,w,d,h,c):
    box(*p(u,v,z),w,.6*d,h,c,ang)


def elo(a,b,r,c,n=9,top=None):
    beam(p(*a),p(*b),r,c,n,top)


def poste(u,v,z,r,h,c,n=16,top=None):
    cylinder(*p(u,v,z),r,h,c,n,top)


def argola(u,v,z,r,t,c):
    ring(*p(u,v,z),r,t,c,16)


def curva(pts,r,c,n=9):
    for a,b in zip(pts,pts[1:]):elo(a,b,r,c,n)
    for q in pts[1:-1]:ball(*p(*q),r,.6*r,r,c,n,5)


def porca(u,v,z,r=1.54):
    elo((u,v,z),(u,v+1,z),r,ferro,8)
    elo((u,v+1,z),(u,v+2.1,z),.89*r,prata,6)
    bloco(u,v+2.18,z,r*.94,.31,.28*r,aco)


def raio(centro,v,z,escala,c,plano=False):
    def ponto(x,y):
        return p(centro+x*escala,v+y*escala,z) if plano else p(centro+x*escala,v,z-y*escala)
    a,b,d,e,f,g=[ponto(i,j)for i,j in ((-.3,-1),(.67,-1),(-.14,-.07),(.51,-.07),(-.55,1.16),(-.29,.19))]
    h=ponto(-.67,.19)
    quad(a,b,d,h,c)
    quad(d,e,f,g,c)
    tri(d,g,h,c)


def piso():
    # Entrada sobre o eixo do capacho. As soleiras laterais acompanham
    # o recuo da grade 57 nas duas extremidades do gatilho.
    shadow(*p(0,35,.59),179,61,.44)
    bloco(1,124,.64,274,242,2.4,tinta)
    for i in range(8):
        for j in range(6):
            u=-117.55+i*34
            v=24+38*j
            c=mix(ferro,aco,.48+.37*sin(1.34*i+3.81*j))
            bloco(u,v,2,33.87,37.43,.66,c)
            bloco(u,v+18.67,2.26,33.45,.43,.26,chapa)
    # Faixa de chegada em borracha azul com grafismo de luva e raio.
    for k,c in enumerate((tinta,ouro,tangerina,marinho)):
        bloco(0,-6,2.48+k*.36,95-4*k,71-3.69*k,.33,c)
    for t in (-1,1):
        for j in range(3):
            bloco(t*(38-3.1*j),-6,3.83,1.87,53-j*3,.22,ouro if j!=1 else tangerina)
        for j in range(6):
            bloco(t*42,-26+j*8,3.46,1.31,3.7,.43,branco)
    for k,c in enumerate((0x253cb2,azul)):
        poste(0,-6,3.74+.17*k,25.4-k*2.21,.18,c,32)
    raio(-4,-6,4.17,18.91,luz,True)
    for u,v,r,c in [(5,-13,10.5,sombra),(6,-14,9.71,laca),(2,-16,4.31,0xf54633),(-2,-9,4.37,rubi)]:
        poste(u,v,4.26,r,.17,c)
    bloco(7,-4,4.56,15,5,.18,sombra)
    bloco(7,-3,4.72,11,2,.13,tangerina)
    # Divisória recuada à direita, revestida de placas de metal.
    for u,v,w in [(-96,21,59),(104,14,75)]:
        bloco(u,v+7,65,w,14,130,tinta)
        for j in range(3):
            x=u-w/2+w*(j+.5)/3
            bloco(x,v+14,61,w/3-1,3,118,ferro)
            for z in (7,70,117):porca(x-w/6+3,v+15.5,z)
            for z in (32,88):
                bloco(x,v+15.6,z,w/3-3,1,48,aco if (z==32)^(j==1) else 0x50627a)
                bloco(x,v+16,z+23,w/3-2,.83,1.42,chapa)
        for z,c in [(5,tinta),(12,cabos),(63,tinta),(68,ouro),(111,cabos),(116,aco)]:
            bloco(u,v+15,z,w+1,3.82,3.51,c)
        for d in (-1,1):
            x=u+(w/2-1)*d
            bloco(x,v+12,62,5,13,122,cabos)
            bloco(x,v+18,65,3.65,2,119,ferro)
            for z in (6,66,118):porca(x,v+19,z,1.73)
    # Lados sólidos nas duas laterais e vigas no topo. O centro do
    # edifício fica aberto para enxergar o treinador entrando pelo fundo.
    for d in (-1,1):
        x=138 if d==1 else -126
        bloco(x,143,63,9,259,126,tinta)
        for j in range(7):
            y=33.5+39*j
            for h,z in ((54,31),(60,91)):
                bloco(x,y,z,12,37,h,0x425374 if (j+h)%2 else ferro)
                bloco(x,y-17,z,14,2,h,aco)
            bloco(x,y,62,13,38,3.8,cabos)
            for z in (7,117):elo((x-7,y,z),(x+7,y,z),1.61,prata,6)
        for z,c,h in [(9,tinta,12),(118,rubi,5),(123,laca,4),(127,tinta,5)]:
            bloco(x,144,z,15.35,262,h,c)
    # Vigas do recinto, com vão sobre a área reservada ao tapete.
    for u in (-125,-114,98,122):
        bloco(u,145,124,8,246,7.42,cabos)
        bloco(u,145,128,8.62,246,1.82,aco)
    for v in (14,94,177,248):
        if v==14 or v==248:
            faixas=((6,268),)
        else:faixas=((-119,20),(119,44))
        for x,w in faixas:
            bloco(x,v,131,w,9.11,5.63,ferro)
            bloco(x,v,134.12,w,8.88,1.29,aco)
            bloco(x,v+4.1,132,w,.97,1.3,chapa)
        for u in (-125,-114,98,122):
            bloco(u,v,135,10.3,12,1.67,ferro)
            for j in (-1,1):poste(u+3*j,v+2*j,135.8,1.41,.97,prata,6)


def luva(u,v,z,s):
    # Luva acolchoada na ponta do mastro, com punho de couro e atadura.
    for h,r,d,c in [(0,10,5,rubi),(5,11,12,laca),(17,9,3,sombra)]:
        poste(u,v,z+h*s,r*s,d*s,c)
    for h in (3,16):argola(u,v,z+h*s,10.58*s,.96*s,sombra)
    for a,b,h,r,q,t,c in [(0,0,25,12.7,12,14.71,rubi),(-2,1,29,11.1,11.2,11,0xee422a),
                            (8,8,23,6.19,5.33,8.7,laca),(5,4,20,7,4,4,sombra)]:
        ball(*p(u+a*s,v+b*s,z+h*s),r*s,q*.6*s,t*s,c,13,8)
    bloco(u,v+10*s,z+10*s,11*s,2*s,8*s,ouro)
    bloco(u,v+11*s,z+10*s,7.31*s,.69*s,4*s,luz)


def mastros():
    for i,(x,v,h) in enumerate(((-151,0,188),(159,6,182),(-227,40,67))):
        shadow(*p(x,v,.41),13,6,.53)
        poste(x,v,0,6.35,h,cabos,16)
        for j in (0,21,42,63):
            for z,r,t,c in ((0,10,4,sombra),(4,9.53,12,laca),(16,10,3,rubi)):
                poste(x,v,j+z,r,t,c)
            argola(x,v,j+14.1,9.62,.67,tangerina)
            if i==0 and j!=63:
                elo((x,v+4,j+10),(-226,40,j+10),2.51,prata,10)
                elo((x,v+4,j+10),(-158,4,j+10),4.6,ouro,10)
        if i!=2:
            poste(x,v,81,7.2,h-83,ferro)
            poste(x,v,82,8.7,6.8,aco)
            if i==0:luva(x,v,h,.97)
            else:
                poste(x,v,h-6,15.4,11,tinta)
                poste(x,v,h+5,12.3,2,ferro)
                for w,d in ((5,18),(18,5)):bloco(x,v,h+7,w,d,.5,branco)
    for x in (-126,138):
        for v in (14,257):
            poste(x,v,126,7.58,55,laca)
            for h in (138,154,170):
                poste(x,v,h-5,9.64,11,rubi)
                argola(x,v,h+2.4,9.56,1.1,laca)
                elo((x,v,h),(x,271-v,h),1.94,prata,10)
                if x<0:
                    elo((x,v,h),(138,v,h),1.94,prata,10)
                    if v==14:elo((-151,0,h),(-128,v,h),2.68,ouro)
            bloco(x,v+4,154,18.64,13,49,marinho)
            bloco(x,v+5,158,19.61,13.77,44,azul)
            bloco(x,v+12,157,14,1,36,anil)
            raio(x,v+12.7,156,9.12,branco)
            for h in (143,172):porca(x,v+12.3,h,1.33)
    # Arco auxiliar da escada lateral.
    for y in (64,89):
        curva([(-143,y,0),(-143,y,27),(-140,y,32),(-134,y,32)],3.51,aco)



def calcada():
    # Piso comum à bilheteria e ao recuo do portão. Alinha-se à faixa
    # da praça coberta pelo anexo. Uma calçada baixa contorna as vigas.
    def q(x,y,z):
        return (x,510-.22*(x-605)+y,z)
    for j in range(8):
        for i in range(11):
            w,d=29.4,18.4
            x=453+i*w
            y=-4+j*d
            c=tint(aco,.86+.14*sin(i*.62+j*2.36))
            quad(q(x,y,.92),q(x+w,y,.92),q(x+w,y+d,.92),q(x,y+d,.92),c)
            quad(q(x,y,.94),q(x+.65,y,.94),q(x+.65,y+d,.94),q(x,y+d,.94),ferro)
            quad(q(x,y+d-.74,.98),q(x+w,y+d-.74,.98),q(x+w,y+d,.98),q(x,y+d,.98),chapa)
    for i in range(18):
        x=451+18*i
        c=prata if i%2 else ouro
        quad(q(x,-8,1.1),q(x+17.92,-8,1.1),q(x+17.92,-3,1.1),q(x,-3,1.1),ferro)
        quad(q(x+1,-7,1.3),q(x+16,-7,1.3),q(x+16,-4,1.3),q(x+1,-4,1.3),c)
    # Rampas laterais para a faixa de entrada.
    for k in (-1,1):
        bloco(56*k,-44,1.62,8,108,.91,tinta)
        bloco(56*k,-44,2.14,4,108,.24,ouro)
        for j in range(9):
            bloco(56*k,-93+j*12,2.42,6,3,.41,chapa)
    for j in range(4):
        v=-87+12*j
        for k in (-1,1):
            bloco(20*k,v,1.47,29,7.91,.37,ferro)
            bloco(20*k,v-3,1.76,28.73,.89,.36,chapa)
    for j in range(2):
        for k in (-1,1):
            elo((0,-72+j*11,1.86),(6*k,-78+j*11,1.86),1.07,luz)


def placa():
    # Letras-caixa verde limão apoiadas nas cordas superiores, com
    # laterais escuras e fita amarela na aresta de cima.
    # Contornos convexos em uma grade unitária, origem no pé da letra.
    a=[[(0,0),(.24,0),(.59,1),(.33,1)],[(.76,0),(1,0),(.67,1),(.41,1)],
        [(.21,.28),(.79,.28),(.79,.49),(.21,.49)]]
    e=[[(0,0),(.25,0),(.25,1),(0,1)],
       [(0,0),(1,0),(1,.22),(0,.22)],
       [(0,.4),(.86,.4),(.86,.61),(0,.61)],
       [(0,.78),(1,.78),(1,1),(0,1)]]
    r=[e[0],[(.05,.78),(.97,.78),(.76,1),(.05,1)],
       [(.72,.57),(1,.57),(.97,.78),(.72,.82)],
       [(.12,.37),(.71,.37),(1,.57),(.71,.6),(.12,.6)],
       [(.71,0),(1.04,0),(.63,.52),(.34,.52)]]
    n=[e[0],[(.74,0),(1,0),(1,1),(.74,1)],
       [(.72,0),(.96,0),(.28,1),(.04,1)]]
    for j,formas in enumerate((a,r,e,n,a)):
        x=-94.5+38*j
        for k,pts in enumerate(formas):
            def t(a,b,d):return p(x+a*32,d,141+b*32)
            d=27+k*.087
            for m in range(len(pts)):
                f,g=pts[m-1],pts[m]
                c=jade if f[0]<g[0] else lima
                quad(t(*f,13),t(*g,13),t(*g,d),t(*f,d),c)
                if f[0]>g[0]:
                    elo((x+f[0]*32,d,141+f[1]*32),(x+g[0]*32,d,141+g[1]*32),.52,luz,5)
            for m in range(1,len(pts)-1):tri(t(*pts[0],d),t(*pts[m],d),t(*pts[m+1],d),menta)
        for dx in (5,25):bloco(x+dx,18,138,4.3,6.75,7.83,ferro)
    for x in (-106,107):
        for j in range(3):
            z=138+16*j
            elo((x,14,z),(x,22,z),3.55,cabos)
            elo((x,22,z),(x,24,z),3.21,ouro)
            elo((x,24,z),(x,25,z),2.44,luz)


def energia():
    # Benjamim e fios da placa vistos pelo corte superior do ringue.
    bloco(101,73,139,58,41,15,ferro)
    bloco(101,73,144,58.81,42,13,0xb2ab87)
    bloco(101,73,151,58,41,.92,branco)
    for i in range(3):
        x=84+17*i
        bloco(x,73,151.71,14,27,.82,0xdfd1a7)
        bloco(x,73,152,12,24,.85,chapa)
        for j in (-1,1):
            bloco(x+j*2.73,76,152.73,1.39,6,.69,tinta)
        poste(x,64,152.41,1.82,1,cabos,12)
        poste(x,64,153.42,1.68,.55,aco,6)
        bloco(x,64,153.98,.41,2.56,.23,cabos)
    for x,u,z in ((84,-55,143),(101,19,137),(118,73,139)):
        y=71 if x!=84 else 78
        bloco(x,y,159,11.2,15.2,13,cabos)
        bloco(x,y,164,11.41,15.4,4,ferro)
        bloco(x,y,162,11.8,15.77,1.2,aco)
        poste(x,y,166,4.1,5,ferro)
        # Curva Bézier cúbica entre o conector e o letreiro.
        def cabo(i):
            t=i/24
            b=1-t
            a=(b*b*b,3*b*b*t,3*b*t*t,t*t*t)
            pts=((u,25,143),(u+11,55,z-14),(x-18,62,191),(x,y,171))
            return tuple(sum(q[j]*w for q,w in zip(pts,a)) for j in range(3))
        pts=[cabo(i)for i in range(25)]
        for q,w in zip(pts,pts[1:]):elo(q,w,2.06,cabos,9)
    curva([(119,92,145),(121,98,142),(128,102,140),(142,102,144),(147,103,139),(150,104,127)],2.83,prata)
    # Bandeira de sinalização abaixo da tomada, ao lado do vão.
    bloco(86,39,51,30,14,73,cabos)
    bloco(86,46,50,28,2.47,66,tinta)
    for z,c in ((23,laca),(34,ouro),(45,lima)):
        elo((86,47,z),(86,50,z),5.14,ferro)
        elo((86,50,z),(86,51,z),4.26,c)
    for j in range(4):bloco(86,48,62+j*4,19.6,1.31,1.44,aco)
    for d in (-1,1):
        bloqueio=86+d*13
        bloco(bloqueio,47,52,1.91,3,68,aco)
        porca(bloqueio,48,82,1.14)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    calcada()
    piso()
    mastros()
    placa()
    energia()
    salvar("arena-externa",768,640)


if __name__=='__main__':montar()

