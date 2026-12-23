"""SAIB02 · Galeria das máquinas. Rodar com python -B pc/lab2.py."""
from lab1 import *


def pisos():
    # Recortes da passarela seguindo as bordas da grade de circulação.
    a,b,e,f,g,h=(40,125),(710,133),(548,644),(34,724),(38,365),(246,348)
    p=plano(a,b,(676,260),(51,289),700,200)
    pavimento(p,7,2,lambda x,y:1.12-.00075*abs(x-350),0x919599)
    p=plano((450,267),(676,258),(638,267),(449,287),2,1)
    placa(p,0,0,2,1,grafite,-2.6)
    for k in [0,1]:chapa(p,k+.018,.07,.96,.86,lata,-1.84,.09)
    # A dobra dianteira é decomposta em ambos os lados do vértice da curva.
    p=plano((51,289),(451,270),(451,333),g,400,100)
    pavimento(p,4,1,lambda x,y:.97+.21*sin(x*.012),0x919697)
    p=plano(h,(451,333),(524,512),(256,543),300,200)
    pavimento(p,3,2,lambda x,y:.8+.3*cos(y*.014),0x898883)
    p=plano((37,568),(520,512),e,f,500,200)
    pavimento(p,5,2,lambda x,y:1.15-.0016*abs(x-350),0x85848a)
    # Duas linhas de orientação e dois círculos de acesso.
    for a,b,c,d in [(g,(442,335),(445,343),(36,375)),
                     ((123,557),(531,508),(534,518),(122,569)),
                     ((24,727),(546,643),(550,659),(8,749))]:
        q=plano(a,b,c,d)
        for k,w,r in [(0,1,ferro),(.06,.79,zinco),(.19,.31,cromo)]:
            placa(q,0,k,1,w,r,1.3+k)
    for x,y in [(250,354),(268,572)]:
        ring(x,y,1.56,13,2.3,ferro,20)
        ring(x,y,2.6,13,1.04,gelo,20)
        for i in range(4):
            a=i*tau/4
            ponto((x+12.85*cos(a),y+7.7*sin(a),3.14),1.17,ouro)
    for x,y in [(103,239),(89,224),(524,209),(105,605)]:
        cylinder(x,y,.43,10,1.35,aco,12)
        ring(x,y,1.84,9,.73,grafite,12)
    for k in range(3):
        x=154+k*8
        beam((x,273,1.32),(x+14,268,1.32),.87,cromo,5)


def revestir(p,w,h,c,n):
    placa(p,0,0,w,h,tinta,-3)
    for j in range(n):
        a=w/n
        for k in range(3):
            chapa(p,1+j*a,1+k*h/3,a-2,h/3-1,tint(c,u(.86,1.12)),0,5)
            for v in [6,a-7]:ponto(p(j*a+v,5+k*h/3,.7),1.24,tinta)
        casco(p,j*a,1,a,10,-.2,4,grafite)
        placa(p,j*a,9,a,1.3,zinco,4.15)


def portao(p,x,w,h,alerta):
    casco(p,x-9,1,w+18,h+8,1,5,ferro)
    for r,c in [(0,zinco),(2,ferro),(5,tinta),(9,preto)]:
        chapa(p,x+r-3,0,w+6-2*r,h+1-r,c,7+r*.16,6)
    for k in (x-9,x+w-1):
        metal(p,k,0,11,h+9,9,grafite,2.2)
        if alerta:
            placa(p,k,2,11,h+4,tinta,10.08)
            for j in range(6):
                a=j*16+1
                quad(p(k,a,11),p(k+11,a+8,11),p(k+11,a+16,11),p(k,a+8,11),mel)
        else:
            placa(p,k+4,6,2,h-12,aco,10.21)
            for j in range(5):casco(p,k+1,8+16*j,9,4,9,4,zinco)
    casco(p,x-11,h,w+23,14,2,11,grafite)
    if alerta:faixa(p,x-8,h+1,w+12,12,14)
    metal(p,x+w*.5-16,h+12,32,8,11,tinta,2)
    placa(p,x+w*.5-12,h+14,24,3.8,fogo if alerta else menta,12.4)


def fundos():
    p,w=face((15,118),(657,141),-.053)
    revestir(p,w,291,grafite,12)
    portao(p,106,81,84,False)
    portao(p,416,79,98,True)
    focos(p,49,59,30,104,5)
    # Bloco das válvulas. Os dois cilindros são altos e seguem fora da tela.
    p,w=face((229,177),(410,177))
    casco(p,0,0,w,257,-66,64,ferro)
    revestir(p,w,257,aco,4)
    for x,y,r in [(307,187,31),(375,183,30)]:
        shadow(x,y,.92,r*1.4,r*.73,.46)
        tubo(x,y,0,r,298,0x667482)
        for z in [3,14,82,166,232]:
            flange((x,y,z),(x,y,z+8),r,ferro)
            if z>14:ring(x,y,z-2,r,.9,zinco,28)
        for i in range(9):
            t=i*pi/9
            a=x+cos(t)*r;b=y+sin(t)*r*.6
            for z in [27,98,184]:beam((a,b,z),(a,b,z+51),1,grafite,6)
        p,w=face((x-15,y+20),(x+15,y+20))
        metal(p,0,22,30,17,0,ferro,1.7)
        grelha(p,12,25,15,12,4)
        for k in range(3):ponto(p(6,25+k*4,2),1.52,[mel,rubi,menta][k])
    duto((248,179,8),(248,176,258),13,grafite,6)
    duto((269,179,8),(269,176,258),6,bronze,6)
    p,w=face((642,138),(660,290))
    revestir(p,w,240,0x505166,5)
    # Reverso da parede esquerda com luminárias de emergência brancas.
    p,w=face((11,750),(39,120),-.18)
    revestir(p,w,275,0x435268,13)
    for k in (73,815):
        focos(p,k,33,32,197,23)
    tubo(44,153,0,18,256,zinco)
    for i in range(10):ring(44,153,16+25*i,17,2.1,grafite,13)


def passarela():
    # Plataforma suspensa. A grade perfurada expõe a tubulação inferior.
    p=plano((31,370),(243,352),(260,537),(32,565),219,232)
    placa(p,0,0,219,232,0x090f20,-39)
    for i in range(11):
        a,b=p(13+18*i,5,-31),p(13+18*i,230,-31)
        duto(a,b,6,ferro,5)
    for k in [0,185]:
        casco_lateral=plano(p(k,0,0)[:2],p(k+34,0,0)[:2],p(k+34,232,0)[:2],p(k,232,0)[:2],34,232)
        placa(casco_lateral,0,0,34,232,ferro,1.26)
        for i in range(4):
            chapa(casco_lateral,0,58*i,34,57,lata,2,3)
    for k in range(22):
        beam(p(33+k*7,62,-8),p(33+k*7,187,-8),.84,0x705354,4)
    for i in range(20):
        beam(p(31,63+i*6,-9),p(185,63+i*6,-9),1.03,0xb5623c,4)
    for j in (65,181):
        beam(p(26,j,-2),p(187,j,-2),4.2,cobre,6)
    for i,k in enumerate([12,207]):
        x,y,z=p(190,k,1)
        tubo(x,y,z,19,22,aco)
        cylinder(x,y,z+22,20,3,cromo,10,17)
        ring(x,y,z+12,19,.91,zinco,16)
        beam(p(0,k,1),p(198,k,1),10,grafite,5)
        beam(p(0,k,6),p(198,k,6),7,zinco,5)
    # Estrutura tubular vermelha suspensa sobre o fosso.
    for y in [433,516]:
        for v in (0,47):
            beam((39+v,y,-16),(-64+v,y,310),4,rubi,6)
        for j in range(4):
            a=38-28*j
            beam((a+47,y,j*88),(a-28,y,j*88+89),3,veludo,6)
            beam((a,y,j*88),(a+47,y,j*88),4,rubi,6)
    for z in range(0,300,45):
        x=87-z*.311
        beam((x,434,z),(x,517,z),3,veludo,6)


def divisoria():
    # Parede direita com condutas e dois seccionadores na base.
    p,w=face((490,389),(578,643),.21)
    revestir(p,w,116,0x637081,8)
    for i in range(10):
        d=w/10
        casco(p,d*i,107,d,12,-64,66,ferro)
        casco(p,d*i+1,112,d-2,9,-61,62,cromo)
        for k in [10,40]:
            placa(p,d*i+k,121.1,1.2,.43,ferro,-42)
            a,b=p(d*i+k,122,-5),p(d*i+k,122,-55)
            beam(a,b,.84,zinco,4)
        for j in [18,62]:
            chapa(p,d*i+2,j,d-4,38,aco,4,3)
            if not i%3:grelha(p,d*i+8,j+6,d-15,25,6)
    for x in (0,w-41):
        casco(p,x,0,48,120,-94,111,grafite)
        metal(p,x,1,48,119,18,zinco,6.6)
        casco(p,x-1,119,50,3,-95,117,cromo)
        placa(p,x+4,85,42,4,ferro,21)
        for j in range(4):placa(p,x+5+j*9,89,5,4,mel,21)
    for z in [28,53]:
        a=p(107,z,7);b=p(107,z+7,30)
        beam(a,b,7.1,grafite,11,5)
        beam(b,p(129,z-3,36),2.1,cromo,7)
    for k in (0,1):
        duto(p(132,27+k*18,12),p(w-44,27+k*18,12),5,zinco,7)
    # Cintas de ancoragem da parede e caixa de contato. A borda da base
    # acompanha o corredor em vez de cobrir a passagem transversal.
    for j in (1,3,4,6,8):
        k=j*w/10
        casco(p,k,2,9,104,2,8,ferro)
        metal(p,k+1,3,7,102,10,lata,1.5)
        for y in (7,54,100):ponto(p(k+5,y,12),1.92,zinco)
    q=plano((423,272),(532,258),(598,636),(509,655),2,8)
    placa(q,0,0,2,8,sombra_azul,-4)
    for j in range(8):
        for i in range(2):
            chapa(q,i,j,.98,.98,grafite,-3.79,.14)
    duto((462,281,-11),(508,398,-7),8,ferro,5)
    duto((474,286,-7),(532,398,-6),7,grafite,6)
    duto((450,288,-8),(473,391,-5),5,cobre,6)
    casco(p,211,58,64,42,6,14,ferro)
    def painel(k,h,r):return p(k,h,21+r)
    mostrador(painel,215,62,34,31,menta)
    teclas(painel,253,62,4,3,4)
    chave(painel,262,85,4)


def maquinas():
    vazio(640,768)
    pisos()
    fundos()
    passarela()
    divisoria()
    salvar('lab2',640,768)


if __name__=='__main__':
    maquinas()
