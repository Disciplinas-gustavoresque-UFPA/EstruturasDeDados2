use wasm_bindgen::prelude::*;

pub mod sorting;

#[wasm_bindgen]
pub fn sort_with_trace(
    algorithm: &str,
    values: Vec<i32>,
) -> Result<JsValue, JsValue> {
    let result = sorting::sorting_visualization::sort_with_trace(algorithm, values);

    serde_wasm_bindgen::to_value(&result)
        .map_err(|error| JsValue::from_str(&error.to_string()))
}