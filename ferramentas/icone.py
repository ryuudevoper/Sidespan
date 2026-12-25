"""Desenha o ícone do Sidespan (monitor com o celular à frente). Uso: python ferramentas/icone.py"""
from pathlib import Path
from PIL import Image, ImageDraw

CLARO, AZUL, FUNDO, BORDA = (236, 236, 239), (142, 163, 204), (31, 32, 35), (58, 59, 66)
raiz = Path(__file__).resolve().parent.parent


def desenhar(n):
    s = max(1024, n * 4)
    im = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)

    def ret(x0, y0, x1, y1, r, **k):
        d.rounded_rectangle([int(v * s) for v in (x0, y0, x1, y1)], int(r * s), **k)

    # Em tamanhos pequenos o traço engrossa para não sumir.
    w = 0.075 if n <= 32 else 0.06
    ret(0, 0, 1, 1, 0.225, fill=BORDA)
    ret(0.02, 0.02, 0.98, 0.98, 0.208, fill=FUNDO)
    ret(0.17, 0.235, 0.76, 0.635, 0.075, outline=CLARO, width=int(w * s))
    ret(0.30, 0.71, 0.56, 0.71 + w, 0.03, fill=CLARO)
    ret(0.575, 0.33, 0.885, 0.82, 0.095, fill=FUNDO)
    ret(0.62, 0.375, 0.84, 0.775, 0.055, fill=AZUL)
    return im.resize((n, n), Image.LANCZOS)


tamanhos = [256, 128, 64, 48, 32, 24, 20, 16]
quadros = [desenhar(n) for n in tamanhos]
quadros[0].save(raiz / "pc/recursos/sidespan.ico", sizes=[(n, n) for n in tamanhos], append_images=quadros[1:])
(raiz / "docs/imagens").mkdir(parents=True, exist_ok=True)
desenhar(256).save(raiz / "docs/imagens/sidespan.png")
