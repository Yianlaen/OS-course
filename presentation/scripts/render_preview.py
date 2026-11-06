#!/usr/bin/env python3
"""Render Beamer PDF pages and eight-page overview sheets."""
from pathlib import Path
import sys
import pymupdf
from PIL import Image, ImageDraw, ImageFont
root=Path(__file__).resolve().parents[1]
pdf=pymupdf.open(root/(sys.argv[1] if len(sys.argv)>1 else 'ostep.pdf'))
out=root/'preview';out.mkdir(exist_ok=True)
for pattern in ('slide-*.png','overview-*.png'):
 for p in out.glob(pattern):p.unlink()
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16)
w,h,g,label=640,360,20,32
for group in range((len(pdf)+7)//8):
 rows=(min(8,len(pdf)-group*8)+1)//2
 sheet=Image.new('RGB',(2*w+3*g,rows*(h+label)+(rows+1)*g),'#eeeeee')
 draw=ImageDraw.Draw(sheet)
 for j in range(8):
  i=group*8+j
  if i>=len(pdf):break
  pix=pdf[i].get_pixmap(matrix=pymupdf.Matrix(2,2),alpha=False)
  im=Image.frombytes('RGB',[pix.width,pix.height],pix.samples)
  im.save(out/f'slide-{i+1:02d}.png')
  x=g+(j%2)*(w+g);y=g+(j//2)*(h+label+g)
  draw.text((x,y+4),f'PAGE {i+1:02d}',font=font,fill='black')
  sheet.paste(im.resize((w,h),Image.Resampling.LANCZOS),(x,y+label))
 sheet.save(out/f'overview-{group+1:02d}.png')
print(f'Rendered {len(pdf)} Beamer pages.')
