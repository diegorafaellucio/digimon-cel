"""Portão da fortaleza, GCAN05 (40). python -B pc/canion5.py."""
from canion2 import *

w,h=896,640
norte=[(-24,562),(70,519),(122,431),(173,400),(234,382),(301,327),
       (326,292),(369,290),(421,319),(562,300),(629,318),(702,339),
       (745,330),(805,291),(918,245)]
sul=[(22,559),(74,615),(154,630),(267,617),(351,606),(371,591),(375,522),
     (443,535),(520,521),(602,527),(658,563),(721,536),(765,517),(796,456),
     (821,434),(833,404),(930,389)]
alaranjado=0xc95b22
cobre=0x984b28


def terreno():
    fundo(w,h)
    fundo_forte=[(-21,568),(82,492),(117,384),(142,146),(216,95),(449,102),
                 (523,214),(567,268),(627,317),*norte[10:]]
    borda(fundo_forte,620,0x9a4732,True)
    chao(fundo_forte+list(reversed(sul)),0xe4a863,27)
    borda(sul,340,0xc36b37)
    for j in range(3):
        for x in [2,24,48,62,544,584,619,667,706,762,801,850,901]:
            y=curva(fundo_forte,x)-68-39*j
            pedra(x+u(-18,9),y,0,72,44,264+j*117,pick(rochas))
    for _ in range(167):
        x=pick([u(-11,141),u(579,797)])
        y=curva(norte,x)-19+u(-15,14)
        s=u(1.84,12)
        pedra(x,y,0,s*1.29,s*.83,s*.92,pick(rochas))
    for x,y in [(124,504),(225,415),(599,325),(745,345),(703,350),(478,499),(276,567)]:
        for _ in range(17):
            grass(x+u(-14,15),y+u(-5,6),u(.55,.95),u(.72,1.1),.33)


def poste(x,y,z,w,h,n):
    for i in (-1,1):
        box(x+i*w*.5,y,z+h*.5,5,10,h,cobre)
        box(x+i*w*.5-2,y+5,z+h*.5,2.39,3,h,alaranjado)
    for i in range(n):
        s=h/n
        box(x,y,z+i*s,w+7,11,3.8,cobre)
        beam((x-w*.49,y+3,z+i*s),(x+w*.49,y+3,z+(i+1)*s),4.24,alaranjado,5)
        beam((x+w*.49,y,z+i*s),(x-w*.49,y,z+(i+1)*s),3.42,cobre,5)
        for a in [-1,1]:porca(x+a*w*.49,y+7,z+i*s,1.8)


def placa():
    # Letras recortadas em chapa, na cinta superior que cobre o portão.
    glifos=([[(1,2),(4,0),(12,0),(16,4),(16,22),(13,26),(5,26),(1,21),(1,2)]],
             [[(14,22),(12,26),(4,26),(0,21),(0,4),(4,0),(15,0),(15,11),(8,11)]],
             [[(0,0),(0,26),(11,26),(15,22),(15,16),(11,12),(0,12)],[(7,12),(17,0)]],
             [[(15,26),(0,26),(0,0),(15,0)],[(0,13),(11,13)]])
    def v(x,y,d=0):return 296+x,294-.19*x+d,94+y
    quad(v(-10,-9),v(104,-9),v(104,36),v(-10,36),escuro)
    for k in (-7,34):beam(v(-8,k,1),v(102,k,1),1.92,aco)
    for i,letra in enumerate(glifos):
        for pontos in letra:
            for a,b in zip(pontos,pontos[1:]):
                beam(v(a[0]+25*i,a[1],4),v(b[0]+25*i,b[1],4),3.44,0xe35123,8)
                beam(v(a[0]+25*i,a[1]+1,5.8),v(b[0]+25*i,b[1]+1,5.8),1.09,mel,6)
    for i in [-5,98]:
        for j in [-3,30]:porca(*v(i,j,2),2.14)


def entrada():
    box(347,238,206,261,32,415,0x56342d)
    box(184,209,193,87,52,400,0x52312d)
    for j in range(7):box(183,236,99+j*34,77,9,17,aco)
    for i in range(39):
        box(223+i*6.55,256,186,5,4,395,tint(0x643c2d,u(.8,1.07)))
    # A porta aberta se prolonga até o limiar 51. O guarda fica à frente.
    box(349,283,46,83,9,92,0x101522)
    for i in range(4):
        box(347,291-i*1.6,4+8*i,76-3*i,6,5,tint(aco,1-.13*i))
    for i in range(9):
        x=311+9*i
        tri((x,291,66),(x+8,291,66),(x+4,292,51),ouro)
        tri((x+4,292,51),(x+8,291,66),(x+10,290,63),bronze)
    for z in [45,75,140,244,316]:
        box(349,284,z,212,10,6,ferro,-.2)
    for x in (258,410):poste(x,267,0,28,301,9)
    for x in (145,487):poste(x,179,0,34,285,8)
    # Malha do mezanino, telha, cobertura ondulada e espigões do telhado.
    for x in range(279,395,5):box(x,268,175,1.4,5,54,escuro)
    for z in range(155,207,9):box(337,268,z,122,2,2,ferro)
    for x in range(220,444,5):
        beam((x,272,246+.13*(x-220)),(x,176,278+.13*(x-220)),4.22,pick([aco,ferro,0x647080]),5)
    box(331,273,256,230,15,16,aco,-.15)
    for i in range(9):
        x=269+i*15
        cylinder(x,275-.09*(x-269),264,6,24,ferro,9,.19)
    for j in range(5):
        box(340,261,208+j*8,139,5,6,0x623628,.11*j)
    for x,y in [(401,313),(426,291),(427,319)]:
        z=210
        if y<300:z+=5
        beam((x,y-34,z),(x,y,z),12.72,ferro,14)
        ball(x,y+2,z,8.59,5.88,10.18,aceso,16,8)
        for t in (-1,0,1):box(x+t*5,y+8,z,.79,1,18,ferro)
    for x,y in [(156,252),(178,276),(482,288)]:
        a=1 if x<250 else -1
        beam((x,y,0),(x,y,188),8.19,bronze)
        beam((x,y,189),(x+a*118,y-11,198),8.63,bronze)
        ball(x,y,188,9,5.41,9,cobre)
    for x in range(147,551,9):
        if 304<=x<=390:continue
        box(x,286+(382-x)*.13,47,8.7,4,u(86,142),pick([aco,ferro,0x644438]))
    placa()


def palicada():
    for i,x in enumerate([141,158,177,196,217,235,255,276,297,402,422,445,467,491,514,538,562,586,607]):
        y=317+max(0,300-x)*.45 if x<=300 else 307-(x-400)*.065
        r=u(10,13)
        h=u(68,102)
        c=pick([0x384558,0x4a4650,0x434354,0x48515b])
        cylinder(x,y,0,r,h,c,12)
        cylinder(x,y,h,r,27,tint(c,1.17),12,.51)
        ring(x,y,h,r,.95,ouro,12)
        ring(x,y,h*.68,r,.76,ferro,12)
        for j in range(4):
            box(x+j*5-8,y+7,11,4.68,6,u(28,53),pick([aco,0x474253,0x634a41]))
        shadow(x,y,.29,r*1.76,r*.86,.55)


def helice():
    # O eixo da hélice da guarda segue o declive à esquerda da entrada.
    x,y=231,394
    box(x,y,2,49,26,3,bronze,.21)
    for s in (-1,1):
        for k in (-1,1):
            beam((x+16*s,y+9*k,3),(x+3*s,y+3*k,113),2.5,alaranjado)
    for i in range(6):
        r=16-2*i
        beam((x-r,y+6,i*17+7),(x+r-2,y+5,i*17+24),1.23,cobre)
    a=(x,y+3,118)
    beam((x-9,y-6,118),a,11,ferro,12)
    ball(*a,7,5,8,ouro)
    for i in range(3):
        q=tau*i/3+.64
        def ponta(r,t):return x+cos(q+t)*r,y+8,118+sin(q+t)*r
        quad(ponta(5,-.11),ponta(5,.11),ponta(43,.09),ponta(44,-.18),estanho)
        tri(ponta(30,-.19),ponta(43,.09),ponta(44,-.18),ouro)


if __name__=="__main__":
    inicio(5)
    terreno()
    entrada()
    palicada()
    helice()
    salvar("canion5",w,h)

