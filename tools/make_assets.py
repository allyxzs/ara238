"""Gera print.png e demo.gif do ARA 238 com PIL (papel-jornal invertido)."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)
W, H = 1200, 750
FUNDO, CREME, SUAVE, LINHA, VERMELHO, VERDE = (
    (12, 12, 12), (245, 238, 221), (184, 168, 136), (87, 79, 61),
    (255, 90, 90), (159, 214, 110))


def fonte(tamanho, negrito=False, serifada=False):
    if serifada:
        nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"]
    else:
        nomes = ["DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        for nome in nomes:
            caminho = base + nome
            if os.path.exists(caminho):
                return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def quadro(itens_ok):
    img = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(img)
    d.text((48, 36), "O Jornal do Bairro", font=fonte(34, True, True), fill=CREME)
    d.text((1152, 52), "ARA 238 · edição local · 2380", font=fonte(17),
           fill=SUAVE, anchor="ra")
    d.line([48, 92, 1152, 92], fill=CREME, width=3)
    d.line([48, 98, 1152, 98], fill=CREME, width=1)
    for i, rotulo in enumerate(["Pauta do dia", "Checagem", "Fontes", "Ética"]):
        x = 48 + i * 168
        d.rounded_rectangle([x, 116, x + 152, 154], 19,
                            fill=CREME if i == 0 else FUNDO,
                            outline=LINHA, width=1)
        d.text((x + 76, 135), rotulo, font=fonte(16, i == 0),
               fill=FUNDO if i == 0 else SUAVE, anchor="mm")
    d.text((48, 176), "Mutirão reforma a quadra do", font=fonte(46, True, True), fill=CREME)
    d.text((48, 232), "Jardim Aurora no sábado", font=fonte(46, True, True), fill=CREME)
    d.text((48, 296), "Moradores, escola e prefeitura dividem material e mão de obra.",
           font=fonte(20, serifada=True), fill=SUAVE)
    colunas = [
        "A quadra poliesportiva do Jardim",
        "Aurora, fechada desde março de",
        "2026, será reformada em mutirão",
        "neste sábado, a partir das 8h.",
        "Cerca de 120 voluntários já",
        "confirmaram presença, segundo a",
        "associação de moradores.",
    ]
    colunas2 = [
        "A prefeitura fornecerá tinta,",
        "redes novas e um engenheiro.",
        "Os alunos voltam a usar a quadra",
        "nas aulas de educação física a",
        "partir de segunda-feira, disse a",
        "diretora da escola municipal.",
    ]
    for i, linha in enumerate(colunas):
        d.text((48, 348 + i * 30), linha, font=fonte(19, serifada=True), fill=CREME)
    for i, linha in enumerate(colunas2):
        d.text((420, 348 + i * 30), linha, font=fonte(19, serifada=True), fill=CREME)
    d.rectangle([48, 586, 470, 644], outline=CREME, width=2)
    d.text((259, 615), "85/100 · PRONTA PARA PUBLICAR", font=fonte(19, True),
           fill=CREME, anchor="mm")
    x0 = 790
    d.text((x0, 348), "CHECKLIST DE CHECAGEM", font=fonte(16, True), fill=CREME)
    d.line([x0, 376, 1152, 376], fill=LINHA, width=1)
    itens = ["2+ fontes independentes", "Outro lado ouvido", "Dados conferidos",
             "Foto creditada", "Manchete fiel", "Lide completo",
             "Sem dados pessoais"]
    for i, rotulo in enumerate(itens):
        y = 392 + i * 36
        ok = i < itens_ok and i < 6
        sinal = "✓" if ok else ("✗" if i == 6 else "·")
        d.text((x0, y), sinal, font=fonte(20, True), fill=VERDE if ok else VERMELHO)
        d.text((x0 + 32, y + 2), rotulo, font=fonte(18), fill=CREME)
    d.text((48, 686), "ARA 238 · Jornalismo Comunitário — checagem e ética, 100% local",
           font=fonte(19, True), fill=CREME)
    return img


def main():
    quadro(7).save(os.path.join(ASSETS, "print.png"))
    quadros = [quadro(i) for i in range(1, 9)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=520, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
