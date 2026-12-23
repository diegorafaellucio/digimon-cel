"""MAYO08A, oficina e ponte da floresta. Reutilizada em MAYO08B.
A seção ausente muda apenas a laje, o guarda-corpo e as vigas de sustentação.
"""
from mata4a import *


def oficina():
    # Oficina de manutenção com duto, venezianas, vigas e telhado em duas águas.
    box(298,90,1.11,205,54,2.14,aco,-.04)
    for i in range(12):
        cylinder(207+i*16,114,2.22,1.55,.81,estanho,7)
    for x in (154,386):
        cylinder(x,52,0,36,119,0x36808b,16)
        for h in [7,83,116]:
            cylinder(x,52,h,37,4,0x65423c,16)
            ring(x,52,h+3.5,36,1.2,ouro)
        cano([(x-6,87,15),(x,79,31),(x,38,97)],5,ferro)
    box(283,48,71,216,88,142,0xc3c1ab)
    for x in (182,226,284,343,388):
        box(x,95,74,6,5,148,aco)
        for i in range(8):porca(x,98,15+i*15,1.52)
    for x in [200,257,313,365]:
        for h in [63,112]:
            box(x,95,h,34,3,27,ferro)
            for i in range(4):
                box(x,98,h-10+i*6,31,2,2,0x768a90)
    for j in range(4):
        x=285+j*8
        box(x,96,21,7,4,42,0x845143)
    for j in range(2):
        x=176+120*j
        for i in range(3):
            box(x+i*44,103,44,5,9,88,0x6a4939)
        beam((x,104,81),(x+79,104,49),2.3,ferro)
    box(235,102,38,78,4,76,escuro)
    for k in (0,1):
        x=219+32*k
        cylinder(x,106,.2,13,33,aco,12)
        cylinder(x,106,29,14,7,bronze,12)
        for y,r,c in [(104,14,aco),(114,12,estanho),(118,10,ferro),(121,7,escuro)]:
            beam((x,y,38),(x,y+4,38),r,c,17)
    for x,y in [(348,110),(133,72)]:
        cylinder(x,y,1,11,32,0xb43d30,14)
        for z in [1,23,30]:
            cylinder(x,y,z,11.61,2,ferro,14)
        cylinder(x,y,32,10.79,.7,aceso,14)
    # Alimentação do motor e do poço de água em conduítes separados.
    for i,c in enumerate([0x1d5981,0x4f8eb4,0xcb442e]):
        cano([(379,41+i*4,81),(397+i*9,55+i*4,67),(423+i*8,80,42),
              (419+i*8,156,-32),(404+i*12,230,-84)],4,c)
    cano([(354,-23,9),(445,8,-14),(504,57,-33),(537,165,-63)],15,aco)


def ponte(partida):
    # O tabuleiro é uma superfície contínua na projeção de ambas as câmeras.
    def canto(t,b,z=.48):
        return p(t,196-(t-313)*.166+b*131,z)
    def placa(a,b,i,j,h,c):
        quad(canto(a,i,h),canto(b,i,h),canto(b,j,h),canto(a,j,h),c)
    def fim(t):
        if not partida:return 663
        return curva([(0,528),(.17,543),(.28,534),(.34,517),(.41,529),(.55,547),
                      (.63,553),(.72,569),(.86,592),(1,573)],t)
    # Treliças e fixações expostas no vão.
    for y in (0,.97):
        for a in range(363,654,27):
            b=a+27
            if partida and a>=fim(y):break
            for h in [-6,-44]:
                beam(canto(a,y,h),canto(b,y,h),3.75,aco,6)
            for j in (0,1):
                beam(canto(a,y,-6-j*37),canto(b,y,-43+j*37),2.23,ferro,6)
            for i in range(4):
                beam(canto(a,y,-11-i*8),canto(b,y,-11-i*8),.93,bronze)
    for j in range(36):
        i,k=j/36,(j+1)/36
        a,b=fim(i),fim(k)
        x1,x2=285+39*i,285+39*k
        quad(canto(x1,i),canto(a,i),canto(b,k),canto(x2,k),0xc8cbc5)
        quad(canto(a,i),canto(a,i,-10),canto(b,k,-10),canto(b,k),aco)
        if partida and j%3==0:
            beam(canto(a,i,-4),canto(a+u(6,27),i+u(-.03,.07),u(-23,-3)),1.53,bronze)
        if j%9==0:
            beam(canto(432,i,.71),canto(a,i,.71),.69,aco)
    for x in range(433,670,48):
        for j in range(12):
            if x+1<=fim((j+.5)/12):beam(canto(x,j/12,.65),canto(x,(j+1)/12,.65),.64,aco)
    # Listras de alerta alinhadas em perspectiva.
    for j in range(26):
        def v(k,dx):
            return canto(309+43*k/26+dx,k/26,1.1)
        quad(v(j,0),v(j,10),v(j+1,10),v(j+1,0),ferro if j%2 else mel)
    for y in (0,.95):
        for x in range(311 if not y else 353,int(fim(y))-8,8):
            quad(canto(x+5,y,1.13),canto(x+13,y,1.13),canto(x+8,y+.05,1.14),
                 canto(x,y+.05,1.14),0x262939 if x%16<8 else 0xf8ce41)
    for j in (0,1):
        for x in range(397+j*46,int(fim(j))-11,16):
            # Parapeito delgado. O corrimão frontal termina abaixo da faixa 0.
            k=1.06 if j else -.053
            beam(canto(x,j,.3),canto(x,k,0),1.58,aco)
            beam(canto(x,k,0),canto(x,k-.111,18),.97,ferro)
            beam(canto(x,k-.111,18),canto(x+16,k-.111,18),1.16,ferro)
    if not partida:return
    # Última lasca da outra margem e escombros no piso.
    for i in range(8):
        a=.5+i*.054
        placa(638-16*sin(i*.65),665,a,a+.054,.6,estanho)
    for i in range(36):
        b=u(.04,.96)
        a=fim(b)-u(7,73)
        x,y,_=canto(a,b)
        pedra(x,y,1.1,u(2,9),u(1,4),u(1.2,2.5),pick([0xa7a899,0xbdb5a8,0x827e77]))


def travessia(partida):
    agua(640,768,-148,lambda x,y:mix(0x12637a,0x298e91,y/650))
    for pts,r,c in [([(367,416,-24),(451,460,-49),(509,556,-141)],19,aco),
                    ([(365,412,-48),(473,477,-89),(549,489,-130)],9,0x527875),
                    ([(357,452,-45),(388,478,-84),(394,633,-141)],3,0x94382f),
                    ([(378,394,-52),(512,417,-88),(550,376,-75),(658,396,-33)],31,aco),
                    ([(533,363,-61),(574,379,-91),(669,469,-123)],28,ferro)]:
        cano(pts,r,c)
    margem=[(396,-33),(390,121),(428,151),(457,281),(431,336),(388,371),(335,403),
            (307,426),(298,521),(292,611),(322,668),(362,688),(411,788)]
    borda(margem,188,0x8e6046)
    def cor(x,y):
        a=abs(x-258-.44*(y-138))+abs(104-y)*.54
        if x<78 and 95<y<201:a=abs(y-143)*2
        return mix(quintal(x,y),0xdba771,(106-a+8*sin(y*.18)+11*cos(x*.099))/27)
    campo([(-30,-33)]+margem+[(-30,788)],cor,pasto=lambda x,y:not (x>263 and y<341))
    for i in range(6):
        y=431+i*32
        x=296-.081*(y-430)
        beam(p(x,y,1),p(x+48,y+48,-89),4,bronze)
        beam(p(x+6,y,1),p(x+3,y+36,1),8.14,aco,6)
        for j in range(5):
            cylinder(x+6,y+6*j,1,1.61,2.55,ferro,6)
    mata([(5,71,.91),(-15,43,1.1),(32,349,.86),(41,433,1.02),
          (20,491,1.13),(28,552,1.03),(16,621,1.11),(6,712,1.01),(6,781,.91)])
    moitas([(55,264),(71,304),(63,366),(71,431),(59,489),(36,551),
            (38,612),(44,652),(38,710),(28,755)],.9)
    oficina()
    ponte(partida)


if __name__=="__main__":
    inicio(8)
    travessia(False)
    salvar("mata8a",640,768)
