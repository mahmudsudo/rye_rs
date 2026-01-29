use super::Application;
use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;

impl Application {
    pub async fn run_axum(self, app: Router) -> Result<(), Box<dyn std::error::Error>> {
        let addr_str = format!("{}:{}", self.settings.server.host, self.settings.server.port);
        let addr: SocketAddr = addr_str.parse()?;
        
        tracing::info!("Starting Axum server on {}", addr);
        
        let listener = TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}
