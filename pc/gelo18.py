"""FRZL18 · Casa de Frigimon. Interior de gelo em corte junto à lareira."""
from gelo14 import *


def abrigo():
    # O círculo é interrompido na porta ao sul. Fundo índigo e fiadas de
    # tijolos esculpidos, com uma camada de neve nas bordas da cúpula.
    quad((-3,-3,-2),(390,-3,-2),(390,268,-2),(-3,268,-2),0x080e1c)
    elipse(199,158,-.64,190,175,0x274260)
    elipse(199,158,-.32,175,147,frio)
    elipse(199,158,-.2,170,142,neve)
    calota(384,256,lambda x,y:hypot((x-199)/164,(y-158)/137)<1)
    def p(t,d,z):return 199+(165*d-.17*z)*cos(t),158+(139*d-.14*z)*sin(t),z
    for j in range(6):
        z=j*16
        n=28
        for i in range(n):
            a=(i+j*.5)*tau/n
            b=a+tau/n
            f=sin((a+b)*.5)
            if f>.63:continue
            if f>.12 and j>0:continue
            if f>-.48 and j>3:continue
            c=pick([0xcbe5fc,0xa8ceed,0xbfe6fa,0x90c6e5])
            tijolo(p,a+.003,b-.003,z,15.9,c,.078)
    for i in range(32):
        a=pi*(1+i/32)
        x,y,z=p(a,.89,0)
        ball(x,y,1,11,7,u(3,6),po,8,4)
    # Soleira curva e duas rosetas de gelo junto à saída.
    for x in (117,275):
        for j,c in enumerate((frio,neve,0x66abc8)):
            r=16-2*j
            elipse(x,221,1+j*.13,r,r*.69,c)
        estrela(x,221,1.67,9,gelo)
        for k in (-1,1):
            beam((x-5,221-4*k,1.58),(x+5,221+4*k,1.58),.61,gelo)
    for x in range(147,262,19):
        y=252-.0028*(x-201)**2
        box(x,y,.7,18,21,1.1,frio)
        box(x,y,1.32,17,19,.27,glaciar)


def estante():
    # Refrigerador ao lado do boneco, com porta dupla e fechos de cobre.
    p=lambda a,b,z:(84+a-z*.55,107-a*.59+z,b)
    casco(p,-13,0,27,58,-22,1.45,0x9bbacc)
    for b,h in [(1,34),(36,21)]:
        metal(p,-13,b,27,h,2,neve,1.73)
        placa(p,-10,b+4,2,h*.52,0x9ab7d1,3)
        casco(p,-10,b+4,2,h*.52,3,2.4,tabaco)
        ponto(p(-9,b+4,5.5),1.4,cobre)
    ball(91,98,59,16,11,2.7,neve,10,5)
    # Aparelho de climatização sobre o colchão azul.
    p=lambda a,b,z:(183+a,49-a*.08+z,b)
    casco(p,-55,0,110,33,-12,2.64,marinho)
    metal(p,-55,0,110,33,3,0x7b9db3)
    for x in (-50,-15,20):
        grelha(lambda a,b,z:p(a,b,z+4),x,6,30,22,6)
        for i,c in enumerate([carmim,mel,menta]):ponto(p(x+4+i*5,4,6),1,c)
    for x in (-50,53):ponto(p(x,29,5),1.46,cromo)
    # Fio de alimentação revestido de tecido, contornando o banco.
    cabo([(285,76,19),(275,85,8),(266,86,2),(260,99,1.74),
          (241,100,1.74),(230,114,1.74),(214,128,1.74)],1.92,0x863921,7)
    p=lambda a,b,z:(294+a,83+.24*a+z,b)
    casco(p,-14,0,28,37,-17,0,zinco)
    metal(p,-14,0,28,37,.11,gelo)
    for x in (-7,2):
        placa(p,x,23,3,8,tinta,1)
        placa(p,x,9,3,8,tinta,1)
    cabo([p(-2,12,2),p(-5,15,9),p(-12,13,4),(285,76,19)],4.31,tabaco)


def boneco():
    x,y=68,146
    shadow(x,y,.24,15,8,.43)
    ball(x,y,12,13,9,14,neve,16,8)
    ball(x,y,32,10,7,10,po,16,8)
    ring(x,y,23,8.35,1.75,vinho,15)
    box(76,149,19,3.9,2.34,12,carmim,-.2)
    for d in (-1,1):
        ponto((x+d*3.2,y+5.7,35),1.17,breu)
        beam((x+d*8,y,14),(x+d*14,y,21),.94,tabaco)
        ball(x+d*14,y,21,3,1.7,3.9,carmim,10,6)
    beam((x,y+6,32),(x+6,y+11,32),2.13,0xff7b2a,8,.13)
    for z in (9,15,20):ponto((x,y+8,z),1.56,tinta)
    for i in range(5):ponto((x+(i-2)*1.9,y+6.3,28+.31*(i-2)**2),.62,tinta)
    cylinder(x,y,39,9,3,marinho,19)
    cylinder(x,y,42,8,8,0x216285,21,5)
    ponto((x,y,51),2.11,neve)


def luminaria():
    # Mesinha baixa. O aro preserva a área livre para caminhar entre os bancos.
    x,y=196,136
    for a,b in [(146,158),(185,98)]:
        shadow(a,b,.13,23,11,.31)
        elipse(a,b,.31,21,13,marinho)
        elipse(a,b,.39,19,11,0x2f7998)
        elipse(a,b,.45,17,9,0x38a8ad)
        elipse(a,b,.51,14,6,0x78d9cc,.12)
        estrela(a,b,.64,5,ouro)
    for j in range(4):
        elipse(x,y,.33+j*.21,50-j*3,32-j*2,[frio,neve,glaciar,0x6aa6be][j])
    for d in (-1,1):
        for e in (-1,1):
            cylinder(x+17*d,y+9*e,1,2.8,12,tabaco,9)
    p=lambda a,b,z:(x+a-.55*b,y+.61*b+.32*a,z)
    casco(p,-20,-19,40,38,9,4,frio)
    metal(p,-20,-19,40,38,13,gelo)
    placa(p,-15,-14,30,28,glaciar,14)
    elipse(x,y,15,11,6,cromo)
    cylinder(x,y,15,7,3,ouro,16,4)
    cylinder(x,y,18,2.1,12,tabaco,12)
    cylinder(x,y,29,12,14,0x45e6ad,16,6)
    for z,r,c in [(29,12,ouro),(31,11,0xbdf66e),(43,6,menta)]:ring(x,y,z,r,.82,c)
    ponto((x,y,44),2,ouro)
    for j in range(7):
        t=j*pi/7
        estrela(x+cos(t)*10.7,y+sin(t)*6.33,34,1.47,po)


def casa():
    abrigo()
    estante()
    boneco()
    luminaria()
    salvar('gelo18',384,256)


if __name__=='__main__':
    casa()

