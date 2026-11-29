use actix_web::{Responder, HttpResponse, get};

#[get("/")]
pub async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello, world!")
}

pub async fn hi() -> impl Responder {
    HttpResponse::Ok().body("Hi, there!")
}