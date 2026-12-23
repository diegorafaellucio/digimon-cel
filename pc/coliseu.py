"""Arena dos besouros para a câmera fixa de combate. python -B pc/coliseu.py

Em STDDAT/B_TOGI.TMD o tablado de terra tem 24 setores e 3 faixas até
o raio 1995. A pista aqui é rebatida na câmera do PC, com arquibancadas
mais próximas e a tribuna voltada para o centro da janela de combate.
"""
from besouro1 import (inicio, salvar, mix, u, pick, sin, cos, tau, pi,
                      tri, quad, beam, ball, cylinder, box, shadow, tint,
                      grass, flowers, folhagem, cipo, tapete, casca, cedro,
                      bronze, ouro, mel, aceso, marfim, ferro, estanho)
from besouro2 import rubro, carmim, escuro
from arvores import _tuft

cx,cy,ky = 256,167,.434
turquesa,azul = 0x39b6a3,0x1a6771
quente,vinho = 0xe54c37,0x692234
palha,barro = 0xf9d183,0x984729


def arco(a,r,z=0):
    return cx+r*cos(a),cy+r*ky*sin(a),z


def faixa(a,b,r,s,z,c,h=None):
    h=z if h is None else h
    quad(arco(a,r,z),arco(b,r,z),arco(b,s,h),arco(a,s,h),c)


def anel(r,s,z,c,n=120):
    for i in range(n):
        faixa(i*tau/n,(i+1)*tau/n,r,s,z,c)


def escaravelho(p,cor,asa,dorso):
    """Brasão da vila, desenhado tanto no saibro como no pano da tribuna."""
    def placa(forma,c,destaque):
        def pos(a,b):
            x,y,z=p(a,b)
            return (x,y+.08,z+.075) if destaque else (x,y,z)
        a,b,*cauda=forma
        for d in cauda:
            tri(pos(*a),pos(*b),pos(*d),c)
            b=d
    for k in (-1,1):
        def lado(forma,c,destaque=False):
            placa([(x*k,y) for x,y in forma],c,destaque)
        lado([(1,-6),(8,-13),(6,-17),(1,-12)],cor)
        lado([(8,-13),(9,-18),(6,-17)],cor)
        lado([(6,-17),(9,-18),(4,-23)],cor)
        lado([(2,-9),(8,-9),(11,-6),(10,-1),(0,-1),(0,-7)],dorso)
        lado([(1,0),(11,0),(12,5),(9,13),(1,19)],asa)
        lado([(2,1),(9,1),(3,13)],dorso,True)
        lado([(2,-6),(7,-6),(5,-3),(3,-3)],aceso,True)
        for i in range(3):
            x,y=[(10,-3),(12,4),(10,10)][i]
            a,b=[(16,-7),(17,4),(14,13)][i]
            f=[-13,2,18][i]
            lado([(x,y-1),(a+.8,b-1),(a-.4,b+1),(x,y+1)],cor)
            lado([(a-1,b),(a+1,b),(20,f)],cor)


def tablado():
    # Fosso sombreado, relva sob o tablado e arquibancada de madeira.
    quad((-5,-5,-14),(517,-5,-14),(517,325,-14),(-5,325,-14),0x243137)
    for i in range(168):
        a,b=i*tau/168,(i+1)*tau/168
        x,y,_=arco(a,215)
        faixa(a,b,192,228,-6,tint(tapete(x,y),u(.72,1.02)))
        faixa(a,b,228,291,-6,tint(casca,u(.65,.99)))
        faixa(a,b,194,194,-5.9,0x684230,-.5)
        faixa(a,b,193,198,0,tint(0xa47040,u(.84,1.06)))
        faixa(a,b,198,198,0,casca,-5.9)
        if i%2==0:
            faixa(a,a+.003,194,198,.04,casca)
        # Desgaste nas junções e variação tonal suave dentro da arena.
        for j in range(24):
            r=194*j/24; s=194*(j+1)/24
            x,y,_=arco(a,r)
            valor=.47+.10*sin(x*.043-y*.09)+.08*sin(x*.133+y*.17)
            valor+=.35*(1-r/194)+.08*cos(x*.063+y*.078)+u(-.058,.058)
            cor=mix(0xc89054,0xf3d68f,valor)
            if j==0:
                tri((cx,cy,0),arco(a,s),arco(b,s),cor)
            else:
                faixa(a,b,r,s,0,cor)
    for _ in range(890):
        a=u(0,tau); r=u(0,193**2)**.5
        if r<49:continue
        x,y,z=arco(a,r,.041)
        c=pick([0xd19e60,0xd9ad6d,0xe6bb78,0xf6d992,0xf4cc86])
        for j in range(pick([1,2,4])):
            k=u(.14,1.20)
            tri((x-k,y,z),(x+k,y,z),(x,y+k*.66,z),c)
            x+=u(-3,3); y+=u(-1.6,1.6)
    for _ in range(450):
        a=u(0,tau)
        r=u(201,225)
        if sin(a)<0 and r>215:continue
        x,y,_=arco(a,r)
        if u(0,1)<.09:flowers(x,y,.64,pick([0xffd363,0xff8254,marfim]),-5.92)
        else:grass(x,y,u(.72,1.32),u(.88,1.2),-5.92)
    anel(190,193,.08,0x764529)
    anel(186,190,.084,0x9f4c30)
    anel(186,187,.10,marfim)
    anel(182.5,184,.11,0xffedb8)
    anel(169,170,.09,0xfbe1a2)
    for j in range(24):
        a=tau*j/24
        for i in range(3):
            b=a+(i-1)*.026
            cor=barro if i==1 else aceso
            quad(arco(b,171,.12),arco(b+.012,176.5,.12),
                 arco(b,182,.12),arco(b-.012,176.5,.12),cor)
        faixa(a+.046,a+tau/24-.046,174,175,.12,0xe9b76f)
        faixa(a+.046,a+tau/24-.046,177,179,.12,marfim)
        faixa(a+.006,a+tau/24-.006,187.6,189.5,.11,
              quente if j not in range(6,18) else azul)
    for k in (-1,1):
        # Linhas de largada em giz, interrompidas pelo brasão.
        a=pi/2*k
        for r in (56,86,116,146):
            quad(arco(a-.96/r,r,.10),arco(a+.96/r,r,.10),
                 arco(a+.96/(r+21),r+21,.10),arco(a-.96/(r+21),r+21,.10),marfim)
        for j in range(2):
            x=cx+k*(83+4*j)
            quad((x-1,cy-15,.1),(x+1,cy-15,.1),(x+1,cy+15,.1),(x-1,cy+15,.1),
                 marfim if j==0 else (0xac6141 if k==1 else 0x6e9180))
    anel(51,53,.12,0xffebad)
    anel(46,49,.12,0xbb733e)
    anel(43,44,.12,0xfce0a0)
    escaravelho(lambda x,y:(cx+1.77*x,cy+1.8*ky*(y+2),.20),barro,0xc36b38,0x914632)


def publico(x,y,z,r,claro):
    # Pequenos insetos com antenas, carapaça de duas cores e olhos acesos.
    cor=pick([0x679d6a,0xe08243,0x64aba5,0xc55452,0x5b7799,0xca9843,0x9877a8])
    cor=tint(cor,claro)
    face=tint(0x283448,claro)
    estilo=pick([0,1,2])
    def v(a,b,h):return x+a*r,y+b*r,z+h*r
    def ovo(a,b,h,w,d,l,c):ball(*v(a,b,h),w*r,d*r,l*r,c,7,4)
    ovo(0,0,4,4.9,2.63,4.97,cor)
    ovo(0,.7,9,5.54,3.21,5.4,cor)
    ovo(0,2.64,8.74,4.32,2,3.45,face)
    for s in (-1,1):
        ovo(s*1.9,4.27,9.4,.75,.60,1.17,tint(aceso,claro))
        h=u(3.6,9.6)
        beam(v(s*3,.4,4),v(s*6,.48,h),.94*r,face,5)
        ovo(s*6,.48,h,1.59,.95,1.73,cor)
        if estilo==0:
            beam(v(s*2,1,12),v(s*4.5,1.4,17),1.21*r,cor,5,.15*r)
        elif estilo==1:
            beam(v(s*2,1,12),v(s*4.8,1,15),.51*r,face,4)
            ovo(s*4.8,1,15,.98,.60,1.09,tint(cor,1.18))
    if estilo==2:beam(v(0,3,12),v(0,3.9,17),1.64*r,tint(cor,1.23),6,.08*r)


def arquibancada():
    # A estrutura do coliseu fica embutida entre as raízes de BETL02.
    # Usar o arco externo e recuar a mata para não cortar a plateia.
    for i in range(80):
        a=pi+i*pi/80
        x,y,z=arco(a,285)
        _tuft(x,y,21,22,11,24,pick([0x295948,0x315839,0x50733c]),1.15)
        _tuft(x,y+4,10,15,7,16,pick([0x325844,0x3b7a52,0x669241]),1.1)
    for j in range(2):
        r,z=(220,2) if j==0 else (248,16)
        for i in range(56):
            a=pi+i*pi/56; b=a+pi/56
            faixa(a,b,r-2,r-2,z-11,tint(casca,u(.77,1.11)),z)
            faixa(a,b,r-2,r+26,z,tint(cedro,u(.78,1.09)))
            faixa(a,b,r-2.2,r-2.2,z-3,bronze,z-1)
            faixa(a,b,r-2.3,r-2.3,z-1,ouro,z)
            faixa(a,b,r+16,r+16,z,tint(casca,.82),z+4)
            ang=(a+b)*.5+.019*j
            x,y,_=arco(ang,r+9)
            if abs(x-cx)<30 or x<-1 or x>513 or y-.8*z<6:continue
            shadow(x,y,z+.03,7.6,4.4,.63)
            publico(x,y,z,u(.85,1.13),.87 if j==0 else .61)
    # Mureta com os mesmos 24 vãos do anel. Lanternas de latão nas juntas.
    for i in range(96):
        a=pi+i*pi/96; b=a+pi/96
        faixa(a,b,213,213,-6,casca,9)
        faixa(a,b,213,217,9,tint(cedro,u(.92,1.26)))
        faixa(a,b,212,212,-.2,bronze,6.3)
        faixa(a,b,211.8,211.8,6.3,mel,7.3)
        faixa(a,b,211.8,211.8,-1,ouro,.1)
        if i%2:
            x,y,_=arco(a,211.7)
            ball(x,y,3.2,1.14,.76,1.23,mel,6,3)
        if i%8==0:
            x,y,_=arco(a,215)
            for r,z,h,c in [(4.1,-5,6,bronze),(3.2,1,13,cedro),
                            (3.82,9,2.1,ouro),(4.21,13,2.4,ferro)]:
                cylinder(x,y,z,r,h,c,8)
            ball(x,y,16,3.43,2.2,3.26,aceso,8,4)
            cylinder(x,y,17.3,4.62,3.35,bronze,8,.9)
    for k in (-1,1):
        for x,y in [(44,164),(34,189),(52,214),(72,231),(109,246),(137,257),(165,267)]:
            folhagem(cx+k*(cx-x),y,-5.9,.56,pick([0x478d4a,0x288a64,0x7ba732]))


def bandeira(x,y,c):
    # Flâmula com duas dobras, franjas e veios bordados.
    for d in (-1,1):
        cylinder(x+d*14,y-1,-2,1.57,67,bronze,8)
        ball(x+d*14,y-1,64,2.41,1.61,2.43,mel)
    beam((x-16,y,53),(x+16,y,53),1.47,ouro)
    def pano(a,h,v=0):
        return x+a,y+1+.82*sin(a*.66)+v,h
    for i in range(-12,12):
        lo=7+.58*abs(i); hi=7+.58*abs(i+1)
        cor=tint(c,1+.099*cos(i*.66))
        quad(pano(i,lo),pano(i+1,hi),pano(i+1,54),pano(i,54),cor)
        quad(pano(i,lo,.25),pano(i+1,hi,.25),pano(i+1,hi+1.6,.25),pano(i,lo+1.6,.25),mel)
    for i in [-10,10]:
        beam(pano(i,14,.49),pano(i,52,.49),.41,mel,5)
    escaravelho(lambda a,b:pano(a*.49,32-.59*b,1.98),aceso,mel,marfim)
    for i in (-7,0,7):
        beam(pano(i,50,1),pano(i,55,1),1.1,marfim,5)


def tribuna():
    # Arco metálico, colunas, hera e brasão central.
    box(cx,53,34,54,12,84,casca)
    for j in range(-5,6):
        x=cx+4.42*j
        box(x,60,32,4.24,3,69,tint(cedro,u(.68,.91)))
    for i in range(20):
        a=i*pi/20; b=(i+1)*pi/20
        def v(t,r):return cx+r*cos(t),62,9+1.04*r*sin(t)
        tri((cx,62,9),v(a,21),v(b,21),escuro)
        quad(v(a,21),v(b,21),v(b,23.6),v(a,23.6),ouro)
        beam(v(a,25),v(b,25),1.1,mel)
    for j in range(9):
        x=cx-16+j*4
        box(x,63,10,1.02,1,17,ferro)
        beam((x,63,18),(x,63,21),1.43,ouro,5,.03)
    for k in (-1,1):
        for i,c in enumerate((turquesa,quente)):
            bandeira(cx+k*(65+94*i),62+27*i,c if k==-1 else (rubro if i==0 else azul))
        x=cx+k*25
        cylinder(x,64,-5,4,57,casca)
        for z in [2,6,29,48]:cylinder(x,64,z,5,2,ouro)
        ball(x,64,51,4.15,2.78,4.4,mel)
        for j in range(4):
            cipo(cx+k*(30+5*j),62,56,pick([4,5,6]),.50)
        for i in range(11):
            a=(33+i*2.83)*pi/180
            beam((cx+k*31*cos(a),64,11+31*sin(a)),
                 (cx+k*30*cos(a+.05),64,11+31*sin(a+.05)),1.13,marfim)
        for ancho,z in [(14,29),(18,31),(22,33)]:
            beam((cx+k*6,65,z),(cx+k*ancho,65,z+3.8),1.9,ouro,6,.47)
    ball(cx,65,36,10.9,4.7,11.2,ferro,12,7)
    for k in (-1,1):
        ball(cx+k*4.1,69,34,3.74,2.14,7.7,turquesa)
        ball(cx+k*2.1,70,43,1.34,1.05,1.38,aceso)
        beam((cx+k*4,67,44),(cx+k*9,67,52),1.76,mel,8,1.21)
        beam((cx+k*9,67,52),(cx+k*4,67,58),1.31,mel,8,.09)


def coliseu():
    inicio(10622)
    tablado()
    arquibancada()
    tribuna()
    salvar("coliseu",512,320)


if __name__=="__main__":
    coliseu()
