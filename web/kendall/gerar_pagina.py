"""Gera a página da correlação de Kendall, pronta para abrir com dois cliques.

Uso (na pasta web/kendall):

    python3 gerar_pagina.py

O que o script faz:
1. compila a ponte (pasta `ponte`) para WebAssembly, com o Cargo;
2. embute o arquivo .wasm (em base64) dentro de `pagina.html`;
3. grava o resultado em `kendall.html`.

O .wasm vai dentro da página porque o navegador não deixa uma página aberta
como arquivo (file://) baixar outro arquivo ao lado dela.
Pré-requisito: `rustup target add wasm32-unknown-unknown` (uma vez só).
"""

import base64
import pathlib
import subprocess

AQUI = pathlib.Path(__file__).resolve().parent
PONTE = AQUI / "ponte"

subprocess.run(
    ["cargo", "build", "--release", "--target", "wasm32-unknown-unknown"],
    cwd=PONTE,
    check=True,
)
wasm = (PONTE / "target/wasm32-unknown-unknown/release/ponte_kendall.wasm").read_bytes()
modelo = (AQUI / "pagina.html").read_text(encoding="utf-8")
pagina = modelo.replace("%WASM_BASE64%", base64.b64encode(wasm).decode("ascii"))
destino = AQUI / "kendall.html"
destino.write_text(pagina, encoding="utf-8")
print(f"Página gerada: {destino} ({len(wasm):,} bytes de WebAssembly)".replace(",", "."))
