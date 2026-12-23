"""STIC02, Bifurcação do Pântano. Gerar com python -B pc/pantano2.py."""
from pantano1 import (inicio_mapa,brejo,plugue,folha,taboa,ondas,cabo,
                      monte,maquina,cobre,cedro,acoite,perola)
from mata4a import (u,pick,mix,p,entre,quintal,grass,flowers,aco,estanho,ferro,
                    escuro,ouro,bronze,aceso,mel,menta,porca,pedra,salvar,box,
                    tri,quad,beam,ring,cylinder,shadow,ball,tint)
from sucata1 import grade,roda
from antigo0 import argila,sedimentos,tronco,samambaia
from arvores import _tuft


def cabine():
    # A frente do banheiro termina antes da primeira linha de células 120.
    # A própria soleira dá continuidade à plataforma, nivelada com o chão.
    x,y=304,93
    def v(a,b,h):return x+a+b*.11,y+b-.08*a,h
    def t(a,b,h,w,d,g,c):box(*v(a,b,h),w,d,g,c,-.13)
    shadow(307,102,.4,61,35,.44)
    for i in range(10):
        a=(i-4.5)*8.4
        t(a,0,3,8.2,48,6,acoite if i%2 else 0x446776)
        for b in [-18,18]:cylinder(*v(a,b,6.1),1,.42,estanho,7)
    t(0,-21,62,75,7,119,0x263c49)
    for j in range(-4,5):t(j*8,-16,60,7.83,3,110,tint(0x377267,u(.81,1.06)))
    for d in (-1,1):
        t(37*d,0,57,6,42,113,0x265157)
        t(37*d,21,58,7,7,115,0x50918b)
        for h in (8,29,84,104):
            t(37*d,21,h,9,8,4,ouro)
            porca(*v(37*d,26,h),1.32,mel)
        t(37*d,19,66,2,9,16,menta)
        beam(v(37*d,20,77),v(18*d,20,102),3.72,acoite,8)
        t(23*d,3,7,10,21,2,perola)
        for j in range(5):
            t(23*d,-4+3*j,8.2,6,.87,.3,estanho)
    # Louça, válvula, assento e rolo pendurado na lateral.
    t(-3,-10,49,25,8,22,perola)
    t(-3,-10,60,27,9,3,0xffedcf)
    t(4,-5,54,7,3.46,1.61,aco)
    cylinder(*v(-3,-9,6),4.67,38,estanho,12)
    cylinder(*v(-2,4,7),10,13,perola,19,15)
    cylinder(*v(-2,4,20),13,1.28,0x28435b,19)
    ring(*v(-2,4,21),14,2.51,0xfff9e9,24)
    beam(v(22,8,44),v(36,8,44),.81,aco,8)
    beam(v(24,8,44),v(34,8,44),5,aceso,13)
    t(28,11,39,10,1,9,perola)
    t(0,0,111,88,49,9,ferro)
    for j in range(10):
        t(j*8.8-39.6,0,117,8.4,49,4,tint(0x418480,u(.88,1.16)))
    t(0,25,108,92,5,13,bronze)
    t(0,27,107,70,4,11,acoite)
    for a in (-22,22):t(a,29,107,20,1.6,3,menta)
    for r,b,c in [(10,29,ouro),(8.6,30,escuro),(7,31,0x188f84)]:
        beam(v(0,b,106),v(0,b+1.62,106),r,c,22)
    # Símbolo em relevo visível em baixa resolução.
    ball(*v(0,33,107),3.23,1.12,3.7,aceso,14,7)
    t(0,32,103,7,2,2.5,aceso)
    for i in (0,1):
        a,b,c,d=v(-34,24+i*6,1.4),v(38,24+i*6,1.4),v(38,30+i*6,1.4),v(-34,30+i*6,1.4)
        quad(a,b,c,d,cinza if i else acoite)
    for j in range(9):
        t(j*8-28,31,2,6.26,2,1.03,mel if j%2 else ferro)


cinza=0x91a0a6


def margem():
    def cor(x,y):
        a=min(abs(x-42-1.07*y),abs(x-497+.55*y))
        return mix(argila(x,y),quintal(x,y),min(.79,max(0,a-43)/93))
    perfil=[(-24,284),(49,321),(115,303),(94,276),(140,256),(228,251),(235,216),
            (304,222),(352,199),(403,220),(476,205),(514,216),(520,252),(548,268),
            (554,298),(609,315),(681,367)]
    sedimentos([(-24,-24)]+perfil+[(681,-24)],cor)
    for a,b in zip(perfil,perfil[1:]):
        for z,h,c in ((.04,-2,0xc19550),(-2,-6.7,0x81503b)):
            quad((*a,z),(*b,z),(*b,h),(*a,h),c)
        for j in range(11):
            x,y=entre(a,b,u(.02,.92))
            r=u(.6,3.6)
            pedra(x,y,-.6,r,r*.64,r*.8,tint(cor(x,y),u(.6,1.17)))
            if x<114 or x>489 or (236<x<316):
                grass(x,y-1,u(.69,1.36),.97)
            if u(0,1)<.31:
                folha(x+u(-9,9),y+u(6,17),u(1.6,5.9),-1.6)
    # Chapas de passagem, parcialmente cobertas por areia.
    def pavimento(x,y,w,h,t,z):
        def q(a,b,l=0):
            return x+a*w-.16*b*h,y+b*h+a*t,z+l
        quad(q(0,0),q(1,0),q(1,1),q(0,1),aco)
        for i in range(4):
            for j in range(2):
                a,b=.25*i,.5*j
                c=pick([0x697a7c,0x8e9179,0x697777,0x84947e])
                quad(q(a+.004,b+.004,.08),q(a+.246,b+.004,.08),q(a+.246,b+.496,.08),q(a+.004,b+.496,.08),c)
                tri(q(a+.21,b+.02,.13),q(a+.03,b+.41,.13),q(a+.03,b+.05,.13),tint(c,1.06))
                cylinder(*q(a+.051,b+.05,.28),1.2,.35,bronze,7)
        for j in range(24):
            a,b=u(.05,.92),u(0,.97)
            tri(q(a,b,.25),q(a+.04,b,.25),q(a,b+.09,.25),pick([0x716042,0xa89360]))
    pavimento(393,144,70,36,-3,.5)
    pavimento(386,179,70,42,-5,.68)
    for x,y,s in [(105,32,1.27),(173,75,.87),(194,105,.85),(233,133,.88),
                  (227,111,1),(257,165,.72),(26,310,.61),(245,182,.49)]:
        taboa(x,y,s)
        for _ in range(5):
            taboa(x+u(-7,23),y+u(-25,2),s*.73)
    for i in range(73):
        x,y=u(91,234),u(17,136)
        if x<92+1.08*y:continue
        grass(x,y,1.41,u(.78,1.18))
        if i%2==0:flowers(x-1,y,1.53,0xffc779)


def figueira():
    # Figueira com longas raízes aéreas, cogumelos ocres nas costelas e
    # flores pequenas entre as folhas. O trilho 112 passa à esquerda.
    for x,y,r,h,t in [(634,93,39,566,9),(655,246,55,817,36),(687,278,39,725,12)]:
        tronco(x,y,r,h,0,t)
    for j in range(16):
        x=639+u(-28,39)
        y=u(71,234)
        r=u(6,16)
        b=(x-u(8,36),y+u(11,22),u(24,64))
        c=(max(562,b[0]-u(9,23)),b[1]+u(17,33),u(3,17))
        d=(max(561,c[0]-u(4,27)),c[1]+u(6,25),-6)
        co=pick((0x745742,0x815c46,0x5b4341,0x84654b))
        beam((x,y,193),b,r,co,10,r*1.49)
        beam(b,c,r*1.48,co,10,r*.94)
        beam(c,d,r,co,10,r*.35)
        ball(*b,r*1.46,r*.93,r*1.43,co,12,7)
        for k in range(6):
            t=u(.25,.98)
            q=entre((x,y,193),b,t)
            q=(q[0]-r*.73,q[1]+r*.58,q[2])
            w=u(2,8)
            ball(*q,w,w*.56,w*.43,pick([0xff9141,0xa86443,0xf0bb5c]),10,5)
    for x,y,s in [(619,223,.92),(575,262,.72),(643,297,.9),(609,342,.72),
                  (559,176,.72),(605,132,.79),(615,53,1.47),(663,115,.62)]:
        samambaia(x,y,1.21*s)
        taboa(x,y+5,s)
    for x,y,z,r in [(623,162,83,28),(660,204,104,47),(596,79,88,30)]:
        _tuft(x,y,z,r,r*.53,r*.62,0xc27436,.92,True)
    for _ in range(27):
        x,y=u(582,646),u(265,336)
        folha(x,y,u(2,7),-1.4)
    # Barril que aparece entre as raízes.
    for i in range(2):
        x,y=532+i*20,212+i*42
        cylinder(x,y,-7,16,30,cedro,18)
        cylinder(x,y,23,16,2,cobre,18)
        for z in (1,17,24):ring(x,y,z,16,1.36,ouro,18)
        cylinder(x,y,25,12,1,0x2f433b,19)
        ondas(x,y+4,-1.44,18)


def recifes():
    # A sucata invade a água a oeste. Caixotes, velhas rodas e uma porta
    # de grade atravessam o canto da tela em diagonal.
    # O Gekomon do evento 12 entra em (103,571). Deixar a fiação na
    # beira da pilha, fora da passada da perna esquerda do figurante.
    for x,y,s in [(-27,436,.73),(-16,518,.76),(12,623,.8),(43,716,1.02),(82,802,.88)]:
        monte(x,y,s,16)
    for x,y,z,r in [(19,421,71,31),(44,555,65,26),(71,651,54,31)]:
        roda(x,y,z,r,bronze)
    maquina(14,384,41,65,77,0x754139)
    maquina(46,612,33,72,74,0x31505f,False)
    grade(p(24,755,91),p(72,691,99),p(109,705,91),p(66,780,72),5,9,estanho)
    cabo([(22,470,28),(42,524,12),(72,571,29),(122,642,35)],4.1,bronze)
    for x,y,s in [(19,234,.91),(31,283,.73),(23,322,1.23),(21,375,.91),(41,492,.6),(79,641,.73)]:
        taboa(x,y,s*1.37)
        samambaia(x,y+8,s*1.44)
    for x,y in [(185,397),(235,348),(139,461),(677,526),(571,565),(548,605)]:
        for j in range(2):taboa(x+j*21,y-j*14,.81,False)
    for x,y,r in [(291,228,12),(329,215,7),(312,243,9),(609,303,11),(588,327,8),(83,311,6)]:
        folha(x,y,r,-1.56,r==11)
    # Um dos pinos coincide com a borda do traçado. Fica mergulhado
    # na lâmina de água e a abraçadeira repousa no núcleo intransponível.
    plugue(523,408,.96,1.33)
    for j in range(6):
        x,y=537+u(15,66),391+u(-10,10)
        folha(x,y+34,u(3,11),-1.27)


def bifurcacao():
    inicio_mapa(139)
    brejo(640,768,[(331,229,214),(376,649,236),(189,404,128)])
    margem()
    cabine()
    figueira()
    recifes()
    # Galhos e flores de sombra nas margens. A água central segue livre.
    for x,y,s in [(25,255,.87),(32,321,.8),(194,44,.9),(229,102,.74),
                  (592,227,.92),(625,315,.84),(128,20,.53),(584,96,.76)]:
        samambaia(x,y,s*1.28)
        for j in range(10):
            flowers(x+u(-9,9),y+u(-5,7),u(.81,1.57),pick((aceso,0xffca57,0xff8b70)),.33)
    for x,y,r in [(294,231,5),(575,612,7),(547,632,4),(589,601,6),(466,481,6),
                  (455,496,8),(637,383,5),(141,648,8),(125,663,4),(105,602,8)]:
        folha(x,y,r,-1)
        ondas(x,y,-2.1,r*1.6,0x88b093)
    salvar('pantano2',640,768)


if __name__=='__main__':
    bifurcacao()
