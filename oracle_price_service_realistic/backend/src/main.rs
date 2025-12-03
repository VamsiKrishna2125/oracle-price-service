
use actix_web::{web, App, HttpServer};
#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting oracle backend (skeleton)"); 
    HttpServer::new(|| App::new()).bind(("127.0.0.1", 8080))?.run().await?;
    Ok(())
}
