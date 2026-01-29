use super::Application;
use actix_web::{App, HttpServer};
use std::net::SocketAddr;

impl Application {
    pub async fn run_actix<F, I, S, B>(self, factory: F) -> std::io::Result<()>
    where
        F: Fn() -> I + Send + Clone + 'static,
        I: Into<App<S, B>>,
        S: 'static,
        B: 'static,
    {
        let addr_str = format!("{}:{}", self.settings.server.host, self.settings.server.port);
        // let addr: SocketAddr = addr_str.parse().unwrap(); // Actix bind takes string too

        tracing::info!("Starting Actix server on {}", addr_str);

        HttpServer::new(factory)
            .bind(addr_str)?
            .run()
            .await
    }
}
