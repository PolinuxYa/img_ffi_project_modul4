use std::ffi::CString;
use std::path::{Path, PathBuf};

use libloading::{Library, Symbol};

use crate::error::ImageProcessorError;

type ProcessFn = unsafe extern "C" fn(u32, u32, *mut u8, *const std::ffi::c_char);

pub struct Plugin {
    _lib: Library,
    process_fn: ProcessFn,
}

impl Plugin {
    pub fn load(plugin_dir: &Path, plugin_name: &str) -> Result<Self, ImageProcessorError> {
        let file_name = format!("{}{}{}", lib_prefix(), plugin_name, lib_extension());
        let lib_path = plugin_dir.join(file_name);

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
        let expected = (width as usize) * (height as usize) * 4;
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
        unsafe { (self.process_fn)(width, height, rgba.as_mut_ptr(), params_c.as_ptr()) };
        Ok(())
    }
}

pub fn default_plugin_path() -> PathBuf {
    PathBuf::from("target/debug")
}

fn lib_prefix() -> &'static str {
    if cfg!(target_os = "windows") {
        ""
    } else {
        "lib"
    }
}

fn lib_extension() -> &'static str {
    if cfg!(target_os = "windows") {
        ".dll"
    } else if cfg!(target_os = "macos") {
        ".dylib"
    } else {
        ".so"
    }
}
