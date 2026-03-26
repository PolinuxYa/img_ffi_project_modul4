# image_ffi_project

Проект включает CLI-приложение `image_processor`, которое загружает PNG-изображение, динамически подключает плагин и сохраняет результат. Плагины реализованы как динамические библиотеки (`cdylib`).

## Структура

- `image_processor` — CLI-приложение (загрузка PNG, вызов плагина, сохранение результата)
- `mirror_plugin` — пример динамического плагина (зеркальный разворот)
- `blur_plugin` — пример динамического плагина (размытие)

## Сборка

```bash
cargo build
```

## Тесты

```bash
cargo test
```

## Запуск CLI

```bash
cargo run -p image_processor -- \
  --input input.png \
  --output output.png \
  --plugin mirror_plugin \
  --params params.json \
  --plugin-path target/debug
```

Аргументы:

- `--input` — путь к исходному PNG-файлу
- `--output` — путь, куда будет сохранено обработанное PNG-изображение
- `--plugin` — имя плагина без расширения (например, `mirror_plugin`)
- `--params` — путь к текстовому файлу с параметрами плагина (строка JSON)
- `--plugin-path` — директория, где лежат библиотеки плагинов (по умолчанию `target/debug`)

## Параметры плагина (`params`)

`--params` передаёт плагину строку JSON.

Пример для blur:

```json
{"radius": 2, "iterations": 3}
```

## Обработка: пайплайн

`image_processor` делает следующее:

1. Загружает и декодирует входной PNG с помощью `image`.
2. Преобразует изображение в `Rgba8` и получает плоский буфер RGBA (`width * height * 4` байт).
3. Загружает динамическую библиотеку плагина из `--plugin-path`:
   - Linux: `lib<plugin>.so`
   - macOS: `lib<plugin>.dylib`
   - Windows: `<plugin>.dll`
4. Загружает и вызывает функцию плагина с API:

```rust
#[no_mangle]
pub extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,     // RGBA-буфер, 4 байта на пиксель
    params: *const c_char,  // текст параметров из файла (JSON)
)
```

5. После обработки плагином изображение сохраняется в PNG по пути `--output`.

## Примеры `params` для плагинов

- `mirror_plugin`: `{"horizontal": true, "vertical": false}`
- `blur_plugin`: `{"radius": 2, "iterations": 3}`

## Валидация параметров

Параметры валидируются строго: неизвестные поля в JSON считаются ошибкой, и плагин в таком случае не применяет эффект.
