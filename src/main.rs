mod handlers;
mod models;

use actix_web::{App, HttpServer, web};
use crate::handlers::generals::{ hello, hi};
use crate::handlers::bookmarks::get_bookmarks;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(hello).route("/hi", web::get().to(hi))
            .service(get_bookmarks)
    }).bind("0.0.0.0:8080")?.run().await
}
