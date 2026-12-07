use std::format;

use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(test)]
mod tests {
    use super::*;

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