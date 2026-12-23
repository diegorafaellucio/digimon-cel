"""GCAN11, loja de Monochromon. Gerar com python -B pc/canion11.py.
O balcão oblíquo segue a fileira de atendimento 81. A frente cobre os
pés do lojista em (156,129). O cliente vem do tapete em (304,174).
"""
from math import cos,sin,pi,hypot
from random import Random
from loja2 import (salvar,mix,pendente,porca,bronze,mel,ouro,aceso,
                   tubo,carvalho,tinta,tabua,escuro,aco,ferro,menta)
from scene import tri,quad,box,ball,beam,cylinder,ring,shadow,tint

rng=Random(49017)
u=rng.uniform
pick=rng.choice
chumbo=0x263044
linho=0xe4b373
azul=0x286584
jade=0x1b877e
prata=0xb4ccd2
marfim=0xffefca
vermelho=0xc93d31
laranja=0xf07331
verde=0x49a45a
lata=0xd2ccab
ameixa=0x491e36


def piso():
    # O piso se prolonga sob todo o tapete 110, até as últimas células
    # antes da curva de saída, inclusive onde o recorte do fundo era preto.
    box(190,135,-3,494,332,4.6,chumbo)
    def p(i,j,z=0):
        return 140+59*i+35*j,162+29*j-i*(15+1.31*j),z
    for i in range(-7,10):
        for j in range(-4,8):
            x,y,_=p(i+.5,j+.5)
            d=hypot(x-153,(y-186)*1.3)
            k=min(1.0,.33+.66*d/247)
            a=mix(0xeac588,0x586374,k)
            c=tint(mix(a,0xf4c282,.39*max(0,1-hypot(x-255,y-168)/69)),u(.92,1.07))
            quad(p(i,j),p(i+1,j),p(i+1,j+1),p(i,j+1),c)
            for s in range(2):
                def v(t,d,z):return p(i+(d if s else t),j+(t if s else d),z)
                quad(v(0,0,.05),v(1,0,.05),v(1,.028,.05),v(0,.028,.05),tint(c,.59))
                quad(v(0,.027,.07),v(1,.027,.07),v(1,.049,.07),v(0,.049,.07),tint(c,1.24))
                for l in (.11,.9):
                    cylinder(*v(l,.075,.12),.83,.26,aco,8)
            if u(0,1)<.67:tri(p(i+.09,j+.06,.1),p(i+.92,j+.08,.1),p(i+.11,j+.5,.1),tint(c,1.091))
            for l in range(39):
                a,b=i+u(.05,.89),j+u(.06,.95)
                tri(p(a,b,.13),p(a+.12,b-.011,.13),p(a+.059,b+.02,.13),tint(c,u(.82,1.205)))
    # Corte da sala em perspectiva e perfil rebitado.
    for a,b,d,e in [((-22,124),(81,260),(-22,275),(81,275)),
                    ((77,260),(269,202),(77,278),(269,278)),
                    ((269,202),(324,223),(269,276),(324,276)),
                    ((324,223),(410,184),(324,276),(410,276))]:
        quad((*a,.31),(*b,.31),(*e,.31),(*d,.31),0x161b2a)
        beam((*a,.47),(*b,.47),1.18,ferro,6)
    for j in range(15):
        shadow(19+j*24,133-j*2.55,.42,28,16,.35)
    # Tapete de lã debruado, dois chifres dourados e uma estrela central.
    def pt(a,b,z=0):return 311+a+1.31*b,172+b-.32*a,z+1.02
    for l,(w,h,c) in enumerate([(43,13,ameixa),(42,12,marfim),(40,11,vermelho),(36,9,mel),(34,8,vermelho)]):
        quad(pt(-w,-h,.091*l),pt(w,-h,.091*l),pt(w,h,.091*l),pt(-w,h,.091*l),c)
    for d in (-1,1):
        for j in range(8):
            def v(a,b):return pt(d*(7+2.83*a),b+2.3-.09*a*a,.54)
            quad(v(j,-2+.25*j),v(j+1,-2+.25*(j+1)),v(j+1,1-.12*j),v(j,1-.12*j),marfim)
        for j in range(19):
            y=-11+j*1.2
            beam(pt(42*d,y,.1),pt((43+u(1,4))*d,y,.11),.31,marfim)
    for i in range(8):
        def ponta(i):
            t=i*pi/4
            k=.44 if i%2 else 1
            return pt(7*k*cos(t),5.7*k*sin(t),.62)
        tri(pt(0,0,.62),ponta(i),ponta(i+1),aceso)


def parede():
    # Painéis de chapa com luz quente de refletor. A empena lateral
    # acompanha a inclinação do piso até a porta.
    def v(a,h,d=0):return a,114-.102*a+d,h
    for i in range(-2,12):
        for j in range(8):
            a=i*30; z=j*21
            cor=mix(0x5a5558,0xd4a377,.3+.61*max(0,1-hypot(a-148,1.2*z-96)/159))
            quad(v(a,z),v(a+30,z),v(a+30,z+21),v(a,z+21),tint(cor,u(.81,1.08)))
            beam(v(a,z),v(a,z+21),.42,tint(cor,.73),5)
            if i<3 or i>7:porca(*v(a+3,z+3,.26),.97)
    for j in range(8):
        def t(a,h):return 287+a*14,85+8.8*a,h
        quad(t(j,-2),t(j+1,-2),t(j+1,195),t(j,195),tint(0x91715e,u(.79,1.06)))
        beam(t(j,-2),t(j,190),.63,0x685356,6)
        for z,r,c in [(3,3,carvalho),(16,2.36,aco),(79,1.28,bronze),(82,.7,mel)]:
            beam(t(j,z),t(j+1,z),r,c,7)
    for x in (51,271,291):
        box(*v(x,76,2),10,9,162,ferro)
        box(*v(x-2,76,7),3,2,162,aco)
        for z in range(6,161,15):porca(*v(x+2,z,7),1.25)
    for z in (104,131):
        beam(v(42,z,16),v(303,z,16),3.7,chumbo,6)
        beam(v(42,z+1,18),v(303,z+1,18),1.19,aco,5)
    for i in range(12):
        x=43+i*22
        beam(v(x,104,16),v(x,131,16),2.36,ferro,6)
        beam(v(x,104+27*(i%2),16),v(x+22,131-27*(i%2),16),1.47,aco,6)
        porca(*v(x,104,18),1.32,ouro)
    for r,c in [(6.2,bronze),(4.7,ouro),(3.6,tabua)]:
        tubo([(218,102,134),(218,102,42),(226,102,35),(238,101,35)],r,c)
    for z in (58,95):
        cylinder(218,102,z,7,4,aco,13)
        ring(218,102,z+3.5,7,.62,prata)
    for k in range(3):
        tubo([(232+5*k,92,135),(245+k*7,93,71),(261+k*5,93,58),(268,95,32+k*6)],.95,(chumbo,vermelho,aco)[k])
    pendente(62,129,131,13)
    pendente(231,124,131,11)
    # Janela alta no lado esquerdo com lâminas de madeira.
    box(17,113,69,53,2,63,carvalho)
    box(17,115,69,46,2,55,mel)
    for i in range(6):
        box(17,117,47+i*8.6,44,2,6.6,mix(0xffb645,0xfff4c2,i/5))
        box(17,118,45+i*8.6,48,2,1.72,bronze)
    box(17,119,69,3,2,54,tabua)


def conserva(x,y,z,c,r=4.3,h=11):
    cylinder(x,y,z,r,h,c,14)
    for dz in (0,h-1):
        cylinder(x,y,z+dz,r+.25,1,prata,13)
    cylinder(x,y,z+h*.28,r+.19,h*.34,marfim,14)
    box(x,y+.59*r,z+.45*h,1.7,.54,1.87,c)
    cylinder(x,y,z+h+.1,r*.83,.19,aco,12)
    beam((x-r*.58,y,z+h+.31),(x,y,z+h+.31),.58,prata)


def frasco(x,y,z,r,c):
    cylinder(x,y,z,r,1.5*r,c,13)
    cylinder(x,y,z+1.5*r,r,.6*r,c,13,.54*r)
    cylinder(x,y,z+2.1*r,.52*r,.71*r,c,11)
    cylinder(x,y,z+2.61*r,.64*r,.48*r,mel,11)
    cylinder(x,y,z+.29*r,r*1.03,.72*r,marfim,12)
    beam((x-.47*r,y+.54*r,z+1.22*r),(x-.42*r,y+.51*r,z+1.75*r),.52,aceso,6)


def estoque():
    # Nichos profundos com conservas, rolos de lona, caixas e cilindros.
    for k in range(4):
        x=83+k*37
        y=124-x*.107
        box(x,y-12,48,37.25,1.21,92,0x302d39,-.174)
        for j in range(5):
            z=2+19*j
            box(x,y-4,z,38,14,2.12,aco,-.174)
            box(x+.9,y+3,z,38,1.11,2.61,prata,-.174)
            box(x+11,y+2.7,z,8.1,1.42,2.21,mel,-.174)
            modo=(j+2*k)%5
            for l in range(3):
                a=x-11+11*l
                b=y-(a-x)*.107-2
                if modo==0:
                    frasco(a,b,z+1,4.7,[jade,azul,vermelho][l])
                elif modo==1:
                    conserva(a,b,z+1,vermelho if k!=0 else verde,4.8,14)
                elif modo==2:
                    box(a,b,z+7.3,10,8.3,12,tabua,-.17)
                    box(a,b,z+8,2,8.7,12.7,lata,-.17)
                elif modo==3:
                    beam((a,b-3,z+9),(a+.5,b+4,z+9),4.86,mel,13)
                    beam((a+.5,b+4,z+9),(a+.6,b+4.34,z+9),2.85,bronze,13)
                else:
                    conserva(a,b,z+1,jade,4.8,12)
        for t in (-18.5,18.5):
            box(x+t,y-3-.107*t,49,2,15,96,ferro,-.17)
            for z in (9,39,77):porca(x+t+.9,y+4-.107*t,z,1.12,aco)


def caixa(x,y,z,w=41,h=30):
    a=-.3
    box(x,y,z+h*.5,w,.54*w,h,tabua,a)
    def pt(i,j,f):return x+w*(i+.27*j),y+.6*w*(j-.31*i),z+f*h
    for d in (-1,1):
        beam(pt(.5*d,.49,.04),pt(.5*d,.49,.98),1.45,carvalho,4)
        beam(pt(-.48,.49,.5-.46*d),pt(.48,.49,.5+.46*d),1.22,0xe59649,5)
    for z1 in (.094,.88):
        box(x,y,z+z1*h,w+2,w*.54+1.15,3.1,carvalho,a)
    box(x,y,z+h+.61,.21*w,.53*w,1.2,linho,a)


def carga():
    caixa(21,132,.6,48,39)
    caixa(28,131,41,34,24)
    caixa(52,152,.6,34,23)
    for k in range(3):
        conserva(44+k*9,153-k*1.5,24,vermelho,3.8,8)
    # Maleta com fechaduras, manopla de couro e cantos metálicos.
    box(24,179,18,19,31,36,ferro,-.24)
    for j in (-1,1):
        box(24+3*j,179+8*j,18,22,2,38,ouro,-.24)
    for d in (0,32):
        box(24,179,d+2,21,32,4,aco,-.24)
    tubo([(23,175,35),(23,175,42),(26,184,42),(26,184,35)],1.67,escuro)
    for x,y,r in [(23,179,23),(30,141,31),(49,155,23),(94,130,35)]:
        shadow(x,y,.43,r,r*.67,.33)


def balcao():
    # O corte do lado de trás é estreito junto ao caixa, mantendo Monochromon
    # visível mesmo com seus pés no piso em (156,129).
    def p(a,b,z):return 132+a+b*1.12,158-.218*a+b,z
    for i in range(4):
        a=177*i/3
        for b in (-11,0):
            x,y,z=p(a,b,0)
            box(x,y,10,6,4.2,20,ferro,-.35)
            box(x,y,2,8,5.4,4,aco,-.35)
            shadow(x,y,.42,14,8,.45)
    for i in range(10):
        a=i*17.7
        shadow(*p(a,-5,.3),22,12,.38)
        c=tint(tinta,1.09 if i%2 else .93)
        quad(p(a,-2,6),p(a+17.7,-2,6),p(a+17.7,-2,22),p(a,-2,22),c)
        quad(p(a,-1.6,7),p(a+17.7,-1.6,7),p(a+17.7,-1.6,8),p(a,-1.6,8),ouro)
        porca(*p(a+8.9,-1.5,16),1.12,prata)
    for a,b,k,c in [(19,21,.9,ferro),(21,22,1,ouro),(22,24,1.41,carvalho),(24,25.2,1.8,linho)]:
        for u0,v0,u1,v1 in [(-4,-12,-4,k),(-4,k,181,k),(181,k,181,-12)]:
            quad(p(u0,v0,a),p(u1,v1,a),p(u1,v1,b),p(u0,v0,b),c)
    for i in range(16):
        a=-4+i*185/16
        b=a+185/16
        c=mix(0xb46530,0xf4c577,.55+.3*cos(i*.46))
        quad(p(a,-12,25.2),p(b,-12,25.2),p(b,1.8,25.2),p(a,1.8,25.2),c)
        for l in range(7):
            d=u(-12,1)
            tri(p(a,d,25.3),p(b,d+.15,25.3),p((a+b)*.5,d+.48,25.3),tint(c,u(.83,1.13)))
    # Placa de atendimento, pinos, talão, trocados e sino de mesa.
    box(*p(49,-5,25.7),17,7,.68,marfim,-.32)
    for i in range(4):beam(p(43,-8+i*1.44,26.12),p(53,-8+i*1.44,26.12),.19,aco,4)
    for j in range(5):
        cylinder(*p(65,-7,25.35+.79*j),3.2,.77,ouro if j%2 else mel,13)
    x,y,_=p(78,-5,26)
    cylinder(x,y,25.38,6,1.21,carvalho,18)
    ball(x,y,27,5.1,3,4.6,mel,19,11)
    cylinder(x,y,31,1.82,1,bronze,13)
    cylinder(x,y,32,2.24,.79,aceso,13)
    for i in range(3):
        conserva(*p(92+i*10,-6,25.3),[verde,vermelho,azul][i],4.52,9.1)
    x,y,z=p(132,-6,25.4)
    box(x,y,z+4,24,11,8,aco,-.34)
    box(x,y,z+9,22,11,2,lata,-.34)
    box(x-3,y-2,z+14,21,5.9,9,jade,-.34)
    box(x-3,y+.7,z+14,16,1,5.92,chumbo,-.34)
    for k in range(4):
        for h in (0,1):
            cylinder(x-6+4*k+1.6*h,y+1.1+2.8*h-1*k,z+10,.96,.81,marfim,6)
        a=x-8+3.6*k
        box(a,y+2.5-.77*k,z+14,1,1.25,3.7,menta,-.34)
    box(x-7,y-5,z+19,8,1.26,5,marfim,-.34)
    x,y,z=p(162,-6,25.5)
    box(x,y,z+1.3,27,12,3,carvalho,-.28)
    for i in range(4):
        a=x+i*5.5-8.3
        ball(a,y-.92*(i-2),z+6,4.7,3,4.2,vermelho if i%2 else laranja,15,9)
        beam((a,y-.92*(i-2),z+10),(a+1,y-.92*(i-2),z+12),.72,verde,5)
    for i in (-1,1):
        cylinder(x-6+11*i,y-5,z,1.08,26,bronze,9)
    for j in range(7):
        a=x-15+4.2*j
        def v(k,d):return a+k*4.2-7+8*d,y-10+8*d-.68*j,z+28-4*d
        c=laranja if j%2 else marfim
        quad(v(0,0),v(1,0),v(1,1),v(0,1),c)
        ball(*v(.5,1),2.37,1,2.8,c,10,6)


def loja():
    piso()
    parede()
    estoque()
    carga()
    balcao()
    salvar('canion11',384,256)


if __name__=='__main__':
    loja()
