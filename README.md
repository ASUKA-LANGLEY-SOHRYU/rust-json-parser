# jsonparser

Минимальный JSON-парсер на Rust. Проект разбирает JSON-текст или UTF-8-файл в дерево значений: `null`, логические значения, числа, строки, массивы и объекты. Парсер также проверяет корректность JSON и возвращает ошибку при неверном вводе.

## Сборка и запуск

Нужен установленный [Rust](https://www.rust-lang.org/tools/install) с Cargo.

```bash
cargo build
cargo run
```

Запуск использует пример `samples/json1.json` и выводит разобранное дерево в консоль.

## Тесты

```bash
cargo test
```

## Использование как библиотеки

```rust
use jsonparser::JsonParser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let value = JsonParser::parse_str(r#"{"hello": "world"}"#)?;
    println!("{value:#?}");
    Ok(())
}
```

Для чтения JSON из файла используйте `JsonParser::parse_file("path/to/file.json")`.
