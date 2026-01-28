use reqwest::Client;
use serde_json::json;
use tracing::{info, error};
use crate::models::tasks::{CommentTask, PostTask, ReplyTask, RepostTask, RepostWithQuoteTask};

const X_API_BASE: &str = "https://api.x.com/2";


pub async fn execute_comment_task(task: CommentTask) {
    let client = Client::new();

    let url = format!("{}/tweets", X_API_BASE);

    // Building JSON body
    let body = json!({
        "text": task.comment,
        "reply": {
            "in_reply_to_tweet_id": task.tweet_id
        }
    });

    let response = client
        .post(url)
        .bearer_auth(task.auth_token)
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                let resp_text = resp.text().await.unwrap_or_default();
                info!(
                    "✅ Comment Success | user={} | tweet={} | response={}",
                    task.user_id, task.tweet_id, resp_text
                );
            } else {
                let response_status = resp.status() ;
                let err_text = resp.text().await.unwrap_or_default();
                error!(
                    "❌ Comment Failed | user={} | tweet={} | status={} | error={}",
                    task.user_id, task.tweet_id, response_status, err_text
                );
            }
        }
        Err(e) => {
            error!(
                "❌ Comment Request Error | user={} | tweet={} | error={}",
                task.user_id, task.tweet_id, e
            );
        }
    }
}


pub async fn execute_post_task(task: PostTask) {
    let client = Client::new();
    let url = format!("{}/tweets", X_API_BASE);

    let body = json!({
        "text": task.text
        // media upload omitted here – normally media_ids go here
    });

    let response = client
        .post(url)
        .bearer_auth(task.auth_token)
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                info!("✅ Post Success | user={}", task.user_id);
            } else {
                let err = resp.text().await.unwrap_or_default();
                error!("❌ Post Failed | user={} | {}", task.user_id, err);
            }
        }
        Err(e) => {
            error!("❌ Post Request Error | user={} | {}", task.user_id, e);
        }
    }
}


pub async fn execute_reply_task(task: ReplyTask) {
    let client = Client::new();
    let url = format!("{}/tweets", X_API_BASE);

    let body = json!({
        "text": task.text,
        "reply": {
            "in_reply_to_tweet_id": task.tweet_id
        }
    });

    let response = client
        .post(url)
        .bearer_auth(task.auth_token)
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                info!("✅ Reply Success | user={} | tweet={}", task.user_id, task.tweet_id);
            } else {
                let err = resp.text().await.unwrap_or_default();
                error!("❌ Reply Failed | user={} | {}", task.user_id, err);
            }
        }
        Err(e) => {
            error!("❌ Reply Request Error | user={} | {}", task.user_id, e);
        }
    }
}


pub async fn execute_repost_with_quote_task(task: RepostWithQuoteTask) {
    let client = Client::new();
    let url = format!("{}/tweets", X_API_BASE);

    let body = json!({
        "text": task.text,
        "quote_tweet_id": task.tweet_id
    });

    let response = client
        .post(url)
        .bearer_auth(task.auth_token)
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                info!("✅ Quote Repost Success | user={} | tweet={}", task.user_id, task.tweet_id);
            } else {
                let err = resp.text().await.unwrap_or_default();
                error!("❌ Quote Repost Failed | user={} | {}", task.user_id, err);
            }
        }
        Err(e) => {
            error!("❌ Quote Repost Request Error | user={} | {}", task.user_id, e);
        }
    }
}


pub async fn execute_repost_task(task: RepostTask) {
    let client = Client::new();

    let url = format!(
        "{}/users/{}/retweets",
        X_API_BASE, task.user_id
    );

    let body = json!({
        "tweet_id": task.tweet_id
    });

    let response = client
        .post(url)
        .bearer_auth(task.auth_token)
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                info!("✅ Repost Success | user={} | tweet={}", task.user_id, task.tweet_id);
            } else {
                let err = resp.text().await.unwrap_or_default();
                error!("❌ Repost Failed | user={} | {}", task.user_id, err);
            }
        }
        Err(e) => {
            error!("❌ Repost Request Error | user={} | {}", task.user_id, e);
        }
    }
}
