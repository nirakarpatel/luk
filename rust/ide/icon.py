import ctypes as c,struct,pathlib
k=c.WinDLL('kernel32',use_last_error=True)
k.BeginUpdateResourceW.restype=c.c_void_p
h=c.c_void_p(k.BeginUpdateResourceW(str(pathlib.Path("Luk IDE.exe").resolve()),0))
assert h.value,c.get_last_error()
ico=pathlib.Path('ide/luk.ico').read_bytes()
group=ico[:6]
def add(t,i,data):
 assert k.UpdateResourceW(h,t,i,0,data,len(data)),c.get_last_error()
for j in range(struct.unpack_from('<H',ico,4)[0]):
 start=6+16*j
 size,offset=struct.unpack_from('<II',ico,start+8)
 group+=ico[start:start+12]+struct.pack('<H',j+1)
 add(3,j+1,ico[offset:offset+size])
add(14,1,group)
assert k.EndUpdateResourceW(h,0),c.get_last_error()
