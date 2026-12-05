// Wrapper around wasm_bindgen_cli library.
// Required so we can resolve it via cargo rather than installing globally

fn main() {
    env_logger::init();
    if let Err(err) = wasm_bindgen_cli::wasm_bindgen::run_cli_with_args(std::env::args_os()) {
        eprintln!("error: {:?}", err);
        std::process::exit(1);
    }
}
