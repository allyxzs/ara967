#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL a partir da
saída REAL de `./bin/ara967 demo`. Cena: diorama de bacia em caixa de
vidro — morros, rio serpenteando, árvores, sol; etiquetas ao lado.
Simulação rotulada, como no resto do agente."""
import math
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
L, A = 820, 460
FD = "/usr/share/fonts/truetype/dejavu/"
SERIF_B = lambda t: ImageFont.truetype(FD + "DejaVuSerif-Bold.ttf", t)  # noqa: E731
SERIF_I = lambda t: ImageFont.truetype(FD + "DejaVuSerif.ttf", t)  # noqa: E731
MONO = lambda t: ImageFont.truetype(FD + "DejaVuSansMono.ttf", t)  # noqa: E731


def ler_demo():
    saida = subprocess.run([str(RAIZ / "bin" / "ara967"), "demo"],
                           capture_output=True, text=True, check=True, cwd=RAIZ).stdout
    m = re.search(r"ultimo_mes: (\S+) chuva_mm=([\d.]+) rio_m=([\d.]+)±([\d.]+) "
                  r"especies=(\d+) cobertura_pct=([\d.]+) temp_c=([\d.]+)", saida)
    s = re.search(r"saude_brinquedo: ([\d.]+)", saida)
    if not m or not s:
        sys.exit("demo inesperada")
    return {"mes": m.group(1), "chuva": float(m.group(2)), "rio": float(m.group(3)),
            "inc": float(m.group(4)), "esp": int(m.group(5)),
            "cob": float(m.group(6)), "temp": float(m.group(7)),
            "saude": float(s.group(1))}


def cena(d, frac=1.0):
    img = Image.new("RGB", (L, A), (223, 230, 210))
    dr = ImageDraw.Draw(img, "RGBA")
    dr.text((30, 16), "ARA 967 · Ecossistemas em Dados", font=SERIF_B(26), fill=(39, 68, 52))
    dr.text((30, 50), "diorama de bacia em caixa de vidro — simulação rotulada",
            font=SERIF_I(14), fill=(92, 107, 78))
    # vitrine de madeira
    dr.rounded_rectangle([28, 84, 540, 402], 8, fill=(138, 107, 66))
    dr.rectangle([42, 98, 526, 388], fill=(207, 228, 226))
    # céu, sol, nuvens
    dr.ellipse([448, 112, 500, 164], fill=(232, 182, 76), outline=(201, 151, 58), width=3)
    for cx, cy, rx in [(130, 128, 52), (300, 116, 42)]:
        dr.ellipse([cx - rx, cy - 16, cx + rx, cy + 16], fill=(255, 255, 255, 235))
    # morros
    dr.polygon([(42, 388), (42, 300), (170, 205), (310, 262), (430, 215),
                (526, 252), (526, 388)], fill=(122, 154, 99))
    dr.polygon([(42, 388), (42, 338), (210, 272), (380, 318), (526, 292),
                (526, 388)], fill=(82, 112, 74))
    # rio serpenteando (largura ~ nível simulado, cresce com frac)
    larg = (10 + d["rio"] * 7) * (0.4 + 0.6 * frac)
    pontos = [(292, 238), (318, 292), (296, 338), (322, 388)]
    for (x1, y1), (x2, y2) in zip(pontos, pontos[1:]):
        dr.line([x1, y1, x2, y2], fill=(61, 126, 166), width=int(larg))
    for x, y in pontos:
        dr.ellipse([x - larg / 2, y - larg / 2, x + larg / 2, y + larg / 2],
                   fill=(61, 126, 166))
    # árvores conforme cobertura
    n = int(d["cob"] / 4 * frac) + 2
    for i in range(n):
        x = 62 + (i * 173) % 440
        y = 262 + (i * 67) % 108
        if 262 < x < 352:
            continue
        r = 12 + (i * 7) % 9
        dr.rectangle([x - 2, y, x + 3, y + 15], fill=(93, 70, 48))
        dr.ellipse([x - r, y - r - 8, x + r, y + r - 8],
                   fill=(70, 96, 60) if i % 3 else (95, 127, 85))
    # reflexo do vidro + placa
    dr.polygon([(90, 98), (170, 98), (96, 388), (52, 388)], fill=(255, 255, 255, 60))
    dr.rounded_rectangle([150, 404, 418, 432], 3, fill=(243, 236, 217),
                         outline=(169, 143, 95))
    dr.text((284, 410), "BACIA HIDROGRÁFICA · ESPÉCIME Nº 967",
            font=MONO(12), fill=(67, 48, 31), anchor="ma")
    # etiquetas de espécime
    etiquetas = [(f"{d['mes']}", "último mês simulado"),
                 (f"{d['rio']:.2f}±{d['inc']:.2f} m", "nível do rio fictício"),
                 (f"{d['chuva']:.0f} mm", "chuva do mês"),
                 (f"{d['esp']}", "espécies observadas"),
                 (f"{d['cob']:.1f} %", "cobertura florestal"),
                 (f"{d['saude']:.1f} / 100", "saúde de brinquedo")]
    for i, (valor, rotulo) in enumerate(etiquetas):
        x = 566 + (i % 2) * 122
        y = 92 + (i // 2) * 104
        dr.rounded_rectangle([x, y, x + 114, y + 90], 3, fill=(255, 250, 240),
                             outline=(201, 181, 134))
        dr.rectangle([x, y, x + 114, y + 6], fill=(61, 126, 166))
        dr.text((x + 8, y + 16), valor, font=SERIF_B(15), fill=(39, 68, 52))
        for j, palavra in enumerate(rotulo.split(" / ")):
            dr.text((x + 8, y + 44 + j * 15), palavra, font=SERIF_I(10),
                    fill=(107, 90, 62))
    dr.text((566, 410), "bacia fictícia · incerteza explícita",
            font=SERIF_I(12), fill=(92, 107, 78))
    return img


def main():
    d = ler_demo()
    cena(d).save(RAIZ / "assets" / "print.png")
    quadros = [cena(d, frac=(i + 1) / 12) for i in range(12)]
    quadros += [cena(d)] * 4
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460)")


if __name__ == "__main__":
    main()
