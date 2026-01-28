### Creating a new post

End Point : POST https://api.x.com/2/tweets ( same for the , new post , reply to a post etc.)


Headers : Authorization: Bearer <auth_token>
          Content-Type: application/json

`{
    "text": "Hello from Redis queue worker!"
}`


### Reply To a Post

End Point : POST https://api.x.com/2/tweets

`{
    "text": "Thanks for your insight!",
    "reply": {
        "in_reply_to_tweet_id": "9876543210"
    }
}`


### Quote to a Post

End Point : POST https://api.x.com/2/tweets

`{
    "text": "Here’s my take",
    "quote_tweet_id": "9876543210"
}`

### Repost a post

End Point : POST https://api.x.com/2/users/:id/retweets

`{
    "tweet_id": "9876543210"
}`

### Comment to a Post

End Point : POST https://api.x.com/2/tweets

`{
    "text": "This is my comment",
    "reply": {
        "in_reply_to_tweet_id": "TARGET_TWEET_ID"
    }
}`








