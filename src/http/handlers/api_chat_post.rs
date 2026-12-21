use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use serde_json::json;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[laravel::input]
pub struct NewPost {
    chat_id: i64,
    user_id: i64,
    body: String,
}
#[laravel::input]
pub struct ListPost {
    chat_id: i64,
}
#[laravel::input]
pub struct DeletePost {
    chat_post_id: i64,
}
#[laravel::input]
pub struct UpdatePost {
    id: i64,
    body: String,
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
    println!("body: {:?}", req.body);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    
    db::query!(r#"INSERT INTO chat_post 
     (chat_id, user_id , body , created_at) 
     VALUES ({req.chat_id}, {req.user_id} ,{req.body}, NOW())"#)
        .insert()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: DeletePost = request.parse()?;
    println!("chat_post_id: {:?}", req.chat_post_id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    db::query!(r#"DELETE FROM chat_post 
    WHERE id = {req.chat_post_id}
    "#)
        .delete()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}

pub async fn list(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: ListPost = request.parse()?;
    println!("chat_id: {:?}", req.chat_id);    

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let items = db::query!(r#"SELECT chat_post.id
  , chat_post.chat_id
  ,chat_post.user_id
  ,chat_post.title
  ,chat_post.body
  ,TO_CHAR(chat_post.created_at, 'YYYY-MM-DD HH24:MI') AS created_date
  ,users.name
  FROM chat_post
  LEFT OUTER JOIN users ON
  (users.id = chat_post.user_id)
  WHERE chat_post.chat_id = {req.chat_id}
  ORDER BY chat_post.id DESC   
  LIMIT 1000    
    "#)
        .select_result_sets()
        .await?;
    #[derive(Debug, Serialize, Deserialize)]
    struct OutPost {
        id: i64,
        chat_id: i64,
        user_id: i64,
        name: String,
        body: String,
        created_date: String,
    }    
    let mut id_num = 0;
    let mut chat_id = 0;
    let mut user_id = 0;
    let mut name_str = String::new();
    let mut created_date = String::new();
    let mut body = String::new();
    let mut items_posts: Vec<OutPost> = Vec::new();
    for row in &items[0].rows {
        id_num = row.try_get("id").unwrap();
        chat_id = row.try_get("chat_id").unwrap();
        user_id = row.try_get("user_id").unwrap();
        body = row.try_get("body").unwrap();
        name_str = row.try_get("name").unwrap();
        created_date = row.try_get("created_date").unwrap();
        println!("id={}", id_num);
        let postRow = OutPost {
            id: id_num,
            chat_id: chat_id,
            user_id: user_id,
            name: name_str.to_string(),
            body: body.to_string(),
            created_date: created_date.to_string(),
        };
        items_posts.push(postRow);
    }
    let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": out_data.to_string() });
    return Ok(json_response.to_string());
}

pub async fn update(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: UpdatePost = request.parse()?;
    println!("id: {:?}", req.id);
    println!("body: {:?}", req.body);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    
    db::query!(r#"UPDATE chat_post 
    SET body={req.body} WHERE id = {req.id}"#)
        .update()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}