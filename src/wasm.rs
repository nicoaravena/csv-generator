use wasm_bindgen::prelude::*;

// This is like the `#[wasm_bindgen(start)]`, but for an async function.
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    // CSV Generator WebAssembly module loaded
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    console_log!("Hello, {}!", name);
}

#[wasm_bindgen]
pub fn generate_sample_csv() -> String {
    use crate::CsvConfigWrapper;

    let mut config = CsvConfigWrapper::new();
    config.set_custom_name("sample".to_string());
    config.set_num_rows(5);
    config.add_column("First Name".to_string(), "FirstName".to_string()).unwrap();
    config.add_column("Last Name".to_string(), "LastName".to_string()).unwrap();
    config.add_column("Phone".to_string(), "PhoneNumber".to_string()).unwrap();

    config.generate_csv().unwrap_or_else(|e| format!("Error: {:?}", e))
}
