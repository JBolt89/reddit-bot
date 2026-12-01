#![allow(unreachable_code)]
use crate::utility::has_pro_redditor_role;
use crate::{Context, Error};
use playground_api::endpoints;

/// Evaluate Rust code! Please don't do stupid shit with this.
#[poise::command(slash_command, prefix_command, check = "has_pro_redditor_role")]
pub async fn eval(
    ctx: Context<'_>,
    #[description = "The code to evaluate."]
    #[rest]
    code: String,
) -> Result<(), Error> {
    ctx.defer_or_broadcast().await?;
    let client = playground_api::Client::default();

    let code = code.trim();
    let mut code = code.trim_matches(['`']);

    if let Some(c) = code.trim_prefix("rs").into() {
        code = c;
    }

    if let Some(c) = code.trim_prefix("rust").into() {
        code = c;
    }

    let request = endpoints::ExecuteRequest::new(
        endpoints::Channel::Stable,
        endpoints::Mode::Release,
        endpoints::Edition::Edition2024,
        endpoints::CrateType::Binary,
        false,
        false,
        code.into(),
    );

    let response = client.execute(&request).await?;
    if response.success {
        ctx.say(format!("```\n{}\n```", response.stdout)).await?;
    } else {
        ctx.say(format!("an error occurred in ur code: {}", response.stderr))
            .await?;
    }
    Ok(())
}
