"""MAYO06. Ponta de pesca e horizonte do lago. python -B pc/mata6.py."""
from mata4a import *


def lirio(x,y,s):
    # Flores abertas voltadas para a água, com dobra central nos tépalos.
    for j in range(8):
        a=tau*j/8
        d,e=cos(a),sin(a)
        def pos(l,b,h):return (x+s*(l*d-b*e),y+s*(l*e+b*d)*.6,s*h)
        q=pos(0,0,0)
        g=pos(16,u(-6,6),u(15,31))
        for k in (-1,1):
            tri(q,g,pos(9,4*k,11),tint(0x56952f,u(.69,1.45)))
    h=37*s
    beam((x,y,0),(x,y,h),.88*s,0x558a24)
    cor=pick([0xf26253,0xf98929,0xcb2743,0xe73a5d])
    for j in range(6):
        a=j*tau/6
        def pet(i,b,k):return x+s*(i*cos(a)-b*sin(a)),y+s*k,h+s*(i*sin(a)+k*.73)
        centro=pet(0,0,1)
        for k in [-1,1]:
            tri(centro,pet(9,k*5,2),pet(13,0,3),cor)
            tri(pet(9,k*5,2),pet(15,k*4,4),pet(13,0,3),0xffb36a)
            tri(pet(13,0,3),pet(15,k*4,4),pet(21,0,5),aceso)
    ball(x,y+4*s,h,3*s,2*s,3*s,mel,7,4)


def lago():
    for y in range(-4,74,2):
        quad(*[p(x,b,-391) for x,b in [(-20,y),(1310,y),(1310,y+2),(-20,y+2)]],mix(0x58afea,0xfce4af,y/67))
    for i in range(23):
        x,y=u(-30,1340),u(8,39)
        for j in range(6):
            ball(*p(x+u(-56,56),y+u(-4,4),-346),u(12,52),4,5,0xfff8dd,9,4)
    for x in range(-10,1311,10):
        y=72+u(-3,3)
        r=u(12,23) if 118<x<335 or x>981 else u(6,13)
        pedra(*p(x,y,-244),21,5,r*1.58,pick([0x347775,0x508578,0x6c9683]))
        bush(x,y-158.4,.47,.85,-198)
    agua(1280,256,-12,lambda x,y:mix(0x407ea6,0x137799,(y-68)/175),69)
    for x,y,s in [(528,100,.75),(1247,121,1.25)]:
        cylinder(x,y-4,-5,73*s,5,0x66a136,26)
        tree(x,y,s)
        moitas([(x+j*19,y) for j in range(-2,3)],s*.89)
    costa=[(696,146),(711,133),(757,126),(937,127),(1073,122),(1206,120),(1300,117),
           (1300,296),(1070,302),(995,211),(880,196),(782,173),(725,162)]
    campo(costa,passo=8)
    borda(costa,12,0x6c603d)
    for i,(x,y) in enumerate([(23,123),(83,124),(144,121),(183,124),(233,118),(310,117),
                               (349,118),(416,118),(466,153),(646,113),(685,108),(923,93)]):
        h,r=[(42,6),(31,16),(35,4),(12,2),(7,2),(22,2),(130,4),(13,1.6),
             (15,14),(31,2),(11,2),(25,3)][i]
        cano([(x,y,-8),(x+u(-9,8),y-h*.55,h*.52),(x+u(-18,18),y-h,h)],r,pick([ferro,casca,bronze]))
        ring(x,y,-8.3,r+9,1,0x79d4d6)
    cano([(751,186,-8),(758,169,8),(789,177,8),(796,194,-8)],5)
    cerca([(1111,113),(1189,114),(1261,114),(1304,121)])
    for i in range(18):
        lirio(u(1118,1290),u(105,119),u(.37,.63))
    for i in range(96):
        x=u(708,1318)
        y=u(255,285)+max(0,973-x)*.129
        lirio(x,y,u(.58,.96))


if __name__=="__main__":
    inicio(6)
    lago()
    salvar("mata6",1280,256)
