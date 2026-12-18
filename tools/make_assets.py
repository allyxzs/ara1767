#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f87171"; TITLE = 'Chess Training Planner'; SUB = 'Tactics, openings and endgames split by your rating gap.'; HERO = "chess"; N = "1767"
METRICS = [('Minutes / week', '225'), ('Puzzle accuracy', '65%'), ('Rating gap', '250')]
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
A = rgb(ACCENT); BG=(10,13,20); CARD=(18,24,38); TXT=(243,246,251); MUT=(174,185,201)
def font(s,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def frame(t=1.0):
    W,H=1200,750; im=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(im,"RGBA")
    for i in range(28): d.ellipse([W-420+i*6,-260+i*4,W+80-i*2,240-i*2],fill=A+(7,))
    d.rounded_rectangle([48,44,W-48,H-44],32,fill=CARD+(235,),outline=A+(120,),width=2)
    d.text((88,80),f"ARA {N}",font=font(26,True),fill=A)
    d.text((88,118),TITLE,font=font(50,True),fill=TXT)
    d.text((88,188),SUB,font=font(24),fill=MUT)
    for i,lab in enumerate(["EN","PT","ES"]):
        x=W-330+i*78; d.rounded_rectangle([x,78,x+62,118],20,fill=A+(255,) if i==0 else (30,38,56,255))
        d.text((x+16,87),lab,font=font(20,True),fill=(10,12,18) if i==0 else TXT)
    x0,y0,x1,y1=88,258,W-88,540
    if HERO=="arena":
        d.rounded_rectangle([x0+80,y0+10,x1-80,y1-10],18,outline=A,width=6)
        d.line([W//2,y0+10,W//2,y1-10],fill=A,width=3)
        for i,lab in enumerate(["A","K","E","H","C","M","B","F"]):
            px=[W//2,x1-260,x1-58,x1-260,W//2,x0+260,x0+58,x0+260][i]
            py=[y0-2,y0-2,(y0+y1)//2,y1+2,y1+2,y1+2,(y0+y1)//2,y0-2][i]
            d.ellipse([px-24,py-24,px+24,py+24],fill=BG,outline=A,width=4)
            d.text((px-9,py-14),lab,font=font(24,True),fill=A)
        for i,v in enumerate([20,18,6]):
            d.rounded_rectangle([x0+170,y0+70+i*62,x0+170+560*v/20*t,y0+108+i*62],19,fill=A+(130+50*i,))
    elif HERO=="chess":
        for r in range(8):
            for c in range(8):
                x,y=430+c*44,y0+r*35
                d.rectangle([x,y,x+44,y+35],fill=A+(110,) if (r+c)%2 else (255,255,255,26))
        for i,v in enumerate([99,45,45,36]):
            d.rounded_rectangle([x0,y0+20+i*64,x0+290*v/99*t,y0+52+i*64],16,fill=A+(140+30*i,))
    elif HERO=="goban":
        gx,gy,step=330,y0+6,42
        for i in range(13):
            d.line([gx+i*step,gy,gx+i*step,gy+12*step],fill=(255,255,255,70),width=2)
            d.line([gx,gy+i*step,gx+12*step,gy+i*step],fill=(255,255,255,70),width=2)
        seed=1768
        def rnd():
            nonlocal seed; seed=(seed*1103515245+12345)%2147483648; return seed/2147483648
        used=set()
        for i in range(int(96*t)):
            while True:
                cx,cy=int(rnd()*13),int(rnd()*13)
                if (cx,cy) not in used: used.add((cx,cy)); break
            px,py=gx+cx*step,gy+cy*step
            d.ellipse([px-17,py-17,px+17,py+17],fill=(11,18,32) if i<48 else (248,250,252),outline=A,width=2)
    elif HERO=="draft":
        for i in range(5):
            y=y0+8+i*54
            d.rounded_rectangle([x0+40,y,x0+470,y+40],20,fill=A+(255,) if i<5*t else (255,255,255,20))
            d.text((x0+70,y+8),f"PICK {i+1}",font=font(22,True),fill=(20,16,10))
            d.rounded_rectangle([x0+540,y,x1-40,y+40],20,fill=(248,113,113,235) if i<4*t else (255,255,255,20))
            d.text((x0+570,y+8),f"BAN {i+1}",font=font(22,True),fill=(69,10,10))
    else:
        for i,v in enumerate([3720,3815,3540]):
            h=240*v/3815*t; x=x0+120+i*300
            d.rounded_rectangle([x,y1-h,x+180,y1],max(2,min(16,int(h//2))),fill=A+(120+55*i,))
            d.text((x+28,y1-h-38),f"{v}s",font=font(26,True),fill=TXT)
        for i in range(12):
            d.rounded_rectangle([x0+i*86,y0-6+((i*37)%40),x0+i*86+52,y0+8+((i*37)%40)],7,fill=A+(70+(i*13)%110,))
    for i,(lab,val) in enumerate(METRICS):
        x=88+i*348; d.rounded_rectangle([x,612,x+316,690],20,fill=(12,17,28),outline=(51,65,85))
        d.text((x+22,626),lab,font=font(19),fill=MUT); d.text((x+22,650),val,font=font(31,True),fill=TXT)
    return im
if __name__=="__main__":
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(0.15+0.85*i/11) for i in range(12)]+[frame(1.0)]*4
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
