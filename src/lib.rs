use wasm_bindgen::prelude::*;

pub mod alignment;
pub mod compression;
pub mod floyd_warshall;
pub mod graph_algorithms;
pub mod graph_core;
pub mod graph_trace;
pub mod graph_visualizer;
pub mod hopcroft_karp;
pub mod machine_learning;
pub mod metaheuristics;
pub mod searching;
pub mod sorting;
pub mod utils;

#[wasm_bindgen]
pub fn sort_with_trace(algorithm: &str, values: Vec<i32>) -> Result<JsValue, JsValue> {
    let result = sorting::sorting_visualization::sort_with_trace(algorithm, values);

    serde_wasm_bindgen::to_value(&result).map_err(|error| JsValue::from_str(&error.to_string()))
}
