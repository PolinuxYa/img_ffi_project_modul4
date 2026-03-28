use std::os::raw::{c_char, c_int};
use std::slice;

use serde::Deserialize;

/// Совпадает с `image_processor::plugin_loader::PLUGIN_OK`.
const PLUGIN_OK: c_int = 0;
/// Совпадает с `image_processor::plugin_loader::PLUGIN_ERR`.
const PLUGIN_ERR: c_int = -1;
/// Совпадает с `image_processor::plugin_loader::PLUGIN_ERR_BUFFER_SIZE`.
const PLUGIN_ERR_BUFFER_SIZE: c_int = 2;

fn rgba_byte_len(width: u32, height: u32) -> Option<usize> {
    let w = width as usize;
    let h = height as usize;
    w.checked_mul(h)?.checked_mul(4)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MirrorParams {
    #[serde(default = "default_true")]
    horizontal: bool,
    #[serde(default)]
    vertical: bool,
}

fn default_true() -> bool {
    true
}

/// Отражает изображение по горизонтали и/или вертикали согласно JSON-параметрам.
///
/// # Safety
///
/// Вызывающий код обязан гарантировать, что `data` указывает на доступный для записи буфер
/// длиной ровно `width * height * 4` байт на время вызова. `params` — либо null, либо указатель
/// на корректную NUL-терминированную C-строку.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    data: *mut u8,
    params: *const c_char,
) -> c_int {
    if data.is_null() {
        return PLUGIN_ERR;
    }
    let Some(len) = rgba_byte_len(width, height) else {
        return PLUGIN_ERR_BUFFER_SIZE;
    };
    if len == 0 {
        return PLUGIN_OK;
    }

    // SAFETY: Вызывающая сторона передает валидный RGBA-буфер размером width*height*4 байт.
    let pixels = unsafe { slice::from_raw_parts_mut(data, len) };
    let Some(parsed) = parse_params(params) else {
        return PLUGIN_OK;
    };
    if !parsed.horizontal && !parsed.vertical {
        return PLUGIN_OK;
    }

    if parsed.horizontal {
        mirror_horizontal(pixels, width as usize, height as usize);
    }
    if parsed.vertical {
        mirror_vertical(pixels, width as usize, height as usize);
    }
    PLUGIN_OK
}

fn mirror_horizontal(pixels: &mut [u8], width: usize, height: usize) {
    let row_len = width * 4;
    for y in 0..height {
        let row_start = y * row_len;
        let row = &mut pixels[row_start..row_start + row_len];
        for x in 0..(width / 2) {
            let left = x * 4;
            let right = (width - 1 - x) * 4;
            row.swap(left, right);
            row.swap(left + 1, right + 1);
            row.swap(left + 2, right + 2);
            row.swap(left + 3, right + 3);
        }
    }
}

fn mirror_vertical(pixels: &mut [u8], width: usize, height: usize) {
    let row_len = width * 4;
    for y in 0..(height / 2) {
        let top = y * row_len;
        let bottom = (height - 1 - y) * row_len;
        for i in 0..row_len {
            pixels.swap(top + i, bottom + i);
        }
    }
}

fn parse_params(params: *const c_char) -> Option<MirrorParams> {
    let text = if params.is_null() {
        String::new()
    } else {
        // SAFETY: Вызывающая сторона передает указатель на C-строку, завершенную NUL-байтом.
        unsafe { std::ffi::CStr::from_ptr(params) }
            .to_string_lossy()
            .to_string()
    };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(MirrorParams {
            horizontal: true,
            vertical: false,
        });
    }

    serde_json::from_str::<MirrorParams>(trimmed).ok()
}

#[cfg(test)]
mod tests {
    use super::{mirror_horizontal, mirror_vertical, parse_params};

    #[test]
    fn horizontal_mirror_swaps_pixels_in_row() {
        let mut pixels = vec![
            1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255, // 1x4
        ];
        mirror_horizontal(&mut pixels, 4, 1);
        let got: Vec<u8> = pixels.chunks_exact(4).map(|p| p[0]).collect();
        assert_eq!(got, vec![4, 3, 2, 1]);
    }

    #[test]
    fn vertical_mirror_swaps_rows() {
        let mut pixels = vec![
            10, 0, 0, 255, 11, 0, 0, 255, // row 0
            20, 0, 0, 255, 21, 0, 0, 255, // row 1
        ];
        mirror_vertical(&mut pixels, 2, 2);
        let got: Vec<u8> = pixels.chunks_exact(4).map(|p| p[0]).collect();
        assert_eq!(got, vec![20, 21, 10, 11]);
    }

    #[test]
    fn parse_params_from_json() {
        let raw = std::ffi::CString::new(r#"{"horizontal":false,"vertical":true}"#)
            .expect("валидная C-строка");
        let parsed = parse_params(raw.as_ptr()).expect("валидный JSON");
        assert!(!parsed.horizontal);
        assert!(parsed.vertical);
    }

    #[test]
    fn parse_params_rejects_unknown_fields() {
        let raw = std::ffi::CString::new(r#"{"horizontal":true,"extra":1}"#)
            .expect("валидная C-строка");
        assert!(parse_params(raw.as_ptr()).is_none());
    }
}
