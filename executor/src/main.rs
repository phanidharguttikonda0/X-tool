mod models;
mod services;


#[tokio::main]
async fn main() {
    // basically over here we are going to listen to the Queue, as of know we are not having any queue to use.
    // we will just execute the task each and every task.
    tracing_subscriber::fmt::init();
    let sample_posts = build_sample_posts("NGNYUVBfT012cEI4RURPM0lMODNzNDNPakd5S0RDaW8tbVhuSTR3ejZNZmtUOjE3Njk1ODA1MjQxNjI6MTowOmF0OjE".to_string()).await ;
    tracing::info!("sample posts are {:?}", sample_posts) ;
    for task in sample_posts {
        process_task(Task::Post(task)).await ;
    }
}
/*
curl -X POST https://api.x.com/2/oauth2/token -H "Content-Type: application/x-www-form-urlencoded" -d "grant_type=authorization_code" -d "client_id=TXEyTTh5QUxmQ1BtWTZ2NUtERWY6MTpjaQ" -d "redirect_uri=https://127.0.0.1:3000/callback" -d "code=UGhhOUg5WTVjc2g5UlJuWVVuSHZNVG1mQkZxaV9rOHlpQmxacF9peFRMeE90OjE3Njk1ODA0OTIzMDU6MToxOmFjOjE" -d "code_verifier=hJZY9Pd3LC7CCrkhzUcDhS4Pl8ndDLv9SDW7AwBxU"
{"token_type":"bearer","expires_in":7200,"access_token":"NGNYUVBfT012cEI4RURPM0lMODNzNDNPakd5S0RDaW8tbVhuSTR3ejZNZmtUOjE3Njk1ODA1MjQxNjI6MTowOmF0OjE","scope":"tweet.write users.read tweet.read offline.access","refresh_token":"TXdsZGw2aExzN3EwZTY2RjZ4TzNxRnV6TGRQbkw3bVQ0bUNVU3k1ekVrZmp2OjE3Njk1ODA1MjQxNjI6MTowOnJ0OjE"}%

*/


use crate::models::tasks::{PostTask, Task, TaskType};
use crate::services::worker_dispatcher::process_task;

use reqwest::Client;
use serde_json::Value;

pub async fn fetch_user_id(auth_token: &str) -> Result<String, reqwest::Error> {
    let client = Client::new();

    let res: Value = client
        .get("https://api.x.com/2/users/me")
        .bearer_auth(auth_token)
        .send()
        .await?
        .json()
        .await?;

    Ok(res["data"]["id"].as_str().unwrap().to_string())
}


pub async fn build_sample_posts(auth_token: String) -> Vec<PostTask> {
    // Fetch user_id dynamically from X API
    let user_id = fetch_user_id(&auth_token)
        .await
        .expect("Failed to fetch user id");

    let post_only_text = PostTask {
        task_type: TaskType::POST,
        user_id: user_id.clone(),
        auth_token: auth_token.clone(),
        text: "Hello X! This is my first automated post 🚀".to_string(),
        media_urls: vec![],
    };

    let post_text_with_image = PostTask {
        task_type: TaskType::POST,
        user_id,
        auth_token,
        text: "Here is the X Automated Tool Architecture 🦀".to_string(),
        media_urls: vec![
            "/home/phani/Downloads/X-tool-Architecture.jpeg".to_string()
        ],
    };

    vec![post_only_text, post_text_with_image]
}
