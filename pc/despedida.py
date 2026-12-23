"""TEND02. A celebração ocorre diante da casa reformada de Jijimon.
A cerca, a horta, o banco e o lago usam as peças da abertura.
"""
from math import pi, cos, sin
from random import Random
from loja2 import salvar
from scene import cylinder, ring, ball, beam, shadow, tri, quad, tint
from city import build, frame, planter, wood, dark, gold, steel, iron, sea, jade, cream

def reforma():
    p,b,barra=frame(389,303,-.238)
    r=Random(237)
    mel=0xE4AC59
    telha=0xBF4332
    forro=0x723138
    sombra=0x212237
    shadow(414,344,.12,105,38,.48)
    b(0,0,46,168,86,92,mel)
    for j in range(13):
        b(0,43.4,9+j*6.45,165,1.3,6.14,r.choice([0xCC8244,0xD48B47,0xCF7F42]))
    for s in (-1,1):
        for x in (37,79):
            b(s*x,44,46,7,6,85,wood)
            b(s*x,47,17,9,3,14,iron)
            for z in (13,21,68,82):
                ball(*p(s*x,49,z),1.4,1,1.4,gold,6,3)
        b(s*85,0,45,2,88,83,wood)
        for y in range(-38,43,12):
            b(s*86,y,42,2,1,72,0x744335)
        for y in (-43,43):
            tri(p(0,y,157),p(s*91,y,85),p(0,y,85),mel)
        # Caibros e beiral de metal perfurado.
        barra((0,49,154),(s*99,49,78),6,forro,8)
        barra((0,50.4,155),(s*99,50.4,79),3.2,0xF3AF54,8)
        for j in range(15):
            x=j*6.4+4
            ball(*p(s*x,52.6,155-.77*x),1.45,.7,1.5,iron,7,3)
        def tel(x,y,h=0):
            return p(s*x,y,166-.77*x+h)
        quad(tel(0,-52),tel(102,-52),tel(102,52),tel(0,52),forro)
        # Telhas curvas em escamas, fileiras desencontradas.
        for k in range(10):
            x=k*9.75
            for j in range(13):
                y=-48+j*8+(k%2)*2
                cor=tint(telha,r.uniform(.84,1.17))
                prev=tel(x+8,y-4,1.8)
                for i in range(1,7):
                    a=i*pi/6
                    v=tel(x+8+4*sin(a),y-4*cos(a),1.8+sin(a)*.8)
                    tri(tel(x,y,3.9),prev,v,cor)
                    prev=v
                quad(tel(x,y-4,3.7),tel(x,y+4,3.7),tel(x+8,y+4,1.8),tel(x+8,y-4,1.8),cor)
        barra((s*101,-52,86),(s*101,52,86),4,wood)
        for y in (-49,-18,18,49):
            barra((s*83,y,66),(s*98,y,84),2.6,dark)
    for k in range(11):
        barra((0,k*9.5-53,163),(0,k*9.5-43.2,163),7.6,0xD28536,10)
    b(0,48,6,175,19,10,wood)
    for i in range(20):
        b((i-9.5)*8.5,48,11,8.2,18,1.2,tint(mel,r.uniform(.84,1.09)))
    for k in range(3):
        b(0,58+k*4,4-k,64,5,7-2*k,wood)
        b(0,58+k*4,8-2*k,64,5,1,mel)
    b(0,48.5,29,58,1.7,36,sombra)
    for j in range(22):
        def arc(i,rad):
            return p(rad*cos(pi*i/22),49.8,46+rad*sin(pi*i/22))
        tri(p(0,49.8,46),arc(j,30),arc(j+1,30),sombra)
        quad(arc(j,29),arc(j,35),arc(j+1,35),arc(j+1,29),tint(wood,1.2 if j%2 else .96))
    for s in (-1,1):
        b(32*s,49,29,6,3,36,wood)
    for i in range(3):
        b(0,50.2,14+i*4.6,57,1.1,4.8,tint(0x68423B,1.1-i*.23))
    b(57,48,46,32,6,28,dark)
    b(57,51,46,27,2,23,sea)
    for z in (40,51):
        for x in (51,63):
            b(x,52,z,10,.8,9,0xFFDD86)
    b(57,51,30,38,8,4,wood)
    b(-54,49,47,23,6,29,iron)
    for z in (40,47,54):
        b(-54,52,z,17,2,2,steel)
    # Janela do sótão e lanterna.
    b(0,48,100,26,6,21,wood)
    b(0,52,100,21,3,16,jade)
    for s in (-1,1):
        barra((s*9,54,99),(0,54,105),1.3,cream)
        barra((s*9,54,99),(0,54,94),1.3,gold)
    ball(*p(0,54,86),5,4,6,0x71F5C5,10,5)
    x,y,_=p(53,4,0)
    cylinder(x,y,112,12,49,0xDC913A,12)
    for z in (131,155,161):
        ring(x,y,z,12,2,iron,12)
    cylinder(x,y,161,10,1,sombra,12)
    # Receptor parabólico sobre a cumeeira e teclado embutido na água esquerda.
    barra((0,10,166),(0,10,181),2,steel)
    def prato(j,rad):
        a=j*pi/12
        return p(rad*cos(a),10+.019*rad**2+.36*rad*sin(a),182+rad*sin(a))
    for j in range(24):
        tri(p(0,10,182),prato(j,15),prato(j+1,15),0xF3EED0)
        beam(prato(j,15),prato(j+1,15),.9,steel)
    barra((0,10,182),(-4,24,191),.93,iron)
    ball(*p(-4,24,191),2,1.3,2,gold,7,4)
    def tecla(x,y,h):
        return p(x,y,166+x*.77+h)
    def painel(x,y,w,d,h,cor):
        quad(tecla(x,y,h),tecla(x+w,y,h),tecla(x+w,y+d,h),tecla(x,y+d,h),cor)
    painel(-77,4,50,19,6,sea)
    painel(-75,6,46,14,7,iron)
    for i in range(9):
        painel(-74+5*i,7,4,11,7.6,cream)
        if i%3: painel(-76+5*i,7,2.8,6,8.3,dark)
    for s in (-1,1):
        x,y,_=p(s*65,65,0)
        planter(x,y,0,.85,jade if s<0 else wood)

if __name__ == "__main__":
    build(reforma)
    salvar("despedida",768,640)
