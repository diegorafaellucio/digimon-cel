"""TUNN10, área 33. Crosta de lava solidificada. python -B pc/tunel10.py.

O evento 6 avisa que a lava endureceu. A formação escura é contínua até
as saídas 110 e 111. No canto NE, a parede junto ao poço é recortada
para acompanhar a passagem sob a rocha da imagem do disco.
"""
from math import sin, cos, hypot, tau
from tunel1 import (salvar, falha, rocha_alta, veio, curva, ponto, mix, entre,
                    rocha, brasa, recorte, rng, pick, u)
from scene import tri, quad, tint, shadow

W,H=768,512
norte=[(-35,77),(48,69),(130,66),(191,84),(284,96),(356,108),(434,119),
       (500,115),(526,76),(583,69),(616,80),(654,105),(794,185)]
leste=[(-24,616),(66,629),(118,646),(157,644),(201,620),(226,581),(343,633),(540,644)]
sul=[(292,593),(340,485),(365,467),(401,447),(419,424),(423,342),
     (399,276),(396,255),(416,233),(456,226),(530,214),(605,204),(665,158),(805,138)]
oeste=[(217,-22),(304,-12),(370,16),(418,47),(442,81),(554,87)]


def calor(x,y):
    a=.18*sin(x*.037+y*.023)+.14*cos(y*.086-x*.051)+.12*sin(x*.012-y*.043)
    return min(1,max(0,.53+a+.09*cos(.118*x+.029*y)))


def basalto():
    # A malha dupla separa as fissuras dos prismas basálticos. A projeção
    # usa um diagrama de Voronoi com distorção análoga à lente original.
    ant=[]
    for y in range(-18,H+26,7):
        linha=[(x+u(-4,4),y+u(-2,2),-.71) for x in range(-32,W+41,13)]
        for a,b,c,d in zip(ant,ant[1:],linha[1:],linha):
            x=a[0]
            tom=mix(0x8c442d,0xf19b50,calor(x,y))
            quad(a,b,c,d,mix(tom,0x653b31,(x-338)/93))
        ant=linha
    # Intervalos de 13 px horizontais e 9 px projetados. Os centros
    # candidatos são só os das 48 células vizinhas do reticulado.
    nos={}
    for i in range(-4,58):
        for j in range(-1,63):
            nos[i,j]=(13*i+u(-5.5,5.5),9*j+u(-3.89,3.89))
    for (i,j),(x,y) in nos.items():
        if y<curva(norte,x)-27 or y>curva(sul,x)+47 or x>671:continue
        pol=[(x-30,y-27),(x+30,y-27),(x+30,y+27),(x-30,y+27)]
        for a in range(i-3,i+4):
            for b in range(j-3,j+4):
                if (a,b)==(i,j) or (a,b) not in nos:continue
                px,py=nos[a,b]
                dx=px-x
                dy=py-y
                if dx*dx+dy*dy*2>1390:continue
                pol=recorte(pol,lambda r,s:(r-x-.5*dx)*dx+(s-y-.5*dy)*dy*2)
        if len(pol)<3:continue
        k=calor(x,y)
        trans=min(1,max(0,(x-332)/116))
        cor=mix(mix(0x523238,0xb56637,k),0xb47b48,trans*.86)
        dist=min(y-curva(norte,x),curva(sul,x)-y,x-curva(oeste,y),curva(leste,y)-x)
        cor=tint(cor,u(.88,1.12)*(.69+.31*min(1,max(0,dist/41))))
        h=u(.11,.51)
        r=(.056+.059*k)*(1-trans*.94)
        orla=[];topo=[]
        for v in pol:
            orla.append((*entre(v,(x,y),r),-.61))
            topo.append((*entre(v,(x,y),r+u(.11,.22)),h*u(.55,1.04)))
        for m in range(len(pol)):
            quad(orla[m-1],orla[m],topo[m],topo[m-1],tint(cor,u(.65,.95)))
            tri(topo[m-1],topo[m],(x,y,h+.04),tint(cor,u(.93,1.09)))
        if rng.random()<.24:
            s=u(.23,1.49)
            rocha(x,y,h,s*1.38,s*.91,s*.57,tint(cor,u(.75,1.38)),5)


def caverna():
    falha(norte,232,0x33202b,0x84402b,espaco=13)
    falha(leste,251,0x241e29,0x53333b,True,True)
    falha(oeste,182,0x1b1825,0x492e35,False,True)
    falha(sul,469,0x261c2d,0x64342e,True,espaco=20)
    for x in range(-10,700,18):
        y=curva(norte,x)
        c=mix(0x8f4630,0x37212c,min(1,abs(x-220)/290))
        rocha_alta(x,y-10,-1,u(18,24),u(8,14),u(120,235),tint(c,u(.86,1.32)))
        shadow(x,y,1,24,8,.65)
    for i in range(7):
        for x in range(451,855,38):
            y=curva(sul,x)+68+58*i
            c=mix(0x774035,0x281d2a,.23+i*.16)
            rocha_alta(x+u(-7,7),y,0,u(24,44),u(11,23),u(39,55),tint(c,u(.77,1.16)))
    # Corte da abóbada. A parte superior e a borda direita
    # mantêm o formato de poço sem esconder o acesso pelo oeste.
    for x,y in [(502,98),(515,78),(535,67),(558,58),(593,59),(619,71),(640,93),
                (655,126),(653,168),(651,200),(619,256),(581,261),(545,268)]:
        r=u(15,23)
        rocha_alta(x,y,0,r,8,64,tint(0x472c33,u(.82,1.31)),5)
        if y<111:
            shadow(x,y,1,r*1.49,12,.69)
    for i in range(5):
        for j in range(8):
            y=364+37*j
            x=curva(oeste,y)-38-31*i
            rocha_alta(x,y,0,24,16,34,tint(0x442833,u(.6,1.18)),5)
    for x,y,s in [(71,68,.7),(181,87,.51),(312,104,.74),(449,119,.59),
                  (575,68,1.1),(639,178,.74),(41,421,.85),(469,234,.87)]:
        rocha(x,y,0,12,6,6,0x562930)
        veio(x,y,4,s)
    # Bancada de blocos em primeiro plano à direita da confluência.
    for j in range(8):
        for i in range(7):
            x=471+54*i+15*sin(j*1.7)
            y=279+40*j+7*cos(i*2+j)
            t=.19+j*.11
            c=mix(0x704436,0x271d2c,t)
            rocha(*ponto(x,y+25,154),u(34,58),u(15,27),u(36,53),tint(c,u(.81,1.07)),9)
    for _ in range(225):
        x=u(-20,393)
        y=curva(norte,x)+u(-4,6)
        r=u(.6,5.5)
        rocha(x,y,0,r*1.39,r*.84,r*.83,pick([0x693129,0x4e2a30,0x8d3f25]))
    for _ in range(63):
        x=u(2,493)
        y=curva(norte,x)-u(6,52)
        brasa(x,y,84,u(.16,.71),pick([0xffcd76,0xff9733,0xff762f]))


if __name__=="__main__":
    rng.seed(3310127)
    basalto()
    caverna()
    salvar(10,W,H)

