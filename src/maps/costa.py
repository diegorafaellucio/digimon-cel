"""MAYO02. Encosta sobre o braço de mar, cabo e acumulador da mata."""
from scene import *
from arvores import tree, bush
from gramado import grass, flowers
from random import Random
rng = Random(217)
u, pick = rng.uniform, rng.choice
def mix(a,b,t):
    t = min(1,max(0,t))
    return sum(round(((a>>s)&255)*(1-t)+((b>>s)&255)*t)<<s for s in (0,8,16))

def malha(z, cor):
    prev = []
    for y in range(-60,550,6):
        row = [(x+u(-3,3),y+u(-2,2),z) for x in range(-20,929,10)]
        if prev:
            for a,b,c,d in zip(prev,prev[1:],row[1:],row):
                for pts in ((a,b,c),(a,c,d)):
                    x,y = [sum(v)/3 for v in zip(*pts)][:2]
                    tinta=cor(x,y)
                    if tinta is not None: tri(*pts,tinta)
        prev=row

def espuma(x,y):
    return margem(y+25)-77+3*sin(y*.18)+max(0,y-169)*2
def agua(x,y):
    if x<510 or y>312: return
    t=x-espuma(x,y)
    return tint(mix(mix(0x1887aa,0x51d9d1,(t-72)/46),0xffedbe,(t-118)/15),u(.98,1.02))
def mar():
    malha(-31,agua)
    for _ in range(370):
        x,y=u(550,910),u(-36,280)
        if x>espuma(x,y)+132: continue
        l=u(.6,10)
        col=0xf1ffef if x>espuma(x,y)+114 else pick([0x5ad2d2,0xa0ede0,0x338eae])
        quad((x-l,y,-30.6),(x-.33*l,y-.57,-30.6),(x+l,y+.18,-30.6),(x+.26*l,y+.65,-30.6),col)
# A enseada tem uma reentrância no paredão, visível por baixo da grama.
litoral=[(500,-32),(616,5),(676,26),(749,44),(792,77),(859,127),(882,165),(872,200),
         (841,219),(819,248),(829,263),(920,339)]
def margem(y):
    for (x,a),(q,b) in zip(litoral,litoral[1:]):
        if y<=b:return x+(q-x)*(y-a)/(b-a)
    return 950
mar()
def trilha(x,y):
    d1=abs(y-226-56*sin((x-196)/186))+max(0,x-734)
    d2=abs(x-194-.0023*(500-y)**2)+max(0,230-y)
    d3=abs(y-404+.86*(896-x))+max(0,706-x)
    d4=abs(x-538-61*sin(.011*y))+max(0,y-257)
    return min(d1,d2,d3,d4)
def pigmento(x,y):
    if x>margem(y):return
    luz=.52+.16*sin(.037*x+.054*y)+.16*cos(.08*y-.021*x)+.1*sin(.14*x+.024*y)
    luz+=min(.17,max(-.32,(y-158)/237))
    gram=mix(0x308257,0xb0d75d,luz)
    d=trilha(x,y)+3*sin(.16*x-.28*y)+4*sin(.052*x+.058*y)
    gram=mix(gram,mix(0xc99856,0xf6d486,luz),(47-d)/48)
    return tint(gram,u(.98,1.02))
malha(0,pigmento)
last=None
for y in range(-18,336,6):
    x=margem(y)+u(-2,2)
    col=[(x+d,y,h) for d,h in [(-14,.05),(1,1),(4,-3),(0,-7),(-2,-21),(2,-33)]]
    if last:
        for p,q,a,b,c in zip(last,last[1:],col,col[1:],[0x8abb4b,0x679639,0x695339,0x6b4e42,0x513e41]):
            quad(p,q,b,a,tint(c,u(.8,1.1)))
    if rng.random()<.7:
        grass(x-u(2,8),y,u(.95,1.5))
    if rng.random()<.22:
        flowers(x-u(4,10),y,1.42,pick([0xffba74,0xffedbe]))
    last=col
for _ in range(3300):
    x,y=u(-2,900),u(0,516)
    if x>margem(y)-5:continue
    if trilha(x,y)<33:
        r=u(.4,4)
        tri((x-r,y,.12),(x+r,y,.12),(x-.5,y+u(.4,1.5),.12),pick([0xd3a661,0xf9dd97,0xd5b170]))
    elif rng.random()<.32:
        grass(x,y,u(.63,1.22),u(.79,1.16))
    else:
        w=u(.9,6)
        quad((x-w,y,.05),(x-.4*w,y-.25*w,.05),(x+w,y,.05),(x+.2*w,y+.27*w,.05),tint(pigmento(x,y),pick([1.13,.85])))
for x,y,s in [(3,125,1.29),(72,108,1.19),(125,100,.97),(189,110,1.24),(239,112,1.34),
              (304,111,1.35),(357,139,1.34),(406,78,1.14),(258,215,1.14),(20,437,1.53),
              (538,415,1.51),(365,589,1.16),(427,538,.98),(477,585,1.23),(554,569,.89),
              (602,597,1.17),(695,589,1.15)]:
    tree(x,y,s,u(.8,1.03))
for x,y in [(42,128),(161,118),(208,157),(302,193),(341,142),(393,117),(430,154),(489,169),
            (41,381),(12,447),(579,414),(497,400),(322,497),(461,504),(618,493),(667,477)]:
    bush(x,y,u(.82,1.4),u(.88,1.11))
    for _ in range(18):
        grass(x+u(-27,27),y+u(-4,11),u(1,2))
    for _ in range(7):
        flowers(x+u(-24,24),y+u(5,17),u(.8,1.45),pick([0xffca61,0xff7882,0xfff3d4,0xb5b9ff]))

# Acumulador montado entre os ramos. Fio com dois pinos e abraçadeira.
shadow(460,181,.1,42,17,.47)
cylinder(460,179,0,18,13,0x284452,16)
ring(460,179,10,18,1.6,0xb57642,16)
beam((460,178,5),(460,147,114),10,0x645037,8,7)
for a,b in [((460,169,75),(434,154,105)),((459,168,72),(485,157,103))]:beam(a,b,5.2,0x704630)
for x,y,z,s in [(438,161,88,1.5),(485,163,87,1.36),(460,163,109,1.6),(445,164,55,1.1),(478,165,58,1.42),(458,167,32,1.26)]:
    bush(x,y,s,1,z)
def fio(pts,r,c):
    for a,b in zip(pts,pts[1:]):
        beam(a,b,r,c,9)
        ball(*a,r,.6*r,r,c,8,4)
fio([(460,153,135),(473,162,116),(482,165,84),(490,160,54),(497,151,23),(511,136,5),(537,117,4)],3.1,0x423341)
beam((518,130,4),(529,122,4),4.1,0x1b293b)
beam((529,122,4),(544,114,4),6,0xc84c2d,12)
for dy in [-2,2]:beam((544,114+dy,5),(552,109+dy,5),1,0xe5b158)
def p(dx):return 460+dx,148+dx*-.11,140+dx*.12
for a,b,r,c in [(-27,27,16,0x546479),(-23,-5,16.5,0x819997),(1,20,16.5,0x7a958e),
                (-28,-24,17,0x29334a),(23,28,17,0x29334a),(-5,0,17,0x414e59),
                (17,20,17,0xffb351),(28,29,12,0x577578),(29,30,7,0x1d364c)]:
    beam(p(a),p(b),r,c,20)
for dx in (-18,-12,-6):
    beam((460+dx,159,144),(462+dx,159,150),1.2,0x2c4047)
# Alçapão na borda noroeste.
x,y=117,159
shadow(x,y,.3,31,20,.4)
for z,r,h,c in [(0,25,3,0x253f42),(3,23,1,0x697c5c),(4,19,1,0xb2a573)]:
    cylinder(x,y,z,r,h,c,32)
ring(x,y,4,21,1.4,0xa2bc79,32)
for s in [-1,1]:
    box(x+11*s,y-2*s,5.7,4,9,1.3,0x233138,-.29)
    for j in [-1,1]:cylinder(x+15*s,y+6*j,4.4,1.42,1,0xffd080,6)
box(x,y,5.6,18,7,1,0x67583f,-.29)
box(x,y,6.1,16,5,1,0xdda965,-.29)
save('costa',896,512)

