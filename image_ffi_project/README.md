# image_ffi_project

Workspace for `image_processor` and plugin crates.

## Structure

- `image_processor` - CLI app that loads PNG, applies plugin, saves result
- `mirror_plugin` - sample dynamic plugin (horizontal mirror)
- `blur_plugin` - sample dynamic plugin (box blur, `radius` from params)

## Build

```bash
cargo build
```

## Tests

```bash
cargo test
```

## Run CLI

```bash
cargo run -p image_processor -- \
  --input input.png \
  --output output.png \
  --plugin mirror_plugin \
  --params params.txt \
  --plugin-path target/debug
```

`params.txt` example (JSON):

```text
{"radius":2,"iterations":3}
```

## Processing pipeline

`image_processor` does the following:

1. Loads and decodes input PNG using `image`.
2. Converts image to `Rgba8`, reads `width`, `height`, and flat RGBA buffer.
3. Dynamically loads plugin library from `--plugin-path`:
   - Linux: `lib<plugin>.so`
   - macOS: `lib<plugin>.dylib`
   - Windows: `<plugin>.dll`
4. Resolves plugin function with this API:

```rust
#[no_mangle]
pub extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,     // RGBA-буфер, 4 байта на пиксель
    params: *const c_char,  // текст параметров из файла
)
```

5. Rebuilds image from the same RGBA buffer and saves PNG to `--output`.

## Plugin params examples

- `mirror_plugin`: `{"horizontal":true,"vertical":false}`
- `blur_plugin`: `{"radius":2,"iterations":3}`

Параметры валидируются строго: неизвестные поля в JSON считаются ошибкой, и плагин в таком случае не применяет эффект.
