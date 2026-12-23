"""Jijimon's workshop. All furnishings are 3D meshes, in map coordinates."""
from scene import *
import random
rng=random.Random(117)
pick=rng.choice
rf=rng.uniform
wood=0x985633
oak=0xd79557
brass=0xe39c40
ink=0x252235
navy=0x28404f
blue=0x376776
iron=0x63838c
ivory=0xffedbe
red=0xd93632
gold=0xffcc53
mint=0x43dbbd

def tin(x,y,z,r,h,col):
    cylinder(x,y,z,r,h,col,14)
    for f in (.06,.94):cylinder(x,y,z+h*f,r*1.04,1,brass if col==red else ink,14)
    cylinder(x,y,z+h,r*.66,1,iron,14)
    cylinder(x,y,z+h+1,r*.29,.8,navy,10)
def jar(x,y,z,r,col):
    cylinder(x,y,z,r*.8,r*.95,col,12,top=r)
    cylinder(x,y,z+r*.95,r,r*.56,col,12,top=r*.58)
    cylinder(x,y,z+r*1.51,r*.55,r*.36,brass,12)
    cylinder(x,y,z+r*1.78,r*.69,r*.15,ivory,12)
    cylinder(x,y,z+r*1.92,r*.46,.3,ink)
def stud(x,y,z):ball(x,y,z,1.2,.78,1.2,brass,7,4)

# Planks laid parallel to the back wall. Split boards, wood grain, nails and joins.
box(320,192,-3,680,430,4,0x723b2b)
def floor(x,y,z):
    return x+.33*y,y-.091*x,z
for row in range(40):
    y=row*12
    x= -180-rf(0,70)
    while x<650:
        w=rf(70,138)
        c=pick([0xd09967,0xcb9060,0xc98d58,0xd69e69,0xcd9667,0xd9a571])
        def board(x,y,w,d,h,c):
            quad(floor(x,y,h),floor(x+w,y,h),floor(x+w,y+d,h),floor(x,y+d,h),c)
        board(x,y,w-.42,11.66,0,c)
        board(x,y+.08,w-.45,.32,.01,tint(c,1.18))
        for j in range(8):
            sx=x+rf(3,w-26);sy=y+rf(.8,10.9);l=rf(4,23)
            tri(floor(sx,sy,.04),floor(sx+l,sy-.21,.04),floor(sx+l*.36,sy+rf(.08,.48),.04),tint(c,pick([.88,.92,1.10])))
        for dy in (2.4,9.3):
            a,b,z=floor(x+2, y+dy,.05)
            cylinder(a,b,z,.48,.03,0x845742,5)
        x+=w

# Chamfered slat wall and paired steel braces.
def wall(start,end,panels):
    x,y=start;u,v=end
    def point(i,z,t=0):
        return (x+(u-x)*i,y+(v-y)*i+t,z)
    for i in range(panels):
        l=i/panels;r=(i+1)/panels
        col=pick([0x9c583b,0x934c34,0xba7043,0xa8623b])
        quad(point(l,0),point(r,0),point(r,150),point(l,150),col)
        beam(point(l,0),point(l,140),.8,0x5e332b,5)
        for k in range(5):
            m=rf(l,r);j=rf(5,90)
            beam(point(m,j,.12),point(m,j+rf(3,24),.12),.24,tint(col,1.28),4)
    for z,r,c in [(3,5,navy),(9,1,brass),(64,5,navy),(68,1.1,iron),(72,1,brass)]:
        beam(point(0,z,1),point(1,z,1),r,c,8)
    for i in range(0,panels+1,5):
        t=i/panels;px,py,_=point(t,0)
        cylinder(px,py+2,0,7,140,blue,8)
        for k in [0,54,73]:
            cylinder(px,py+2,k,8,6,navy,8)
            cylinder(px,py+2,k+5,8.4,1.6,brass,8)
            stud(px,py+7,k+2)
        shadow(px,py+3,.4,18,8)
wall((0,145),(405,100),25)
wall((405,100),(660,213),15)
wall((35,149),(83,350),12)

# Wall vents, cable conduits and luminous gauge.
for x,y in [(124,135),(308,114),(466,134)]:
    beam((x,y,0),(x,y,112),3.1,iron,10)
    for z in (12,41,91):cylinder(x,y,z,3.8,3,ink)
for z in (89,96):
    beam((52,142,z),(404,107,z),2,blue)
for x,y,z in [(86,134,56),(270,121,108),(570,179,74)]:
    box(x,y,z,50,5,38,navy,-.14)
    for k in range(8):box(x,y+4,z-13+k*3.7,46,2,2,iron,-.14)
for x,y in [(187,130),(220,127)]:
    box(x,y,53,27,4,32,0x772e25,-.14)
    box(x,y+3,53,24,1,28,red,-.14)
    for j in (-1,1):
        box(x+j*5,y+4,59,2,1,6,ivory)
    box(x,y+4,52,13,1,7,ivory)
    box(x,y+4,46,3,1,8,ivory)

# Hanging lamp and under-shelf storage.
x,y=255,126
cylinder(x,y,94,2,105,ink)
cylinder(x,y,80,8,17,0xffdb81)
cylinder(x,y,83,9.8,1.4,brass)
cylinder(x,y,96,16,10,blue,16,top=4)
cylinder(x,y,94,16.5,2,brass,16)
for x,y,r,c in [(157,141,13,red),(179,138,8,0x2fa497),(384,114,9,0x4a8988)]:
    shadow(x,y,.18,r*1.65,r)
    jar(x,y,0,r,c)
for x,y,z in [(355,115,68),(350,116,32)]:
    box(x,y,z,75,13,5,wood,-.14)
    box(x,y+6,z+2,76,1.8,1.2,brass,-.14)
    for k in range(5):
        xx=x-26+k*12
        yy=y+1-(k-2)*1.1
        tin(xx,yy,z+2.5,rf(4,5.3),rf(9,17),pick([red,blue,ivory,0x448881,navy]))
    for u in (-24,24):beam((x+u,y-5,z-14),(x+u,y+6,z-1),2,navy)

# Pair of red hanging devices and a small blue control box.
for x,y,z,c in [(426,116,53,red),(450,127,43,red),(479,141,44,0xb4bfc0)]:
    cylinder(x,y,z+16,1.6,109,ink)
    box(x,y,z,16,9,30,c,-.04)
    box(x,y+5,z-2,10,1.5,14,navy)
    box(x,y+6,z,6,1,7,blue)
    for u in (-3,3):ball(x+u,y+6,z+10,1.3,.8,1.35,gold)
    for u in (-7,7):beam((x+u,y+4,z-14),(x+u,y+4,z+14),.58,brass,6)
    for k in range(9):
        def cable(j):return x+3*j+4,y-j*.7,z+13-j*2.1+1.4*j*j*.25
        beam(cable(k),cable(k+1),1,navy,6)
for x,y,z in [(546,175,0),(600,189,0),(603,189,46)]:
    box(x,y,z+22,51,32,44,navy)
    box(x,y+16,z+22,44,2,36,blue)
    for k in range(3):box(x,y+17,z+9+4*k,33,1,1.6,ink)
    box(x,y+18,z+31,15,2,3,brass)

# Digi-device woven into rug, buttons, display, D-pad, golden bindings and tassels.
def pt(u,v,z):
    return 269+.965*u+.92*v,184-.204*u+.952*v,z
def patch(u,v,w,h,z,c):
    quad(pt(u,v,z),pt(u+w,v,z),pt(u+w,v+h,z),pt(u,v+h,z),c)
def disk(x,y,rx,ry,z,c):
    for k in range(24):
        def a(j):return pt(x+rx*cos(j*tau/24),y+ry*sin(j*tau/24),z)
        tri(pt(x,y,z),a(k),a(k+1),c)
shadow(333,193,.18,90,38,.54)
patch(-1,0,103,36,.41,0x642733)
for i in range(34):
    for u in [-4,101]:
        patch(u,i+.48,4.4,.53,.6,pick([ivory,gold,0xb14d24]))
for u,v,w,h,z,c in [(0,0,101,35,.74,0xb3232a),(1,1,99,33,.81,gold),(2,1.7,97,31.5,.91,red),
    (18,3,59,29,1.,0x732334),(19,3.6,57,27.8,1.1,ivory),(23,5.7,49,23.6,1.2,0x194150),
    (25,6.8,45,21.4,1.3,0x0e2639),(26,7.2,43,20.5,1.4,0x3b989b),(27,7.6,41,18.7,1.5,0x6ed6be)]:
    patch(u,v,w,h,z,c)
for i in range(9):patch(27,8+i*2,41,.21,1.6,0xa8f4d4)
for j,row in enumerate(['0011111100','0111111110','1100110011','1100110011','1111111111','0110000110','0011111100','0100000010']):
    for i,ch in enumerate(row):
        if ch=='1':patch(33+3*i,10+1.82*j,3.1,1.86,1.75,navy)
for v,c in [(8,gold),(17,mint),(26,0xff9575)]:
    disk(88,v,6,3.56,1.2,0x5b1c35)
    disk(88,v-.5,4.3,2.62,1.5,c)
    disk(87,v-1,1.75,.75,1.6,ivory)
patch(4,16,11,2.8,1.25,ink)
patch(7.4,14,4.1,6.8,1.27,ink)
for k in range(20):
    patch(2+k*5,2.4,2.5,.45,1.23,ivory)
    patch(2+k*5,32,2.5,.45,1.23,ivory)

for x,y in [(108,219),(158,260)]:
    box(x,y,4,99,63,8,wood,-.17)
    box(x,y,8,97,61,1,0xc48e44,-.17)
tin(151,327,0,40,92,blue)
for x,y in [(288,318),(515,312)]:
    box(x,y,26,71,41,52,wood,.1)
    box(x,y,54,76,44,5,oak,.1)
    for u in [-32,32]:box(x+u,y+21,25,3,3,52,brass)
for i in range(6):
    tin(490+12*(i%4),308+14*(i//4),57,5,rf(9,22),pick([iron,navy,red]))
box(288,319,64,63,36,18,red,.1)
box(288,319,74,39,26,2,navy,.1)
box(288,319,75,32,22,1,mint,.1)
save('casa',640,384)

