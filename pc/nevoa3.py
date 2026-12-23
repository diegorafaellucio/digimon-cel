"""MIST03 · Clareira das estátuas. Gerar com python -B pc/nevoa3.py."""
from nevoa1 import *
from struct import unpack_from
from collections import defaultdict


def fossil(id,x,y,h,angulo,calcario=True):
    """Esculturas em pedra a partir da primeira pose dos modelos locais.

    A imagem da floresta não informa IDs para as figuras petrificadas.
    As poses são escolhidas pela silhueta. Reagrupar amostras numa grade
    reduz o detalhe miúdo, preservando bicos, orelhas e a pose dos pés.
    """
    data=(PC/'recursos'/'atores'/f'{id}.atc').read_bytes()
    magic,idx,w,l,nt,na,np,*frames=unpack_from('<4s9I',data)
    assert magic==b'ATC1' and idx==id
    off=40+nt*4+na*w*l+sum(frames)
    vertices=[]; faces=[]
    for _ in range(np):
        nv,ni,nf=unpack_from('<3I',data,off)
        off+=12
        xyz=[unpack_from('<3f',data,off+i*40) for i in range(nv)]
        off+=nv*40
        base=len(vertices)
        for j in range(0,ni*2,6):
            faces.append(tuple(base+k for k in unpack_from('<3H',data,off+j)))
        off+=ni*2
        flex=unpack_from(f'<{nf}H',data,off)
        off+=nf*2
        mat=unpack_from('<12f',data,off)
        for k,t in enumerate(flex):
            xyz[t]=[a/32 for a in unpack_from('<3h',data,off+48+12*k)]
        off+=(48+nf*12)*sum(frames)
        for a,b,c in xyz:
            vertices.append(tuple(mat[i]*a+mat[i+1]*b+mat[i+2]*c+mat[i+3] for i in (0,4,8)))
    assert off==len(data)
    base=min(v[1] for v in vertices)
    s=h/(max(v[1] for v in vertices)-base)
    a=cos(angulo);b=sin(angulo)
    partes=defaultdict(list)
    pontos=[]
    for i,j,k in vertices:
        v=((a*i+b*k)*s,(a*k-b*i)*s,(j-base)*s)
        chave=tuple(round(q*28/h) for q in v)
        partes[chave].append(v)
        pontos.append(chave)
    pts={}
    for chave,grupo in partes.items():
        i,j,k=(sum(e)/len(e) for e in zip(*grupo))
        pts[chave]=(x+i,y+j*.60,k+1.7)
    sombra=0x596e69 if calcario else 0x465554
    claro=0xe5e9c8 if calcario else 0x93a598
    vistos=set()
    for a,b,c in faces:
        i,j,k=pontos[a],pontos[b],pontos[c]
        if i==j or j==k or k==i:continue
        face=tuple(sorted((i,j,k)))
        if face in vistos:continue
        vistos.add(face)
        v1,v2,v3=pts[i],pts[j],pts[k]
        alto=(v1[2]+v2[2]+v3[2])/(3*h)
        f=saturar(alto*.61+.34+.084*sin(i[1]*.7+i[2]*.8))
        cor=mix(sombra,claro,f)
        if f<.48:cor=mix(cor,musgo,saturar((.48-f)*1.8))
        tri(v1,v2,v3,cor)
    shadow(x,y,.22,h*.68,h*.29,.68)
    cylinder(x,y,.01,h*.39,2.7,sombra,9,h*.31)
    for j in range(5):
        b=tau*j/5
        pedra(x+h*.37*cos(b),y+h*.23*sin(b),h*u(.058,.137),h*u(.041,.13))


def estatuas():
    # O grupo circunda a alcova de Kokatorimon. A faixa do evento 52
    # passa ao sul, sem uma barreira atravessando a clareira.
    fossil(45,170,176,46,-.13)
    fossil(3,243,145,44,-.85)
    fossil(18,267,167,30,.97)
    fossil(44,234,194,31,-.16)
    fossil(1,171,206,14,.81)
    fossil(4,96,331,41,-.47,False)
    fossil(47,385,224,40,-.86,False)
    for x,y in [(145,190),(204,155),(197,119),(235,121),(145,231),(331,192)]:
        for j in range(8):
            flowers(x+u(-10,10),y+u(-6,6),u(.79,1.47),pick((0xffe371,0xfffbdb,0x78c2cc)))
    for x,y in [(201,140),(137,111),(288,102)]:
        luzinha(x,y,.69)


def trilha():
    def luz(x,y):
        d=abs(y-406+21*sin(x*.011))
        base=saturar((175-d)/112)
        caminho=saturar((154-abs(x-262-25*cos(y*.039)))/95)*saturar((y-23)/98)
        return clareira(x,y,.035+.72*max(base,caminho))
    def nevoeiro(x,y,c):
        q=saturar(1-y/125)*saturar(1-abs(x-302)/156)
        return mix(c,0x61a59a,q*.45)
    solo(768,640,luz,nevoeiro)
    # Fenda sombreada entre os velhos troncos atrás do encontro.
    for x,y,r,h,dx in [(78,78,44,175,52),(128,120,36,247,-19),(219,59,46,187,-23),
                        (411,99,54,172,21),(461,153,49,256,16),(522,188,67,296,-34),
                        (677,148,66,311,62),(783,176,62,233,-22),(38,241,46,285,-11)]:
        toco(x,y,r,h,dx)
    ramo([(116,78,32),(172,89,110),(235,57,134),(309,55,168)],35,5,0x344642)
    ramo([(446,118,20),(417,129,91),(353,68,155),(326,32,168)],24,11)
    crista([(31,69,57,145),(95,125,53,54),(178,51,42,76),(220,28,37,85),
            (17,230,43,97),(81,237,33,79),(21,289,43,89),
            (755,166,72,162),(711,210,57,107),(647,198,51,86),
            (540,184,61,102),(472,211,46,139),(413,130,28,65),
            (428,255,17,29),(467,239,34,59),
            (7,659,82,109),(158,663,76,86),(218,652,43,101),
            (536,658,74,99),(645,651,88,127),(739,598,63,86)])
    cano_antigo((100,182,115),(127,273,21),21,3)
    cano_antigo((598,89,98),(612,235,24),32,4)
    cano_antigo((303,679,22),(412,580,17),36,12)
    cano_antigo((734,184,89),(695,235,34),12,3)
    borda([(9,314),(51,292),(107,272),(146,212),(142,146),(203,82),(254,83)],.97)
    borda([(416,93),(403,137),(371,181),(407,215),(449,249),(525,266),
           (595,262),(722,267),(817,243)],1.19)
    borda([(-9,572),(84,585),(199,605),(269,601),(388,605),(475,562),
           (585,540),(698,541),(762,536)],1.14)
    for x,y,z,r in [(41,108,94,79),(185,61,80,41),(450,73,96,57),(679,92,104,66),
                    (53,257,106,32),(706,661,102,67),(600,668,88,59)]:
        copa(x,y,z,r,True)
    for x,y,s in [(534,285,.97),(368,157,.86),(687,272,1.16),(76,295,1.03)]:
        luzinha(x,y,s)
    estatuas()
    outono(768,640,luz,[(724,194,193),(432,187,201),(552,207,257),(15,280,225),
                        (155,94,168),(74,207,266)])
    salvar("nevoa3",768,640)


if __name__=="__main__":
    trilha()
