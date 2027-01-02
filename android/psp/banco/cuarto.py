# Escena de prueba para los rayos: un cuarto cerrado con una claraboya de reja, cajas y bolas, sin sombras. Firmado: CAZU
# Necesita Pillow. Las barras de encima son «marcadores»: los rayos no deben tocarlas.
# cuarto.py salida.elf [0,0.06,0.12,0.06] [piedra]: lo segundo es dónde va la cámara en cada cuadro, para probar en movimiento.
# Con «piedra», las paredes y el piso llevan textura de piedra y hay una lámpara.
import struct,math,sys
B=0x08804000
f24=lambda x: struct.unpack('<I',struct.pack('<f',x))[0]>>8
V=b''; L=(.35,.8,.48)
def tri(a,b,c,col,ns=None):
    global V
    for k,p in enumerate((a,b,c)):
        n=ns[k] if ns else N(a,b,c)
        l=.45+.5*max(0,sum(x*y for x,y in zip(n,L)))
        r,g,bl=(min(255,int(255*q*l)) for q in col)
        V+=struct.pack('<Ifff',0xff000000|bl<<16|g<<8|r,*p)
def N(a,b,c):
    u=[b[i]-a[i] for i in range(3)];v=[c[i]-a[i] for i in range(3)]
    n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]);m=math.sqrt(sum(x*x for x in n)) or 1
    return [x/m for x in n]
def quad(a,b,c,d,col): tri(a,b,c,col); tri(a,c,d,col)
def caja(x,z,w,h,t,g,col,y=-2):
    P=[(x+(sx*w*math.cos(g)-sz*t*math.sin(g)),y+hy,z+(sx*w*math.sin(g)+sz*t*math.cos(g))) for hy in (0,h) for sx,sz in ((-1,1),(1,1),(1,-1),(-1,-1))]
    for q in ((0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,6,7)): quad(*[P[i] for i in q],col)
def bola(x,y,z,r,col,n=16):
    p=lambda i,j:(math.sin(i*math.pi/n)*math.cos(j*math.pi/n),math.cos(i*math.pi/n),math.sin(i*math.pi/n)*math.sin(j*math.pi/n))
    for i in range(n):
        for j in range(2*n):
            q=[p(i,j),p(i,j+1),p(i+1,j+1),p(i+1,j)]; w=[(x+r*a,y+r*b,z+r*c) for a,b,c in q]
            tri(w[0],w[1],w[2],col,q[:3]); tri(w[0],w[2],w[3],col,[q[0],q[2],q[3]])
g=(.85,.83,.78)
quad((-4,-2,-6),(4,-2,-6),(4,3,-6),(-4,3,-6),g)
quad((-4,-2,2),(-4,-2,-6),(-4,3,-6),(-4,3,2),(.9,.15,.1)); quad((4,-2,-6),(4,-2,2),(4,3,2),(4,3,-6),(.15,.75,.2))
caja(-1.9,-3.9,.9,2.6,.9,.35,g); caja(1.6,-2.6,.8,1.2,.8,-.4,(.3,.5,.95)); caja(3.3,-5.2,.35,4.5,.35,0,g); caja(-3.4,-1.2,.5,.5,.5,.1,(.95,.75,.2))
bola(1.6,-.2,-2.6,.6,(.95,.6,.2)); bola(-.3,-1.45,-1.6,.55,g); bola(-1.0,-1.7,-.9,.3,(.9,.3,.7)); bola(3.0,-1.5,-3.6,.5,g)
PIEDRA='piedra' in sys.argv
if PIEDRA: bola(-3.2,-.35,-1.2,.3,(3,2.1,.9))
t=(.55,.5,.45)
def techo(x0,x1,z0,z1): quad((x0,3,z0),(x1,3,z0),(x1,3,z1),(x0,3,z1),t); quad((x0,3.2,z0),(x1,3.2,z0),(x1,3.2,z1),(x0,3.2,z1),t)
techo(-4,0,-6,14);techo(2.6,14,-6,14);techo(0,2.6,-6,-4.6);techo(0,2.6,-2,14)
nv=len(V)//16
from PIL import Image,ImageDraw,ImageFont
import random; random.seed(3)
def tq(p,uv,l):  # cuadro con textura: uv, color, posición
    l=int(255*l); q=[struct.pack('<ffIfff',*u,0xff000000|l<<16|l<<8|l,*x) for u,x in zip(uv,p)]
    return b''.join(q[i] for i in (0,1,2,0,2,3))
T1=Image.new('RGBA',(64,64)); d=ImageDraw.Draw(T1)
for i in range(64):
    for j in range(64):
        k=random.randint(-9,9)+(12 if (i//32+j//32)%2 else -14); T1.putpixel((i,j),(196+k,186+k,166+k,255) if i%32 and j%32 else (118,108,96,255))
if PIEDRA:
    for i in range(64):
        for j in range(64):
            f=j//16; x=(i+f%2*16)%32; y=j%16; b=min(x,31-x,y,15-y); k=((i+f%2*16)//32*7+f*5)%4*9+random.randint(-14,14)
            T1.putpixel((i,j),(74+k//3,66+k//3,58+k//3,255) if b<1 else (150+k+(14 if x<4 or y<3 else -12 if x>28 or y>12 else 0),)*2+(132+k,255))
T2=Image.new('RGBA',(64,64),(0,0,0,0)); d=ImageDraw.Draw(T2)
for k in range(0,64,16): d.rectangle((k,0,k+4,63),fill=(70,60,50,255)); d.rectangle((0,k,63,k+4),fill=(70,60,50,255))
G=(b'' if not PIEDRA else tq([(-3.99,-2,2),(-3.99,-2,-6),(-3.99,3,-6),(-3.99,3,2)],[(0,3),(5,3),(5,0),(0,0)],.8)+tq([(-4,-2,-5.99),(4,-2,-5.99),(4,3,-5.99),(-4,3,-5.99)],[(0,3),(5,3),(5,0),(0,0)],.9)+tq([(3.99,-2,-6),(3.99,-2,2),(3.99,3,2),(3.99,3,-6)],[(0,3),(5,3),(5,0),(0,0)],.65))+tq([(-4,-2,2),(4,-2,2),(4,-2,-6),(-4,-2,-6)],[(0,6),(6,6),(6,0),(0,0)],.93)+tq([(0,3.1,-4.6),(2.6,3.1,-4.6),(2.6,3.1,-2),(0,3.1,-2)],[(0,1),(1,1),(1,0),(0,0)],.95)
P=[(0,0),(1,0),(2,0)]
A=[]; 
c=lambda op,a=0:A.append(op<<24|a&0xffffff)
TX=lambda w: w+len(G)+15&~15
def lista(fb,vaddr):
    A.clear()
    c(0x9C,fb);c(0x9D,512);c(0x9E,0x110000);c(0x9F,512);c(0xD2,3);c(0x15,0);c(0x16,271<<10|479);c(0xD4,0);c(0xD5,271<<10|479)
    c(0xD6,0);c(0xD7,65535);c(0x4C,(2048-240)<<4);c(0x4D,(2048-136)<<4)
    for o,x in ((0x42,240.),(0x43,-136.),(0x44,-32767.5),(0x45,2048.),(0x46,2048.),(0x47,32767.5)): c(o,f24(x))
    for o in (0x17,0x18,0x19,0x1A,0x1B,0x1D,0x1E,0x1F,0x20,0x21,0x22,0x24,0x25,0x27,0x28,0xE7,0xE8,0xE9): c(o,0)
    c(0x1C,1);c(0x50,1)
    c(0x10,(vaddr>>8)&0xF0000);c(0x12,1<<23|7<<2|2<<7);c(0x01,vaddr);c(0xD3,1|7<<8);c(0x04,6<<16|2);c(0xD3,0)
    n,f=.5,60.;t=1/math.tan(math.radians(30))
    c(0x3A);[c(0x3B,f24(x)) for x in (1,0,0,0,1,0,0,0,1,0,0,0)]
    a=.12;co,si=math.cos(a),math.sin(a)
    c(0x3C);[c(0x3D,f24(x)) for x in (1,0,0, 0,co,si, 0,-si,co, XX,-.4,-4.2)]
    c(0x3E);[c(0x3F,f24(x)) for x in (t*9/16,0,0,0, 0,t,0,0, 0,0,(f+n)/(n-f),-1, 0,0,2*f*n/(n-f),0)]
    c(0x23,1);c(0xDE,7);c(0x12,7<<2|3<<7)
    v=vaddr+32
    c(0x10,(v>>8)&0xF0000);c(0x01,v)
    for i in range(0,nv,3000): c(0x04,3<<16|min(3000,nv-i))
    def tex(a): c(0xA0,a);c(0xA8,(a>>8)&0xF0000|64);c(0xB8,6<<8|6);c(0xC3,3);c(0xC2,0);c(0xC0,0);c(0xC8,0);c(0xC6,0x101);c(0xC7,0);c(0xC9,0);c(0xCB)
    c(0x1E,1);c(0x48,f24(1.));c(0x49,f24(1.));c(0x4A,0);c(0x4B,0);c(0x12,3|7<<2|3<<7)
    w=v+len(V); c(0x10,(w>>8)&0xF0000);c(0x01,w)
    for k in (0,1): tex(TX(w)+0x4000*k); c(0xC9,0x100*k); c(0x22,k); c(0xDB,6|0x10<<8|0xff<<16); c(0x04,3<<16|(24 if PIEDRA and not k else 6))
    c(0x1E,0);c(0x22,0);c(0x23,0);c(0x12,1<<23|7<<2|2<<7);h=TX(w)+0x8000;c(0x10,(h>>8)&0xF0000);c(0x01,h);c(0x04,6<<16|6)
    c(0x0F);c(0x0C)
    return struct.pack('<%dI'%len(A),*A)
borra=struct.pack('<IhhhhIhhhh',0xff604020,0,0,0,0,0xff604020,480,272,0,0)
borra=struct.pack('<Ihhh2x',0xff604020,0,0,0)+struct.pack('<Ihhh2x',0xff604020,480,272,0); borra=borra.ljust(32,b'\0')
# datos en posiciones fijas
PASO=[float(x) for x in (sys.argv[2] if len(sys.argv)>2 else '0,0').split(',')]; D=bytearray(0x1000*(len(PASO)+1)); at=lambda o,b:D.__setitem__(slice(o,o+len(b)),b)
VA=B+len(D)
for k,XX in enumerate(PASO): at(0x1000*(k+1),lista(0x88000*(k&1),VA))
# importaciones
at(0x600,b'sceGe_user\0'); at(0x620,b'sceDisplay\0')
at(0x640,struct.pack('<5I',0xAB49E76A,0xB287BD61,0x0E20F177,0x289D82FE,0x984C27E7))
for i in range(5): at(0x680+8*i,struct.pack('<2I',0x03e00008,0))
at(0x6C0,struct.pack('<IHHBBHII',B+0x600,0,0x4001,5,0,2,B+0x640,B+0x680)+struct.pack('<IHHBBHII',B+0x620,0,0x4001,5,0,3,B+0x648,B+0x690))
at(0x700,struct.pack('<HBB28sIIIII',0,1,1,b'cuarto',B+0x8000,0,0,B+0x6C0,B+0x6E8))
C=[]
li=lambda r,x:C.extend([0x3c000000|r<<16|(x>>16)&0xffff,0x34000000|r<<21|r<<16|x&0xffff])
def llama(i,*a):
    for k,x in enumerate(a): li(4+k,x)
    C.extend([0x0c000000|((B+0x680+8*i)>>2)&0x3ffffff,0])
llama(2,0,480,272); lazo=len(C)
for l,fb in [(0x1000*(k+1),0x88000*(k&1)) for k in range(len(PASO))]:
    llama(0,B+l,0,0xffffffff,0); llama(1,0); llama(4); llama(3,0x04000000+fb,512,3,1)
C.extend([0x08000000|((B+lazo*4)>>2)&0x3ffffff,0]); at(0,struct.pack('<%dI'%len(C),*C)); assert len(C)*4<0x600
D=bytes(D)+borra+V
D=(D+G).ljust(TX(VA+32+len(V))-B,b'\0')+T1.tobytes()+T2.tobytes()
m=lambda x,y,X,Y,q: struct.pack('<Ihhh2x',q,x,y,0)+struct.pack('<Ihhh2x',q,X,Y,0)
D+=m(12,10,150,34,0xff202020)+m(16,14,120,30,0xff30d040)+m(380,232,468,260,0xffe0e0e0)
n=len(D); nom=b'\0.shstrtab\0.text\0.rodata.sceModuleInfo\0'; o=0x1000; so=o+n; sh=(so+len(nom)+3)&~3
elf=b'\x7fELF\1\1\1'.ljust(16,b'\0')+struct.pack('<HHIIIIIHHHHHH',2,8,1,B,52,sh,0x10a23001,52,32,1,40,4,1)
elf+=struct.pack('<8I',1,o,B,o+0x700,n,n,7,0x1000); elf=elf.ljust(o,b'\0')+D+nom; elf=elf.ljust(sh,b'\0')
elf+=bytes(40)+struct.pack('<10I',1,3,0,0,so,len(nom),0,0,1,0)+struct.pack('<10I',11,1,7,B,o,n,0,0,16,0)+struct.pack('<10I',17,1,2,B+0x700,o+0x700,52,0,0,4,0)
open(sys.argv[1],'wb').write(elf); print(nv,'vértices')
