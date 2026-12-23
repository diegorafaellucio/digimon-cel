"""YAKA16 · Oficina do porão. Rodar com python -B pc/mansao16.py."""
from mansao13 import *


def encanamento():
    tubo(151,388,0,8,196,grafite)
    for h in (8,74,159,188):
        flange((151,388,h),(151,388,h+6),8,ferro)
    a=[(151,388,122),(165,388,122),(169,388,133),(185,388,137),(196,388,132),
       (202,388,124),(202,388,78),(211,388,67),(254,388,67),(265,388,78),(265,388,122),
       (274,388,136),(297,388,136),(305,388,147),(305,388,162)]
    cabo(a,4.1,grafite)
    for x,y,h in [a[5],a[9],a[10],(202,388,98),(305,388,151)]:
        cylinder(x,y,h-4,6,9,ferro,12)
        cylinder(x,y,h-3,6.4,2,bronze,12)
    # Válvula circular de volante vermelho, haste e cubo de bronze.
    c=(230,395,67)
    ponto((230,388,67),10,ferro)
    beam((230,388,67),c,3,bronze)
    for i in range(16):
        def p(j):return (230+10*cos(j*tau/16),396,67+10*sin(j*tau/16))
        beam(p(i),p(i+1),1.5,veludo)
        if i%4==0:beam(c,p(i),1.13,cobre)
    ponto(c,3.4,mel)
    p,w=face((279,387),(326,387))
    casco(p,0,157,w,53,-5,6,ferro)
    metal(p,0,158,w,51,1,grafite,4)
    metal(p,5,163,w-10,41,3,0x738372,1.5)
    for j in range(5):placa(p,11,194-j*3,22,1.4,tinta,4)
    for k,c in enumerate((mel,fogo,verde)):ponto(p(15+8*k,172,4),2.2,c)


def escada():
    # O ponto de transferência 111 na base é livre até x=301.
    for j in range(21):
        x=315+8.5*j;y=399-j*.35;z=6.6*j
        h=z+2.4
        if j>15:h+=17*(j-15)
        box(x,y,h-4,8.6,23,8,nogueira,.04)
        box(x-1,y,h,11,24,2.8,carvalho,.04)
        box(x-6,y,h+1,1.1,24,1,ocre,.04)
        if j in (1,5,10,15,20):
            cylinder(x,y-10,h,1.52,35,carvalho,9)
            ponto((x,y-10,h+35),2.2,bronze)
    for y in (390,407):
        beam((316,y,0),(448,y-5,99),6.2,nogueira,4)
        beam((448,y-5,99),(489,y-7,223),7,carvalho,4)
    cabo([(323,389,44),(442,384,137),(485,382,254)],2.9,ocre)
    beam((447,384,100),(503,382,311),8,carvalho,5)


def bancada():
    p=plano((322,424),(365,419),(387,454),(342,460),40,60)
    for x in (1,39):
        for i in (3,57):
            beam(p(x,i,0),p(x,i,45),2.2,nogueira,6)
            beam(p(x,2,8),p(x,58,8),2.2,nogueira,5)
    for i,c in enumerate([carvalho,0xad563a,carvalho]):
        placa(p,0,i*20,40,19.95,c,45)
    for j in [0,60]:beam(p(0,j,45),p(40,j,45),3,bronze,5)
    for j in [0,40]:beam(p(j,0,45),p(j,60,45),2.4,nogueira)
    # Torno de ferro e parafuso de bancada.
    a,b=p(22,22,56),p(22,47,56)
    for r in (21,42):
        x,y,z=p(22,r,45)
        box(x,y,49,15,8,7,grafite,.81)
        box(x,y,59,11,5,16,ferro,.81)
        box(x,y,67,14,6,3,zinco,.81)
    beam(a,b,4.1,grafite,14)
    beam(b,p(22,59,56),1.3,zinco)
    beam(p(16,57,56),p(28,57,56),1.2,nogueira)
    beam(p(4,12,48),p(6,40,48),1.3,bronze)
    beam(p(0,13,48),p(10,13,48),3,ferro)
    # Chave caída e tampão da caldeira.
    beam((350,472,4),(374,495,4),3.87,grafite)
    for a in ((350,472,6),(363,484,6)):ponto(a,6,ferro)


def porao():
    vazio(640,640)
    piso((46,520),(140,378),(522,378),(518,520),11,lambda x,y:1.09-.002*abs(x-270))
    parede((49,515),(142,380),481,0xdabd8a,0,False,[(93,61,124,True)],321)
    parede((142,380),(517,380),321,0xb5aa81)
    parede((517,380),(601,515),321,0xb7a076,0,False,(),475)
    for k in (0,1,2):
        y=404+k*10
        beam((474,y,120-k*13),(535,y,124-k*13),9,grafite,13)
        flange((484,y,121-k*13),(490,y,121-k*13),9,ferro)
        ponto((474,y,120-k*13),11,ferro)
    # Muro em primeiro plano só fora da área de jogo.
    p,w=face((487,514),(600,514))
    casco(p,0,0,w,452,-98,98,0x524047)
    metal(p,0,1,w,451,0,0x504147,5)
    encanamento()
    escada()
    bancada()
    box(410,436,26,69,38,52,nogueira)
    p,w=face((375,456),(444,456))
    painel(p,0,0,w,52,carvalho)
    barril(415,436,24,55,52)
    barril(417,488,27,59)
    salvar('mansao16',640,640)


if __name__=='__main__':
    porao()
