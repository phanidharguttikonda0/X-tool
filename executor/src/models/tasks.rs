use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum TaskType {
    POST,
    REPOSTWITHQUOTE,
    REPOST,
    COMMENT,
    REPLY,
}


#[derive(Debug, Serialize, Deserialize)]
pub enum Task {
    Post(PostTask),
    Reply(ReplyTask),
    Comment(CommentTask),
    Repost(RepostTask),
    RepostWithQuote(RepostWithQuoteTask),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PostTask {
    pub task_type: TaskType,
    pub user_id: String,
    pub auth_token: String,
    pub text: String, // hashtags and mentions were included over here
    pub media_urls: Vec<String>,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct ReplyTask {
    pub task_type: TaskType,
    pub user_id: String,
    pub auth_token: String,
    pub text: String,
    pub tweet_id: String
}



#[derive(Debug, Serialize, Deserialize)]
pub struct RepostWithQuoteTask {
    pub task_type: TaskType,
    pub user_id: String,
    pub auth_token: String,
    pub tweet_id: String,
    pub text: String
}


#[derive(Debug, Serialize, Deserialize)]
pub struct RepostTask {
    pub task_type: TaskType,
    pub user_id: String,
    pub auth_token: String,
    pub tweet_id: String,
}



#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommentTask {
    pub task_type: TaskType,
    pub user_id: String,
    pub auth_token: String,
    pub tweet_id: String,
    pub comment: String
}

