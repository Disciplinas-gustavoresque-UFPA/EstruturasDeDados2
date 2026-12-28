//! Binario do aplicativo interativo de visualizacao e execucao de algoritmos em grafos.
//!
//! Execute com:
//! ```bash
//! cargo run --features graph-visualizer --bin graph_visualizer
//! ```

fn main() {
    if let Err(err) = estruturas_de_dados2::graph_visualizer::run_interactive_app() {
        eprintln!("Erro ao iniciar Graph Visualizer: {err}");
        std::process::exit(1);
    }
}
