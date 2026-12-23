"""ROOM05B • área 215, restaurante com Giromon.

O fundo do disco é igual ao da ROOM05A, mas o mapa abre as três
fileiras junto à parede esquerda. A mesa vira um aparador estreito
e um móvel musical marca a nova ala. O NPC 161 é desenhado pelo jogo.
"""
from interior05a import *


def movel():
    # Caixa de música dos anos 50, arco em baquelite e grelha dourada.
    # Apenas decoração do canto de Giromon, sem gatilho próprio.
    def p(x,z,t=0):
        return piso(36.87+.14*t,66.52-.098*x,z)

    def arco(r,t):
        return [p(r*cos(tau*i/48),39+r*sin(tau*i/48),t)for i in range(25)]

    placa_piso(34.72,64.69,2.26,3.66,.1,2.67,cafe)
    placa_piso(34.81,64.81,2.03,3.41,2.61,36.48,verniz)
    for k in range(24):
        a,b=arco(17,-14.7)[k:k+2]
        c,d=arco(17,0)[k:k+2]
        quad(a,b,d,c,tint(verniz,.83+.24*sin(pi*k/24)))
    for k,(r,c)in enumerate(((17.07,soja),(16.6,cobre),(16.1,tomate),
                              (14.44,ouro),(13.7,luz),(12.43,creme),(11.46,cafe),(10.43,azul))):
        t=.21*k
        placa(p,-r,2.74,2*r,36.43,t,c)
        pts=arco(r,t)
        for a,b in zip(pts,pts[1:]):
            tri(p(0,39,t),a,b,c)
    # Cúpula de vidro verde, disco e etiqueta bicolor.
    for k,(r,c)in enumerate(((9.82,ceano),(8.34,menta),(7.63,preto),
                              (6.92,ferro),(6.46,noite),(3.47,vermelhao),(1.31,luz))):
        roda(p,0,40,r,r,1.71+.124*k,c,24)
    percurso(p,[(7,44),(4.38,44),(1.37,39.7)],.69,prata,2.68)
    for a in (-1,1):
        for z,h,c in ((6,19,ceano),(9,13,0xaeffd5),(12,6.3,branco)):
            placa(p,12.91*a-.84,z,1.68,h,1.68,c)
        for z in (5,24.6,32,36):
            placa(p,13.45*a-3.51,z,7.02,1.77,1.92,ouro)
        for z in (27.8,30.6):roda(p,13*a,z,1.17,1.1,2.12,ceano,10)
    # Losangos de latão sobre feltro, obtidos por segmentos recortados.
    placa(p,-9.77,5.61,19.54,19.26,2.11,soja)
    for k in range(-4,5):
        for s in (-1,1):
            a=max(-9,-9-k*4.5)
            b=min(9,9-k*4.5)
            if b-a>0:
                percurso(p,[(a*s,15.41+a+4.5*k),(b*s,15.41+b+4.5*k)],.38,bambu,2.53,5)
    for r,c,d in ((4.97,ouro,2.86),(4.11,tomate,3.12),(2.6,creme,3.51)):
        roda(p,0,15.41,r,r,d,c)
    for k,(x,w,h,c) in enumerate(((-10.91,21.82,7.36,ouro),
                                   (-10.21,20.42,6.27,aco),(-9.73,19.46,5.47,creme))):
        placa(p,x,29.73-h/2,w,h,2.98+.17*k,c)
    for j in range(2):
        for i in range(6):
            placa(p,-8.85+3*i,27.85+2.2*j,2.66,1.51,3.65,vermelhao if (i+j)%3==0 else menta)
    for z,c in ((1.07,soja),(2.11,cobre),(3.51,ouro)):
        placa(p,-17.91,z,35.82,1.31,2.87,c)
    x,y,_=p(0,0)
    shadow(x,y,.31,21,7,.43)


def discos():
    # Suporte dos vinis no antigo canto das mesas.
    placa_piso(34.71,60.74,2.33,3.63,0,16.62,terra)
    placa_piso(34.58,60.58,2.64,3.95,16.62,.92,bambu)
    placa_piso(34.58,60.58,2.64,3.95,17.54,1.14,tomate)
    for k in range(9):
        x=61.01+.274*k
        h=18.67+u(9.76,13.34)
        c=pick((creme,azul,carmim,mel,salsa,ferro))
        p=lambda a,b,d:piso(36.93+d,x+.244*a,b)
        placa_piso(35.36,x,1.55,.241,18.67,h-18.67,c)
        placa(p,.08,20,.82,.77,.067,luz)
        placa(p,.2,h-3,.5,1,.068,louca)
    x,y,z=piso(35.93,63.92,18.77)
    for k in range(4):cylinder(x,y,z+k*.58,4.91,.57,noite if k%2 else ferro,15)
    cylinder(x,y,z+2.33,1.87,.14,vermelhao,15)
    cylinder(x,y,z+2.5,.51,.14,luz,8)


def montar():
    sala()
    movel()
    discos()
    salvar('interior05b',512,384)


if __name__=='__main__':montar()

