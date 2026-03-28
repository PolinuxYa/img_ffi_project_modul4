use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::ffi::CString;
use std::path::{Path, PathBuf};

use libloading::{Library, Symbol};
use std::os::raw::c_int;

use crate::error::ImageProcessorError;

/// Успех и коды ошибок из плагина `process_image` (C ABI).
pub const PLUGIN_OK: c_int = 0;
/// Общая ошибка (например, null-указатель на пиксели).
pub const PLUGIN_ERR: c_int = -1;
pub const PLUGIN_ERR_NUMERIC_RANGE: c_int = 1;
/// `width * height * 4` не помещается в `usize` на целевой платформе плагина.
pub const PLUGIN_ERR_BUFFER_SIZE: c_int = 2;

fn rgba_byte_len(width: u32, height: u32) -> Option<usize> {
    let w = width as usize;
    let h = height as usize;
    w.checked_mul(h)?.checked_mul(4)
}

type ProcessFn = unsafe extern "C" fn(u32, u32, *mut u8, *const std::ffi::c_char) -> c_int;

pub struct Plugin {
    _lib: Library,
    process_fn: ProcessFn,
}

impl Plugin {
    pub fn load(plugin_dir: &Path, plugin_name: &str) -> Result<Self, ImageProcessorError> {
        let lib_path = plugin_dir.join(plugin_library_filename(plugin_name));

        if !lib_path.exists() {
            return Err(ImageProcessorError::PluginLoad(format!(
                "plugin library not found at {}",
                lib_path.display()
            )));
        }

        // SAFETY: Загрузка динамической библиотеки небезопасна по природе; используем проверенный путь.
        let lib = unsafe { Library::new(&lib_path) }.map_err(|e| {
            ImageProcessorError::PluginLoad(format!("{} ({})", lib_path.display(), e))
        })?;

        let process_fn = unsafe {
            // SAFETY: Запрашиваем символ с точно ожидаемой сигнатурой C ABI.
            let symbol: Symbol<ProcessFn> = lib
                .get(b"process_image\0")
                .map_err(|e| ImageProcessorError::SymbolLoad(e.to_string()))?;
            *symbol
        };

        Ok(Self {
            _lib: lib,
            process_fn,
        })
    }

    pub fn process(
        &self,
        rgba: &mut [u8],
        width: u32,
        height: u32,
        params: &str,
    ) -> Result<(), ImageProcessorError> {
        let Some(expected) = rgba_byte_len(width, height) else {
            return Err(ImageProcessorError::PluginProcessing(
                "RGBA buffer byte length does not fit in usize (overflow)".to_string(),
            ));
        };
        if rgba.len() != expected {
            return Err(ImageProcessorError::InvalidBufferLength {
                expected,
                actual: rgba.len(),
            });
        }

        let params_c = CString::new(params).map_err(|e| {
            ImageProcessorError::InvalidParams(format!("contains interior null byte: {e}"))
        })?;

        // SAFETY: Длина буфера проверена; указатели остаются валидными на время вызова.
        let code = unsafe { (self.process_fn)(width, height, rgba.as_mut_ptr(), params_c.as_ptr()) };
        match code {
            PLUGIN_OK => Ok(()),
            PLUGIN_ERR => Err(ImageProcessorError::PluginProcessing(
                "plugin reported an error (e.g. null RGBA buffer pointer)".to_string(),
            )),
            PLUGIN_ERR_NUMERIC_RANGE => Err(ImageProcessorError::PluginProcessing(
                "image width, height, or blur radius do not fit in i32 (numeric range)"
                    .to_string(),
            )),
            PLUGIN_ERR_BUFFER_SIZE => Err(ImageProcessorError::PluginProcessing(
                "RGBA buffer byte length does not fit in usize (overflow)".to_string(),
            )),
            other => Err(ImageProcessorError::PluginProcessing(format!(
                "plugin returned unexpected error code {other}"
            ))),
        }
    }
}

pub fn default_plugin_path() -> PathBuf {
    PathBuf::from("target/debug")
}

fn plugin_library_filename(plugin_name: &str) -> String {
    format!("{DLL_PREFIX}{plugin_name}{DLL_SUFFIX}")
}
