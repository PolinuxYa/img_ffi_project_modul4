use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::slice;

/// Совпадает с `image_processor::plugin_loader::PLUGIN_OK`.
const PLUGIN_OK: c_int = 0;
/// Совпадает с `image_processor::plugin_loader::PLUGIN_ERR`.
const PLUGIN_ERR: c_int = -1;
/// Совпадает с `image_processor::plugin_loader::PLUGIN_ERR_NUMERIC_RANGE`.
const PLUGIN_ERR_NUMERIC_RANGE: c_int = 1;
/// Совпадает с `image_processor::plugin_loader::PLUGIN_ERR_BUFFER_SIZE`.
const PLUGIN_ERR_BUFFER_SIZE: c_int = 2;

fn rgba_byte_len(width: u32, height: u32) -> Option<usize> {
    let w = width as usize;
    let h = height as usize;
    w.checked_mul(h)?.checked_mul(4)
}

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BlurParams {
    #[serde(default = "default_radius")]
    radius: u32,
    #[serde(default = "default_iterations")]
    iterations: u32,
}

fn default_radius() -> u32 {
    1
}

fn default_iterations() -> u32 {
    1
}

/// Обрабатывает RGBA-буфер согласно JSON-параметрам.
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

    let Some(parsed) = parse_params(params) else {
        return PLUGIN_OK;
    };
    if parsed.radius == 0 || parsed.iterations == 0 {
        return PLUGIN_OK;
    }

    let w: i32 = match width.try_into() {
        Ok(v) => v,
        Err(_) => return PLUGIN_ERR_NUMERIC_RANGE,
    };
    let h: i32 = match height.try_into() {
        Ok(v) => v,
        Err(_) => return PLUGIN_ERR_NUMERIC_RANGE,
    };
    let radius: i32 = match parsed.radius.try_into() {
        Ok(v) => v,
        Err(_) => return PLUGIN_ERR_NUMERIC_RANGE,
    };

    // SAFETY: Вызывающая сторона передает валидный RGBA-буфер размером width*height*4 байт.
    let pixels = unsafe { slice::from_raw_parts_mut(data, len) };
    for _ in 0..parsed.iterations {
        blur_once(pixels, width as usize, w, h, radius);
    }
    PLUGIN_OK
}

fn blur_once(pixels: &mut [u8], width: usize, w: i32, h: i32, radius: i32) {
    let src = pixels.to_vec();

    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            let mut total_weight = 0.0f32;

            for ny in (y - radius)..=(y + radius) {
                if ny < 0 || ny >= h {
                    continue;
                }
                for nx in (x - radius)..=(x + radius) {
                    if nx < 0 || nx >= w {
                        continue;
                    }
                    let dx = (nx - x) as f32;
                    let dy = (ny - y) as f32;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let weight = 1.0 / (1.0 + dist);

                    let idx = ((ny as usize) * (width as usize) + (nx as usize)) * 4;
                    acc[0] += src[idx] as f32 * weight;
                    acc[1] += src[idx + 1] as f32 * weight;
                    acc[2] += src[idx + 2] as f32 * weight;
                    acc[3] += src[idx + 3] as f32 * weight;
                    total_weight += weight;
                }
            }

            if total_weight > 0.0 {
                let out_idx = ((y as usize) * width + (x as usize)) * 4;
                pixels[out_idx] = (acc[0] / total_weight).round().clamp(0.0, 255.0) as u8;
                pixels[out_idx + 1] = (acc[1] / total_weight).round().clamp(0.0, 255.0) as u8;
                pixels[out_idx + 2] = (acc[2] / total_weight).round().clamp(0.0, 255.0) as u8;
                pixels[out_idx + 3] = (acc[3] / total_weight).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

fn parse_params(params: *const c_char) -> Option<BlurParams> {
    if params.is_null() {
        return Some(BlurParams {
            radius: 1,
            iterations: 1,
        });
    }
    // SAFETY: Вызывающая сторона передает указатель на C-строку, завершенную NUL-байтом.
    let raw = match unsafe { CStr::from_ptr(params) }.to_str() {
        Ok(v) => v.trim().to_string(),
        Err(_) => {
            return Some(BlurParams {
                radius: 1,
                iterations: 1,
            });
        }
    };
    if raw.is_empty() {
        return Some(BlurParams {
            radius: 1,
            iterations: 1,
        });
    }

    serde_json::from_str::<BlurParams>(&raw).ok()
}

#[cfg(test)]
mod tests {
    use super::{blur_once, parse_params};
    use std::ffi::CString;

    #[test]
    fn parse_params_from_json() {
        let raw = CString::new(r#"{"radius":3,"iterations":2}"#).expect("валидная C-строка");
        let parsed = parse_params(raw.as_ptr()).expect("валидный JSON");
        assert_eq!(parsed.radius, 3);
        assert_eq!(parsed.iterations, 2);
    }

    #[test]
    fn parse_params_rejects_unknown_fields() {
        let raw = CString::new(r#"{"radius":2,"iterations":1,"extra":42}"#)
            .expect("валидная C-строка");
        assert!(parse_params(raw.as_ptr()).is_none());
    }

    #[test]
    fn rgba_byte_len_overflow_returns_none() {
        assert!(super::rgba_byte_len(u32::MAX, u32::MAX).is_none());
    }

    #[test]
    fn wide_image_width_does_not_fit_i32_without_silent_wrap() {
        let w: u32 = u32::MAX / 2 + 1;
        assert!(i32::try_from(w).is_err());
    }

    #[test]
    fn blur_once_changes_center_pixel() {
        let mut pixels = vec![
            0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, //
            0, 0, 0, 255, 255, 0, 0, 255, 0, 0, 0, 255, //
            0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, //
        ];
        let before = pixels[4 * 4];
        blur_once(&mut pixels, 3, 3, 3, 1);
        let after = pixels[4 * 4];
        assert!(after < before);
        assert!(after > 0);
    }
}
