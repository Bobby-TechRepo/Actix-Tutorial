use actix_web::{Responder, HttpResponse, get};
use crate::models::bookmark::Bookmark;


#[get("/bookmarks")]
pub async fn get_bookmarks() -> impl Responder {
    let bookmarks = vec![
        Bookmark {
            id: 1,
            title: "Example Bookmark".to_string(),
            url: "https://example.com".to_string(),
            tag: "example".to_string(),
        },
    ];
    HttpResponse::Ok().json(&bookmarks)
}