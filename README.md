# SwagUI

UI-kit на Slint и Rust с тёмной темой, шрифтом Onest и 160 иконками MynaUI. В проект входит приложение-каталог с интерактивными примерами.

Сейчас это исходники компонентов и desktop-пример, а не отдельный опубликованный Cargo crate. Компоненты можно перенести в другой Slint-проект вместе с ресурсами.

## Содержание

- [Запуск и сборка](#запуск-и-сборка)
- [Структура проекта](#структура-проекта)
- [Подключение в свой проект](#подключение-в-свой-проект)
- [Кнопки](#кнопки)
- [Табы](#табы)
- [Обычный инпут](#обычный-инпут)
- [Textarea](#textarea)
- [Dynamic search](#dynamic-search)
- [Key-code-input](#key-code-input)
- [Инпут с маской](#инпут-с-маской)
- [Инициализация InputLogic](#инициализация-inputlogic)
- [Модальные окна](#модальные-окна)
- [Иконки MynaUI](#иконки-mynaui)
- [Тема и размеры](#тема-и-размеры)
- [Связь Slint и Rust](#связь-slint-и-rust)
- [Прокрутка и слои](#прокрутка-и-слои)
- [Проверки](#проверки)
- [Загрузка в свой Git-репозиторий](#загрузка-в-свой-git-репозиторий)
- [Ресурсы и лицензии](#ресурсы-и-лицензии)

## Запуск и сборка

Требования:

- Rust 1.95 или новее и Cargo.
- Для Windows MSVC — Visual Studio Build Tools с инструментами C++ и Windows SDK.
- Системные зависимости своей платформы из [инструкции Slint](https://docs.slint.dev/latest/docs/slint/guide/getting-started/).

В проекте закреплены `slint` и `slint-build` версии `1.19.1`. Используются Winit, FemtoVG и интеграция с accessibility API.

```sh
cargo run --locked
```

Первая сборка скачивает зависимости. Шрифт и SVG встраиваются в приложение; при обычном запуске сеть для них не нужна.

Сборка release:

```sh
cargo build --release --locked
```

Windows-приложение появится в `target/release/swag-ui.exe`. Для сборки без скачивания уже закешированных зависимостей добавьте `--offline`.

## Структура проекта

```text
SwagUI/
  assets/
    fonts/
      Onest.ttf
      OFL.txt
    icons/
      solid/
      LICENSE
      ...svg
  src/
    main.rs
  ui/
    app-window.slint
    icons.slint
    swag.slint
  .gitignore
  build.rs
  Cargo.lock
  Cargo.toml
  README.md
```

| Файл | Назначение |
| --- | --- |
| `ui/swag.slint` | Общая тема, компоненты, типы и глобальный интерфейс `InputLogic` |
| `ui/icons.slint` | Именованные изображения `MynaIcons` и модель `MynaIcons.all` |
| `ui/app-window.slint` | Каталог и примеры подключения компонентов |
| `src/main.rs` | Запуск, обработчики кода и маски, фильтрация поиска, unit-тесты |
| `build.rs` | Компиляция Slint, стиль `fluent-dark` и встраивание ресурсов |
| `Cargo.lock` | Зафиксированное дерево зависимостей приложения |

## Подключение в свой проект

1. Скопируйте `ui/swag.slint`, `ui/icons.slint` и каталог `assets`, сохранив относительные пути: `ui` и `assets` находятся рядом.
2. Подключите зависимости из `Cargo.toml` и компиляцию из `build.rs`.
3. Создайте своё окно и импортируйте нужные компоненты.
4. Для `SwagKeyCodeInput` и `SwagMaskedInput` также подключите [InputLogic](#инициализация-inputlogic).

Зависимости:

```toml
[dependencies]
slint = { version = "=1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-femtovg", "accessibility", "compat-1-18"] }

[build-dependencies]
slint-build = "=1.19.1"
```

`build.rs`:

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/app-window.slint", config)
        .expect("Failed to compile Slint UI");
}
```

Минимальное `ui/app-window.slint`:

```slint
import { SwagTheme, SwagButton, SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component AppWindow inherits Window {
    title: "My app";
    preferred-width: 480px;
    preferred-height: 240px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    default-font-size: SwagTheme.font-size;

    VerticalLayout {
        padding: 28px;
        spacing: 20px;
        alignment: start;

        SwagInput {
            label: "Project name";
            placeholder: "Untitled";
        }

        SwagButton {
            text: "Create project";
            icon: MynaIcons.plus;
            kind: blue;
        }
    }
}
```

Минимальное `src/main.rs` для этого окна:

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    AppWindow::new()?.run()
}
```

Пути в примерах Slint рассчитаны на файлы внутри `ui`. В другом каталоге скорректируйте импорты.
Примеры с наследованием от `VerticalLayout` и `HorizontalLayout` — вложенные компоненты: импортируйте их и размещайте внутри своего `Window`. Для запуска отдельного окна используйте корневой компонент, наследующий `Window`, как в минимальном примере выше.

## Кнопки

`SwagButton` — кнопка с текстом, иконкой или только иконкой.

| Свойство | Тип | По умолчанию | Назначение |
| --- | --- | --- | --- |
| `text` | `string` | `""` | Надпись и доступное название |
| `icon` | `image` | Пустое изображение | Иконка перед текстом |
| `kind` | `ButtonKind` | `solid` | Оформление |
| `enabled` | `bool` | `true` | Доступность действия |
| `compact` | `bool` | `false` | Показать только иконку |
| `has-focus` | `bool`, выход | — | Есть ли фокус |
| `pressed` | `bool`, выход | — | Нажата мышью или клавиатурой |

Событие: `clicked()`.

Метод: `focus-from-keyboard()` переводит фокус на кнопку и показывает клавиатурную обводку. Обычный `focus()` переводит фокус без неё.

| `ButtonKind` | Оформление |
| --- | --- |
| `solid` | Светлая заливка и тёмный текст |
| `soft` | Светло-серая заливка |
| `muted` | Приглушённая серая заливка |
| `glass` | Полупрозрачный градиент, без размытия фона |
| `success` | Зелёная заливка и градиентная обводка |
| `danger` | Красная заливка и градиентная обводка |
| `blue` | Синяя заливка `#2563eb` и градиентная обводка |
| `ghost` | Прозрачный фон, подложка плавно появляется при наведении |

```slint
import { SwagButton } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component ButtonExamples inherits HorizontalLayout {
    spacing: 12px;

    SwagButton {
        text: "Save";
        icon: MynaIcons.check;
        kind: success;
    }

    SwagButton {
        text: "Delete";
        kind: danger;
    }

    SwagButton {
        text: "Like";
        icon: MynaIcons.heart;
        compact: true;
        kind: muted;
    }

    SwagButton {
        text: "Close";
        icon: MynaIcons.x;
        compact: true;
        kind: ghost;
    }
}
```

Обычная высота — 48 px. Иконка с текстом имеет размер 19 px, в `compact` — 22 px. `ghost` рассчитывает размер по содержимому с отступами 6 px. Для кнопки без видимого текста задавайте `text`, чтобы сохранить доступное название.

Enter и Space активируют кнопку. Клик мышью не показывает клавиатурную обводку.

## Табы

`SwagTabs` переключает выбранное значение. Содержимое вкладок размещает приложение.

| Свойство | Тип | По умолчанию |
| --- | --- | --- |
| `tabs` | `[string]` | `["Overview", "Activity", "Settings"]` |
| `current-index` | `int`, чтение/запись | `0` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |

Событие: `selected(index: int)`. Индексы начинаются с нуля. Программное изменение `current-index` меняет выбор без события пользовательского нажатия.

```slint
import { SwagTheme, SwagTabs } from "swag.slint";

export component TabExample inherits VerticalLayout {
    spacing: 16px;

    navigation := SwagTabs {
        tabs: ["Overview", "Activity", "Settings"];
        animated: true;
    }

    Text {
        text: navigation.tabs[navigation.current-index];
        color: SwagTheme.foreground;
    }
}
```

Все табы имеют одинаковую ширину. Индикатор пересчитывает геометрию при изменении размеров. Стрелки влево и вправо переключают вкладки, Home и End переходят к крайним.

## Обычный инпут

`SwagInput` — базовое текстовое поле. Программно меняйте `text`, для пользовательских изменений используйте `edited`.

| Свойство | Тип | По умолчанию | Назначение |
| --- | --- | --- | --- |
| `label` | `string` | `""` | Подпись над полем |
| `placeholder` | `string` | `""` | Текст пустого поля |
| `text` | `string`, чтение/запись | `""` | Текущее содержимое |
| `enabled` | `bool` | `true` | Доступность поля |
| `read-only` | `bool` | `false` | Запрет редактирования |
| `error` | `string` | `""` | Сообщение ошибки и красная рамка |
| `icon` | `image` | Пустое изображение | Иконка слева |
| `multiline` | `bool` | `false` | Многострочный режим |
| `field-height` | `length` | 48 px, для multiline 144 px | Высота области ввода |
| `horizontal-padding` | `length` | `17px` | Боковые отступы |
| `text-alignment` | `TextHorizontalAlignment` | `left` | Горизонтальное выравнивание |
| `suggestions` | `[string]` | `[]` | Подготовленные подсказки для поиска |

Выходные свойства:

| Свойство | Тип | Значение |
| --- | --- | --- |
| `has-focus` | `bool` | Есть ли фокус |
| `cursor-offset` | `int` | Позиция курсора в байтах UTF-8 |
| `suggestion-index` | `int` | Выбранная подсказка, `-1` означает отсутствие выбора |
| `show-suggestions` | `bool` | Можно ли показывать список |
| `suggestions-x` | `length` | X поля в координатах окна |
| `suggestions-y` | `length` | Y под полем с отступом 8 px |
| `suggestions-width` | `length` | Ширина поля |

События и методы:

| API | Назначение |
| --- | --- |
| `edited(text: string)` | Пользователь изменил текст |
| `accepted(text: string)` | Enter в однострочном поле |
| `key-pressed(event: KeyEvent) -> EventResult` | Дополнительная обработка клавиш; `accept` останавливает стандартную обработку |
| `suggestion-selected(text: string)` | Выбрана подсказка |
| `select-all()` | Выделить весь текст |
| `set-selection(anchor: int, cursor: int)` | Задать выделение байтовыми смещениями UTF-8 |
| `dismiss-suggestions()` | Закрыть подсказки |
| `select-suggestion(index: int)` | Записать подсказку в поле и вызвать событие выбора |

```slint
import { SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component InputExamples inherits VerticalLayout {
    spacing: 20px;

    SwagInput {
        label: "Search";
        placeholder: "Search anything";
        icon: MynaIcons.search;
    }

    SwagInput {
        label: "Project name";
        text: "SwagUI";
    }

    SwagInput {
        label: "Email";
        text: "hello@";
        error: "Enter a valid email";
    }
}
```

`error` задаёт приложение. Обычный инпут сам не валидирует email или другие значения. При фокусе не добавляется яркая обводка; рамка ошибки сохраняется.

## Textarea

`SwagTextArea` наследует `SwagInput` и включает `multiline: true`. Поддерживает перенос строк, внутреннюю прокрутку и прокрутку к курсору при наборе.

Используйте те же `label`, `text`, `placeholder`, `error`, `enabled` и `read-only`. Высоту меняйте через `field-height`. Основное событие — `edited(text: string)`; Enter добавляет новую строку.

```slint
import { SwagTextArea } from "swag.slint";

export component TextareaExample inherits VerticalLayout {
    SwagTextArea {
        label: "Message";
        placeholder: "Write a message";
        field-height: 180px;
    }
}
```

## Dynamic search

Поиск состоит из `SwagInput` и `SwagSearchPopup`. Приложение фильтрует данные и передаёт результат в `suggestions`. Обычный Search в каталоге и Dynamic search — отдельные примеры.

Свойства `SwagSearchPopup`:

| Свойство | Тип | Назначение |
| --- | --- | --- |
| `open` | `bool` | Показать список |
| `suggestions` | `[string]` | Все совпадения, без ограничения на пять элементов |
| `current-index` | `int` | Выбранная строка, по умолчанию `-1` |
| `anchor-x` | `length` | `input.suggestions-x` |
| `anchor-y` | `length` | `input.suggestions-y` |
| `anchor-width` | `length` | `input.suggestions-width` |

Событие: `selected(index: int)`. Передайте его в `input.select-suggestion(index)`.

```slint
import { SwagTheme, SwagInput, SwagSearchPopup } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component SearchExample inherits Window {
    preferred-width: 600px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    in property <[string]> matches;
    callback query-changed(string);

    VerticalLayout {
        padding: 28px;
        alignment: start;

        search := SwagInput {
            label: "Dynamic search";
            placeholder: "Search components";
            icon: MynaIcons.search;
            suggestions: root.matches;
            edited(query) => { root.query-changed(query); }
        }
    }

    SwagSearchPopup {
        open: search.show-suggestions;
        suggestions: root.matches;
        current-index: search.suggestion-index;
        anchor-x: search.suggestions-x;
        anchor-y: search.suggestions-y;
        anchor-width: search.suggestions-width;
        selected(index) => { search.select-suggestion(index); }
    }
}
```

`SwagSearchPopup` размещается непосредственно в окне, после основного содержимого, вне `ScrollView` и layout. Он не меняет размеры сетки. Высота рассчитана максимум на пять строк; остальные прокручиваются внутри списка. При нехватке места снизу список открывается над полем.

Появление и скрытие анимированы. Стрелки вверх и вниз меняют выбранную строку и прокручивают её в видимую область, Enter выбирает, Escape закрывает список. Выбор обновляет `text` и вызывает `suggestion-selected`. Пустой запрос и потеря фокуса закрывают подсказки.

В Rust обработайте `on_query_changed`, затем вызовите `set_matches` с моделью строк. Готовый вариант фильтрации без учёта регистра смотрите в `search_suggestions()` и `main()` файла `src/main.rs`.

## Key-code-input

`SwagKeyCodeInput` создаёт группу отдельных ячеек и собирает их содержимое.

| Свойство | Тип | По умолчанию | Назначение |
| --- | --- | --- | --- |
| `label` | `string` | `""` | Подпись группы |
| `count` | `int` | `3` | Количество ячеек |
| `mode` | `CodeInputMode` | `number` | Допустимые символы |
| `enabled` | `bool` | `true` | Доступность группы |
| `value` | `string`, выход | `""` | Значения ячеек подряд |
| `cells` | `[string]`, выход | — | Отдельные значения с сохранением пустых ячеек |
| `complete` | `bool`, выход | `false` | Все ячейки заполнены |

| Режим | Допустимые символы |
| --- | --- |
| `CodeInputMode.number` | Цифры 0–9 |
| `CodeInputMode.text` | Буквы, включая кириллицу |
| `CodeInputMode.key` | Любые печатные символы, включая пробелы |

События:

- `edited(value: string)` — собранное значение изменилось.
- `completed(value: string)` — значение изменилось и вся группа заполнена.

```slint
import { SwagKeyCodeInput, CodeInputMode } from "swag.slint";

export { InputLogic, CodeInputMode, CodeEdit, MaskEdit } from "swag.slint";

export component CodeExample inherits VerticalLayout {
    out property <string> code: code-input.value;
    out property <bool> code-complete: code-input.complete;
    callback code-ready(string);

    code-input := SwagKeyCodeInput {
        label: "Key code";
        count: 3;
        mode: CodeInputMode.number;
        completed(value) => { root.code-ready(value); }
    }
}
```

Подключите [InputLogic](#инициализация-inputlogic), иначе фильтрация и сбор данных не будут работать.

При вводе фокус переходит к следующей ячейке. Вставка распределяет подходящие символы начиная с текущей ячейки; избыток отбрасывается. Backspace в пустой ячейке удаляет значение предыдущей и возвращает фокус. Стрелки влево и вправо меняют ячейку.

Фиксированного лимита `count` нет; длинная группа прокручивается по горизонтали. Изменение режима фильтрует уже введённые значения, уменьшение `count` обрезает группу. При нулевом количестве `complete` остаётся `false`.

`value` не сохраняет позиции пустых ячеек: `["1", "", "3"]` даёт `"13"`. Если позиции важны, читайте `cells` и `complete`. Одна ячейка хранит один Unicode-символ; составной emoji может занять несколько ячеек.

## Инпут с маской

`SwagMaskedInput` наследует `SwagInput` и разделяет исходное значение и форматированный текст.

| Свойство | Тип | По умолчанию | Назначение |
| --- | --- | --- | --- |
| `mask` | `string` | `"XXX-XXX-XXX"` | `X` обозначает цифру |
| `value` | `string`, чтение/запись | `""` | Исходные цифры без разделителей |
| `text` | `string` | — | Форматированное отображение |
| `complete` | `bool`, выход | `false` | Все `X` заполнены |
| `placeholder` | `string` | Значение `mask` | Текст пустого поля |

Также доступны `label`, `enabled`, `read-only`, `error`, `icon` и размеры базового инпута.

| Событие | Назначение |
| --- | --- |
| `value-edited(value: string)` | Пользователь изменил исходные цифры |
| `completed(value: string)` | Значение изменилось и маска заполнена |

```slint
import { SwagMaskedInput } from "swag.slint";

export { InputLogic, CodeInputMode, CodeEdit, MaskEdit } from "swag.slint";

export component MaskExample inherits VerticalLayout {
    in-out property <string> phone;
    out property <bool> phone-complete: phone-input.complete;

    phone-input := SwagMaskedInput {
        label: "Phone number";
        mask: "XXX XXX XXXX";
        value <=> root.phone;
    }
}
```

Подключите [InputLogic](#инициализация-inputlogic). Для программного заполнения и отправки данных используйте `value`, для обработки пользовательского ввода — `value-edited`. Не заменяйте обработчики `edited` и `key-pressed` в производном компоненте: они обслуживают маску.

| Маска | Отображение | `value` |
| --- | --- | --- |
| `XXX-XXX-XXX` | `123-456-789` | `123456789` |
| `XXX XXX XXX` | `123 456 789` | `123456789` |
| `(XXX) XXX-XXXX` | `(123) 456-7890` | `1234567890` |

Количество `X` задаёт максимальную длину. Неподходящие символы и лишние цифры отбрасываются. Разделители появляются по мере заполнения; Backspace и Delete позволяют редактировать цифры рядом с ними.

Используйте `X` и нечисловые разделители. Фиксированные цифры кода страны в маске сейчас не поддерживаются; храните такой префикс отдельно. `complete` проверяет заполнение позиций, а не существование телефонного номера. Пустая маска возвращает пустое значение и `complete: false`.

## Инициализация InputLogic

Для кода и маски Slint отвечает за интерфейс, Rust — за фильтрацию и форматирование. Обработчики в `src/main.rs` уже подключены при запуске каталога.

При переносе в другое приложение:

1. Экспортируйте типы из корневого `.slint`-файла, как в примерах выше.
2. Перенесите `code_character_allowed()`, `edit_code()`, `edit_mask()` и `initialize_input_logic()` из `src/main.rs`.
3. В сигнатуре `initialize_input_logic()` замените `AppWindow` на имя своего сгенерированного корневого компонента.
4. Вызовите инициализацию после создания окна и до `run()`.

```rust
let window = AppWindow::new()?;
initialize_input_logic(&window);
window.run()
```

Инициализация регистрирует `InputLogic.edit-code` и `InputLogic.edit-mask`, затем устанавливает `InputLogic.ready: true`. Не устанавливайте `ready` вручную до регистрации обработчиков.

| Тип | Поля |
| --- | --- |
| `CodeEdit` | `cells: [string]`, `value: string`, `next-index: int`, `complete: bool` |
| `MaskEdit` | `value: string`, `text: string`, `cursor: int`, `complete: bool` |

Сигнатуры глобальных обработчиков:

```text
edit-code(cells, index, inserted, count, mode) -> CodeEdit
edit-mask(mask, previous, candidate, cursor, deletion) -> MaskEdit
```

`index: -1` нормализует код без ввода. У маски `cursor` задаётся байтовым смещением UTF-8, `-1` означает конец текста; `deletion` равен `-1` для Backspace, `1` для Delete и `0` для обычного изменения.

## Модальные окна

`SwagModal` — затемнение окна и диалог с заголовком, необязательным сообщением и действиями.

| Свойство | Тип | По умолчанию |
| --- | --- | --- |
| `open` | `bool`, чтение/запись | `false` |
| `title` | `string` | `""` |
| `message` | `string` | `""` |
| `confirm-text` | `string` | `"Continue"` |
| `cancel-text` | `string` | `"Cancel"` |
| `confirm-kind` | `ButtonKind` | `solid` |
| `dismiss-on-backdrop` | `bool` | `true` |

- `confirmed()` — пользователь подтвердил действие.
- `closed()` — окно закрылось любым способом.
- `close()` — программно закрыть окно.

```slint
import { SwagTheme, SwagButton, SwagModal } from "swag.slint";

export component ModalExample inherits Window {
    preferred-width: 640px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    callback delete-requested;

    VerticalLayout {
        padding: 28px;
        alignment: start;

        opener := SwagButton {
            text: "Delete project";
            kind: danger;
            clicked => { confirmation.open = true; }
        }
    }

    confirmation := SwagModal {
        title: "Delete project?";
        message: "This action cannot be undone.";
        confirm-text: "Delete";
        cancel-text: "Cancel";
        confirm-kind: danger;
        confirmed => { root.delete-requested(); }
        closed => { opener.focus(); }
    }
}
```

Размещайте модалку после основного содержимого окна, вне прокрутки и сетки. При одновременном использовании поиска разместите модалку после `SwagSearchPopup`, чтобы она находилась выше.

`cancel-text: ""` скрывает отмену. Крестик использует `ghost`: размер от иконки и отступов, фон только при наведении. Escape закрывает окно, Tab и Shift+Tab переключают его кнопки. `dismiss-on-backdrop: false` запрещает закрытие нажатием на затемнение, но сохраняет Escape и крестик.

Для восстановления фокуса используйте `closed`, как в примере. Каталог только демонстрирует подтверждение: реальные сохранение и удаление выполняются обработчиками приложения.

## Иконки MynaUI

В комплекте 160 SVG: 128 контурных и 32 залитых. Имена находятся в `ui/icons.slint`, сами файлы — в `assets/icons` и `assets/icons/solid`.

```slint
import { SwagButton, SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component IconExamples inherits HorizontalLayout {
    spacing: 16px;

    SwagButton {
        text: "Save";
        icon: MynaIcons.check;
        kind: blue;
    }

    SwagButton {
        text: "Home";
        icon: MynaIcons.home-solid;
        compact: true;
        kind: muted;
    }

    SwagInput {
        placeholder: "Search";
        icon: MynaIcons.search;
    }

    Image {
        source: MynaIcons.heart;
        width: 24px;
        height: 24px;
        colorize: #ffffff;
    }
}
```

| API | Назначение |
| --- | --- |
| `MynaIcons.home` | Контурная иконка |
| `MynaIcons.home-solid` | Залитый вариант |
| `MynaIcons.arrow-right` | Имена с дефисами сохраняются |
| `MynaIcons.all` | Модель `[MynaIcon]` всех включённых иконок |
| `MynaIcon.name` | Имя иконки |
| `MynaIcon.source` | Изображение для `Image.source` или свойства `icon` |

Для отдельного `Image` размер задаётся через `width` и `height`, цвет — через `colorize`. В кнопках и инпутах размер и цвет выбирает компонент.

Внизу каталога есть поиск по имени. Выбор иконки показывает строку `icon: MynaIcons.<имя>;`. В Rust пример работы с `MynaIcons.all` и фильтрацией находится в `main()` и `filter_icons()`.

Чтобы добавить свою MynaUI-иконку:

1. Поместите SVG в `assets/icons`, залитый вариант — в `assets/icons/solid`.
2. Добавьте свойство изображения в `MynaIcons` по образцу существующих.
3. Добавьте `{ name, source }` в `MynaIcons.all`, чтобы иконка появилась в каталоге.

Набор взят из [MynaUI Icons, commit db4c1b9](https://github.com/praveenjuge/mynaui-icons/tree/db4c1b94f9d76adb835bc1ca4626c94fa5d41ad7).

## Тема и размеры

Токены находятся в `SwagTheme` файла `ui/swag.slint`.

| Токен | Значение |
| --- | --- |
| `background` | `#050505` |
| `surface` | `#141414` |
| `raised` | `#292727` |
| `border` | `#343232` |
| `foreground` | `#f7f7f7` |
| `secondary` | `#a6a3a3` |
| `placeholder` | `#858181` |
| `focus` | `#c8c4c4` |
| `danger` | `#ed8989` |
| `control-height` | `48px` |
| `font-size` | `15px` |
| `motion` | `160ms` |

Это выходные свойства глобального объекта: их читают компоненты. Для изменения общей темы редактируйте исходные токены; runtime-переключатель тем сейчас не реализован.

Onest импортируется из локального TTF. В корневом окне задавайте `default-font-family: "Onest"`; для обычного текста приложения также задавайте цвет, например `SwagTheme.foreground`.

Радиус полей — 16 px, модалки — 24 px, обычные кнопки и табы имеют скругление по половине высоты. Для настройки конкретного инпута доступны `field-height`, `horizontal-padding` и `text-alignment`.

## Связь Slint и Rust

Для данных используйте свойства корневого компонента, для действий — callbacks. Двусторонняя привязка записывается через `<=>`.

```slint
import { SwagTheme, SwagInput, SwagButton } from "swag.slint";

export component BridgeExample inherits Window {
    preferred-width: 480px;
    preferred-height: 260px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    in-out property <string> project-name;
    callback save-project(string);

    VerticalLayout {
        padding: 28px;
        spacing: 20px;
        alignment: start;

        SwagInput {
            label: "Project name";
            text <=> root.project-name;
        }

        SwagButton {
            text: "Save";
            kind: blue;
            clicked => { root.save-project(root.project-name); }
        }
    }
}
```

Для такого корневого компонента Rust-код выглядит так:

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let window = BridgeExample::new()?;
    window.set_project_name("My project".into());
    window.on_save_project(|name| {
        println!("Save: {name}");
    });
    window.run()
}
```

| Slint | Rust |
| --- | --- |
| `project-name` | `get_project_name()` / `set_project_name(...)` |
| `save-project(string)` | `on_save_project(...)` |
| `string` | `slint::SharedString` |
| `[string]` | `slint::ModelRc<slint::SharedString>` |
| `CodeInputMode.number` | `CodeInputMode::Number` |

Модель строк для поиска:

```rust
let matches: Vec<slint::SharedString> = ["Save", "Search", "Settings"]
    .into_iter()
    .map(slint::SharedString::from)
    .collect();
let model: slint::ModelRc<slint::SharedString> =
    std::rc::Rc::new(slint::VecModel::from(matches)).into();
```

Передавайте `model` в сгенерированный setter своего свойства, например `set_matches(model)`. Для доступа к окну из сохраняемого callback используйте `as_weak()` и `upgrade()`, как в `src/main.rs`, чтобы не создавать цикл владения.

## Прокрутка и слои

В каталоге используется `ScrollView` со следующими правилами:

- Основное содержимое находится в одном вертикальном layout.
- `content-height` не меньше минимальной высоты содержимого.
- Горизонтальная прокрутка страницы отключена.
- Поисковые подсказки и модалки размещены отдельными детьми окна поверх каталога.
- У textarea и списка подсказок своя внутренняя прокрутка; у длинной группы кода — горизонтальная.

Пример контейнера:

```slint
import { ScrollView } from "std-widgets.slint";
import { SwagTheme } from "swag.slint";

export component ScrollExample inherits Window {
    preferred-width: 600px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";

    ScrollView {
        horizontal-scrollbar-policy: always-off;
        vertical-scrollbar-policy: as-needed;
        content-width: self.visible-width;
        content-height: max(self.visible-height, content.min-height);

        content := VerticalLayout {
            padding: 28px;
            spacing: 16px;
            alignment: start;

            for index in 20: Text {
                text: "Item " + (index + 1);
                color: SwagTheme.foreground;
            }
        }
    }
}
```

## Проверки

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
```

Unit-тесты проверяют фильтрацию поиска и иконок, режимы и вставку кода, пустые ячейки, форматирование маски, длину, удаление у разделителей и позицию курсора. Они не заменяют ручную проверку фокуса, анимации и размеров в окне.

Если сборка сообщает, что не может заменить `swag-ui.exe`, закройте запущенный экземпляр перед повторной сборкой.

## Загрузка в свой Git-репозиторий

`target/` исключён через `.gitignore`. `Cargo.lock`, исходники, шрифт, SVG и лицензии ресурсов должны оставаться в репозитории.

После локального коммита создайте пустой удалённый репозиторий и укажите его URL:

```sh
git remote add origin https://github.com/YOUR-USER/YOUR-REPOSITORY.git
git push -u origin main
```

Для следующих изменений:

```sh
git add .
git commit -m "Update SwagUI"
git push
```

## Ресурсы и лицензии

| Ресурс | Лицензия / источник |
| --- | --- |
| Onest | SIL Open Font License 1.1, текст в `assets/fonts/OFL.txt` |
| MynaUI Icons | MIT, текст в `assets/icons/LICENSE` |
| Slint | [Лицензирование Slint](https://slint.dev/license) |

Отдельная лицензия на исходный код SwagUI пока не задана. Лицензии шрифта и иконок не задают лицензию остальных файлов проекта.
