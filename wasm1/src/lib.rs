use std::format;

use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::{Document, Window, console, window};

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(4, 4);
    }
}

#[wasm_bindgen]
pub fn reverse(word: &str) -> String {
    let reversed_word: String = word.chars().rev().collect();
    format!("{}", reversed_word)
}

#[wasm_bindgen]
pub fn get_document_and_delete_able() -> String {
    if let Some(window) = window()
        && let Some(document) = window.document()
    {
        console::log_1(&"Window & Document Found!".into());
        if let Some(able) = document.get_element_by_id("able") {
            able.remove();
            console::log_1(&"Removed Able!!".into());
        } else {
            console::log_1(&"We could not find Able!!".into());
        }
    } else {
        console::log_1(&"No Document Found".into());
    }

    "Ok".to_string()
}