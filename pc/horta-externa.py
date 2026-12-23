"""Alas da horta de carne. Execute python -B pc/horta-externa.py.

A câmera, os pés dos vendedores e o ponto de passagem seguem TWNA02/03/04
e TWNA08/09/10. As três peças trocam os mesmos trechos das bases de cidade.
Os canteiros da beira do lago e os locais de colheita 81/83 são comuns.
"""
from math import sin, cos, pi, tau
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src/maps'))
import scene
from scene import beam, ball, box, quad, tri, ring, shadow, cylinder, tint
from city import frame, leaf, blossom

MAPAS = PC / 'recursos/mapas'
FACES = ((41321, 56595), (67837, 80525))
SOMBRAS = ((15, 41), (61, 115))
LIMITE = 410
madeira, mogno, mel, noz = 0xAD6031, 0x76382B, 0xE3A452, 0x4B2B30
ferro, aco, zinco = 0x344451, 0x526A77, 0x91B2B1
oceano, azul, verde = 0x104760, 0x128799, 0x1D7462
marfim, ouro, vermelho = 0xFFEBB6, 0xFBBE36, 0xD83929
rng = Random()
u, pick = rng.uniform, rng.choice


def origem(nome):
    raw = (MAPAS / (nome + '.mesh')).read_bytes()
    tag, w, h, nf, ns = struct.unpack_from('<4s4I', raw)
    assert (tag, w, h) == (b'DWC2', 768, 640)
    i = 20 + 40 * nf
    assert len(raw) == i + 24*ns
    return raw[20:i], raw[i:]


def vegetacao(nivel, faces, sombras):
    # A horta antiga (41321..42011) dá lugar aos sulcos. Conservar as
    # árvores e as moitas fora da terra cultivada com a mesma geometria
    # nas quatro casas. Na horta maior a orla avança até a borda esquerda.
    cortes = [(41321, 42011), (79259, 79681)]
    retirar = {112}
    if nivel:
        cortes.append((77995, 78417))
        retirar.add(109)
    if nivel == 2:
        cortes.extend([(42011, 43135), (49869, 56595)])
        retirar.update((15, 16, *range(29, 41)))
        # Os agrupamentos em woods() têm uma sombra por arbusto.
        for inicio, fim, s in [
            (68895,69105,66), (69949,70165,71), (71427,71633,78),
            (72477,72685,83), (72685,72899,84), (73537,73747,88),
            (73747,73963,89), (74811,75027,94), (76093,76305,100),
            (76507,76721,102), (76721,76937,103)
        ]:
            cortes.append((inicio,fim))
            retirar.add(s)
    for grupo, (inicio, fim) in enumerate(FACES):
        def copiar(a, b):
            if grupo == 0:
                scene._faces.extend(faces[a*40:b*40])
                return
            # A segunda faixa de woods() intercala arbustos do oeste e
            # da estação. O mesmo corte é feito na base em montar_vila.
            for i in range(a,b):
                x1,x2,x3=struct.unpack_from('<f8xf8xf',faces,40*i)
                if (x1+x2+x3)/3 < LIMITE:
                    scene._faces.extend(faces[i*40:i*40+40])
        for a, b in sorted(cortes):
            if inicio <= a < fim:
                copiar(inicio,a)
                inicio = b
        copiar(inicio,fim)
    for grupo,(a,b) in enumerate(SOMBRAS):
        for j in range(a,b):
            if j not in retirar and (grupo==0 or struct.unpack_from('<f', sombras, 24*j)[0] < LIMITE):
                scene._shadows.extend(sombras[j*24:j*24+24])


def terra(x, y, z, a, b, cor):
    pontos = []
    for i in range(9):
        t = i*tau/9
        r = u(.78,1.14)
        pontos.append((x+a*r*cos(t), y+b*r*sin(t), z))
    for i, p in enumerate(pontos):
        tri(pontos[i-1],p,(x-.2*a,y-.1*b,z+u(.2,.65)),tint(cor,u(.96,1.04)))


def carne(x, y, z, s, giro, broto=True):
    # Polpa assada, faixa dourada e osso com ponta bifurcada. Os brotos
    # ficam junto ao chão, preservando o formato de carne mesmo em miniatura.
    p, _, _ = frame(x,y,giro)
    def q(dx,dy,h):
        return p(s*dx,s*dy,z+h*s)
    cor = pick([0xD03A23,0xB93220,0xD94225,0xC9361B,0xE24D22])
    if broto:
        shadow(x,y,z,9*s,5.6*s,.54)
        for j in range(6):
            leaf(x,y,z+.7,j*tau/6+giro,u(7.2,10.6)*s,u(.18,.6),
                 pick([0x467B39,0x68A437,0x9EBF39,0x70B42C]))
    # Perfil convexo alargado, com luz de borda e marcas da grelha.
    eixo = u(-.45,.45)
    prev = []
    for h,r in [(0,3.8),(2,6.1),(5.9,6.35),(8,5.2),(9.3,2.6),(9.45,.1)]:
        aro = [q(h*eixo+r*cos(t*tau/10),.6*r*sin(t*tau/10),h) for t in range(10)]
        if prev:
            for j in range(10):
                c = tint(cor,[.72,.87,.91,.97,1.,.95,.86,.87,.83,.74][j] * (1.18 if h>6 else 1.))
                if h==8 and j in (3,4,6,9):
                    c=0xED7739
                if h==9.3:
                    c=0xFEA155 if j in (4,6,8) else 0xED6634
                quad(prev[j-1],prev[j],aro[j],aro[j-1],c)
        prev=aro
    for j in (-1,1):
        beam(q(4.2*eixo+2*j-1,3.52,3),q(4.2*eixo+2*j+1,3.52,6),.45*s,0x8F3128,5)
    beam(q(8*eixo,0,8.6),q(13*eixo,0,13.4),1.25*s,0xFFF4C7,7)
    for j in (-1,1):
        ball(*q(13*eixo+1.16*j,0,13.55),1.55*s,1.07*s,1.66*s,0xFFF7DB,7,3)


def canteiro(x, y, w, d, nx, ny, escala):
    p, _, _ = frame(x,y,-.157)
    # Bordas recortadas à mão, terra fofa e camalhões à volta de cada touceira.
    for k in range(2):
        pts=[]
        for i in range(56):
            a=i*tau/56
            def curva(z):
                return (1 if z>0 else -1)*abs(z)**.49
            pts.append(p((w*.5+u(-1,4)-k*4)*curva(cos(a)),
                         (d*.5+u(-.6,2.4)-k*2)*curva(sin(a)), .3+1.4*k))
        if k:
            for i in range(56):
                quad(anterior[i],anterior[i-1],pts[i-1],pts[i],pick([0xB15E40,0x97432D,0xBD643D]))
                tri(pts[i],pts[i-1],p(0,0,1.7),0x9D5331)
        anterior=pts
    for j in range(ny):
        b = ((j+.5)/ny-.5)*d
        for i in range(36):
            a = (i/35-.5)*(w-13)
            xx,yy,z = p(a,b+u(-2.7,2.7),1.78+u(0,.14))
            terra(xx,yy,z,u(3.5,6.5),u(2.3,3.5),
                  pick([0xCB7943,0xB1643C,0xCD7942,0xD08344,0xAA6434]))
        for i in range(nx):
            a = ((i+.5)/nx-.5)*(w-7)
            xx,yy,z = p(a+u(-1.8,1.8), b+u(-.88,.88), 2.45)
            s=escala*u(.83,1.12)
            terra(xx,yy,z,10*s,5.8*s,0x843D27)
            carne(xx,yy,z+.16,s,u(-.75,.45))
    for i in range(int(w*d/87)):
        a,b=u(-w*.45,w*.45),u(-d*.47,d*.47)
        xx,yy,z=p(a,b,2.01)
        r=u(.36,1.62)
        ball(xx,yy,z,r,r*.69,r*.75,pick([0x80422D,0xF09B51,0xAF5530]),5,2)
    for lado in (-1,1):
        for j in range(14):
            xx,yy,z=p(u(-w*.49,w*.49),lado*(d/2+u(2.,5.)),.17)
            for k in range(4):
                leaf(xx,yy,z,k*1.62+j,u(2.1,4.6),u(.44,1.04),pick([0x849D2C,0x97C932,0x45934B]))


def placa():
    p,b,f = frame(304,167,-.30)
    for dir in (-1,1):
        b(dir*7.8,0,10,1.8,1.5,20,0xE4BB75)
        b(dir*7.8,0,2,2.3,2,4.5,mogno)
    b(0,0,18,21,2.2,14,oceano)
    b(0,.4,18,19.5,2.1,12,azul)
    for x in (-8.6,8.6):
        ball(*p(x,1.5,18),.65,.52,.65,ouro,5,3)
    f((-5,2,15.5),(5,2,20.5),1.02,marfim)
    for x in [-5,5]:
        for k in (-1,1):
            ball(*p(x+.5*k,2,18+x*.5-k),1.28,.7,1.3,0xFFEDB4,6,3)
    b(0,-.1,25,23,3.2,1.3,ouro)
    shadow(305,168,.17,11,3.8,.32)


def cerca():
    # Barreiras industriais pretas e amarelas da ampliação de Vegiemon.
    postes=[(-11+45*i,124-4.3*i) for i in range(8)]
    postes.extend([(311,119),(316,140),(329,186),(337,211)])
    for k,(x,y) in enumerate(postes):
        cylinder(x,y,0,3.15,5,ferro,8)
        cylinder(x,y,4,1.47,81,aco,8)
        cylinder(x,y,82,1.95,3,zinco,8)
        for z in (12,27,46,69):
            cylinder(x,y,z,1.92,2.31,ferro,7)
        shadow(x,y,.14,5.7,3,.39)
        if not k or k == 10:
            continue
        x0,y0=postes[k-1]
        def q(t,h,desl=0):
            return (x0+t*(x-x0)+desl*.56, y0+t*(y-y0)+desl, h)
        for z in (9,66,76):
            beam(q(0,z),q(1,z),1.03,zinco,6)
        # Tela losangular de malha galvanizada, sem cobrir a faixa.
        for sentido in (-1,1):
            for i in range(-2,6):
                a,b=i*.23,i*.23+.44
                if b<=0 or a>=1:
                    continue
                l=max(0,a)
                r=min(1,b)
                def ponta(t):
                    return q(t,38+sentido*(56*(t-a)/.44-28))
                beam(ponta(l),ponta(r),.34,aco,4)
        quad(q(0,26,.9),q(1,26,.9),q(1,47,.9),q(0,47,.9),0x263042)
        for i in range(-1,3):
            # Recorte das listras no limite das chapas. Os dois recortes
            # laterais se encontram no poste sem distorcer a diagonal.
            a=i/3; b=a+1/6
            faixa=[(a,0),(b,0),(b+.25,1),(a+.25,1)]
            for lim in (0,1):
                recorte=[]
                for j,(v,h) in enumerate(faixa):
                    v0,h0=faixa[j-1]
                    ok,antes=(v>=0,v0>=0) if lim==0 else (v<=1,v0<=1)
                    if ok!=antes:
                        recorte.append((lim,h0+(h-h0)*(lim-v0)/(v-v0)))
                    if ok:
                        recorte.append((v,h))
                faixa=recorte
            pts=[q(v,26+21*h,1.44) for v,h in faixa]
            for j in range(2,len(pts)):
                tri(pts[0],pts[j-1],pts[j],ouro)
        for z in (26,47):
            beam(q(0,z,1.3),q(1,z,1.3),.84,ferro,5)


def banca():
    # Balcão com caixas de colheita, cestos e telha ondulada, no lado da
    # porteira oposto a Vegiemon. O corredor ao leste permanece aberto.
    p,b,f=frame(311,166,-.16)
    shadow(312,168,.15,28,19,.45)
    b(0,0,1.7,39,29,3,aco)
    for i in range(10):
        b(-17.1+i*3.8,0,3,3.64,28.6,1.42,tint(mel,u(.71,1.09)))
    for lado in (-1,1):
        for fundo in (-1,1):
            a,t=lado*18,fundo*13
            b(a,t,36,2.66,2.1,70,verde)
            b(a,t,7,3.44,2.5,11,ferro)
            for h in (10,54,69):
                b(a,t,h,3.6,2.72,2.8,ouro)
            f((a,t,55),(a-lado*10,t,70),1.17,mogno)
        b(0,lado*13,69,40,2,4,mogno)
        b(lado*18,0,69,2.2,28,4,verde)
    # Mostrador de ripas e reforços de canto.
    b(0,3,12,33,17,16,mogno)
    for i in range(9):
        b(-14.7+i*3.68,11.8,12,3.52,1.3,15,tint(mel,u(.71,1.03)))
    for j in (6,18.7):
        b(0,12.6,j,35.5,1.2,1.2,noz)
    b(0,4,20.2,35.5,19,2.5,mel)
    b(0,4,21.61,34,18,.8,0x894231)
    for x,y in [(-9,2),(0,3),(9,3),(-5,9),(6,10)]:
        carne(*p(x,y,22.2),u(.66,.84),u(-1.,1.),False)
    for i in range(3):
        b(0,-12,11+i*8,34.5,2.1,6.8,madeira)
    # Telhado de zinco pintado e beiral com borda de tecido recortada.
    def telha(x,y,dz=0):
        return p(x,y,76-y*.16+dz)
    for i in range(14):
        x=i*3.62-25.34
        cor=pick([0xDADDC5,0xEFE6BD,0xD3DBC7])
        for j in range(4):
            a=x+j*.905
            def pt(v,y):
                return telha(v,y,1.33*sin((v-x)*pi/3.62))
            quad(pt(a,-17),pt(a+.905,-17),pt(a+.905,17),pt(a,17),cor)
    for y in (-17,17):
        beam(telha(-25.34,y),telha(25.34,y),1.66,verde,8)
    for x in (-20.,20.):
        for y in (-13.,13.):
            cylinder(*telha(x,y,1.32),1.06,.92,aco,8)
    for j in range(9):
        x=(j-4)*5.47;cor=marfim if j%2 else vermelho
        b(x,16.8,69,5.45,.95,7.4,cor)
        ball(*p(x,16.8,65.5),2.74,.55,2.9,cor,9,4)
    # Sinal de costela ao centro da testeira do telhado.
    b(0,18,74,21,2,11,oceano)
    f((-6,20,71),(6,20,77),1.14,marfim)
    for sinal in (-1,1):
        for v in (-1,1):
            ball(*p(6*sinal+.5*v,20,74+sinal*3-v),1.52,.7,1.42,marfim,7,4)
    ball(*p(0,20,74),5.3,1.46,4.6,vermelho,9,5)
    # Banquinho da horta e regador com arco metálico.
    for l in (-1,1):
        for r in (-1,1):
            f((-32+l*4,10+r*2,13),(-32+l*6,10+r*3,0),1.2,mogno)
    b(-32,10,14,13.4,9.4,2.5,mel)
    b(-32,10,15.4,13,8.95,.5,ouro)
    bx,by,_=p(-31,-2,0)
    cylinder(bx,by,.4,6.34,9.5,azul,10,5.6)
    cylinder(bx,by,10,5.61,.4,oceano,10)
    ring(bx,by,10.2,5.6,.74,zinco,12)
    for i in range(10):
        def arco(j):
            return (bx+5.6*cos(pi*j/10),by,9.8+6.4*sin(pi*j/10))
        beam(arco(i),arco(i+1),.71,zinco,6)
    beam((bx-4,by,3),(bx-11,by,12),1.66,azul,8,1.04)
    beam((bx-11,by,12),(bx-13,by,14),1.17,aco,8,2.87)


def gerar(nivel, faces, sombras):
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(180743+nivel)
    vegetacao(nivel, faces, sombras)
    if nivel==0:
        canteiro(261,187,114,52,3,3,1.)
    elif nivel==1:
        canteiro(230,180,106,81,4,5,.87)
        placa()
    else:
        cerca()
        for x,y in [(34,158),(224,143),(62,239),(243,228)]:
            canteiro(x,y,114,56,3,3,1.16)
        banca()
    for i in range(16):
        if nivel==2:
            x,y=u(75,280),u(78,94)
        else:
            x,y=u(120,181),u(152,201)
        for j in range(4):
            leaf(x,y,.3,j*1.41+i,u(3.2,8),u(.35,1.),pick([0x77A829,0x4C933F,0x90AF30]))
        if i%2:
            beam((x,y,.4),(x+1.4,y,6.6),.41,verde,5)
            blossom(x+1.4,y,6.8,2.6,pick([0xFFE68F,0xFFF5CF,0xFF9B46]))
    nf, ns=len(scene._faces)//40, len(scene._shadows)//24
    out=MAPAS/f'horta-{nivel}.mesh'
    header=struct.pack('<4s4I',b'DWC2',768,640,nf,ns)
    out.write_bytes(header+scene._faces+scene._shadows)
    print(out.name, nf, 'faces,',ns,'sombras')


if __name__=='__main__':
    faces,sombras=origem('city')
    for nome in ('despedida','vila-tesouros','reforma-tesouros'):
        f,s=origem(nome)
        for a,b in FACES:
            assert f[a*40:b*40]==faces[a*40:b*40]
        for a,b in SOMBRAS:
            assert s[a*24:b*24]==sombras[a*24:b*24]
    for nivel in range(3):
        gerar(nivel,faces,sombras)
