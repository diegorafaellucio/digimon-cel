"""GIAS03 · Fundos da fábrica e pátio de sucata."""
from savana2 import *


def tela(a,b,h=49):
    # Alambrado de aço entre postes em coordenadas da cena, faixa de segurança.
    dx,dy=b[0]-a[0],b[1]-a[1]
    w=hypot(dx,dy)
    p=lambda x,z,d:(a[0]+dx*x/w,a[1]+dy*x/w+d,z)
    for t in (0,w):
        tubo(*p(t,0,0)[:2],0,3,h+2,bronze)
        for z in (0,5,h-3):cylinder(*p(t,z,0),4.1,3,ferro,10)
        ponto(p(t,h+3,0),3,cobre)
        barra(*p(t,3,8),*p(t,21,0),2.1)
    placa(p,0,2,w,h-3,tinta,-1)
    for d in (1,-1):
        for k in range(0,round(w+h),8):
            x=min(w,k)
            y=max(0,k-h)
            z=lambda a:(a-k)*d+(h if d==1 else 0)
            beam(p(x,z(x),0),p(y,z(y),0),.48,zinco,5)
    for z in (2,21,h):beam(p(0,z,1),p(w,z,1),1.61,bronze)
    placa(p,0,3,w,17,breu,1)
    for j in range(0,int(w)-12,12):
        quad(p(j,3,2),p(j+5,3,2),p(j+13,20,2),p(j+8,20,2),ouro)


def sucata(x,y,r):
    # Tambores amassados, eixos, molas, chapas e bocas ocas de exaustão.
    macico(x,y,r,r*.57,r*.72,0x473942)
    for j in range(19):
        a=u(0,tau)
        k=u(.05,.96)
        px,py=x+cos(a)*r*k,y+sin(a)*r*k*.57
        z=(1.21-.55*k)*r
        s=u(6,16)
        c=pick([0x977168,ferrugem,grafite,ferro,zinco,0x795350,0x7e4952])
        if j%5==0:
            boca((px,py,z),(px+u(-38,38),py+26,z+u(-12,18)),s,c)
        elif j%5==1:
            ang=u(-1,1)
            box(px,py,z,5*s,s*2,7,c,ang)
            for d in (-1,1):
                dx=cos(ang)*1.99*d*s
                dy=sin(ang)*1.99*d*s
                porca(px+dx,py+dy,z+4,2)
        elif j%5==2:
            tubo(px,py,z-s,s*.62,s*3,c)
            for k in range(5):ring(px,py,z+.4*s*k,s*.83,s*.165,zinco,11)
        elif j%5==3:
            roldana(px,py,z-s,s,s*1.3,c)
        else:
            beam((px,py,z-10),(px-24,py-4,z+30),3,tinta)
            barra(px,py,z-7,px-16,py,z+29,1.8)


def fabrica():
    galpao(119,216,250,140,212,0x865340)
    galpao(369,226,275,137,214,0x6e4e4e)
    galpao(69,248,132,64,103,0x715844)
    galpao(207,277,122,62,64,0x6e4a49)
    galpao(426,308,124,74,95,0x935239)
    galpao(383,172,238,105,197,0x764d43)
    portao(312,266,81,114)
    torre(83,308,54,97)
    for x in (374,414,456,478):
        cano([(x,320,0),(x,320,32),(x,311,45),(x,289,45)],5.4,ferro)
    for x in (195,221,249):
        cano([(x,298,1),(x,298,29),(x,277,31)],5,zinco)
    for x in (93,113):
        cano([(x,239,168),(x,226,199),(x,201,199)],8.3,zinco)
        cano([(x,239,37),(x+31,279,29),(x+51,303,25),(x+92,267,28)],5,ferro)
    for x in (384,422,460):
        cano([(x,229,86),(x,230,145),(x,204,160)],10,zinco)
    for x in (282,309,338):
        motor(x,236,137,15,cobre)
    for x,y,w,z in [(108,227,213,173),(267,249,194,195),(425,256,149,180)]:
        box(x,y,z,w,32,6,ferro)
        for i in range(int(-w/2),int(w/2)+1,22):
            barra(x+i,y+15,z,x+i,y+15,z+31,1.02)
        for d in (14,31):beam((x-w/2,y+15,z+d),(x+w/2,y+15,z+d),1.21,zinco)


def fundos():
    w,h=768,640
    trilha=estrada((75,.65,[(-21,381),(204,413),(343,421),(495,512),(768,541)]),
                   (68,.52,[(474,666),(439,514),(478,425),(656,416)]))
    relva(w,h,trilha,lambda x,y:True)
    fabrica()
    for y in (70,170,255):
        for x in (578,660,749):sucata(x,y+(x-578)*.36,69)
    grade=[(516,271),(579,339),(675,365),(754,433),(809,445)]
    for a,b in zip(grade,grade[1:]):tela(a,b)
    roldana(525,364,0,13,18,ferro)
    talude((8,607,39,60,67),(95,651,87,38,67),(173,659,48,25,38),
           (733,675,44,33,46))
    cano([(128,631,5),(128,624,54),(142,622,62),(151,612,59)],6.3)
    for i in range(12):brita(u(10,175),u(580,634),u(2.1,9.6))
    salvar('savana3',w,h)


if __name__=='__main__':
    fundos()

