//use anyhow::{ensure, Context, Result};
//use laravel::prelude::*;
use laravel::db;

use serde_json::json;
use serde::{Deserialize, Serialize};

#[laravel::input]
pub struct NewPost {
    sql: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    name: String,
}
//pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
pub async fn invoke() -> laravel::Result<std::string::String> {
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let items = db::query!("SELECT id, name FROM projects ORDER BY id DESC LIMIT 100")
        .select_result_sets()
        .await?;
    let mut items_posts: Vec<ResPost> = Vec::new();
    for row in &items[0].rows {
        let post_row = ResPost {
            id: row.try_get("id").unwrap(),
            name: row.try_get("name").unwrap(),
        };
        items_posts.push(post_row);
    }
    let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": out_data.to_string() });
    return Ok(json_response.to_string());
}
