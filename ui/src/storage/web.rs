use std::sync::Arc;

pub struct WebStorage {
    inner: web_sys::Storage,
}

impl super::Storage for WebStorage {
    fn get(&self, key: &str) -> Result<Option<String>, anyhow::Error> {
        self.inner
            .get_item(&format!("storage:{}", key))
            .map_err(|err| anyhow::anyhow!("Failed to get item: {:?}", err))
    }

    fn set(&self, key: &str, value: String) -> Result<(), anyhow::Error> {
        self.inner
            .set_item(&format!("storage:{}", key), &value)
            .map_err(|err| anyhow::anyhow!("Failed to set item: {:?}", err))
    }
}

pub fn init_storage() -> Result<Arc<WebStorage>, anyhow::Error> {
    let inner = web_sys::window()
        .ok_or_else(|| anyhow::anyhow!("Can't access window"))
        .and_then(|window| {
            window
                .local_storage()
                .map_err(|err| anyhow::anyhow!("Can't access localStorage: {:?}", err))
                .and_then(|x| x.ok_or_else(|| anyhow::anyhow!("Can't access localStorage")))
        })?;

    Ok(Arc::new(WebStorage { inner }))
}
