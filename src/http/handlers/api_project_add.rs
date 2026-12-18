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
pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: NewPost = request.parse()?;
    println!("name: {:?}", req.name);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    db::query!("INSERT INTO projects (name) VALUES ({req.name})")
        .insert()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}
