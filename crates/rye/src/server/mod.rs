use crate::Settings;

#[cfg(feature = "axum")]
pub mod axum_adapter;

#[cfg(feature = "actix")]
pub mod actix_adapter;

pub struct Application {
    pub settings: Settings,
}

impl Application {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }
}
