use std::collections::hash_map::Entry;

use crate::{Context, Error};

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

    {
        let mut tags = match ctx.data().tags.lock() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("WARNING: Tags Mutex was poisoned!\nMutating anyway, error: {e}");
                e.into_inner()
            }
        };

        match tags.entry(tag_name.clone()) {
            Entry::Occupied(_entry) => {}
            Entry::Vacant(entry) => {
                entry.insert(content);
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
    if !crate::utility::has_core_team_role(ctx).await? {
        return Ok(());
    }

    let tag_name = name.split_whitespace().collect::<String>();
    let mut delete_success_state = false;
    {
        let mut tags = match ctx.data().tags.lock() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("WARNING: Tags Mutex was poisoned!\nMutating anyway, error: {e}");
                e.into_inner()
            }
        };

        if tags.remove(&tag_name).is_some() {
            delete_success_state = true;
        }
    }

    if delete_success_state {
        ctx.say(format!("tag {tag_name} removed")).await?;
    } else {
        ctx.say(format!("tag {tag_name} doesnt exist you stupid"))
            .await?;
    }

    Ok(())
}
