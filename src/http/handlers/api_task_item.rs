//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use serde_json::json;
use serde::{Deserialize, Serialize};
//use std::error::Error;

#[laravel::input]
pub struct NewPost {
    project_id: i64,
}
#[laravel::input]
pub struct AddPost {
    project_id: i64,
    user_id: i64,
    title: String,
    complete: i64,
    start_date: i64,
    status: String,
}
#[laravel::input]
pub struct DeletePost {
    id: i64,
}

#[laravel::input]
pub struct UpdatePost {
    id: i64,
    project_id: i64,
    user_id: i64,
    title: String,
    complete: i64,
    start_date: i64,
    status: String,
}

pub async fn list(request: Request) -> laravel::Result<std::string::String> {
    //let ret = "api_test".to_string();
    let req: NewPost = request.parse()?;
    println!("project_id={}", req.project_id);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let items = db::query!(r#"SELECT *
    FROM task_item
    WHERE project_id = {req.project_id} 
    ORDER BY id DESC"#)
        .select_result_sets()
        .await?;

    #[derive(Debug, Serialize, Deserialize)]
    struct OutPost {
        id: i64,
        project_id: i64,
        user_id: i64,
        title: String,
        complete: i64,
        start_date: i64,
        status: String,        
    }
    let mut id_num: i64;
    let mut items_posts: Vec<OutPost> = Vec::new();
    for row in &items[0].rows {
        id_num = row.try_get("id").unwrap();
        println!("id={}", id_num);
        let post_row = OutPost {
            id: row.try_get("id").unwrap(),
            title: row.try_get("title").unwrap(),
            project_id: row.try_get("project_id").unwrap(),
            user_id: row.try_get("user_id").unwrap(),
            complete: row.try_get("complete").unwrap(),
            start_date: row.try_get("start_date").unwrap(),
            status: row.try_get("status").unwrap(),            
        };
        items_posts.push(post_row);
    }
    let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": out_data.to_string() });
    return Ok(json_response.to_string());
}

pub async fn add(request: Request) -> laravel::Result<std::string::String> {
    //let ret = "api_test".to_string();
    let req: AddPost = request.parse()?;
    println!("project_id={}", req.project_id);
    println!("user_id={}", req.user_id);
    println!("title={}", req.title);
    println!("complete={}", req.complete);
    println!("start_date={}", req.start_date);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    //let mut id_num = 0;
    db::query!(r#"INSERT INTO task_item 
    (title, content, project_id, complete, start_date, status, user_id) 
    VALUES 
    ({req.title},'', {req.project_id} ,{req.complete} , {req.start_date} 
    , {req.status} ,{req.user_id})"#)
        .insert()
        .await?;

    //let mut items_posts: Vec<ResPost> = Vec::new();
    //let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
    //let ret = "api_test".to_string();
    let req: DeletePost = request.parse()?;
    println!("id={}", req.id);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    db::query!("DELETE FROM task_item WHERE id= {req.id}")
        .delete()
        .await?;

    //let mut items_posts: Vec<ResPost> = Vec::new();
    //let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}

pub async fn update(request: Request) -> laravel::Result<std::string::String> {
    //let ret = "api_test".to_string();
    let req: UpdatePost = request.parse()?;
    println!("id={}", req.id);
    println!("project_id={}", req.project_id);
    println!("user_id={}", req.user_id);
    println!("title={}", req.title);
    println!("complete={}", req.complete);
    println!("start_date={}", req.start_date);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    db::query!(r#"UPDATE task_item 
    SET title = {req.title} ,
    complete= {req.complete} ,
    start_date = {req.start_date} ,
    status = {req.status}
    WHERE id= {req.id}"#)
        .update()
        .await?;

    //let mut items_posts: Vec<ResPost> = Vec::new();
    //let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}