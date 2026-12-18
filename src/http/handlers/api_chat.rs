use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use serde_json::json;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[laravel::input]
pub struct NewPost {
    name: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    title: String,
    content: String,
}

fn valid_email(e: &str) -> bool {
    e.len() <= 254 && e.contains('@') && !e.starts_with('@') && !e.ends_with('@') && !e.contains(' ')
}

pub async fn add(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: NewPost = request.parse()?;
    println!("name: {:?}", req.name);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    db::query!("INSERT INTO chats (name) VALUES ({req.name})")
        .insert()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}

pub async fn list(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let items = db::query!("SELECT id, name FROM chats ORDER BY id DESC LIMIT 1000")
        .select_result_sets()
        .await?;
    #[derive(Debug, Serialize, Deserialize)]
    struct OutPost {
        id: i64,
        name: String,
    }    
    let mut id_num = 0;
    let mut name_str = String::new();
    let mut content_str = String::new();
    let mut items_posts: Vec<OutPost> = Vec::new();
    for row in &items[0].rows {
        id_num = row.try_get("id").unwrap();
        name_str = row.try_get("name").unwrap();
        //println!("id={} , title: {}, content: {}", id_num, title_str, content_str);
        let postRow = OutPost {
            id: id_num,
            name: name_str,
        };
        items_posts.push(postRow);
    }
    let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": out_data.to_string() });
    return Ok(json_response.to_string());
}
