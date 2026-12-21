use std::sync::OnceLock;

use fontdue::{Font, FontSettings};
use qrcode::{Color, QrCode, types::QrError};

const WIDTH: usize = 640;
const MARGIN: usize = 48;
const ITEM_WIDTH: usize = 350;
const TEXT_SIZE: f32 = 18.0;
const LINE_HEIGHT: usize = 25;
const MAX_LINES: usize = 100;
const MAX_HEIGHT: usize = 24_000;
const MAX_LABEL_BYTES: usize = 512;
const FONT: &[u8] = include_bytes!("../../resources/fonts/NotoSans-Regular.ttf");

pub struct ReceiptImage<'a> {
    pub order_reference: &'a str,
    pub confirmed_date: &'a str,
    pub currency: &'a str,
    pub total_minor: i64,
    pub lines: &'a [ReceiptImageLine<'a>],
    pub verification_url: &'a str,
}

pub struct ReceiptImageLine<'a> {
    pub description: &'a str,
    pub quantity: u32,
    pub total_minor: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum ReceiptImageError {
    #[error("receipt contains too many lines")]
    TooManyLines,
    #[error("receipt content is outside the supported bounds")]
    InvalidContent,
    #[error("the receipt font could not be loaded: {0}")]
    Font(&'static str),
    #[error("the verification link could not be encoded as a QR code")]
    Qr(#[from] QrError),
    #[error("the receipt image could not be encoded as PNG")]
    Png(#[from] png::EncodingError),
}

pub fn render_receipt(receipt: &ReceiptImage<'_>) -> Result<Vec<u8>, ReceiptImageError> {
    validate_bounds(receipt)?;
    static RECEIPT_FONT: OnceLock<Result<Font, &'static str>> = OnceLock::new();
    let font = RECEIPT_FONT
        .get_or_init(|| Font::from_bytes(FONT, FontSettings::default()))
        .as_ref()
        .map_err(|error| ReceiptImageError::Font(error))?;

    let qr = QrCode::new(receipt.verification_url)?;
    let qr_size = qr.width() + 8;
    let qr_scale = (340 / qr_size).min(8);
    let qr_width = qr_size * qr_scale;
    let rows: Vec<_> = receipt
        .lines
        .iter()
        .map(|line| {
            let label = line.description.split_whitespace().collect::<Vec<_>>().join(" ");
            wrap_text(font, &format!("{} × {label}", line.quantity), ITEM_WIDTH)
        })
        .collect();
    let items_height: usize = rows.iter().map(|row| row.len() * LINE_HEIGHT + 12).sum();
    let total_y = 195 + items_height;
    let qr_y = total_y + 60;
    let height = qr_y + qr_width + 52;
    if height > MAX_HEIGHT {
        return Err(ReceiptImageError::InvalidContent);
    }

    let mut canvas = Canvas {
        pixels: vec![255; WIDTH * height],
        font,
    };
    canvas.text(MARGIN, 61, 33.0, "Tokyo Vibes");
    canvas.text(MARGIN, 95, 22.0, "Order receipt");
    canvas.text(MARGIN, 127, TEXT_SIZE, receipt.order_reference);
    canvas.text(MARGIN, 154, TEXT_SIZE, &format!("Confirmed {}", receipt.confirmed_date));
    canvas.rule(170);

    let mut baseline = 198;
    for (line, row) in receipt.lines.iter().zip(rows) {
        canvas.right_text(baseline, TEXT_SIZE, &format_money(receipt.currency, line.total_minor));
        for text in row {
            canvas.text(MARGIN, baseline, TEXT_SIZE, &text);
            baseline += LINE_HEIGHT;
        }
        baseline += 12;
    }

    canvas.rule(total_y);
    canvas.text(MARGIN, total_y + 33, 24.0, "Order total");
    canvas.right_text(total_y + 33, 24.0, &format_money(receipt.currency, receipt.total_minor));
    canvas.qr(&qr, (WIDTH - qr_width) / 2, qr_y, qr_scale);
    let caption = "Scan to verify this receipt";
    let caption_x = (WIDTH - text_width(font, caption, TEXT_SIZE).ceil() as usize) / 2;
    canvas.text(caption_x, qr_y + qr_width + 20, TEXT_SIZE, caption);

    let mut result = Vec::new();
    let mut encoder = png::Encoder::new(&mut result, WIDTH as u32, height as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&canvas.pixels)?;
    writer.finish()?;
    Ok(result)
}

fn validate_bounds(receipt: &ReceiptImage<'_>) -> Result<(), ReceiptImageError> {
    if receipt.lines.len() > MAX_LINES {
        return Err(ReceiptImageError::TooManyLines);
    }
    if receipt.order_reference.is_empty()
        || receipt.order_reference.len() > 48
        || receipt.confirmed_date.is_empty()
        || receipt.confirmed_date.len() > 32
        || receipt.currency.len() != 3
        || !receipt.currency.bytes().all(|byte| byte.is_ascii_uppercase())
        || receipt.verification_url.is_empty()
        || receipt.verification_url.len() > 512
        || receipt
            .lines
            .iter()
            .any(|line| line.description.len() > MAX_LABEL_BYTES)
    {
        return Err(ReceiptImageError::InvalidContent);
    }
    Ok(())
}

fn format_money(currency: &str, minor: i64) -> String {
    let sign = if minor.is_negative() { "-" } else { "" };
    let absolute = minor.unsigned_abs();
    if currency == "NIO" {
        return format!("{sign}C$ {}.{:02}", absolute / 100, absolute % 100);
    }
    format!("{sign}{currency} {}.{:02}", absolute / 100, absolute % 100)
}

fn text_width(font: &Font, text: &str, size: f32) -> f32 {
    text.chars()
        .map(|character| font.metrics(character, size).advance_width)
        .sum()
}

fn wrap_text(font: &Font, text: &str, max_width: usize) -> Vec<String> {
    let mut result = Vec::new();
    let mut row = String::new();
    let mut row_width = 0.0;
    let max_width = max_width as f32;
    let space_width = text_width(font, " ", TEXT_SIZE);
    for word in text.split_whitespace() {
        let width = text_width(font, word, TEXT_SIZE);
        if !row.is_empty() && row_width + space_width + width > max_width {
            result.push(std::mem::take(&mut row));
            row_width = 0.0;
        }
        if !row.is_empty() {
            row.push(' ');
            row_width += space_width;
        }
        for character in word.chars() {
            let width = font.metrics(character, TEXT_SIZE).advance_width;
            if row_width + width > max_width {
                result.push(std::mem::take(&mut row));
                row_width = 0.0;
            }
            row.push(character);
            row_width += width;
        }
    }
    if !row.is_empty() {
        result.push(row);
    }
    result
}

struct Canvas<'a> {
    pixels: Vec<u8>,
    font: &'a Font,
}

impl Canvas<'_> {
    fn text(&mut self, x: usize, baseline: usize, size: f32, text: &str) {
        let mut cursor = x as f32;
        for character in text.chars() {
            let (metrics, bitmap) = self.font.rasterize(character, size);
            let x = cursor.round() as i32 + metrics.xmin;
            let y = baseline as i32 - metrics.ymin - metrics.height as i32;
            for (row, coverage) in bitmap.chunks(metrics.width.max(1)).enumerate() {
                for (column, alpha) in coverage.iter().enumerate() {
                    let pixel_x = x + column as i32;
                    let pixel_y = y + row as i32;
                    if pixel_y >= 0 && (0..WIDTH as i32).contains(&pixel_x) {
                        let position = pixel_y as usize * WIDTH + pixel_x as usize;
                        if let Some(pixel) = self.pixels.get_mut(position) {
                            *pixel = (*pixel).min(255 - alpha);
                        }
                    }
                }
            }
            cursor += metrics.advance_width;
        }
    }

    fn right_text(&mut self, baseline: usize, size: f32, text: &str) {
        let x = WIDTH - MARGIN - text_width(self.font, text, size).ceil() as usize;
        self.text(x, baseline, size, text);
    }

    fn rule(&mut self, y: usize) {
        self.pixels[y * WIDTH + MARGIN..(y + 1) * WIDTH - MARGIN].fill(192);
    }

    fn qr(&mut self, qr: &QrCode, x: usize, y: usize, scale: usize) {
        let quiet_zone = 4 * scale;
        let origin_x = x + quiet_zone;
        let origin_y = y + quiet_zone;
        for row in 0..qr.width() {
            for column in 0..qr.width() {
                if qr[(column, row)] == Color::Dark {
                    for subrow in 0..scale {
                        let start = (origin_y + row * scale + subrow) * WIDTH + origin_x + column * scale;
                        self.pixels[start..start + scale].fill(0);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn example<'a>(lines: &'a [ReceiptImageLine<'a>]) -> ReceiptImage<'a> {
        ReceiptImage {
            order_reference: "TV-2026-0142",
            confirmed_date: "2026-12-02",
            currency: "USD",
            total_minor: 4_200,
            lines,
            verification_url: "https://shop.example.test/receipts/verify/irk9jO6er362cfSbHySjO20ZwrSRamXyQG6Rsfp49eU",
        }
    }

    #[test]
    fn png_contains_a_readable_qr_for_exact_verification_url() {
        let lines = [
            ReceiptImageLine {
                description: "Ribbed shirt (Medium)",
                quantity: 2,
                total_minor: 3_400,
            },
            ReceiptImageLine {
                description: "Écru socks",
                quantity: 1,
                total_minor: 800,
            },
        ];
        let receipt = example(&lines);
        let png = render_receipt(&receipt).unwrap();
        let mut reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut pixels).unwrap();
        assert_eq!(frame.color_type, png::ColorType::Grayscale);
        assert_eq!(frame.bit_depth, png::BitDepth::Eight);

        let width = frame.width as usize;
        let mut image =
            rqrr::PreparedImage::prepare_from_greyscale(width, frame.height as usize, |x, y| pixels[y * width + x]);
        let mut grids = image.detect_grids();
        assert_eq!(grids.len(), 1);
        let (_, decoded) = grids.remove(0).decode().unwrap();
        assert_eq!(decoded, receipt.verification_url);
    }

    #[test]
    fn rejects_an_oversized_receipt_before_allocating_a_canvas() {
        let lines: Vec<_> = (0..101)
            .map(|_| ReceiptImageLine {
                description: "V-neck shirt",
                quantity: 1,
                total_minor: 42,
            })
            .collect();
        assert!(matches!(
            render_receipt(&example(&lines)),
            Err(ReceiptImageError::TooManyLines)
        ));
    }

    #[test]
    fn formats_money_from_integers_without_rounding() {
        assert_eq!(format_money("NIO", 40_000), "C$ 400.00");
        assert_eq!(format_money("USD", 4_205), "USD 42.05");
        assert_eq!(format_money("USD", -5), "-USD 0.05");
    }
}
