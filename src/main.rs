use std::{collections::HashMap, sync::Mutex};

use fontdue::{Font, FontSettings};
use poise::serenity_prelude as serenity;

use crate::cablab_variants::CABLAB_VARIANTS;

mod commands {
    pub mod owner_tools {
        pub mod dm_user;
        pub mod react;
        pub mod save;
    }
    pub mod misc {
        pub mod base64_command;
        pub mod convert_base;
        pub mod eval;
        pub mod ping;
        pub mod random_number;
        pub mod say;
        pub mod tag;
    }
    pub mod jarvis {
        pub mod ask_jarvis;
        mod decider;
        pub mod jarvis_decide;
        pub mod jarvis_phrases;
    }
    pub mod fun {
        pub mod gamble;
        pub mod rainbow_text;
    }
    pub mod admin {
        pub mod set_activity;
        pub mod timeout_role;
    }
}

mod event_functions {
    pub mod anti_cablab;
    pub mod bluebit_check;
    pub mod check_tags;
    pub mod nullscape_check;
}

mod cablab_variants;
mod constants;
mod ns_references;
mod utility;

use crate::commands::misc::tag::Tag;
use crate::constants::*;

#[cfg(test)]
mod tests;

macro_rules! def_reaction {
    ($name:ident!() = $emoji:literal) => {
        macro_rules! $name {
            () => {
                serenity::ReactionType::Unicode($emoji.to_string())
            };
        }
    };
}

macro_rules! redditmas {
    () => {
        serenity::ReactionType::Custom {
            animated: false,
            id: serenity::EmojiId::from(1573174461686095892),
            name: Some("redditmas".to_string()),
        }
    };
}

def_reaction!(up_arrow!() = "⬆️");
def_reaction!(down_arrow!() = "⬇️");
def_reaction!(ques_mark!() = "❓");
def_reaction!(pickle!() = "🥒");

/// User data, which is stored and accessible in all command invocations
#[derive(Debug)]
struct Data {
    gg_sans: Font,
    user_data: UserData,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
struct UserData {
    tags: Mutex<HashMap<String, Tag>>,
    money: Mutex<HashMap<u64, i64>>,
}

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[tokio::main]
async fn main() {
    let token = std::fs::read_to_string("token.txt").expect("token.txt file should exist");
    let intents = serenity::GatewayIntents::all();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                commands::misc::ping::ping(),
                commands::owner_tools::react::react(),
                commands::owner_tools::dm_user::dm_user(),
                commands::owner_tools::save::save_data(),
                commands::misc::random_number::random_number(),
                commands::misc::convert_base::convert_base(),
                commands::misc::base64_command::base64(),
                commands::misc::say::say(),
                commands::misc::eval::eval(),
                commands::misc::tag::tag(),
                commands::jarvis::ask_jarvis::ask_jarvis(),
                commands::jarvis::jarvis_decide::jarvis_decide(),
                commands::fun::gamble::gamble(),
                commands::fun::gamble::gamble_seeded(),
                commands::fun::rainbow_text::rainbow_text(),
                commands::admin::timeout_role::timeout_role(),
                commands::admin::set_activity::set_activity(),
            ],
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some("&".into()),
                ..Default::default()
            },
            event_handler: |framework, event| Box::pin(event_handler(framework, event)),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(load_data("data.json").await)
            })
        })
        .build();

    let client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await;
    client.unwrap().start().await.unwrap();
}

fn is_pickle_message(message: &str) -> bool {
    let mut p = false;
    let mut i = false;
    let mut c = false;
    let mut k = false;
    let mut l = false;
    for char in message.chars() {
        match char {
            'p' => p = true,
            'i' | '1' if p => i = true,
            'c' if i => c = true,
            'k' if c => k = true,
            'l' if k => l = true,
            'e' | '3' if l => return true,
            '🥒' => return true,
            ch if ch.is_alphabetic() => [p, i, c, k, l] = [false; 5],
            _ => {}
        }
    }
    false
}

async fn event_handler(
    framework: poise::FrameworkContext<'_, Data, Error>,
    event: &serenity::FullEvent,
) -> Result<(), Error> {
    let ctx = framework.serenity_context;
    let data = framework.user_data;

    match event {
        serenity::FullEvent::Ready { data_about_bot, .. } => {
            println!("Logged in as {}", data_about_bot.user.name);
            ctx.set_activity(Some(serenity::ActivityData::watching(
                "your redditification",
            )));
        }
        serenity::FullEvent::Message { new_message } => {
            if new_message.content.to_lowercase() == "dumbass" {
                new_message.reply(ctx, "no YOU dumbass").await?;
            }

            if is_pickle_message(&new_message.content) {
                new_message.react(ctx, pickle!()).await?;
            }

            if new_message.author.bot {
                if new_message.author.id == STARBOARD_BOT {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    new_message.react(ctx, ques_mark!()).await?;
                    new_message.react(ctx, redditmas!()).await?;
                } else {
                    new_message.react(ctx, up_arrow!()).await?;
                    new_message.react(ctx, down_arrow!()).await?;
                    new_message.react(ctx, ques_mark!()).await?;
                    new_message.react(ctx, redditmas!()).await?;
                }
            } else {
                tokio::join!(
                    event_functions::bluebit_check::bluebit_check(ctx, new_message),
                    event_functions::nullscape_check::nullscape_check(ctx, new_message),
                    event_functions::anti_cablab::anti_cablab(ctx, new_message),
                    event_functions::check_tags::check_tags(ctx, new_message, data)
                );
            }
        }
        _ => {}
    }
    Ok(())
}

async fn load_data(path: impl AsRef<std::path::Path>) -> Data {
    let gg_sans = Font::from_bytes(
        include_bytes!("assets/gg_sans.ttf") as &[u8],
        FontSettings::default(),
    )
    .expect("gg_sans.ttf should be valid ttf file");

    if let Ok(file) = std::fs::read(path) {
        return match serde_json::from_slice(&file) {
            Ok(d) => Data {
                gg_sans,
                user_data: d,
            },
            Err(e) => {
                eprintln!("Error occurred while deserializing, loading default values. Error: {e}");
                Data {
                    gg_sans,
                    user_data: UserData {
                        tags: Mutex::new(HashMap::new()),
                        money: Mutex::new(HashMap::new()),
                    },
                }
            }
        };
    }

    eprintln!(
        "NOTE: Couldn't load the data file. Most likely reason for this is the file not existing.\nLoaded default values."
    );

    Data {
        gg_sans,
        user_data: UserData {
            tags: Mutex::new(HashMap::new()),
            money: Mutex::new(HashMap::new()),
        },
    }
}
