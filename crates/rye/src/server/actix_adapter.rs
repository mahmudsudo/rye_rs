use super::Application;
use actix_web::{App, HttpServer, body::MessageBody, dev::ServiceFactory, Error};

impl Application {
    pub async fn run_actix<F, T, B>(self, factory: F) -> std::io::Result<()>
    where
        // F is the closure passed from main.rs
        F: Fn() -> App<T> + Send + Clone + 'static,
        
        // T is the internal 'endpoint' of the App (the routing/middleware tree)
        T: ServiceFactory<
            actix_web::dev::ServiceRequest, 
            Config = (), 
            Response = actix_web::dev::ServiceResponse<B>, 
            Error = Error, 
            InitError = ()
        > + 'static,
        
        // B is the type of the body being returned (usually BoxBody or String)
        B: MessageBody + 'static,
    {
        let addr_str = format!("{}:{}", self.settings.server.host, self.settings.server.port);

        tracing::info!("Starting Actix server on {}", addr_str);

        // HttpServer::new(factory) requires factory to return something 
        // that implements IntoServiceFactory<_, actix_http::Request>.
        // The App<T> struct implements this as long as the bounds above are met.
        HttpServer::new(factory)
            .bind(addr_str)?
            .run()
            .await
    }
}