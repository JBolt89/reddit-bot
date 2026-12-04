use crate::{Context, Error};
use serde::Serialize;

/// OWNER ONLY! Saves the bot's data.
#[poise::command(slash_command, prefix_command, owners_only)]
pub async fn save_data(ctx: Context<'_>) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;

    let data = ctx.data();
    let file = std::fs::File::create("data.json")?;
    let mut writer = std::io::BufWriter::new(file);
    data.user_data
        .serialize(&mut serde_json::Serializer::pretty(&mut writer))?;

    ctx.send(
        poise::CreateReply::default()
            .content("saved i thimk")
            .ephemeral(true),
    )
    .await?;

    Ok(())
}
