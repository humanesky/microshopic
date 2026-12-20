use std::{fs::File, io, io::BufReader, path::Path};

use image::{
    DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder, ImageReader, RgbImage, RgbaImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
    imageops::FilterType,
    metadata::Orientation,
};

/// The sizes that browsers can choose from.
const WIDTHS: [u32; 3] = [1600, 800, 400];
const QUALITY: u8 = 82;

/// The space for the logo in the header, in CSS pixels.
const LOGO_SPACE: (u32, u32) = (240, 48);
/// How many pixels the sharpest screens have for each CSS pixel.
const LOGO_DENSITY: u32 = 3;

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

/// A PNG, because logos are often transparent.
pub struct Logo {
    /// The size to show it at, in CSS pixels.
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

    /// Makes the logo for the header. It's never shown larger than the original.
    pub fn into_logo(self) -> image::ImageResult<Logo> {
        let size = (self.pixels.width(), self.pixels.height());
        let (width, height) = fit(size, LOGO_SPACE);
        let space = (LOGO_SPACE.0 * LOGO_DENSITY, LOGO_SPACE.1 * LOGO_DENSITY);
        let sharp = fit(size, space);
        let mut pixels = self.pixels.into_rgba8();
        if sharp != size {
            pixels = shrink(pixels, sharp);
        }

        let mut bytes = Vec::new();
        let mut encoder = PngEncoder::new(&mut bytes);
        if let Some(profile) = self.color_profile {
            // The picture is still usable if its profile can't be added.
            let _ = encoder.set_icc_profile(profile);
        }
        encoder.write_image(&pixels, sharp.0, sharp.1, ExtendedColorType::Rgba8)?;
        Ok(Logo {
            width,
            height,
            bytes,
        })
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

/// The largest size with the same shape that fits into the space, but not larger than the original.
fn fit((width, height): (u32, u32), space: (u32, u32)) -> (u32, u32) {
    let ratio = |space: u32, side: u32| f64::from(space) / f64::from(side);
    let scale = ratio(space.0, width).min(ratio(space.1, height)).min(1.0);
    let side = |side: u32| (f64::from(side) * scale).round().max(1.0) as u32;
    (side(width), side(height))
}

/// Transparent pixels have a color too, which must not show at the edges of the smaller picture. So
/// each color counts only as much as its pixel is visible.
fn shrink(mut pixels: RgbaImage, (width, height): (u32, u32)) -> RgbaImage {
    for pixel in pixels.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0.map(u32::from);
        let weigh = |color: u32| ((color * alpha + 127) / 255) as u8;
        pixel.0 = [weigh(red), weigh(green), weigh(blue), alpha as u8];
    }
    let mut pixels = image::imageops::resize(&pixels, width, height, FilterType::Lanczos3);
    for pixel in pixels.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0.map(u32::from);
        let restore = |color: u32| ((color * 255 + alpha / 2) / alpha.max(1)).min(255) as u8;
        pixel.0 = [restore(red), restore(green), restore(blue), alpha as u8];
    }
    pixels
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
