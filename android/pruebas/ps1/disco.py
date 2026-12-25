# Arma un disco de PS1 de prueba (.bin + .cue) con un programa libre: disco.py programa.exe salida. Necesita pycdlib.
import pycdlib,io,sys
exe=open(sys.argv[1],'rb').read(); out=sys.argv[2]
i=pycdlib.PyCdlib(); i.new(interchange_level=1,sys_ident='PLAYSTATION',vol_ident='REX')
c=b'BOOT = cdrom:\\SLUS_000.01;1\r\nTCB = 4\r\nEVENT = 10\r\nSTACK = 801FFFF0\r\n'
i.add_fp(io.BytesIO(c),len(c),'/SYSTEM.CNF;1'); i.add_fp(io.BytesIO(exe),len(exe),'/SLUS_000.01;1')
b=io.BytesIO(); i.write_fp(b); d=b.getvalue()
bcd=lambda n:(n//10)<<4|n%10
with open(out+'.bin','wb') as f:
  for n in range(len(d)//2048):
    l=n+150; f.write(b'\0'+b'\xff'*10+b'\0'+bytes([bcd(l//4500),bcd(l//75%60),bcd(l%75),2])+b'\0\0\x08\0'*2+d[n*2048:n*2048+2048]+b'\0'*280)
open(out+'.cue','w').write('FILE "%s.BIN" BINARY\r\n  TRACK 01 MODE2/2352\r\n    INDEX 01 00:00:00\r\n'%out.split('/')[-1].upper())
