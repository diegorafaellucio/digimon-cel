"""Small static mesh builder. Footprints are specified in DW map coordinates.
The files contain 3D triangle vertices and material colours, never a screen image.
The third coordinate is elevation. Y increases towards the camera.
"""
from math import cos,sin,sqrt,pi,tau
import struct
from pathlib import Path

_faces=bytearray()
_shadows=bytearray()

def _color(c): return int(c.strip('#'),16) if isinstance(c,str) else int(c)
def tint(color,factor):
    c=_color(color)
    return sum(round(max(0,min(255,((c>>n)&255)*factor)))<<n for n in (16,8,0))

def tri(a,b,c,color):
    _faces.extend(struct.pack('<9fI',*a,*b,*c,_color(color)))
def quad(a,b,c,d,color):
    tri(a,b,c,color)
    tri(c,d,a,color)
def box(x,y,z,w,d,h,color,angle=0):
    a,b=cos(angle),sin(angle)
    def pt(i,j,k):
        return x+(i*w*a-j*d*b/0.6)/2,y+(i*w*b*0.6+j*d*a)/2,z+k*h/2
    _band([pt(i,j,-1) for i,j in ((1,1),(-1,1),(-1,-1),(1,-1))],
          [pt(i,j,1) for i,j in ((1,1),(-1,1),(-1,-1),(1,-1))],color,True)
def _band(u,v,color,close=False):
    n=len(u)
    for i in range(n):
        quad(u[i-1],u[i],v[i],v[i-1],color)
    if close:
        for i in range(1,n-1):
            tri(u[0],u[i+1],u[i],color)
            tri(v[0],v[i],v[i+1],color)
def cylinder(x,y,z,r,h,color,n=12,top=None):
    def rim(size,z):
        return [(x+size*cos(tau*i/n),y+.60*size*sin(tau*i/n),z) for i in range(n)]
    _band(rim(r,z),rim(r if top is None else top,z+h),color,True)
def ball(x,y,z,rx,ry,rz,color,n=9,rings=5):
    prev=None
    for j in range(rings+1):
        v=(j/rings-.5)*pi
        pts=[(x+rx*cos(v)*cos(tau*i/n),y+ry*cos(v)*sin(tau*i/n),z+rz*sin(v)) for i in range(n)]
        if prev:_band(prev,pts,color)
        prev=pts
def _cross(a,b):
    return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def _unit(a):
    l=sqrt(sum(v*v for v in a)) or 1
    return tuple(v/l for v in a)
def beam(a,b,r,color,n=7,top=None):
    k=_unit((b[0]-a[0],(b[1]-a[1])/0.60,b[2]-a[2]))
    u=_unit(_cross(k,(1,0,0) if abs(k[0])<.8 else (0,1,0)))
    v=_cross(k,u)
    def rim(p,size):
        return [tuple(p[j]+size*(cos(tau*i/n)*u[j]+sin(tau*i/n)*v[j])*(.6 if j==1 else 1) for j in range(3)) for i in range(n)]
    _band(rim(a,r),rim(b,r if top is None else top),color,True)
def ring(x,y,z,r,t,color,n=20):
    def arc(i):
        return [(x+(r+t*cos(tau*j/6))*cos(tau*i/n),y+.6*(r+t*cos(tau*j/6))*sin(tau*i/n),z+t*sin(tau*j/6)) for j in range(6)]
    for i in range(n):_band(arc(i),arc(i+1),color)
def shadow(x,y,z,rx,ry,opacity=.35):
    _shadows.extend(struct.pack('<6f',x,y,z,rx,ry,opacity))
def save(name,width,height):
    folder=Path(__file__).resolve().parents[2]/'local/engine/crates/dwrc-psx/assets'
    folder.mkdir(parents=True,exist_ok=True)
    path=folder/(name+'.mesh')
    path.write_bytes(struct.pack('<4s4I',b'DWC2',width,height,len(_faces)//40,len(_shadows)//24)+_faces+_shadows)
    print(f'{path.name} {len(_faces)//40:,} faces, {len(_shadows)//24} contact shadows')

