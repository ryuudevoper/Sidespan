"""Atualiza os ícones dos contribuidores no fim dos READMEs.

Lê da entrada padrão uma linha "login<TAB>id" por pessoa e troca o que está entre as marcas.
Quem já está no README continua lá, porque o GitHub pode demorar para incluir alguém novo na lista.
"""

import re
import sys
from pathlib import Path

BLOCO = re.compile("<!-- contribuidores:inicio -->\n(.*?)<!-- contribuidores:fim -->", re.S)
PESSOA = re.compile(r'github\.com/([\w-]+)"><img src="https://avatars\.githubusercontent\.com/u/(\d+)')

lista = {num: login for login, num in (linha.split("\t") for linha in sys.stdin.read().splitlines() if linha.strip())}

for nome in ("README.md", "README.en.md", "README.es.md"):
    arquivo = Path(nome)
    texto = arquivo.read_bytes().decode("utf-8")
    blocos = BLOCO.findall(texto)
    if len(blocos) != 1:
        sys.exit(f"{nome}: esperava um par de marcas, achei {len(blocos)}.")
    # O número da conta não muda quando a pessoa troca de nome no GitHub.
    pessoas = lista | {num: login for login, num in PESSOA.findall(blocos[0]) if num not in lista}
    icones = "".join(
        f'<a href="https://github.com/{login}"><img src="https://avatars.githubusercontent.com/u/{num}?s=96" '
        f'width="48" height="48" alt="{login}" title="{login}"></a>\n'
        for num, login in pessoas.items()
    )
    novo = BLOCO.sub(lambda _: f"<!-- contribuidores:inicio -->\n{icones}<!-- contribuidores:fim -->", texto)
    arquivo.write_bytes(novo.encode("utf-8"))
