use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    matarakan_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    matarakan_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn momo_directive(seed: u32) -> String {
    matarakan_core::momo_directive(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    matarakan_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    matarakan_core::CHANNEL_URL.to_string()
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    matarakan_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    matarakan_core::viewport_tier(width).to_string()
}
