use wasm_bindgen::prelude::*;

pub mod alignment;
pub mod compression;
pub mod eertree;
pub mod fisher_jenks;

pub mod graph_core;
pub mod hopcroft_karp;
pub mod isotonic;

pub mod kaplan_meier;
pub mod otsu;
pub mod permutation;
pub mod searching;
pub mod sorting;
pub mod sparse_polynomial;
pub mod temporal_network;
pub mod theil_sen;
pub mod utils;

#[wasm_bindgen]
pub fn sort_with_trace(algorithm: &str, values: Vec<i32>) -> Result<JsValue, JsValue> {
    let result = sorting::sorting_visualization::sort_with_trace(algorithm, values);

    serde_wasm_bindgen::to_value(&result).map_err(|error| JsValue::from_str(&error.to_string()))
}
