#[derive(serde::Serialize, serde::Deserialize)]
pub struct Bookmark {
    pub id: i32,
    pub title: String,
    pub url: String,
    pub tag: String
}