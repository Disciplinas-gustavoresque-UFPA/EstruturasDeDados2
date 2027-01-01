"""Gera a página da regressão linear simples, pronta para abrir com dois cliques.

Uso (na pasta web/regressao_linear):

    python3 gerar_pagina.py

O que o script faz:
1. compila a ponte (pasta `ponte`) para WebAssembly, com o Cargo;
2. embute o arquivo .wasm (em base64) e o exemplo de notas dentro de
   `pagina.html`;
3. grava o resultado em `regressao_linear.html`.

O .wasm vai dentro da página porque o navegador não deixa uma página aberta
como arquivo (file://) baixar outro arquivo ao lado dela.
Pré-requisito: `rustup target add wasm32-unknown-unknown` (uma vez só).
"""

import base64
import json
import pathlib
import subprocess

AQUI = pathlib.Path(__file__).resolve().parent
PONTE = AQUI / "ponte"

subprocess.run(
    ["cargo", "build", "--release", "--target", "wasm32-unknown-unknown"],
    cwd=PONTE,
    check=True,
)
wasm = (PONTE / "target/wasm32-unknown-unknown/release/ponte_regressao.wasm").read_bytes()
notas = (AQUI / "exemplos/notas_ficticias.csv").read_text(encoding="utf-8").strip()

modelo = (AQUI / "pagina.html").read_text(encoding="utf-8")
# json.dumps gera um texto JavaScript válido (aspas e quebras de linha protegidas);
# tiramos as aspas das pontas porque o modelo já as tem.
pagina = modelo.replace("%WASM_BASE64%", base64.b64encode(wasm).decode("ascii")).replace(
    "%NOTAS_CSV%", json.dumps(notas)[1:-1]
)
destino = AQUI / "regressao_linear.html"
destino.write_text(pagina, encoding="utf-8")
print(f"Página gerada: {destino} ({len(wasm):,} bytes de WebAssembly)".replace(",", "."))
