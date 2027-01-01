disjoin Set union / union find
1. Para que serve
Gerencia uma coleção de conjuntos disjuntos (sem elementos em comum) de forma quase constante — complexidade amortizada $O(\alpha(n))$ — utilizando as heurísticas de compressão de caminho (path compression) na busca e união por tamanho (union by size) na mesclagem. Permite unir grupos e verificar rapidamente se dois elementos pertencem ao mesmo componente.

2. Como usar

Compile e execute o arquivo (inicializado por padrão com 15 elementos, índices 0 a 14):

Comandos disponíveis no terminal interativo:

    -union <a> <b>: une os conjuntos que contêm a e b
    -connected <a> <b>: retorna true se a e b estiverem no mesmo grupo
    -find <x>: exibe o elemento representante (raiz) do conjunto de x
    -size <x>: exibe a quantidade de elementos no conjunto de x
    -count: mostra o total de conjuntos disjuntos ativos
    -sair: encerra o programa

3. Aplicação prática

    Algoritmos em grafos: detecção de ciclos em grafos não direcionados e cálculo da Árvore Geradora Mínima (algoritmo de Kruskal).

    Redes e conectividade: verificação em tempo real de roteamento entre nós de rede, agrupamento de amigos em redes sociais ou detecção de componentes conectados em processamento de imagens