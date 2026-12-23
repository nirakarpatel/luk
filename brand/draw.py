from PIL import Image,ImageDraw,ImageFont
from pathlib import Path
import zipfile
root=Path(__file__).resolve().parent
mint='#88F7C2';teal='#32CE9A';deep='#13795F';fog='#EFF5F5';bg='#0D1015'
# 100 unit grid. Folded slash and a separate cursor.
mark=[(mint,[(2,87),(32,13),(57,13),(27,87)]),(deep,[(27,87),(36,65),(47,87)]),(teal,[(36,65),(75,65),(66,87),(47,87)]),(mint,[(74,45),(97,45),(90,62),(67,62)])]
# custom geometric lettering
def arc(x,y,r,a,b):
 import math
 return [(round(x+r*math.cos(math.radians(i)),2),round(y+r*math.sin(math.radians(i)),2)) for i in range(a,b+(1 if a<b else -1),1 if a<b else -1)]
def letters(c):
 return [(c,p) for p in [[(121,13),(138,13),(138,71),(167,71),(167,87),(121,87)],[(174,34),(190,34)]+arc(200,63,10,180,0)+[(210,34),(226,34),(226,87),(210,87),(210,83)]+arc(198,64,24,60,180),[(238,13),(254,13),(254,52),(271,34),(291,34),(268,59),(292,87),(272,87),(254,65),(254,87),(238,87)]]]
def render(parts,w,size):
 im=Image.new('RGBA',(size*4,round(size*400/w)))
 d=ImageDraw.Draw(im)
 for col,p in parts:d.polygon([(round(x*4*size/w),round(y*4*size/w)) for x,y in p],col)
 return im.resize((size,round(size*100/w)),Image.Resampling.LANCZOS)
def export(name,parts,w):
 svg=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} 100" role="img" aria-label="Luk">\n'
 for col,p in parts:svg+=f'<polygon fill="{col}" points="'+' '.join(f'{x},{y}' for x,y in p)+'"/>\n'
 (root/(name+'.svg')).write_text(svg+'</svg>\n')
 render(parts,w,1200 if w==100 else 2400).save(root/(name+'.png'))
export('luk',mark,100)
export('luk-dark',mark+letters(fog),300)
export('luk-light',mark+letters(bg),300)
export('luk-mono',[('#10141A',p) for _,p in mark]+letters(bg),300)
def icon(size):
 im=Image.new('RGBA',(size,size))
 ImageDraw.Draw(im).rounded_rectangle((0,0,size-1,size-1),size*.23,bg)
 a=render(mark,100,round(.81*size));im.alpha_composite(a,((size-a.width)//2,round(size*.076)))
 return im
icon(1024).save(root/'luk-app.png')
icon(256).save(root/'luk.ico',sizes=[(i,i) for i in (16,20,24,32,40,48,64,128,256)])
im=Image.new('RGB',(1440,880),bg);d=ImageDraw.Draw(im)
def paste(a,x,y):im.paste(a,(x-a.width//2,y-a.height//2),a)
def title(x,y,s,c,size=20):d.text((x,y),s,font=ImageFont.truetype('A:/LukVideo/work/Medium.ttf',size),fill=c,anchor='mm')
paste(render(mark+letters(fog),300,765),720,236)
title(720,418,'Apni Boli. Apna Code.', '#B4C3C7',32)
d.rectangle((0,546,493,880),fog);d.rectangle((494,546,953,880),mint);d.rectangle((954,546,1440,880),'#191F29')
paste(render(mark+letters(bg),300,321),246,716)
paste(icon(176),724,714)
for i,s in enumerate([88,52,32,16]):paste(render(mark,100,s),1060+i*100,714)
im.save(root/'preview.png')
with zipfile.ZipFile(root/'Luk-brand.zip','w',8) as z:
 for f in root.iterdir():
  if f.suffix in ['.svg','.png','.ico']:z.write(f,f.name)
