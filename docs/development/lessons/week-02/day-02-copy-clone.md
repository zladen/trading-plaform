# Занятие 7 — Неделя 2, День 2

**Тема:** `Copy` и `Clone`: неявное копирование и явное дублирование.

**Ветка:** `lesson/02-02-copy-clone`.

**Статус:** `IN_PROGRESS` (на момент выдачи; актуальный статус — в
[`RUST_LEARNING_PROGRESS.md`](../../RUST_LEARNING_PROGRESS.md)).

**Цель обучения:**
Понять, почему числа и `char` после передачи в функцию остаются доступны, а
`String` — нет. Различать два механизма: **`Copy`** — неявное побитовое
копирование значения без кучи, и **`Clone`** — явное дублирование через
`.clone()`, которое для `String` создаёт новый буфер в куче. Научиться
осознанно выбирать между перемещением, копированием и клонированием и не
вызывать `.clone()` там, где тип и так `Copy`.

**Словарь на сегодня.** Трейт — набор требований к поведению типа. `Copy` и
`Clone` — встроенные трейты стандартной библиотеки. Писать собственные трейты и
`impl` будем позже (Неделя 3 — структуры и `impl`, Неделя 6 — трейты).
`#[derive(...)]` в коде продукта сегодня только **читаешь**: эта запись просит
компилятор автоматически сгенерировать реализацию перечисленных трейтов.
Ссылки `&` и `&mut` — **Неделя 2, День 3**, сегодня их писать нельзя.

---

## Разминка (вспоминание без подсказок)

Ответь коротко, не подглядывая в конспект. На вопросы разминки подсказки не
даются, и в Learning Assessment они не входят. Проверка ответов — в Части 4:
верный ответ по теме из `Spaced Review` продлевает интервал повторения, неверный
возвращает тему в `Topics To Repeat`.

**Р1 (Week 2, День 1 — владение и перемещение).** Что произойдёт при сборке
следующей программы? Назови код ошибки и объясни, кто владеет строкой после
вызова `show`.

```rust
fn show(symbol: String) {
    println!("{symbol}");
}

fn main() {
    let symbol = String::from("btcusdt");
    show(symbol);
    println!("after {symbol}");
}
```

<!-- Ответ: пиши здесь -->

**Р2 (Week 1, День 5 — функции и возвращаемое значение).** Почему эта функция
не компилируется? Назови код ошибки и покажи исправленную строку.

```rust
fn double(x: u64) -> u64 {
    x * 2;
}
```

<!-- Ответ: пиши здесь -->

**Р3 (Week 1, День 4 — циклы; тема не связана с текущей).** Сколько раз
выполнится тело цикла и какое значение будет у `attempts` после него?

```rust
let mut attempts = 0;
while attempts < 3 {
    attempts += 1;
}
```

<!-- Ответ: пиши здесь -->

---

## Часть 1. Теория

### Наблюдение из Дня 1: числа и строки ведут себя по-разному

Вчера мы видели:

```rust
fn print_quantity(quantity: u64) {
    println!("quantity {quantity}");
}

fn main() {
    let quantity = 3;
    print_quantity(quantity);
    println!("quantity again {quantity}");   // работает: 3
}
```

С числом всё в порядке, а с `String` в той же ситуации — ошибка `E0382`. Текст
ошибки подсказывает причину:

```text
move occurs because `symbol` has type `String`, which does not implement the `Copy` trait
```

Сегодня разбираемся, что такое `Copy` и почему у `String` его нет.

### `Copy` — значение копируется побитово и молча

Типы, которые реализуют `Copy`, при присваивании и при передаче в функцию
**копируются**: байты значения просто дублируются на стеке. Оригинал остаётся
действительным, потому что никто не владеет внешним ресурсом — вся информация
лежит внутри самого значения.

```rust
let quantity: u64 = 3;
let copy = quantity;      // копия значения 3
println!("{quantity} {copy}");   // 3 3 — обе переменные доступны
```

`Copy` реализован у скалярных типов из Дня 3:

| Тип | Почему `Copy` |
| --- | --- |
| `u8`, `u16`, `u32`, `u64`, `usize` | фиксированный размер, только число на стеке |
| `i8`, `i16`, `i32`, `i64`, `isize` | то же самое |
| `f32`, `f64` | фиксированный размер, число на стеке |
| `bool` | 1 байт на стеке |
| `char` | 4 байта на стеке |

Копирование происходит **неявно**: в коде не пишется никакого специального
слова. Компилятор сам выбирает копирование, потому что тип помечен `Copy`.

### Почему `String` не может быть `Copy`

`String` — это заголовок на стеке (указатель, длина, ёмкость) и буфер в куче.
Если бы присваивание `let backup = symbol;` копировало заголовок как у `u64`,
получилось бы **два владельца одного буфера в куче**. При выходе из области
видимости оба освободили бы одну и ту же память — то самое двойное освобождение
(`double free`), от которого Rust защищает.

Поэтому у `String` нет `Copy`. Остаётся два варианта: **переместить** владение
или **явно склонировать** значение.

### `Clone` — явное дублирование через `.clone()`

Тип `String` реализует трейт `Clone`. Чтобы получить независимую копию строки,
вызывают метод `.clone()`:

```rust
let symbol = String::from("btcusdt");
let backup = symbol.clone();     // новый буфер в куче
println!("{symbol}");            // btcusdt — оригинал доступен
println!("{backup}");            // btcusdt — копия доступна
```

Что происходит в памяти:

```text
до clone:
  symbol  --> [ptr, len, cap] --> куча: "btcusdt"

после symbol.clone():
  symbol  --> [ptr, len, cap] --> куча: "btcusdt"   (буфер 1)
  backup  --> [ptr, len, cap] --> куча: "btcusdt"   (буфер 2, новая аллокация)
```

Ключевые различия:

| | `Copy` | `Clone` |
| --- | --- | --- |
| Как вызывается | неявно, при присваивании или вызове | явно: `.clone()` |
| Что копируется | все байты значения на стеке | значение целиком; для `String` — новый буфер и байты текста |
| Стоимость | маленькая, фиксированная | может быть большой: зависит от размера данных |
| Оригинал после операции | остаётся доступен | остаётся доступен |
| Есть у `String` | нет | да |
| Есть у `u64`, `bool`, `char` | да | да |

`Clone` есть и у `Copy`-типов, но **вызывать `.clone()` у `u64` не нужно**:
`quantity.clone()` компилируется и работает, однако Clippy с `-D warnings`
считает это ошибкой:

```text
error: using `clone` on type `u64` which implements the `Copy` trait
  = note: `-D clippy::clone-on-copy` implied by `-D warnings`
```

Правило: у `Copy`-типа просто используй значение — `let copy = quantity;`. А
`.clone()` пиши только у типов, которые не `Copy` (сегодня это `String`).

### `Copy` требует `Clone`

В стандартной библиотеке `Copy` объявлен как `pub trait Copy: Clone` — то есть
**любой `Copy`-тип обязан быть `Clone`**. Если попросить компилятор вывести
`Copy` без `Clone`, он откажется:

```rust
#[derive(Copy)]
struct Simple;
```

```text
error[E0277]: the trait bound `Simple: Clone` is not satisfied
note: required by a bound in `Copy`
  |
  | pub trait Copy: Clone {
  |                 ^^^^^ required by this bound in `Copy`
help: consider annotating `Simple` with `#[derive(Clone)]
```

Запись `#[derive(Clone, Copy)]` в коде продукта означает «сгенерировать оба
поведения». Если же попытаться сделать `Copy` тип, внутри которого лежит
`String`, компилятор тоже откажется:

```rust
#[derive(Clone, Copy)]
struct RequestId(String);
```

```text
error[E0204]: the trait `Copy` cannot be implemented for this type
  |
2 | struct RequestId(String);
  |        ^^^^^^^^^ ------ this field does not implement `Copy`
```

Эти два фрагмента кода писать сегодня не нужно: `struct` и `#[derive]` — материал
Недели 3. Мы только **читаем** их, чтобы понимать смысл строк
`#[derive(..., Clone, Copy, ...)]` в продукте.

### Разобранный пример (`worked example`)

Возьмём программу, в которой рядом работают `u64` и `String`.

```rust
fn show_quantity(quantity: u64) {
    println!("quantity {quantity}");
}

fn show_symbol(symbol: String) {
    println!("symbol {symbol}");
}

fn main() {
    let quantity: u64 = 3;
    show_quantity(quantity);
    println!("quantity after {quantity}");

    let symbol = String::from("btcusdt");
    let backup = symbol;              // <-- пауза: предскажи результат до запуска
    show_symbol(symbol);
    println!("backup {backup}");
}
```

**Пауза «что произойдёт, если…».** До запуска ответь себе на три вопроса:

1. Скомпилируется ли программа?
2. Если нет — на какой строке ошибка и какой код?
3. Если заменить `let backup = symbol;` на `let backup = symbol.clone();`,
   что напечатает программа?

**Разбор шаг за шагом.**

- `quantity: u64` — тип `Copy`. `show_quantity(quantity)` копирует число в
  параметр: в `main` остаётся своё `quantity = 3`, в функции — своя копия. Обе
  строки `quantity` печатают `3`.
- `let backup = symbol;` — `String` не `Copy`, поэтому здесь **перемещение**:
  заголовок от `symbol` переходит к `backup`, а `symbol` больше нельзя
  использовать.
- Следующая строка `show_symbol(symbol);` использует перемещённое значение.
  Компилятор останавливает сборку:

```text
error[E0382]: use of moved value: `symbol`
  |
6 |     let symbol = String::from("btcusdt");
  |         ------ move occurs because `symbol` has type `String`, which does not implement the `Copy` trait
7 |     let backup = symbol;
  |                  ------ value moved here
8 |     show_symbol(symbol);
  |                 ^^^^^^ value used here after move
```

Если заменить строку на `let backup = symbol.clone();`, получаются две
независимые строки: `symbol` уходит в `show_symbol` и освобождается в конце
функции, а `backup` остаётся в `main`. Проверено на Cargo 1.97.1:

```text
quantity 3
quantity after 3
symbol btcusdt
backup btcusdt
```

### Когда клонировать, а когда нет

Сегодня `clone()` — единственный способ отдать функции копию строки и оставить
оригинал себе. Завтра появятся ссылки `&T`, и тогда строку можно будет передать
в функцию **без** передачи владения и без клонирования — дешевле.

Пока правило простое: `.clone()` — осознанное решение, а не автоматическая
реакция на ошибку `E0382`. Компилятор сам предлагает `clone()` в подсказке, но
сначала нужно спросить себя: «мне действительно нужна вторая независимая
строка — или я просто выбрал не тот способ передать значение?»

Например, клонировать строку перед перезаписью, чтобы сохранить старое значение,
— нормально:

```rust
let mut pair = String::from("ethusdt");
let pair_backup = pair.clone();      // сохраняем старую строку отдельно
pair = String::from("btcusdt");      // переменной pair присвоена новая строка
println!("pair {pair}");                   // btcusdt
println!("pair_backup {pair_backup}");     // ethusdt
```

Эти две строки живут в разных буферах: присваивание новой строки в `pair` не
меняет `pair_backup`.

### Что прочитать

- «The Rust Programming Language», глава 4.1 «What Is Ownership?» — повторение:
  абзацы про `Copy` и про `clone`.
- Та же книга, приложение C «Derivable Traits» — только разделы `Clone` и
  `Copy`: когда эти трейты можно вывести через `#[derive]`.
- Документация стандартной библиотеки, страницы трейтов `Copy` и `Clone` —
  первые абзацы каждого раздела.

### Связь с проектом

В продукте есть и `Copy`-типы, и типы только с `Clone`:

- `apps/backend/src/config/settings.rs:12, 54, 130, 137` —
  `AppEnvironment`, `LogFormat`, `ShutdownConfig`, `WebSocketConfig` объявлены
  с `#[derive(Debug, Clone, Copy, PartialEq, Eq)]`. Внутри у них нет `String`:
  перечисления без данных и `Duration` — небольшие значения, которые можно
  копировать.
- `apps/backend/src/config/settings.rs:77, 90, 97, 112` — `HttpConfig`,
  `CorsConfig`, `DatabaseConfig`, `RedisConfig` объявлены только с `Clone`:
  внутри есть `String` и `Vec<String>`, которые не `Copy`.
- `apps/backend/src/config/settings.rs:184–188` — `info()` кладёт
  `self.environment` в `InfoConfig` **без `clone()`**: тип `Copy`.
- `apps/backend/src/config/settings.rs:198–215` — `postgres_settings()` и
  `redis_settings()` вызывают `self.database.url.clone()` и
  `self.redis.url.clone()`: строка не `Copy`, а владение в `self` остаётся.
- `apps/backend/src/http/middleware.rs:83` — `request_id.clone()` передаётся в
  `RequestContext`, а оригинал `request_id` ещё используется ниже в `span!` и
  в заголовке ответа. Завтра обсудим, как ссылки позволят обойтись без этой
  копии.

Подробный разбор этих мест — в Части 3.

### Видео к теме

Проверенный каталог — [`RUST_LEARNING_VIDEOS.md`](../../RUST_LEARNING_VIDEOS.md#week-2).
Для Дня 2 каталог содержит три английских ролика (русского именно по
`Copy`/`Clone` в каталоге нет — при желании включи субтитры):

- **EN** [Rust Copy trait VS Clone trait — Amirreza Ask](https://www.youtube.com/watch?v=jC8uR6aaQKI)
- **EN** [Why Does Copy Require Clone in Rust? — Semicolon](https://www.youtube.com/watch?v=E76_0t7oC0Q)
- **EN** [26: Cloning is cool in Rust — Rustfully](https://www.youtube.com/watch?v=m4wOu_-7U2M)

Как смотреть: сначала прочитай теорию и попробуй Часть 2 самостоятельно, потом
включи **один** ролик (начни с Amirreza Ask). Перед тем как автор покажет
результат, поставь паузу и предскажи: скомпилируется ли код, какой будет вывод.
После просмотра закрой видео и запиши главную мысль в 2–3 предложениях в
блоке «Самообъяснение после решения» (Часть 2).

### Ответы

Ответь письменно, своими словами. Это вопросы этапа A Learning Assessment
(вместе с вопросами Части 3); они проверяются на итоговой проверке.

**1.** Чем `Copy` отличается от `Clone`? Почему `String` не может быть `Copy`,
а `u64` может?

<!-- Ответ: пиши здесь -->

**2.** Что делает строка `let backup = symbol;` и что — строка
`let backup = symbol.clone();` для `symbol: String`? В каком случае `symbol`
останется доступна? Сколько буферов в куче получится в каждом случае?

<!-- Ответ: пиши здесь -->

**3.** Следующий код компилируется и печатает `3 3`. Почему он не проходит
`cargo clippy --all-targets -- -D warnings`? Что нужно написать вместо
`.clone()` и почему?

```rust
fn main() {
    let quantity: u64 = 3;
    let copy = quantity.clone();
    println!("{quantity} {copy}");
}
```

<!-- Ответ: пиши здесь -->

**4.** В `apps/backend/src/config/settings.rs` у `AppEnvironment` есть и
`Clone`, и `Copy`, а у `DatabaseConfig` — только `Clone`. Объясни разницу,
глядя на поля этих типов в файле.

<!-- Ответ: пиши здесь -->

**5.** Почему `Copy` требует `Clone`? Что произойдёт, если объявить тип с
`#[derive(Copy)]` без `Clone`? Достаточно описать смысл и назвать ошибку.

<!-- Ответ: пиши здесь -->

---

## Часть 2. Практика Rust

Отдельный пакет:

```bash
cd training
cargo new trade-copy
```

**Ловушка `cargo new`:** пакет может дописаться в `workspace.members` корневого
`Cargo.toml`. Проверь и удали строку, если появилась (`training` уже в
`exclude`, но `members` имеет приоритет).

### Задание

В `training/trade-copy/src/main.rs` напиши программу из двух частей:
сначала проверь поведение `Copy`-типов, затем `String` и `Clone`. Строки и
порядок вызовов — как ниже.

#### С частичной опорой

**1. Функции для `Copy`-типов.** Объяви три функции с готовыми сигнатурами:

```rust
fn show_quantity(quantity: u64) {
    println!("quantity {quantity}");
}

fn show_flag(enabled: bool) {
    println!("enabled {enabled}");
}

fn show_grade(grade: char) {
    println!("grade {grade}");
}
```

В `main` объяви `let quantity: u64 = 3;`, `let enabled: bool = true;`,
`let grade: char = 'A';`. Для каждого значения вызови соответствующую функцию,
а **после** вызова напечатай значение ещё раз в `main`:

```text
quantity 3
quantity after 3
enabled true
enabled after true
grade A
grade after A
```

Значения `Copy`-типов должны остаться доступными после передачи в функцию.

**2. Функция для `String` и `clone()`.** Объяви:

```rust
fn show_symbol(symbol: String) {
    println!("symbol {symbol}");
}
```

В `main` создай строку и независимую копию:

```rust
let symbol = String::from("btcusdt");
let backup = symbol.clone();
show_symbol(symbol);
println!("backup {backup}");
```

Программа должна напечатать `symbol btcusdt` и `backup btcusdt`.

**3. Эксперимент с перемещением.** Временно замени `let backup = symbol.clone();`
на `let backup = symbol;`. Убедись, что программа **не собирается**. Запиши в
Этап B фактический текст ошибки: код ошибки, строку `value moved here` и строку
`value used here after move` (или `borrowed here after move` — как выдаст
компилятор). Затем **верни `.clone()`** обратно.

#### Без опоры

**4. Самостоятельный сценарий.** Допиши в `main` после уже написанного:

- объяви функцию `fn report(symbol: String, quantity: u64)`, которая печатает
  `report {symbol} x{quantity}`;
- объяви `let symbol = String::from("ethusdt");` и `let quantity: u64 = 5;`;
- вызови `report`, передав копию строки (`symbol.clone()`) и число `quantity`;
- после вызова напечатай `quantity again {quantity}` и `original {symbol}`.

Ожидаемые новые строки:

```text
report ethusdt x5
quantity again 5
original ethusdt
```

Здесь нужно самостоятельно выбрать, где достаточно `Copy`, а где нужен
`clone()`, чтобы оригинальная `symbol` осталась доступна.

**5. Самостоятельная задача: сохранить старую строку.** Добавь в `main`
последним блоком сценарий **без готового кода**:

- объяви `let mut pair = String::from("ethusdt");`;
- сохрани независимую копию старой строки в переменную `pair_backup` так,
  чтобы её можно было напечатать после изменения `pair`;
- присвой `pair` новую строку `String::from("btcusdt")`;
- напечатай `pair {pair}` и `pair_backup {pair_backup}`.

Ожидаемые новые строки:

```text
pair btcusdt
pair_backup ethusdt
```

Выбери сам, где здесь нужно `.clone()`, а где достаточно `Copy`-поведения.
Объясни в самообъяснении ниже, почему `pair_backup` не изменился.

### Ограничения

Разрешено: всё из Недели 1, плюс `String::from`, передача и возврат `String`
(День 1), `.clone()` (сегодня). Метод `.clone()` — это первый метод, который ты
пишешь сам; синтаксис такой же, как у `.len()` из Дня 3.

**Запрещено:** ссылки `&` и `&mut` (День 3), `struct` и `impl` (Неделя 3),
`Option`/`Result` (Неделя 3), `Vec` (Неделя 4), `mod`/`pub`/`use` (Неделя 5),
собственные `trait`, generics, замыкания, `.to_owned()`, `format!`, `.as_str()`,
`.len()` и другие методы, кроме `.clone()`. Не клонируй `u64`, `bool`, `char`:
они `Copy`.

### Критерии самостоятельного выполнения

Пакет собирается; `cargo fmt -- --check` = 0; `cargo clippy --all-targets -- -D
warnings` проходит; `cargo build` без предупреждений; программа печатает все
строки из «Ожидаемого результата» (15 строк после этапа C); эксперимент с
перемещением выполнен и записан; самообъяснение заполнено; продукт не изменён;
корневой `Cargo.toml` не содержит `training` в `members`.

### Ожидаемый результат

Базовое решение (пункты 1–5) — 13 строк. Проверено на эталонном решении
(Cargo 1.97.1), `fmt = 0`, `clippy -D warnings = 0`:

```text
quantity 3
quantity after 3
enabled true
enabled after true
grade A
grade after A
symbol btcusdt
backup btcusdt
report ethusdt x5
quantity again 5
original ethusdt
pair btcusdt
pair_backup ethusdt
```

Формат должен совпасть точно: тексты `quantity`, `quantity after`, `enabled`,
`enabled after`, `grade`, `grade after`, `symbol`, `backup`, `pair`,
`pair_backup`, `report`, `quantity again`, `original` заданы в задании.

После этапа C (Часть 4) добавятся две одинаковые строки:

```text
symbol btcusdt
symbol btcusdt
```

### Самообъяснение после решения

Ответь письменно, своими словами. Это часть этапа B.

**С1.** Что делает твоя программа целиком: где значения копируются, где
перемещаются, где клонируются? Назови по одному примеру каждого действия из
своего `main`.

<!-- Ответ: пиши здесь -->

**С2.** Почему для `quantity`, `enabled` и `grade` ты не пишешь `.clone()`? Что
напишет Clippy, если добавить `.clone()` к `u64` при запуске с `-D warnings`?

<!-- Ответ: пиши здесь -->

**С3.** Где твоя программа перестанет собираться, если убрать `.clone()` в
пункте 4? Что именно произойдёт со строкой `symbol` и почему?

<!-- Ответ: пиши здесь -->

**С4 (если смотрел видео).** Главная мысль ролика в 2–3 предложениях.

<!-- Ответ: пиши здесь -->

### Перед сдачей

```bash
cd training/trade-copy
cargo fmt
cargo build
cargo clippy --all-targets -- -D warnings
cargo run
```

`cargo fmt` из корня репозитория пакет **не видит** — запускай его внутри
пакета. Проверь отдельно:

```bash
cargo fmt -- --check; echo $?
```

Порядок: `cargo fmt` запускай **последним перед** `cargo fmt -- --check` и
`cargo run`. Он сам правит отступы и лишние пустые строки.

---

## Часть 3. Разработка проекта

Задача — **чтение и анализ**. Продукт не изменяется; V0.1 не требует здесь
правок.

Файлы:

- `apps/backend/src/config/settings.rs`;
- `apps/backend/src/http/middleware.rs`;
- `crates/shared/src/request_id.rs`.

**Граница чтения.** В этих файлах есть синтаксис из будущих недель: `struct`,
`enum`, `impl`, `#[derive(...)]`, ссылки `&`, `Vec`, `Option`/`Result`, `async`.
Читать его можно, но объяснять нужно только то, о чём спрашивают ниже: где
тип копируется, где клонируется и почему. Если непонятна конструкция вокруг —
скажи об этом, я объясню её отдельно, без влияния на балл.

### Вопросы

**1. `Copy` против `Clone` в настройках.** В
`apps/backend/src/config/settings.rs` найди объявления:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnvironment { /* ... */ }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownConfig {
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout: Duration,
    pub run_migrations: bool,
}
```

Почему `AppEnvironment` и `ShutdownConfig` могут быть `Copy`, а `DatabaseConfig`
— только `Clone`? Какое поле (или поля) запрещает `Copy`? Затем посмотри на
`Config::info()` (строки 184–188) и `Config::postgres_settings()` (строки
198–206): почему в первом случае `self.environment` используется без
`.clone()`, а во втором `self.database.url.clone()` вызывается?

<!-- Ответ: пиши здесь -->

**2. Клонирование идентификатора запроса.** В
`apps/backend/src/http/middleware.rs:79–95`:

```rust
let request_id = parse_request_id(supplied);

request
    .extensions_mut()
    .insert(RequestContext::new(request_id.clone()));

let span = tracing::info_span!(
    "http.request",
    request_id = %request_id,
    // ...
);

let mut response = next.run(request).instrument(span).await;

if let Ok(value) = HeaderValue::from_str(request_id.as_str()) {
    response.headers_mut().insert(&REQUEST_ID_HEADER, value);
}
```

`RequestId` объявлен в `crates/shared/src/request_id.rs:15` с `#[derive(...,
Clone, ...)]` и без `Copy`. Объясни:

(a) почему здесь нужен `request_id.clone()` на строке 83 — что произошло бы,
если передать `request_id` без `.clone()` и затем использовать его на строках
87 и 94?

(б) почему у `RequestId` нет и не может быть `Copy` — посмотри на поле
`struct RequestId(String);` на строке 17;

(в) у `RequestContext` (`middleware.rs:23`) тоже только `Clone`, хотя внутри
одно поле `request_id: RequestId`. Может ли `RequestContext` быть `Copy`?
Почему?

<!-- Ответ: пиши здесь -->

**3. Перечисление без данных.** В `crates/shared/src/request_id.rs:66`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidRequestId {
    Empty,
    TooLong,
    InvalidCharacter,
}
```

Почему это перечисление можно сделать `Copy`, хотя рядом `RequestId` — нельзя?
Что было бы, если бы у одного из вариантов `InvalidRequestId` появилось поле
`String`?

<!-- Ответ: пиши здесь -->

### Что объяснить своими словами по итогам анализа

Сформулируй одним-двумя предложениями правило: как по объявлению типа
(`#[derive(..., Clone, Copy, ...)]`) и его полям понять, можно ли типу давать
`Copy`. Это часть этапа A.

### Критерии готовности

Ответы даны в файле; продукт не изменён; `git diff` по `apps/` и `crates/`
пуст.

### Обязательные тесты

Изменений нет. Регрессии проверяются на этапе оценки:
`cargo test --workspace` — 115 тестов.

---

## Часть 4. Проверка

### Technical Assessment

Порог 85/100. Критерий «Тесты» неприменим (тестирование — Неделя 5); вес
перераспределяется: база 85, множитель 100/85.

| Команда | Ожидание |
| --- | --- |
| `cargo build` в `training/trade-copy` | PASS, без предупреждений |
| `cargo run` в `training/trade-copy` | 13 строк из «Ожидаемого результата» (15 после этапа C) |
| `cargo fmt -- --check` в `training/trade-copy` | PASS, exit=0 |
| `cargo clippy --all-targets -- -D warnings` в `training/trade-copy` | PASS, exit=0 |
| `cargo fmt --all -- --check` | PASS, exit=0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | PASS |
| `cargo test --workspace` | 115 тестов, 0 падений |
| `cargo metadata --no-deps` | `training` не в `members` |
| `git diff main..HEAD -- Cargo.toml Cargo.lock apps crates` | пусто |

### Learning Assessment

Порог 80/100, этапы A–D по §4.3 `RUST_LEARNING_TRACKING.md`. Вопросы всех
этапов записаны в этом файле; ответы вписываются на месте, под вопросом.

| Этап | Где вопросы | Что проверяет |
| --- | --- | --- |
| A | Часть 1 «Ответы» + Часть 3 «Вопросы» | теория и разбор продукта |
| B | ниже, «Этап B» + «Самообъяснение после решения» | понимание собственного кода |
| C | ниже, «Этап C» | самостоятельное изменение |
| D | ниже, «Этап D» | поиск и исправление ошибки |

#### Проверка разминки

Ответы Р1–Р3 проверяются при оценке, но **не входят** в 100 баллов Learning
Assessment. Верный ответ по теме из `Spaced Review` продлевает её интервал
(1 → 3 → 7 → 21 → 60 дней); неверный возвращает тему в `Topics To Repeat` и
сдвигает интервал на шаг назад.

#### Этап B. Понимание собственного кода

Вопросы по `training/trade-copy/src/main.rs`. Отвечай своими словами, не
подглядывая в учебник. Часть ответов записывается в блоке «Самообъяснение после
решения» (С1–С3); здесь — вопросы, которые проверяют понимание механизма.

**Б1.** В пункте 2 после `let backup = symbol.clone();` проследи владельца
строки `btcusdt` в четырёх точках: (а) сразу после `clone()`, (б) внутри
`show_symbol`, (в) сразу после возврата из `show_symbol`, (г) в конце `main`.
Сколько буферов в куче существует в каждой точке и в какой момент каждый из них
освобождается?

<!-- Ответ: пиши здесь -->

**Б2.** В пункте 3 ты убрал `.clone()` и получил ошибку компилятора. Приведи
фактический текст ошибки (код и две ключевые строки: где `value moved here` и
где `value used/borrowed here after move`). Объясни, почему `let backup = symbol;`
перемещает строку, а `let backup = symbol.clone();` — нет.

<!-- Ответ: пиши здесь -->

**Б3.** В пункте 5 строка `pair` после присваивания стала `btcusdt`, а
`pair_backup` осталась `ethusdt`. Объясни, что произошло с памятью при `clone()`
и при последующем присваивании в `pair`. Почему `pair_backup` не изменился
вместе с `pair`?

<!-- Ответ: пиши здесь -->

**Б4.** Для `quantity`, `enabled` и `grade` ты не пишешь `.clone()`. Объясни,
что делает присваивание `let copy = quantity;` и почему для `String` такое же
присваивание ведёт себя иначе. Назови, что именно копируется у `u64` и что
перемещается у `String`.

<!-- Ответ: пиши здесь -->

#### Этап C. Самостоятельное изменение

Добавь в `training/trade-copy/src/main.rs` функцию `show_twice`, которая
печатает одну и ту же строку дважды, не теряя владение:

1. Объяви функцию с сигнатурой:

   ```rust
   fn show_twice(symbol: String)
   ```

   Внутри она должна **дважды** напечатать `symbol btcusdt`, вызвав
   `show_symbol` два раза. Чтобы после первого вызова строка осталась
   доступна, используй `.clone()`.

2. В конце `main` вызови её так:

   ```rust
   show_twice(String::from("btcusdt"));
   ```

3. Программа должна печатать 15 строк: прежние 13 без изменений и в конце ещё
   две одинаковые строки:

   ```text
   symbol btcusdt
   symbol btcusdt
   ```

4. Разрешено только пройденное: функции, `String`, `.clone()`, `println!`.
   Ссылки `&`, `struct`, `impl`, `Option`/`Result`, `Vec` — нельзя. Не
   клонируй `u64` и другие `Copy`-типы.

**Твой код `show_twice` и вызова в `main`:**

```rust

```

**Вывод `cargo run` (15 строк):**

<!-- Ответ: пиши здесь -->

#### Этап D. Поиск и исправление ошибки

Два фрагмента. В каждом ровно один дефект. Оба про `Copy` и `Clone`.

**Дефект 1.**

```rust
fn show_symbol(symbol: String) {
    println!("symbol {symbol}");
}

fn main() {
    let symbol = String::from("btcusdt");
    show_symbol(symbol);
    let backup = symbol.clone();
    println!("backup {backup}");
}
```

**Дефект 2.**

```rust
fn main() {
    let quantity: u64 = 3;
    let copy = quantity.clone();
    println!("{quantity} {copy}");
}
```

#### Как отвечать

Пункты 1–3 ответь **по каждому** дефекту отдельно. Пункт 4 — один ответ на оба.

**1. Что не так и почему?** Для каждого дефекта назови этап, на котором
обнаруживается проблема (компиляция, запуск, Clippy), и код/название ошибки.

**2. Исправление.** Приведи исправленный фрагмент целиком.

**3. Проверка.** Что напечатает программа после исправления и что такое
`cargo clippy --all-targets -- -D warnings`?

**4. Сравнение дефектов.** Какой дефект останавливает сборку, какой проходит
сборку и запуск, но ловится Clippy? Какой дефект опаснее для платформы и почему?
Подумай, что было бы, если бы `clone()` стоял на большом `String`, а не на
`u64`.

#### Дефект 1 — ответы

**1. Что не так и почему?**

<!-- Ответ: пиши здесь -->

**2. Исправление.**

```rust

```

**3. Проверка.**

<!-- Ответ: пиши здесь -->

#### Дефект 2 — ответы

**1. Что не так и почему?**

<!-- Ответ: пиши здесь -->

**2. Исправление.**

```rust

```

**3. Проверка.**

<!-- Ответ: пиши здесь -->

#### Пункт 4 — сравнение дефектов, общий ответ

<!-- Ответ: пиши здесь -->

### Итог

Статус выставляется по §6 `RUST_LEARNING_TRACKING.md` и фиксируется в
[`RUST_LEARNING_PROGRESS.md`](../../RUST_LEARNING_PROGRESS.md). Следующее занятие
(Week 2, Day 3 — ссылки `&T` и `&mut T`) не выдаётся до `ACCEPTED`.
