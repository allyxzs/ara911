#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando a academia
antiga do ARA 911 com os valores reais da demo (lidos do JSON do próprio
binário): o atleta sobe a escada de treino quadro a quadro, a curva de
recompensa é riscada a giz no quadro-negro, a deriva e a detecção são
marcadas e os halteres mostram as puxadas finais."""
import json
import pathlib
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
W, H = 820, 460

PAREDE = (70, 82, 63)
PAREDE_ESCURA = (60, 71, 54)
MADEIRA = (122, 87, 51)
MADEIRA_CLARA = (154, 116, 72)
MADEIRA_ESCURA = (74, 52, 32)
QUADRO = (38, 49, 42)
GIZ = (242, 236, 216)
GIZ_VERDE = (207, 224, 192)
GIZ_FRACO = (157, 184, 148)
CURVA_JANELA = (143, 201, 127)
OURO = (232, 200, 119)
VERMELHO_GIZ = (217, 138, 128)
FERRO = (38, 38, 38)
PELE = (232, 195, 154)
CAMISA = (124, 63, 42)
CALCA = (46, 70, 56)


def fonte(tamanho, negrito=False):
    candidatos = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for c in candidatos:
        if pathlib.Path(c).exists():
            return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def mono(tamanho, negrito=False):
    nome = "DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"
    c = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if pathlib.Path(c).exists():
        return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def valores_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara911"), "simular", "--json"],
        capture_output=True, text=True, check=True,
    ).stdout
    return json.loads(saida)


def fmt(v, casas=3):
    return f"{v:.{casas}f}".replace(".", ",")


def desenhar_atleta(d, x, y):
    """Atleta de costas subindo, haltere na mão direita; (x, y) = pés."""
    d.ellipse([x + 8, y - 92, x + 28, y - 72], fill=PELE, outline=MADEIRA_ESCURA, width=2)
    d.line([x + 17, y - 72, x + 13, y - 42], fill=CAMISA, width=9)
    d.line([x + 13, y - 42, x + 2, y - 18, x, y], fill=CALCA, width=7, joint="curve")
    d.line([x + 13, y - 42, x + 28, y - 24, x + 34, y - 6], fill=CALCA, width=7, joint="curve")
    d.line([x + 16, y - 66, x + 36, y - 54], fill=PELE, width=6)
    d.line([x + 16, y - 66, x - 2, y - 50], fill=PELE, width=6)
    # haltere de ferro
    d.rectangle([x + 32, y - 57, x + 46, y - 51], fill=(61, 61, 61))
    d.ellipse([x + 25, y - 63, x + 39, y - 45], fill=FERRO, outline=(16, 16, 16), width=2)
    d.ellipse([x + 41, y - 63, x + 55, y - 45], fill=FERRO, outline=(16, 16, 16), width=2)


def cena(v, quadro, total=12):
    img = Image.new("RGB", (W, H), PAREDE)
    d = ImageDraw.Draw(img)
    # parede de tijolos pintada de verde
    for y in range(0, H, 56):
        d.line([0, y, W, y], fill=PAREDE_ESCURA, width=2)
    for x in range(59, W, 118):
        d.line([x, 0, x, H], fill=(64, 76, 57), width=1)
    # chão de tábuas
    d.rectangle([0, H - 40, W, H], fill=(90, 63, 36))
    d.line([0, H - 40, W, H - 40], fill=MADEIRA_ESCURA, width=5)
    for x in range(0, W, 92):
        d.line([x, H - 40, x, H], fill=MADEIRA_ESCURA, width=2)

    # placa pintada
    d.rectangle([196, 10, 624, 66], fill=(38, 49, 42), outline=GIZ, width=2)
    d.text((410, 16), "ACADEMIA  ARA 911", font=fonte(24), fill=GIZ, anchor="ma")
    d.text((410, 44), "aprendizado contínuo — escada de treino",
           font=fonte(13), fill=GIZ_VERDE, anchor="ma")

    curva = v["curva"]
    # progresso do quadro: quantos pontos da curva já foram riscados
    n_pontos = max(2, round(len(curva) * (quadro + 1) / total))
    pontos = curva[:n_pontos]
    passo_atual = pontos[-1]["passo"]

    # escada de madeira à esquerda: 10 degraus numerados a giz
    base_x, base_y = 18, 392
    degrau_alcancado = max(0, min(9, round(pontos[-1]["media_janela"] * 10) - 1))
    for i in range(10):
        x = base_x + i * 30
        y = base_y - i * 27
        cor = MADEIRA_CLARA if i <= degrau_alcancado else MADEIRA
        d.rectangle([x, y, x + 78, y + 15], fill=cor, outline=MADEIRA_ESCURA, width=2)
        d.line([x + 6, y + 4, x + 42, y + 4], fill=(242, 236, 216), width=2)
        d.text((x + 70, y + 1), str(i + 1), font=mono(13, True),
               fill=(255, 233, 168) if i <= degrau_alcancado else GIZ, anchor="ra")
    # corrimão de ferro
    d.line([base_x, base_y - 52, base_x + 9 * 30 + 62, base_y - 9 * 27 - 52],
           fill=FERRO, width=6)
    # atleta no degrau alcançado
    ax = base_x + degrau_alcancado * 30 + 14
    ay = base_y - degrau_alcancado * 27
    desenhar_atleta(d, ax, ay)
    # poeira de giz nos degraus já pisados
    for i in range(degrau_alcancado + 1):
        x = base_x + i * 30
        y = base_y - i * 27
        for k in range(3):
            px = x + 12 + ((i * 17 + k * 23) % 60)
            d.ellipse([px, y - 3 - k * 2, px + 3, y - k * 2], fill=GIZ)

    # quadro-negro de treino à direita
    qx0, qy0, qx1, qy1 = 408, 78, 796, 392
    d.rectangle([qx0 - 8, qy0 - 8, qx1 + 8, qy1 + 8], fill=MADEIRA, outline=MADEIRA_ESCURA, width=2)
    d.rectangle([qx0, qy0, qx1, qy1], fill=QUADRO)
    d.text((qx0 + 16, qy0 + 10), "QUADRO DE TREINO", font=fonte(19), fill=GIZ)
    d.text((qx0 + 16, qy0 + 36),
           f"{v['passos']} passos · epsilon {fmt(v['epsilon'], 2)} · seed {v['seed']}",
           font=mono(13), fill=GIZ_VERDE)

    # gráfico da curva a giz
    gx0, gx1, gy0, gy1 = qx0 + 44, qx1 - 18, qy0 + 74, qy0 + 196
    for m in (0.0, 0.25, 0.5, 0.75, 1.0):
        y = gy1 - m * (gy1 - gy0)
        for x in range(int(gx0), int(gx1), 10):
            d.line([x, y, x + 5, y], fill=(61, 74, 64), width=1)
        d.text((gx0 - 6, y), fmt(m, 2), font=mono(11), fill=GIZ_FRACO, anchor="rm")
    d.line([gx0, gy0, gx0, gy1, gx1, gy1], fill=GIZ_VERDE, width=2)

    def px(passo):
        return gx0 + passo / v["passos"] * (gx1 - gx0)

    def py(media):
        return gy1 - max(0.0, min(1.0, media)) * (gy1 - gy0)

    if v["deriva"] is not None and passo_atual >= v["deriva"]:
        x = px(v["deriva"])
        for y in range(int(gy0), int(gy1), 12):
            d.line([x, y, x, y + 7], fill=VERMELHO_GIZ, width=2)
        d.text((x, gy0 - 18), f"deriva {v['deriva'] + 1}", font=mono(12, True),
               fill=VERMELHO_GIZ, anchor="ma")
    if v["deteccao"] is not None and passo_atual >= v["deteccao"]:
        x = px(v["deteccao"])
        d.line([x, gy0, x, gy1], fill=OURO, width=2)
        d.text((x + 4, gy0 + 2), f"detectada {v['deteccao']}", font=mono(12, True),
               fill=OURO)
    for chave, cor, largura in (("media_janela", CURVA_JANELA, 2),
                                ("media_acumulada", GIZ, 3)):
        linha = [(px(p["passo"]), py(p[chave])) for p in pontos]
        if len(linha) > 1:
            d.line(linha, fill=cor, width=largura, joint="curve")
    d.text((gx0, gy1 + 8), "— média acumulada   — janela (100)",
           font=mono(12), fill=GIZ_VERDE)

    # placar a giz (valores finais só no último quadro; antes, o parcial)
    if quadro == total - 1:
        linhas = [
            f"recompensa {v['recompensa_total']}/{v['passos']} · média {fmt(v['media'])}",
            f"regret {fmt(v['regret'], 2)} · oráculo {fmt(v['oraculo_esperado'], 2)}",
            f"preferido: haltere {v['braco_preferido']}",
        ]
    else:
        linhas = [
            f"passo {passo_atual} de {v['passos']}…",
            f"média da janela {fmt(pontos[-1]['media_janela'])}",
            f"regret até aqui {fmt(pontos[-1]['regret_acumulado'], 2)}",
        ]
    for i, linha in enumerate(linhas):
        d.text((qx0 + 16, gy1 + 34 + i * 24), linha, font=mono(15, i == 0), fill=GIZ)

    # halteres no chão, com as puxadas (barras crescem com o treino)
    max_pux = max(b["puxadas"] for b in v["bracos"]) or 1
    frac = (quadro + 1) / total
    for i, b in enumerate(v["bracos"]):
        x = 30 + i * 76
        tam = 10 + int(int(b["nome"].split()[0]) * 0.7)
        cy = 426
        d.ellipse([x, cy - tam // 2, x + tam, cy + tam // 2], fill=FERRO, outline=(16, 16, 16))
        d.rectangle([x + tam, cy - 3, x + tam + 16, cy + 3], fill=(61, 61, 61))
        d.ellipse([x + tam + 16, cy - tam // 2, x + 2 * tam + 16, cy + tam // 2],
                  fill=FERRO, outline=(16, 16, 16))
        cor = OURO if b["nome"] == v["braco_preferido"] and quadro == total - 1 else GIZ_FRACO
        d.rectangle([x, 444, x + 62, 450], fill=(0, 0, 0))
        d.rectangle([x, 444, x + 62 * b["puxadas"] / max_pux * frac, 450], fill=cor)
        d.text((x + 31, 404), b["nome"], font=mono(11, True), fill=cor, anchor="ma")
    if quadro == total - 1:
        d.text((796, 428), "aprendizado de brinquedo · 100% local",
               font=mono(12), fill=GIZ_VERDE, anchor="ra")
    return img


def main():
    v = valores_demo()
    total = 12
    quadros = [cena(v, i, total) for i in range(total)]
    quadros[-1].save(RAIZ / "assets" / "print.png")
    quadros[0].save(
        RAIZ / "assets" / "demo.gif",
        save_all=True,
        append_images=quadros[1:],
        duration=420,
        loop=0,
    )
    print(f"print.png e demo.gif gerados ({total} quadros, {W}x{H}) — "
          f"recompensa {v['recompensa_total']}/{v['passos']}, "
          f"detecção no passo {v['deteccao']}")


if __name__ == "__main__":
    main()
