#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PALETTE="#f472b6"; NAME="Compost Science Lab"; N="1675"; LAYOUT="pile"; ITEMS=[('Thermophilic pile', 62), ('Mesophilic pile', 38), ('Curing pile', 29), ('Leaf mold', 24), ('Bokashi bucket', 33), ('Vermicompost bin', 26)]
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(s):
 for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
  if os.path.exists(p): return ImageFont.truetype(p,s)
 return ImageFont.load_default()
def frame(w,h,prog):
 im=Image.new("RGB",(w,h),(7,10,18)); d=ImageDraw.Draw(im); ac=rgb(PALETTE)
 d.ellipse([w-260,-140,w+80,200],fill=tuple(c//5 for c in ac))
 d.rounded_rectangle([24,20,190,52],16,outline=ac,width=2); d.text((40,27),f"ARA {N}",fill=ac,font=font(18))
 d.text((24,66),NAME,fill=(238,242,255),font=font(34 if w>800 else 24))
 d.rounded_rectangle([24,120,w-24,h-24],22,fill=(18,26,43),outline=(38,54,80),width=2)
 cx,cy=w//2,190
 if LAYOUT in ("binocular","web","drawer","packets","cells"):
  for i in range(6):
   x=70+i*((w-140)//6); d.rounded_rectangle([x,140,x+70,225],14,outline=ac,width=3); d.ellipse([x+22,162,x+48,188],outline=ac,width=3)
 elif LAYOUT in ("layers","pile","canopy"):
  for i in range(4): d.rounded_rectangle([60,140+i*24,w-60,158+i*24],9,fill=tuple(c//(i+1) for c in ac))
 else:
  pts=[(60+i*(w-120)//5,225-int(60*abs(math.sin(i*1.3)))) for i in range(6)]; d.line(pts,fill=ac,width=4)
  for x,y in pts: d.ellipse([x-8,y-8,x+8,y+8],fill=ac)
 mx=max(v for _,v in ITEMS); y=255
 for name,v in ITEMS:
  if y>h-60: break
  d.text((48,y),name[:26],fill=(198,211,238),font=font(16))
  bw=int((w-330)*(v/mx)*prog); d.rounded_rectangle([300,y+2,300+max(bw,4),y+16],7,fill=ac)
  d.text((w-90,y),str(v),fill=(255,255,255),font=font(16)); y+=34
 return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1200,675,1.0).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(640,360,(i+1)/12) for i in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
print("assets ok")
