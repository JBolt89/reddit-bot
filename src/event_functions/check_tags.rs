use poise::serenity_prelude as serenity;

pub async fn check_tags(ctx: &serenity::Context, msg: &serenity::Message, data: &crate::Data) {
    if !msg.content.starts_with("$") {
        return;
    }

    let tags = {
        let tmp = match data.user_data.tags.lock() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("WARNING: Tags Mutex was poisoned!\nReading anyway, error: {e}");
                e.into_inner()
            }
        };

        tmp.clone()
    };

    let content_stripped = match msg.content.strip_prefix("$") {
        Some(s) => s,
        None => &msg.content,
    };

    for tag in tags.iter() {
        if tag.0 == content_stripped {
            msg.channel_id
                .send_message(
                    &ctx.http,
                    serenity::CreateMessage::new().content(&tag.1.content),
                )
                .await
                .expect("Wasn't able to send tag message.");
            return;
        }
    }
}
