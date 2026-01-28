use crate::models::tasks::Task;
use crate::services::executors::*;

pub async fn process_task(task: Task) {
    match task {
        Task::Comment(t) => execute_comment_task(t).await,
        Task::Reply(t) => execute_reply_task(t).await,
        Task::Post(t) => execute_post_task(t).await,
        Task::RepostWithQuote(t) => execute_repost_with_quote_task(t).await,
        Task::Repost(t) => execute_repost_task(t).await,
    }
}

