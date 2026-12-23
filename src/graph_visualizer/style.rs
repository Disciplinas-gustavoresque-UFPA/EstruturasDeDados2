use crate::graph_core::{EdgeId, Graph, NodeId};

/// Cor RGBA simples para desacoplar bibliotecas consumidoras do backend grafico.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const DARK_BG: Self = Self::rgb(15, 23, 42);
    pub const SLATE: Self = Self::rgb(100, 116, 139);
    pub const NODE_DEFAULT: Self = Self::rgb(51, 65, 85);
    pub const NODE_BORDER: Self = Self::rgb(148, 163, 184);
    pub const CYAN: Self = Self::rgb(34, 211, 238);
    pub const EMERALD: Self = Self::rgb(16, 185, 129);
    pub const AMBER: Self = Self::rgb(245, 158, 11);
    pub const CORAL: Self = Self::rgb(249, 115, 22);
    pub const RED: Self = Self::rgb(239, 68, 68);
    pub const VIOLET: Self = Self::rgb(168, 85, 247);
    pub const GOLD: Self = Self::rgb(250, 204, 21);
    pub const WHITE: Self = Self::rgb(248, 250, 252);

    /// Cria uma cor opaca (`a = 255`).
    #[inline]
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Cria uma cor com canal alfa explicito.
    #[inline]
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Retorna a mesma cor com novo valor de alfa (`0..=255`).
    #[inline]
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Interpola linearmente duas cores para `t` em `[0.0, 1.0]`.
    #[must_use]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Mapa de calor para intensidades normalizadas `t` em `[0.0, 1.0]`
    /// (ideal para niveis de feromonio no ACO): slate -> ciano -> ambar -> vermelho/ouro.
    #[must_use]
    pub fn heat(t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        if t < 0.33 {
            Self::SLATE.lerp(Self::CYAN, t / 0.33)
        } else if t < 0.66 {
            Self::CYAN.lerp(Self::AMBER, (t - 0.33) / 0.33)
        } else {
            Self::AMBER.lerp(Self::RED, (t - 0.66) / 0.34)
        }
    }
}

/// Estilo visual de um vertice.
#[derive(Clone, Debug)]
pub struct NodeStyle {
    pub color: Color,
    pub border_color: Color,
    pub border_width: f32,
    pub radius: f32,
    pub glow: Option<Color>,
    pub pulse: bool,
    pub label: Option<String>,
}

impl Default for NodeStyle {
    fn default() -> Self {
        Self {
            color: Color::NODE_DEFAULT,
            border_color: Color::NODE_BORDER,
            border_width: 2.0,
            radius: 20.0,
            glow: None,
            pulse: false,
            label: None,
        }
    }
}

/// Estilo visual de uma aresta.
#[derive(Clone, Debug)]
pub struct EdgeStyle {
    pub color: Color,
    pub width: f32,
    pub opacity: f32,
    pub glow: Option<Color>,
    pub dashed: bool,
    pub flow_speed: f32,
    pub label: Option<String>,
}

impl Default for EdgeStyle {
    fn default() -> Self {
        Self {
            color: Color::SLATE,
            width: 2.0,
            opacity: 0.75,
            glow: None,
            dashed: false,
            flow_speed: 0.0,
            label: None,
        }
    }
}

/// Estado visual de um grafo inteiro, indexado em `O(1)` por `NodeId` e `EdgeId`.
///
/// Projetado para que bibliotecas externas (como Dijkstra e ACO) alterem
/// highlights, brilho, pulso, fluxo e mapas de feromonio em tempo real.
#[derive(Clone, Debug)]
pub struct GraphStyle {
    nodes: Vec<NodeStyle>,
    edges: Vec<EdgeStyle>,
    status_text: String,
}

impl GraphStyle {
    /// Cria um estilo padrao dimensionado para `graph`.
    #[must_use]
    pub fn for_graph<N, E>(graph: &Graph<N, E>) -> Self {
        Self {
            nodes: vec![NodeStyle::default(); graph.node_count()],
            edges: vec![EdgeStyle::default(); graph.edge_count()],
            status_text: String::new(),
        }
    }

    #[cfg(feature = "graph-visualizer")]
    pub(crate) fn ensure_sizes<N, E>(&mut self, graph: &Graph<N, E>) {
        if self.nodes.len() < graph.node_count() {
            self.nodes.resize(graph.node_count(), NodeStyle::default());
        }
        if self.edges.len() < graph.edge_count() {
            self.edges.resize(graph.edge_count(), EdgeStyle::default());
        }
    }

    /// Restaura todos os vertices e arestas para o estilo padrao.
    pub fn reset(&mut self) {
        for n in &mut self.nodes {
            *n = NodeStyle::default();
        }
        for e in &mut self.edges {
            *e = EdgeStyle::default();
        }
    }

    /// Atenua todo o grafo para destacar apenas os elementos marcados depois.
    pub fn dim_all(&mut self) {
        for n in &mut self.nodes {
            n.color = Color::rgb(30, 41, 59);
            n.border_color = Color::rgb(71, 85, 105);
            n.glow = None;
            n.pulse = false;
        }
        for e in &mut self.edges {
            e.color = Color::SLATE;
            e.width = 1.3;
            e.opacity = 0.25;
            e.glow = None;
            e.flow_speed = 0.0;
        }
    }

    /// Define o texto de status exibido na barra superior da janela.
    pub fn set_status(&mut self, text: impl Into<String>) {
        self.status_text = text.into();
    }

    /// Retorna o texto de status atual.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status_text
    }

    /// Acessa o estilo de um vertice.
    #[must_use]
    pub fn node_style(&self, id: NodeId) -> Option<&NodeStyle> {
        self.nodes.get(id.index())
    }

    /// Acessa mutavelmente o estilo de um vertice.
    pub fn node_style_mut(&mut self, id: NodeId) -> Option<&mut NodeStyle> {
        self.nodes.get_mut(id.index())
    }

    /// Substitui o estilo completo de um vertice.
    pub fn set_node_style(&mut self, id: NodeId, style: NodeStyle) {
        if let Some(slot) = self.nodes.get_mut(id.index()) {
            *slot = style;
        }
    }

    /// Acessa o estilo de uma aresta.
    #[must_use]
    pub fn edge_style(&self, id: EdgeId) -> Option<&EdgeStyle> {
        self.edges.get(id.index())
    }

    /// Acessa mutavelmente o estilo de uma aresta.
    pub fn edge_style_mut(&mut self, id: EdgeId) -> Option<&mut EdgeStyle> {
        self.edges.get_mut(id.index())
    }

    /// Substitui o estilo completo de uma aresta.
    pub fn set_edge_style(&mut self, id: EdgeId, style: EdgeStyle) {
        if let Some(slot) = self.edges.get_mut(id.index()) {
            *slot = style;
        }
    }

    /// Destaca um vertice com cor, borda branca e brilho suave (`glow`).
    pub fn highlight_node(&mut self, id: NodeId, color: Color) {
        if let Some(node) = self.nodes.get_mut(id.index()) {
            node.color = color;
            node.border_color = Color::WHITE;
            node.border_width = 2.8;
            node.glow = Some(color.with_alpha(95));
        }
    }

    /// Destaca um vertice com efeito pulsante animado em tempo real
    /// (ideal para o no sendo expandido no Dijkstra ou origem/destino).
    pub fn highlight_node_pulsing(&mut self, id: NodeId, color: Color) {
        self.highlight_node(id, color);
        if let Some(node) = self.nodes.get_mut(id.index()) {
            node.pulse = true;
        }
    }

    /// Destaca uma aresta com cor, espessura e brilho externo.
    pub fn highlight_edge(&mut self, id: EdgeId, color: Color, width: f32) {
        if let Some(edge) = self.edges.get_mut(id.index()) {
            edge.color = color;
            edge.width = width;
            edge.opacity = 1.0;
            edge.glow = Some(color.with_alpha(80));
            edge.dashed = false;
        }
    }

    /// Destaca uma aresta com particulas animadas de fluxo em tempo real.
    pub fn highlight_edge_flow(&mut self, id: EdgeId, color: Color, width: f32, speed: f32) {
        self.highlight_edge(id, color, width);
        if let Some(edge) = self.edges.get_mut(id.index()) {
            edge.flow_speed = speed;
        }
    }

    /// Estiliza uma aresta como tracejada (ideal para arestas candidatas ou descartadas).
    pub fn highlight_edge_dashed(&mut self, id: EdgeId, color: Color, width: f32) {
        if let Some(edge) = self.edges.get_mut(id.index()) {
            edge.color = color;
            edge.width = width;
            edge.opacity = 0.85;
            edge.glow = None;
            edge.dashed = true;
            edge.flow_speed = 0.0;
        }
    }

    /// Destaca um caminho inteiro (vertices e arestas consecutivas) de uma vez
    /// (ideal para o caminho minimo do Dijkstra ou melhor rota do ACO).
    pub fn highlight_path<N, E>(&mut self, graph: &Graph<N, E>, path: &[NodeId], color: Color) {
        for &node in path {
            self.highlight_node(node, color);
        }
        for pair in path.windows(2) {
            if let Some(edge_id) = graph.find_edge(pair[0], pair[1]) {
                self.highlight_edge_flow(edge_id, color, 4.8, 0.75);
            }
        }
    }

    /// Aplica uma intensidade normalizada (`0.0..=1.0`) em uma aresta, ajustando
    /// cor de calor, largura, opacidade, brilho e fluxo nas trilhas mais fortes.
    pub fn set_edge_intensity(&mut self, id: EdgeId, intensity: f32) {
        let t = intensity.clamp(0.0, 1.0);
        if let Some(edge) = self.edges.get_mut(id.index()) {
            let color = Color::heat(t);
            edge.color = color;
            edge.width = 1.4 + t * 6.0;
            edge.opacity = 0.25 + t * 0.75;
            edge.glow = if t > 0.35 {
                Some(color.with_alpha((t * 110.0) as u8))
            } else {
                None
            };
            edge.dashed = false;
            edge.flow_speed = if t > 0.65 { 0.35 + t * 0.65 } else { 0.0 };
        }
    }

    /// Mapeia diretamente um vetor de feromonios (indexado por `EdgeId::index()`)
    /// para efeitos visuais de mapa de calor, largura, brilho e fluxo.
    ///
    /// Uso tipico no ACO: `style.apply_pheromone_map(&pheromones);`.
    pub fn apply_pheromone_map(&mut self, pheromones: &[f64]) {
        let mut min_val = f64::INFINITY;
        let mut max_val = f64::NEG_INFINITY;

        for &val in pheromones {
            if val.is_finite() {
                min_val = min_val.min(val);
                max_val = max_val.max(val);
            }
        }

        if !min_val.is_finite() || !max_val.is_finite() {
            return;
        }

        let span = max_val - min_val;
        for (idx, &val) in pheromones.iter().enumerate() {
            let normalized = if span <= f64::EPSILON {
                0.5
            } else {
                ((val - min_val) / span).clamp(0.0, 1.0) as f32
            };
            self.set_edge_intensity(EdgeId::new(idx), normalized);
        }
    }
}
