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
use jsonparser::{JsonParser, JsonSerializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let value = JsonParser::parse_str(r#"{"hello": "world"}"#)?;
    println!("{value:#?}");

    let serializer = JsonSerializer::create(&value);
    println!("{}", serializer.to_json());
    println!("{}", serializer.to_pretty_json());

    Ok(())
}
```

Для чтения JSON из файла используйте `JsonParser::parse_file("path/to/file.json")`.

`JsonSerializer::create(&value)` создаёт сериализатор для `JsonNode`. Метод `to_json()` возвращает компактную JSON-строку, а `to_pretty_json()` — форматированную с отступами.

## Преобразование структур

Трейты `ToJson` и `FromJson` позволяют преобразовывать значения в JSON-строку и создавать значения из JSON-строки. Для пользовательской структуры реализуйте `ToJsonNode` и `FromJsonNode`: `ToJson` и `FromJson` предоставят методы `to_json()` и `from_json()`.

```rust
use std::collections::HashMap;
use jsonparser::{
    FromJson, FromJsonNode, JsonNode, ToJson, ToJsonNode,
};

struct User {
    name: String,
    age: u8,
}

impl ToJsonNode for User {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::Object(HashMap::from([
            ("name".to_string(), self.name.to_json_node()),
            ("age".to_string(), self.age.to_json_node()),
        ]))
    }
}

impl FromJsonNode for User {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        let JsonNode::Object(mut fields) = node else {
            return Err("ожидался JSON-объект".into());
        };

        let name = String::from_json_node(
            fields.remove("name").ok_or("отсутствует поле `name`")?,
        )?;
        let age = u8::from_json_node(
            fields.remove("age").ok_or("отсутствует поле `age`")?,
        )?;

        Ok(Self { name, age })
    }
}

fn main() -> Result<(), String> {
    let user = User {
        name: "Аня".into(),
        age: 15,
    };

    let json = user.to_json();
    let restored = User::from_json(&json)?;
    Ok(())
}
```

Для `bool`, `String`, целых чисел, `f32`, `f64`, `Option<T>`, `Vec<T>` и `HashMap<String, T>` реализации уже есть. Их можно использовать внутри собственных `ToJsonNode` и `FromJsonNode`, как в примере выше. При сериализации `NaN` и бесконечности преобразуются в `null`, поскольку JSON не имеет для них числовых значений.

## Макросы для структур

Крейт `json_node_derive` содержит derive-макросы `ToJsonNode` и `FromJsonNode`. Они автоматически реализуют одноимённые трейты для структур с именованными полями: поля преобразуются в свойства JSON-объекта, а при чтении JSON значения свойств преобразуются обратно в типы полей. Типы полей должны реализовывать соответствующий трейт. Макросы поддерживают только структуры с именованными полями.

Настроить JSON-свойство можно атрибутом `#[json_properties(...)]` над полем:

| Параметр | Действие |
| --- | --- |
| `name = "property"` | Использовать указанное имя JSON-свойства вместо имени поля Rust. |
| `ignore` | Не включать поле в объект, создаваемый `ToJsonNode`. |
| `default = expression` | В `FromJsonNode` использовать выражение, если свойства нет. |

Если свойство отсутствует и значение по умолчанию не задано, десериализация вернёт ошибку. Сейчас `ignore` влияет на сериализацию; при десериализации поле всё равно ожидается, если для него не задано значение по умолчанию.

```rust
use jsonparser::{FromJson, ToJson};
use json_node_derive::{FromJsonNode, ToJsonNode};

#[derive(ToJsonNode, FromJsonNode)]
struct User {
    name: String,
    age: u8,
    address: Address,
}

#[derive(ToJsonNode, FromJsonNode)]
struct Address {
    city: String,
    street: String,
}

fn main() -> Result<(), String> {
    let user = User {
        name: "Аня".into(),
        age: 15,
        address: Address {
            city: "Москва".into(),
            street: "Тверская".into(),
        },
    };

    let json = user.to_json();
    let restored = User::from_json(&json)?;
    Ok(())
}
```

`ToJson` и `FromJson` предоставляют методы `to_json()` и `from_json()` поверх сгенерированных реализаций. Для использования макросов добавьте `json_node_derive` в зависимости проекта.
