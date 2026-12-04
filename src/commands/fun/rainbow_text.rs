use fontdue::layout::{CoordinateSystem, Layout, TextStyle};
use gif::{Encoder, Frame, Repeat};
use poise::{CreateReply, serenity_prelude::CreateAttachment};

use crate::{Context, Error};

const COLOR_MAP: [u8; 256 * 3] = construct_color_map();

#[poise::command(slash_command, prefix_command)]
pub async fn rainbow_text(ctx: Context<'_>, text: String) -> Result<(), Error> {
    let gg_sans = &ctx.data().gg_sans;
    let fonts = &[gg_sans];
    let mut layout = Layout::new(CoordinateSystem::PositiveYDown);
    layout.append(fonts, &TextStyle::new(&text, 16.0, 0));
    let glyphs = layout.glyphs();
    let width = match layout.lines() {
        Some(lines) => lines
            .iter()
            .map(|l| {
                let g = &glyphs[l.glyph_end];
                g.x as usize + g.width
            })
            .max()
            .unwrap_or(0),
        None => 0,
    };
    let height = layout.height() as usize;
    let mut frame_base = vec![0; width * height];

    for glyph in glyphs {
        let (metrics, rasterized) = gg_sans.rasterize(glyph.parent, 16.0);
        let gx = glyph.x.round() as usize;
        let gy = glyph.y.round() as usize;
        for y in 0..metrics.height {
            for x in 0..metrics.width {
                let fx = x + gx;
                let fy = x + gy;
                frame_base[fx + fy * width] = (rasterized[x + y * metrics.width] > 127) as u8;
            }
        }
    }

    let mut out = Vec::new();
    {
        let mut encoder = Encoder::new(&mut out, width as u16, height as u16, &[]).unwrap();
        encoder.set_repeat(Repeat::Infinite).unwrap();

        for i in 0..256 {
            let mut frame = Frame::default();
            frame.width = width as u16;
            frame.height = height as u16;
            frame.palette = Some(vec![
                0x00,
                0x00,
                0x00,
                COLOR_MAP[i * 3 + 0],
                COLOR_MAP[i * 3 + 1],
                COLOR_MAP[i * 3 + 2],
            ]);
            frame.transparent = Some(0);
            frame.buffer = Cow::Borrowed(&frame_base);
            encoder.write_frame(&frame).unwrap();
        }
    }

    ctx.send(CreateReply::new().reply(true).attachment(
        CreateAttachment::bytes(out, "output.gif").description(format!("{text} in rainbow")),
    ))
    .await?;

    Ok(())
}

const fn construct_color_map() -> [u8; 256 * 3] {
    let mut map = [0; 256 * 3];
    let mut i = 0;
    while i < 256 {
        let deg = i as f32 / 256.0 * 360.0;
        let [r, g, b] = hue2rgb(deg);
        map[i + 0] = r;
        map[i + 1] = g;
        map[i + 2] = b;
        i += 1;
    }
    map
}

const fn hue2rgb(deg: f32) -> [u8; 3] {
    let r = deg % 360.0;
    let deg = if r < 0.0 { r + 360.0 } else { r };
    let sect = deg / 60.0;
    let x = (255.0 - (sect % 2.0 - 1.0).abs() * 255.0).round() as u8;
    match sect as u8 {
        0 => [255, x, 0],
        1 => [255 - x, 255, 0],
        2 => [0, 255, x],
        3 => [0, 255 - x, 255],
        4 => [x, 0, 255],
        5 => [255, 0, 255 - x],
        _ => unreachable!(),
    }
}
