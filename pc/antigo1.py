"""KODA01, o pântano aberto entre a mata e a margem de Brachiomon."""
from antigo0 import *
from arvores import _tuft


def galho(x,y,h,r,z=0,folhas_novas=True):
    # O tronco seco se divide na copa. Os galhos terminais são sempre
    # mais finos que a bifurcação de origem.
    cor=pick(madeira)
    def ramo(a,d,k,esp,prof):
        q=(a[0]+d,a[1]+u(-.17,.17)*k,a[2]+k)
        b=entre(a,q,.6)
        b=(b[0]+u(-.18,.18)*k,b[1],b[2])
        beam(a,b,esp,cor,7,.79*esp)
        beam(b,q,esp*.79,tint(cor,1.13),7,.54*esp)
        if prof>0:
            for i in [-1,1]:
                ramo(q,.49*d+i*u(.17,.64)*k,k*u(.34,.64),esp*.62,prof-1)
        elif folhas_novas and rng.random()<.36:
            for j in range(8):
                t=j*tau/8
                c=pick(folhas)
                def v(w,s):return q[0]+w*cos(t)-s*sin(t),q[1]+s*.45,q[2]+w*.74*sin(t)
                tri(q,v(7,2.1),v(11,0),c)
                tri(q,v(7,-2.1),v(11,0),tint(c,1.22))
    ramo((x,y,z),r*.72,h*.51,r,4)
    shadow(x,y,z+.42,r*2.35,r*1.4,.41)


def horizonte():
    # As encostas frias e as nuvens se dissolvem em névoa ao fundo.
    for j in range(-3,157,3):
        cor=mix(0x4a93dc,0xffefbb,(j+7)/95)
        quad(*[p(x,y,-403)for x,y in [(-25,j),(665,j),(665,j+3),(-25,j+3)]],cor)
    for j in range(8):
        x,y=u(-40,642),u(16,67)
        for i in range(6):
            a,b=x+u(-31,31),y+u(-4,6)
            w=u(24,83)
            ball(*p(a,b,-375),w,2,u(3,6),0xfff6df,8,4)
    for j in range(3):
        z=-315+j*64
        ant=[]
        for x in range(-36,695,18):
            y=84+j*19-22*cos(.019*x+.55*j)+u(-6,6)
            a=p(x,y,z)
            b=p(x,177,z)
            t=entre(a,b,.34)
            g=(t[0]-7,t[1]+u(-9,6),z+u(4,17))
            cor=[0x98b7b9,0x648f97,0x397477][j]
            if ant:
                quad(a,ant[0],ant[1],g,tint(cor,u(.87,1.16)))
                quad(g,ant[1],ant[2],b,tint(cor,u(.82,1.02)))
            ant=[a,g,b]
    for i in range(73):
        x,y=9*i,148+sin(i*.27)*7
        for j in range(2):
            cor=pick([0x507d63,0x598865,0x598a65,0x548b79])
            _tuft(*p(x,y-7*j,-64),u(9,14),5,u(8,15),cor,.51)


def margem():
    horizonte()
    lagoa(640,640,153)
    leste=[(352,175),(491,149),(662,109),(672,347),(546,298),(451,273),(388,226)]
    campo(leste,lambda x,y:mix(quintal(x,y),0x447f42,.41))
    borda(leste[2:],14,0x987149)
    for i in range(11):
        x=428+i*23
        y=223+.44*(x-422)+u(-14,10)
        if i==0:
            tronco(x,y,15,173)
        else:
            tronco(x,y,u(13,26),u(210,347),0,u(-45,28))
        cipo(x+9,y+8,u(188,278),rng.randint(14,21))
    beirada([(427,231),(466,256),(503,273),(534,279),(581,294),(615,302),(644,322)])
    for x,y,t in [(347,217,.82),(456,318,1.1),(522,381,.95),(497,428,.55),(587,496,1.17)]:
        vitoria(x,y,t)
    for x,y in [(456,257),(449,294),(467,311),(501,314),(544,456),(622,461),(562,491)]:
        juncos(x,y,11,.86)
    # Costa do passeio. A península abriga a célula de retorno a KODA00.
    contorno=[(-20,160),(56,156),(183,176),(264,192),(278,209),(252,236),
              (301,248),(350,259),(409,289),(413,338),(447,349),(467,373),
              (428,391),(347,403),(326,434),(334,451),(374,475),(400,483),
              (457,491),(503,504),(554,526),(590,548),(631,574),(657,618)]
    def cor(x,y):
        return mix(argila(x,y),0x856849,.56*max(0,1-abs(x-312)/282)+.25*sin(.023*x+.057*y))
    sedimentos(contorno+[(672,661),(-36,672)],cor)
    borda(contorno[4:],23,0x976343)
    tronco(266,236,16,41,0,3,True)
    tronco(365,272,8,22,-3,5,True)
    galho(198,211,113,4)
    galho(404,334,170,7)
    # Chablis de madeira antiga com metade da casca submersa.
    beam(p(363,422,-8),p(464,386,-2),9.16,casca,12,6)
    beam(p(383,416,-6),p(380,469,-8),3.1,casca,7,1.7)
    beam(p(445,393,-4),p(491,380,.5),3.2,casca,7,.78)
    for x,y in [(364,451),(427,426),(456,421)]:
        tronco(x,y,6,22,-8,u(-3,4),True)
    beirada([(264,239),(294,239),(330,247),(357,257),(400,312),(396,321),
             (460,496),(489,506),(513,516),(540,532),(576,542),(621,581)],.89)
    beirada([(4,232),(1,266),(10,298),(23,324),(9,361),(-2,390),(3,415),(-6,445),
             (8,482),(-3,521),(-8,536),(-12,574),(-17,605)],1.03)


if __name__=="__main__":
    inicio(80)
    margem()
    salvar("antigo1",640,640)
