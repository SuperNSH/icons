use std::str::FromStr;

use image::ExtendedColorType;
use image::codecs::jpeg::JpegEncoder;
use nsh_core::color::Rgba;
use resvg::{tiny_skia, usvg};

use crate::ExportJob;

const SMALLEST: u32 = 16;
const LARGEST: u32 = 4096;
const MODERN_COLORS: [&str; 6] = ["oklch(", "oklab(", "lab(", "lch(", "color(", "color-mix("];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Svg,
    Png,
    Jpeg,
}

impl Kind {
    pub fn of(name: &str) -> Result<Self, String> {
        match name.rsplit_once('.').map(|(_, extension)| extension) {
            Some("svg") => Ok(Self::Svg),
            Some("png") => Ok(Self::Png),
            Some("jpg") => Ok(Self::Jpeg),
            _ => Err(format!("`{name}` is not an svg, png or jpg file name")),
        }
    }

    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
            Self::Jpeg => "jpg",
        }
    }

    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    pub fn label(self) -> &'static str {
        match self {
            Self::Svg => "SVG image",
            Self::Png => "PNG image",
            Self::Jpeg => "JPEG image",
        }
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    pub fn mime(self) -> &'static str {
        match self {
            Self::Svg => "image/svg+xml",
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
        }
    }
}

fn plain_colors(svg: &str) -> String {
    svg.split('"')
        .map(|value| {
            let modern = MODERN_COLORS.iter().any(|start| value.starts_with(start));
            match Rgba::from_str(value) {
                Ok(color) if modern => {
                    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
                    format!(
                        "rgba({},{},{},{})",
                        byte(color.r),
                        byte(color.g),
                        byte(color.b),
                        color.a
                    )
                }
                _ => value.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\"")
}

pub fn encode(kind: Kind, job: &ExportJob) -> Result<Vec<u8>, String> {
    let svg = plain_colors(&job.svg);
    if kind == Kind::Svg {
        return Ok(svg.into_bytes());
    }
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .map_err(|error| error.to_string())?;
    let size = job.size.clamp(SMALLEST, LARGEST);
    let mut pixels = tiny_skia::Pixmap::new(size, size).ok_or("no memory for the image")?;
    if kind == Kind::Jpeg {
        let base = Rgba::from_str(&job.base)
            .ok()
            .and_then(|color| tiny_skia::Color::from_rgba(color.r, color.g, color.b, 1.0));
        pixels.fill(base.unwrap_or(tiny_skia::Color::WHITE));
    }
    let scale = tiny_skia::Transform::from_scale(
        size as f32 / tree.size().width(),
        size as f32 / tree.size().height(),
    );
    resvg::render(&tree, scale, &mut pixels.as_mut());
    if kind == Kind::Png {
        return pixels.encode_png().map_err(|error| error.to_string());
    }
    let colors: Vec<u8> = pixels
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect();
    let mut out = Vec::new();
    let quality = job.quality.clamp(1, 100) as u8;
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode(&colors, size, size, ExtendedColorType::Rgb8)
        .map_err(|error| error.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(svg: &str, size: u32) -> ExportJob {
        ExportJob {
            name: "x.png".into(),
            svg: svg.into(),
            size,
            quality: 90,
            base: "#000000".into(),
        }
    }

    const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8" width="8" height="8"><path fill="oklch(62.8% 0.2577 29.23)" d="M0 0h4v8H0z"/></svg>"##;

    #[test]
    fn a_png_has_the_asked_size_and_the_theme_color() {
        let bytes = encode(Kind::Png, &job(SQUARE, 32)).expect("a png");
        let pixels = tiny_skia::Pixmap::decode_png(&bytes).expect("a readable png");
        assert_eq!((pixels.width(), pixels.height()), (32, 32));
        let inside = pixels.pixel(4, 4).expect("a pixel");
        assert!(inside.red() > 240 && inside.green() < 20 && inside.blue() < 20);
        assert_eq!(pixels.pixel(28, 4).map(|p| p.alpha()), Some(0));
    }

    #[test]
    fn a_jpeg_fills_what_is_clear_with_its_background() {
        let bytes = encode(Kind::Jpeg, &job(SQUARE, 32)).expect("a jpeg");
        assert_eq!(&bytes[..3], &[0xff, 0xd8, 0xff]);
        let image = image::load_from_memory(&bytes)
            .expect("a readable jpeg")
            .into_rgb8();
        assert_eq!(image.dimensions(), (32, 32));
        assert!(image.get_pixel(28, 4).0.iter().all(|channel| *channel < 16));
        assert!(image.get_pixel(4, 4).0[0] > 200);
    }

    #[test]
    fn an_svg_is_the_document_with_colors_every_reader_knows() {
        let text =
            String::from_utf8(encode(Kind::Svg, &job(SQUARE, 0)).expect("an svg")).expect("text");
        assert!(text.contains(r#"fill="rgba("#), "{text}");
        assert!(text.ends_with("</svg>"));
    }

    #[test]
    fn the_name_says_what_to_write() {
        assert_eq!(Kind::of("lucide-house-512.jpg"), Ok(Kind::Jpeg));
        assert!(Kind::of("house").is_err());
    }
}
