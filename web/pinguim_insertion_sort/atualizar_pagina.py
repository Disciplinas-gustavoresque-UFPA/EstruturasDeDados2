"""Compila a ponte para WebAssembly e atualiza o index.html.

Troca só duas linhas do index.html: o WebAssembly (em base64) e o código do
insertion_sort mostrado na tela. Rode de novo sempre que o algoritmo mudar.
"""

import base64
import json
import pathlib
import re
import subprocess

AQUI = pathlib.Path(__file__).resolve().parent
ALGORITMO = AQUI.parents[1] / "src" / "sorting" / "insertion_sort.rs"
PAGINA = AQUI / "index.html"

subprocess.run(
    ["cargo", "build", "--release", "--target", "wasm32-unknown-unknown"],
    cwd=AQUI / "ponte",
    check=True,
)
wasm = AQUI / "ponte" / "target" / "wasm32-unknown-unknown" / "release" / "ponte_insertion_sort.wasm"
wasm64 = base64.b64encode(wasm.read_bytes()).decode()

# Só a função, sem os testes.
codigo = ALGORITMO.read_text(encoding="utf-8").split("#[cfg(test)]")[0].rstrip().splitlines()

pagina = PAGINA.read_text(encoding="utf-8")
pagina = re.sub(r'^const WASM = ".*";$', lambda _: f'const WASM = "{wasm64}";', pagina, count=1, flags=re.M)
pagina = re.sub(r"^const CODIGO = .*;$", lambda _: f"const CODIGO = {json.dumps(codigo, ensure_ascii=False)};", pagina, count=1, flags=re.M)
PAGINA.write_text(pagina, encoding="utf-8")
print("index.html atualizado")
