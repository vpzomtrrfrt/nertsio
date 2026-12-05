#[cfg(target_family = "wasm")]
mod web;

#[cfg(not(target_family = "wasm"))]
mod filesystem;

pub trait Storage {
    fn get(&self, key: &str) -> Result<Option<String>, anyhow::Error>;
    fn set(&self, key: &str, value: String) -> Result<(), anyhow::Error>;
}

#[cfg(target_family = "wasm")]
pub type DefaultStorage = web::WebStorage;

#[cfg(not(target_family = "wasm"))]
pub type DefaultStorage = filesystem::FilesystemStorage;

#[cfg(target_family = "wasm")]
pub use web::init_storage;

#[cfg(not(target_family = "wasm"))]
pub use filesystem::init_storage;
