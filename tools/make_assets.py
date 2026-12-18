#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic): tatami throw arcs."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#facc15"; TITLE = 'Judo Throw Notebook'
SUB = 'Throws, grips and randori arcs on one tatami.'; N = "1759"
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
A = rgb(ACCENT); BG = rgb("#161204"); CARD = rgb("#302808"); TXT = rgb("#fefce8"); MUT = rgb("#d8c690")
def font(s, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, s) if os.path.exists(p) else ImageFont.load_default()
VALS = [12, 8, 12, 14, 16, 12, 15, 10]
CARDS = [('Techniques', '5'), ('Randori Rounds', '3'), ('Ukemi Minutes', '12')]
def frame(t=1.0):
    W, H = 1200, 750; im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im, "RGBA")
    for i in range(28):
        d.ellipse([-220+i*6, -260+i*4, 300-i*2, 250-i*2], fill=A+(7,))
    d.rounded_rectangle([48, 44, W-48, H-44], 32, fill=CARD+(238,), outline=A+(120,), width=2)
    d.text((88, 78), f"ARA {N}", font=font(26, True), fill=A)
    d.text((88, 116), TITLE, font=font(50, True), fill=TXT)
    d.text((88, 184), SUB, font=font(24), fill=MUT)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = W-330+i*78; d.rounded_rectangle([x, 78, x+62, 118], 20, fill=A+(255,) if i == 0 else (40, 40, 48, 255))
        d.text((x+16, 87), lab, font=font(20, True), fill=rgb("#422006") if i == 0 else TXT)
    d.rounded_rectangle([96, 252, W-96, 562], 18, fill=(255,255,255,8), outline=A+(150,), width=3)
    d.rounded_rectangle([W//2-260, 312, W//2+260, 502], 10, outline=A+(90,), width=2)
    shown = max(2, int(round(len(VALS)*t)))
    for i in range(shown):
        x = 150+i*(W-330)/(len(VALS)-1); h = 60+180*VALS[i]/max(VALS)
        d.arc([x, 520-h, x+110, 520], 180, 360, fill=A+(230,), width=7)
        d.ellipse([x-7,513,x+7,527], fill=(254,252,232))

    for i, (lab, val) in enumerate(CARDS):
        x = 88+i*348; d.rounded_rectangle([x, 612, x+316, 690], 20, fill=BG, outline=A+(110,))
        d.text((x+22, 626), lab, font=font(19), fill=MUT); d.text((x+22, 650), val, font=font(32, True), fill=TXT)
    return im
if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(0.15+0.85*i/11) for i in range(12)] + [frame(1.0)]*4
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
