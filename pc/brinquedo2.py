"""OMOC02, Casa dos brinquedos. Gerar com python -B pc/brinquedo2.py.

A cadeira fica ao norte do gatilho 81, o quadrante sudeste recebe a saída
por posição para OMOC01. Os dados grandes ficam à margem do tapete.
"""
from brinquedo1 import (sin,cos,pi,tau,hypot,sqrt,Random,salvar,mix,ball,box,cylinder,
                       beam,tri,quad,ring,tint,shadow,rubi,sol,azul,grama,neve,
                       mel,ouro,creme,turquesa,metal,prata,marinho,carvao,rosa,uva,
                       cores,estrela,fio,brilho)

rng=Random(145)
u=rng.uniform
pick=rng.choice
cacau,madeira,castanho,canela,caramelo=0x452430,0x8d4632,0xa94d25,0xc96f39,0xe49c50
marfim,menta,linho,coral=0xffebcf,0x87d352,0xf8c07c,0xc63245


def tapete():
    box(320,256,-1,702,600,1.93,0x3b3561)
    def p(i,j,z):return 339+i*33+j*24,308-i*17+j*18,z
    for i in range(-17,18):
        for j in range(-16,17):
            x,y,_=p(i+.5,j+.5,0)
            if not (-45<x<690 and -50<y<563):continue
            d=1-min(1,hypot((x-347)/362,(y-310)/292))
            claro=(i+j)%2==0
            c=mix(0xa88e9e,0xfff1db,.6+d*.51) if claro else mix(0x282361,0x6369bc,.43+.6*d)
            c=tint(c,u(.955,1.036))
            quad(p(i,j,0),p(i+1,j,0),p(i+1,j+1,0),p(i,j+1,0),c)
            # Relevo do pesponto e tufos delicados no tecido quadriculado.
            for a in range(2):
                def pt(t,b):
                    return p(i+(t if a else b),j+(b if a else t),.16)
                quad(pt(0,0),pt(1,0),pt(1,.03),pt(0,.03),tint(c,.82))
                for l in range(7):
                    v=l/7+.034
                    quad(pt(v,-.042),pt(v+.039,-.042),pt(v+.056,.053),pt(v+.011,.053),mix(c,marfim,.44))
            for _ in range(18):
                a,b=i+u(.073,.84),j+u(.071,.91)
                tri(p(a,b,.03),p(a+.111,b,.03),p(a+.052,b+.034,.03),tint(c,u(.86,1.13)))
            if (3*i-j)%13==0:
                estrela(x,y,.22,10,tint(c,1.13))
    # Borda dourada que acompanha a saída.
    for j in range(3):
        def v(a,b):return 478+153*a+4*b,526-75*a+5*b,.49
        quad(v(0,j),v(1,j),v(1,j+1),v(0,j+1),(sol,mel,rubi)[j])
    for k in range(7):
        estrela(501+k*19,528-k*9,.61,4.8,marfim)


def barril(x,y,r,h):
    shadow(x,y,.32,r*1.43,r*.86,.45)
    cylinder(x,y,-1,r*.86,h,cacau,20)
    for k in range(16):
        def v(j,z,s=1):
            t=(k+j)*tau/16
            d=(.93+.099*sin(z*pi))*r*s
            return x+d*cos(t),y+.6*d*sin(t),z*h
        c=pick([canela,madeira,castanho,0xdc7d3f,0xae522b])
        for j in range(5):
            a,b=j*.2,(j+1)*.2
            quad(v(.014,a),v(.986,a),v(.986,b),v(.014,b),c)
            quad(v(.012,a,1.003),v(.104,a,1.003),v(.104,b,1.003),v(.012,b,1.003),tint(c,1.29))
            for l in range(4):
                d=u(.05,.77)
                tri(v(d,a,1.011),v(d+.1,a+.034,1.011),v(d+.12,b,1.011),tint(c,u(.74,1.19)))
        tri(v(.004,1),v(.996,1),(x,y,h),mix(c,caramelo,.64))
    for z in (.14,.68,.96):
        raio=r*(.938+.099*sin(z*pi))
        cylinder(x,y,z*h-4,raio+1.24,7,metal,24)
        for d in (-4,3):ring(x,y,z*h+d,raio+1.05,1.21,prata if d>0 else marinho,24)
        for k in range(5):
            t=pi*(.1+k*.2)
            ball(x+(raio+1)*cos(t),y+.6*(raio+1)*sin(t),z*h,1.83,1.09,1.83,prata,9,5)
    for j in range(1,4):ring(x,y,h+.23,j*r*.229,.44,canela,22)


def janela(x,y,z,dir):
    # Aberturas de madeira entalhada, com um vislumbre da praça.
    def v(a,b,t):return x+a+dir*b*.16,y+dir*a*.2+22+t,z+b
    shape=[(-39,0),(40,0),(43,62)]+[(43*cos(pi*i/18),62+37*sin(pi*i/18)) for i in range(1,19)]+[(-39,0)]
    for a,b in zip(shape,shape[1:]):
        tri(v(*a,1),v(*b,1),v(0,45,1),0x8bd5e8)
    for j in range(6):
        quad(v(-40,3+j*5,2),v(40,1+j*5,2),v(40,6+j*5,2),v(-40,8+j*5,2),mix(cores[j],neve,.27))
    for i in range(5):
        ball(*v(-27+i*13,23+sin(i)*4,2),13,2,10,neve,13,7)
    for i,d in enumerate([9,6]):
        fio([v(a,b,d-5+4*i) for a,b in shape],d,cacau if not i else canela,8)
    beam(v(-49,-2,5),v(51,-2,5),7,madeira,10)
    beam(v(-49,1,7),v(51,1,7),3.6,caramelo,9)
    for a,b in [(-33,0),(33,0),(-42,56),(42,56)]:
        ball(*v(a,b,11),2,1.3,2,ouro)


def parede():
    # Curvatura da sala, papel de parede a listras e lambris de tonéis.
    def linha(x):return 122+.00074*(x-302)**2
    for i in range(-3,41):
        x=i*18
        def v(a,h,k=0):return x+a,linha(x+a)-5+k,h
        quad(v(0,-8),v(18,-8),v(18,330),v(0,330),0xffda9f if i%2 else 0xf6c892)
        if i%2:
            for j in range(3):
                z=102+j*42
                quad(v(9,z-7,1),v(14,z,1),v(9,z+7,1),v(4,z,1),0xe7a874)
    janela(85,linha(85),98,-1)
    janela(436,linha(436),97,1)
    for x in range(-43,723,68):
        barril(x,linha(x)+18,37,84)
    for x,y in [(-3,246),(-19,306),(-3,371),(11,440),(4,490),(22,551),
                (652,279),(656,325),(661,374),(656,423),(673,490),
                (455,593),(366,594)]:
        barril(x,y,39,78)


def lareira():
    # Chaminé de tijolos, fogo de papel celofane e pedras arredondadas.
    x,y=600,215
    def v(a,b,h):return x+a-.53*b,y+b+a*.31,h
    def cub(a,b,h,w,d,t,c):box(*v(a,b,h),w,d,t,c,.47)
    shadow(x,y+11,.44,85,54,.61)
    cub(0,0,38,106,21,87,cacau)
    cub(0,18,6,135,45,12,linho)
    cub(0,28,13,83,25,4,carvao)
    for d in (-1,1):
        for j in range(5):cub(d*52,17,17+j*15,22,32,14,[canela,castanho][j%2])
    for j in range(4):
        for d in (-1,1):
            a=v(28*d,17+j*4,19)
            b=v(-29*d,26-j,21+j*3)
            beam(a,b,5,madeira)
            beam(a,b,3.34,mel)
    for j in range(14):
        a,b=u(-25,22),u(22,29)
        h=u(24,48)
        for k in range(3):
            beam(v(a,b+k*2,22),v(a+u(-5,5),b+3,k*.01+22+h*(1-.27*k)),10-k*2,[rubi,mel,0xfff15b][k],9,.31)
    for i in range(34):
        ball(*v(u(-24,21),u(26,31),u(45,79)),1,.6,1,sol)
    for z,c in [(80,linho),(86,marfim)]:
        cub(0,15,z,145,54,9,c)
    for i in range(-3,4):
        estrela(*v(i*18,42,83),5,mel,True)
    for j in range(16):
        for i in range(20):
            def p(t,z,r):
                a=tau*t/20
                return v(r*cos(a),.6*r*sin(a),92+16*j+z)
            if (i+j)%2==0:tom=pick([0xb83e2d,0xe55734,castanho])
            if i==0:tom=castanho
            b=i+(.956 if (i+j)%2 else 1)
            quad(p(i,0,48),p(b,0,48),p(b,15,48),p(i,15,48),tom)
            quad(p(i,0,47.7),p(i+1,0,47.7),p(i+1,16.5,47.7),p(i,16.5,47.7),linho)
            quad(p(i,14.7,48),p(i+1,14.7,48),p(i+1,16.6,48),p(i,16.6,48),linho)
            tri(v(0,0,92+j*16),p(i,0,48),p(i+1,0,48),linho)
            tri(v(0,0,108+j*16),p(i,16,48),p(i+1,16,48),linho)


def presente(x,y,z,r):
    box(x,y,z+r*.5,r,.6*r,r,0x3d9fd0,-.12)
    box(x,y,z+r*.89,r*1.07,.67*r,r*.21,turquesa,-.12)
    box(x,y,z+r*.5,r*.24,.69*r,r*1.03,rosa,-.12)
    box(x,y,z+r*.5,r*1.08,.12*r,r*1.04,rosa,-.12)
    for d in (-1,1):
        fio([(x,y,z+r),(x+d*r*.27,y,z+r*1.3),(x+d*r*.42,y,z+r*1.15),(x,y,z+r*1.02)],2.97,rubi)


def cama():
    # Cobre-leito acolchoado e bolas de festa presas à cabeceira.
    shadow(106,286,.34,124,62,.38)
    def p(i,j,z=0):return 24+i*12+j*17,278+i*10-j*10,15+z
    for i in (0,5):
        for j in (0,6):
            cylinder(*p(i,j,-15),7,21,madeira,12)
    for j in (0,6):
        ball(*p(2.5,j,13),36,23,35,ouro,20,13)
        for i in (-1,1):
            cylinder(*p(2.5+i*2.38,j,-15),6,64,caramelo,12)
            ball(*p(2.5+i*2.38,j,51),8,5,8,sol)
    for i in range(5):
        for j in range(6):
            a,b,c,d=p(i,j,22),p(i+1,j,22),p(i+1,j+1,22),p(i,j+1,22)
            cl=rubi if (i+j)%2 else sol
            for v,w in zip((a,b,c,d),(b,c,d,a)):
                tri(v,w,p(i+.5,j+.5,25),cl)
            if i==4:quad(b,c,p(i+1,j+1,0),p(i+1,j,0),tint(cl,.89))
    ball(*p(2.4,5.1,28),27,14,10,0x60b5fc,19,10)
    presente(*p(1.4,3.19,24),34)
    for j in range(8):
        a=tau*j/8
        x,y=156+29*cos(a),212+10*sin(a)
        z=139+u(-18,21)
        beam((163,219,21),(x,y,z),.66,marfim,5)
        ball(x,y,z,15,9,19,cores[j%7],20,10)
        brilho(x-4,y+7,z+6,2.5,1.3)
        cylinder(x,y,z-21,3,4,cores[j%7],7,.3)


def poltrona():
    # A frente da almofada termina antes do gatilho 81 da poltrona.
    x,y=470,209
    c=0x409a47
    shadow(x,y,.4,67,39,.39)
    ball(x,y-14,54,47,19,40,c,25,15)
    ball(x,y-7,52,39,17,33,0x69c950,22,14)
    ball(x,y+1,22,46,28,22,c,24,14)
    ball(x,y+11,30,36,19,14,menta,22,13)
    for d in (-1,1):
        ball(x+d*38,y+2,41,17,22,18,c,21,12)
        ball(x+d*38,y+16,41,16,10,17,menta,19,12)
        ball(x+d*14,y+10,61,3,2,3,grama)
        beam((x+d*14,y+10,61),(x+d*8,y+9,64),.72,c)
    estrela(x,y+26,16,7,sol,True)
    for j in range(5):
        for i in range(3):
            a=417+j*15-i*7
            b=228+j*5+i*10
            quad((a,b,.42),(a+15,b+5,.42),(a+8,b+15,.42),(a-7,b+10,.42),0x66bc7c if (i+j)%2 else 0x4b9374)


def comoda():
    for k in range(4):
        box(250,199,16+24*k,91,34,23,grama,-.3)
        box(258,217,16+24*k,88,4,19,0x7fc353,-.3)
        for d in (-1,1):
            ball(259+d*25,221-4*d,17+24*k,4,3,4,sol,12,8)
    for d in (-1,1):
        x,y=250+d*47,199-8*d
        cylinder(x,y,1,9,112,0x3b6cae,15)
        ball(x,y,112,9,5.43,9,0x739bc4,15,9)
    box(250,199,103,94,36,8,turquesa,-.3)
    ball(247,229,54,26,13,23,rosa,19,11)
    for d in [-1,1]:
        beam((247+d*10,230,64),(247+d*21,228,94),6,rosa,14,11)
        ball(247+d*21,228,94,11,7,11,rosa,14,10)
        beam((247+d*10,234,70),(247+d*21,234,94),4,0xff997f,13,6)
        ball(247+d*9,241,58,3,2,4,carvao)
        brilho(246+d*9,243,60,.82)
    ball(247,242,52,4,3,3,rubi)
    ball(247,242,46,3,2,4,neve)
    # Abóbora sorridente sobre os barris.
    for j in range(11):
        a=tau*j/11
        ball(330+18*cos(a),150+10.8*sin(a),117,14,8.4,29,mel if j%2 else 0xe38026,16,9)
    fio([(330,150,140),(331,150,152),(340,150,161)],4.1,grama)
    for d in [-1,1]:tri((330+3*d,168,116),(330+10*d,168,131),(330+16*d,168,116),cacau)
    fio([(311+i*6,168,111-(i%2)*6+1.14*(i-3)**2) for i in range(7)],1.8,cacau)


def ursinho(x,y):
    shadow(x,y,.39,73,34,.51)
    cor=0xbc7039
    ball(x,y,45,35,26,45,cor,21,15)
    ball(x+9,y+19,43,22,10,26,linho,21,14)
    for d in (-1,1):
        ball(x+d*34,y+20-7*d,21,18,18,21,cor,20,12)
        ball(x+d*34+4,y+35-7*d,22,12,7,14,linho,17,9)
        ball(x+d*32,y+1-7*d,54,16,13,22,canela,18,12)
        ball(x+d*24,y-2-5*d,114,15,10,16,cor,19,12)
        ball(x+d*24+4,y+5-5*d,114,10,6,10,linho,16,10)
        ball(x+9+d*12,y+21,72,14,8,11,rubi,16,11)
    ball(x+9,y+26,72,6,5,6,rosa,13,9)
    ball(x,y,94,37,23,32,cor,27,15)
    ball(x+14,y+18,91,17,9,11,linho,21,14)
    ball(x+17,y+26,96,6,5,4,carvao,16,11)
    for d in (-1,1):
        ball(x+11+d*16,y+19-4*d,105,4,2.4,5,carvao,14,10)
        brilho(x+10+d*16,y+22-4*d,106,1.2)
        fio([(x+17,y+27,94),(x+17,y+27,89),(x+17+4*d,y+27,87),(x+17+7*d,y+26,90)],.69,cacau,6)
    for i in range(14):
        a=(i-3)*.1
        x1=x-23*cos(a)
        z1=94+28*sin(a)
        beam((x1-1.8,y+17,z1),(x1+1.8,y+17,z1+1),.73,linho,5)


def dado(x,y,t,h=0):
    # Cubo de marfim com arestas arredondadas e pontos incrustados.
    shadow(x,y,.41+h,30,17,.46)
    def v(a,b,z):return x+a*cos(t)-b*sin(t),y+.60*(a*sin(t)+b*cos(t)),z+h
    box(x,y,19+h,31,23.4,31,neve,t)
    box(x,y,19+h,39,18.6,31,neve,t)
    box(x,y,19+h,31,18.6,39,neve,t)
    for i in [-15.5,15.5]:
        for j in [-15.5,15.5]:
            beam(v(i,j,3.5),v(i,j,34.5),4,neve,10)
            for z in (3.5,34.5):
                ball(*v(i,j,z),4,2.4,4,neve,11,7)
                beam(v(i,j,z),v(0,j,z),4,neve,10)
                beam(v(i,j,z),v(i,0,z),4,neve,10)
    for a,b in [(-9,-9),(9,9),(-9,9),(9,-9)]:
        if t>0:cylinder(*v(a,b,38.4),3.6,.49,marinho,14)
        ball(*v(a,19.5,19+b),3.9,1.84,3.65,marinho,14,9)
    for i in (-1,1):
        ball(*v(-19.5 if t>0 else 19.5,11*i,19+i*8),3.5,2.4,3.5,marinho,14,9)
    cylinder(*v(0,0,38.45),5.7 if t<0 else 3.6,.5,rubi if t<0 else marinho,16)


def cactus():
    x,y=58,596
    cylinder(x,y,0,27,40,madeira,21,39)
    ring(x,y,37,38,4.3,canela,26)
    cylinder(x,y,39,36,1,cacau,24)
    for i in range(8):
        a=tau*i/8
        ball(x+12*cos(a),y+7*sin(a),77,9,6,45,grama if i%2 else 0x4f963d,16,11)
    fio([(x+9,y,61),(x+37,y,72),(x+37,y,99)],10,grama,11)
    for i in range(6):
        a=tau*i/6
        ball(x+8*cos(a),y+5*sin(a),122,6,4,7,rosa)
    ball(x,y,126,4,3,4,sol)


def casa():
    tapete()
    parede()
    lareira()
    poltrona()
    cama()
    comoda()
    ursinho(50,374)
    dado(63,279,-.53,38)
    dado(131,321,.46)
    cactus()
    salvar('brinquedo2',640,512)


if __name__=='__main__':
    casa()
