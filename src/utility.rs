use crate::constants::*;
use crate::{Context, Error};

pub async fn has_pro_redditor_role(ctx: Context<'_>) -> Result<bool, Error> {
    let has_role = ctx
        .author()
        .has_role(ctx, RTOC_GUILD, PRO_REDDITOR_ROLE)
        .await?;
    if !has_role {
        ctx.send(
            poise::CreateReply::new()
                .content("you need pro redditor role you samsung fridge")
                .ephemeral(true),
        )
        .await?;
    }

    Ok(has_role)
}

#[allow(dead_code)]
pub async fn has_core_team_role(ctx: Context<'_>) -> Result<bool, Error> {
    let has_role = ctx
        .author()
        .has_role(ctx, RTOC_GUILD, CORE_TEAM_ROLE)
        .await?;
    if !has_role {
        ctx.send(
            poise::CreateReply::new()
                .content("you need core team role you samsung fridge")
                .ephemeral(true),
        )
        .await?;
    }

    Ok(has_role)
}
