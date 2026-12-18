use std::{fs::File, io, io::BufReader, path::Path};

use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageReader, RgbImage, codecs::jpeg::JpegEncoder,
    imageops::FilterType, metadata::Orientation,
};

/// The sizes that browsers can choose from.
const WIDTHS: [u32; 3] = [1600, 800, 400];
const QUALITY: u8 = 82;

/// The largest phone photos have fewer pixels. More could use up the build's memory.
const MAX_PIXELS: u64 = 64_000_000;

/// The longest side that a JPEG can have.
const MAX_SIDE: u32 = 65_535;

pub enum Unusable {
    TooLarge(u32, u32),
    Damaged,
}

pub struct Picture {
    pixels: DynamicImage,
    /// Describes the colors. Without it, photos from many phones look dull.
    color_profile: Option<Vec<u8>>,
}

pub struct Jpeg {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

impl Picture {
    /// Opens a picture and turns it the right way up.
    pub fn open(path: &Path) -> io::Result<Result<Self, Unusable>> {
        let reader = ImageReader::new(BufReader::new(File::open(path)?)).with_guessed_format()?;
        Ok(Self::decode(reader))
    }

    fn decode(reader: ImageReader<BufReader<File>>) -> Result<Self, Unusable> {
        let damaged = |_| Unusable::Damaged;
        let mut decoder = reader.into_decoder().map_err(damaged)?;
        let (width, height) = decoder.dimensions();
        if u64::from(width) * u64::from(height) > MAX_PIXELS || width.max(height) > MAX_SIDE {
            return Err(Unusable::TooLarge(width, height));
        }
        let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let color_profile = decoder.icc_profile().ok().flatten();
        let mut pixels = DynamicImage::from_decoder(decoder).map_err(damaged)?;
        pixels.apply_orientation(orientation);
        Ok(Self {
            pixels,
            // The result is always RGB, so a profile for another kind of color doesn't fit it.
            color_profile: color_profile.filter(|profile| profile.get(16..20) == Some(b"RGB ")),
        })
    }

    /// Makes JPEGs in several sizes, smallest first. They have no metadata, such as the location,
    /// and are never larger than the original.
    pub fn to_jpegs(&self) -> image::ImageResult<Vec<Jpeg>> {
        let mut pixels = on_white(&self.pixels);
        let mut jpegs = Vec::new();
        for limit in WIDTHS {
            let (width, height) = pixels.dimensions();
            if width > limit {
                let ratio = f64::from(limit) / f64::from(width);
                let height = (f64::from(height) * ratio).round().max(1.0) as u32;
                // Each size is made from the one before, which is much faster.
                pixels = image::imageops::resize(&pixels, limit, height, FilterType::Lanczos3);
            } else if !jpegs.is_empty() {
                continue;
            }
            jpegs.push(self.encode(&pixels)?);
        }
        jpegs.reverse();
        Ok(jpegs)
    }

    fn encode(&self, pixels: &RgbImage) -> image::ImageResult<Jpeg> {
        let mut bytes = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut bytes, QUALITY);
        if let Some(profile) = &self.color_profile {
            // The picture is still usable if its profile can't be added.
            let _ = encoder.set_icc_profile(profile.clone());
        }
        encoder.encode_image(pixels)?;
        let (width, height) = pixels.dimensions();
        Ok(Jpeg {
            width,
            height,
            bytes,
        })
    }
}

/// JPEG has no transparency, so transparent parts become white instead of black.
fn on_white(pixels: &DynamicImage) -> RgbImage {
    if !pixels.color().has_alpha() {
        return pixels.to_rgb8();
    }
    let pixels = pixels.to_rgba8();
    let mut result = RgbImage::new(pixels.width(), pixels.height());
    for (from, to) in pixels.pixels().zip(result.pixels_mut()) {
        let [red, green, blue, alpha] = from.0.map(u16::from);
        let mix = |color: u16| ((color * alpha + 255 * (255 - alpha)) / 255) as u8;
        to.0 = [red, green, blue].map(mix);
    }
    result
}
