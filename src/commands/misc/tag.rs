use std::collections::hash_map::Entry;

use crate::constants::*;
use crate::{Context, Error};

#[derive(Debug, serde::Serialize, serde::Deserialize, Hash, Clone)]
pub struct Tag {
    pub creator: u64,
    pub content: String,
}

impl Tag {
    pub fn new(content: String, creator: u64) -> Self {
        Self { creator, content }
    }
}

pub enum DeletionStatus {
    Success,
    MissingPermission,
    Failed,
}

#[poise::command(
    prefix_command,
    slash_command,
    subcommands("create", "delete"),
    subcommand_required
)]
pub async fn tag(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(prefix_command, slash_command)]
pub async fn create(
    ctx: Context<'_>,
    #[description = "Name of the tag to create."] name: String,
    #[description = "Content of the tag."] content: String,
) -> Result<(), Error> {
    let tag_name = name.split_whitespace().collect::<String>();

    let mut insert_success_state = false;

    if !ctx
        .author()
        .has_role(ctx, RTOC_GUILD, PRO_REDDITOR_ROLE)
        .await?
        && content.len() > 100
    {
        ctx.send(
            poise::CreateReply::default()
                .content("tag contents for members without pro redditor are limited to 100")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    {
        let mut tags = match ctx.data().user_data.tags.lock() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("WARNING: Tags Mutex was poisoned!\nMutating anyway, error: {e}");
                e.into_inner()
            }
        };

        match tags.entry(tag_name.clone()) {
            Entry::Occupied(_entry) => {}
            Entry::Vacant(entry) => {
                entry.insert(Tag::new(content, ctx.author().id.get()));
                insert_success_state = true;
            }
        }
    }

    if insert_success_state {
        ctx.say(format!("tag {tag_name} created!!11!")).await?;
    } else {
        ctx.say(format!(
            "\
            tag {tag_name} is already taken, or a big oopsie happened\n\
            if the tag is already taken, consider deleting it with tag delete command if you have perms to do so"
        ))
        .await?;
    }

    Ok(())
}

#[poise::command(prefix_command, slash_command)]
pub async fn delete(
    ctx: Context<'_>,
    #[description = "Name of the tag to create."] name: String,
) -> Result<(), Error> {
    let tag_name = name.split_whitespace().collect::<String>();
    let mut delete_success_state = DeletionStatus::Failed;
    let has_core_team = ctx
        .author()
        .has_role(ctx, RTOC_GUILD, CORE_TEAM_ROLE)
        .await?;

    {
        let mut tags = match ctx.data().user_data.tags.lock() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("WARNING: Tags Mutex was poisoned!\nMutating anyway, error: {e}");
                e.into_inner()
            }
        };

        if let Some(tag) = tags.get(&tag_name) {
            if tag.creator == ctx.author().id.get() || has_core_team {
                if tags.remove(&tag_name).is_some() {
                    delete_success_state = DeletionStatus::Success;
                }
            } else {
                delete_success_state = DeletionStatus::MissingPermission;
            }
        } else {
            delete_success_state = DeletionStatus::Failed;
        }
    }

    match delete_success_state {
        DeletionStatus::Success => {
            ctx.say(format!("tag {tag_name} removed")).await?;
        }
        DeletionStatus::MissingPermission => {
            ctx.say("you either need to be core team or have created the tag to delete the tag")
                .await?;
        }
        DeletionStatus::Failed => {
            ctx.say(format!("tag {tag_name} doesnt exist you stupid"))
                .await?;
        }
    }

    Ok(())
}
