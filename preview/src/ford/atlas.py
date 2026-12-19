"""Build the UI glyph runs from DejaVu using Pillow. Run in this directory."""
from PIL import Image,ImageFont,ImageDraw
from itertools import groupby
from pathlib import Path
out=bytearray()
for name,size in [('Sans-Bold',12),('Sans',15),('Sans-Bold',15),('Serif-Bold',24),('Serif-Bold',36)]:
    font=ImageFont.truetype('DejaVu'+name+'.ttf',size)
    for i in range(32,127):
        text=chr(i)
        a=Image.new('L',(52,50))
        ImageDraw.Draw(a).text((1,0),text,font=font,fill=255)
        runs=bytearray()
        for y in range(50):
            x=0
            for val,g in groupby(round(a.getpixel((u,y))/51) for u in range(52)):
                n=len(list(g))
                if val:runs.extend([x,y,n,val])
                x+=n
        out.append(round(font.getlength(text)))
        out.extend(len(runs).to_bytes(2,'little'))
        out.extend(runs)
Path('glyphs.bin').write_bytes(out)
