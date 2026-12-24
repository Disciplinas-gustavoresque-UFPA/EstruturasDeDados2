import csv
import matplotlib.pyplot as plt

arquivos = []
taxas = []
tempo_comp = []
tempo_decomp = []

with open("benchmarks/resultados.csv", newline="", encoding="utf-8") as f:
    reader = csv.DictReader(f)
    for row in reader:
        arquivos.append(row["arquivo"].split("/")[-1])
        taxas.append(float(row["taxa_pct"]))
        tempo_comp.append(int(row["tempo_comp_us"]))
        tempo_decomp.append(int(row["tempo_decomp_us"]))

# Gráfico 1: Taxa de compressão (% do tamanho original — quanto menor, melhor)
plt.figure(figsize=(7, 4))
plt.bar(arquivos, taxas, color="seagreen")
plt.axhline(100, color="gray", linestyle="--", label="Tamanho original (100%)")
plt.ylabel("Tamanho comprimido / original (%)")
plt.title("Taxa de Compressão LZW por Tipo de Arquivo")
plt.legend()
plt.tight_layout()
plt.savefig("benchmarks/taxa_compressao.png", dpi=150)

# Gráfico 2: Tempo de compressão vs descompressão
x = range(len(arquivos))
largura = 0.35

plt.figure(figsize=(7, 4))
plt.bar([i - largura / 2 for i in x], tempo_comp, width=largura, label="Compressão")
plt.bar([i + largura / 2 for i in x], tempo_decomp, width=largura, label="Descompressão")
plt.xticks(list(x), arquivos)
plt.ylabel("Tempo (µs)")
plt.title("Tempo de Execução LZW (modo --release)")
plt.legend()
plt.tight_layout()
plt.savefig("benchmarks/tempo_execucao.png", dpi=150)

print("Gráficos salvos em benchmarks/")