#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

use slint::Model;

fn code_character_allowed(character: char, mode: CodeInputMode) -> bool {
    match mode {
        CodeInputMode::Number => character.is_ascii_digit(),
        CodeInputMode::Text => character.is_alphabetic(),
        CodeInputMode::Key => !character.is_control(),
    }
}

fn edit_code(
    cells: &[String],
    index: i32,
    inserted: &str,
    count: i32,
    mode: CodeInputMode,
) -> CodeEdit {
    let count = count.max(0) as usize;
    let mut cells: Vec<String> = (0..count)
        .map(|index| {
            cells
                .get(index)
                .into_iter()
                .flat_map(|cell| cell.chars())
                .filter(|character| code_character_allowed(*character, mode))
                .take(1)
                .collect()
        })
        .collect();
    let mut next_index = if count == 0 {
        -1
    } else {
        index.clamp(0, count as i32 - 1)
    };

    if index >= 0 && (index as usize) < count {
        let index = index as usize;
        if inserted.is_empty() {
            cells[index].clear();
        } else {
            let inserted: Vec<char> = inserted
                .chars()
                .filter(|character| code_character_allowed(*character, mode))
                .take(count - index)
                .collect();
            for (offset, character) in inserted.iter().enumerate() {
                cells[index + offset] = character.to_string();
            }
            next_index = (index + inserted.len()).min(count - 1) as i32;
        }
    }

    CodeEdit {
        value: cells.concat().into(),
        complete: count > 0 && cells.iter().all(|cell| !cell.is_empty()),
        next_index,
        cells: std::rc::Rc::new(slint::VecModel::from(
            cells
                .into_iter()
                .map(slint::SharedString::from)
                .collect::<Vec<_>>(),
        ))
        .into(),
    }
}

fn edit_mask(mask: &str, previous: &str, candidate: &str, cursor: i32, deletion: i32) -> MaskEdit {
    let capacity = mask.chars().filter(|character| *character == 'X').count();
    let mut digits: Vec<char> = candidate
        .chars()
        .filter(char::is_ascii_digit)
        .take(capacity)
        .collect();
    let mut cursor_byte = if cursor < 0 {
        candidate.len()
    } else {
        (cursor as usize).min(candidate.len())
    };
    while !candidate.is_char_boundary(cursor_byte) {
        cursor_byte -= 1;
    }
    let mut digits_before_cursor = candidate[..cursor_byte]
        .chars()
        .filter(char::is_ascii_digit)
        .count()
        .min(digits.len());
    let previous_digits: Vec<char> = previous
        .chars()
        .filter(char::is_ascii_digit)
        .take(capacity)
        .collect();

    if previous != candidate && previous_digits == digits {
        if deletion < 0 && digits_before_cursor > 0 {
            digits_before_cursor -= 1;
            digits.remove(digits_before_cursor);
        } else if deletion > 0 && digits_before_cursor < digits.len() {
            digits.remove(digits_before_cursor);
        }
    }

    let mut text = String::new();
    let mut digit_index = 0;
    for character in mask.chars() {
        if digit_index >= digits.len() {
            break;
        }
        if character == 'X' {
            text.push(digits[digit_index]);
            digit_index += 1;
        } else {
            text.push(character);
        }
    }

    let mut formatted_cursor = 0;
    let mut digits_seen = 0;
    for (offset, character) in text.char_indices() {
        if digits_seen >= digits_before_cursor {
            break;
        }
        formatted_cursor = offset + character.len_utf8();
        if character.is_ascii_digit() {
            digits_seen += 1;
        }
    }
    if cursor < 0 {
        formatted_cursor = text.len();
    }

    MaskEdit {
        complete: capacity > 0 && digits.len() == capacity,
        value: digits.into_iter().collect::<String>().into(),
        text: text.into(),
        cursor: formatted_cursor as i32,
    }
}

fn initialize_input_logic(window: &AppWindow) {
    let logic = window.global::<InputLogic>();
    logic.on_edit_code(|cells, index, inserted, count, mode| {
        let cells: Vec<String> = cells.iter().map(|cell| cell.to_string()).collect();
        edit_code(&cells, index, &inserted, count, mode)
    });
    logic.on_edit_mask(|mask, previous, candidate, cursor, deletion| {
        edit_mask(&mask, &previous, &candidate, cursor, deletion)
    });
    logic.set_ready(true);
}

fn search_suggestions(query: &str) -> Vec<slint::SharedString> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }

    [
        "Solid button",
        "Soft button",
        "Muted button",
        "Glass button",
        "Success button",
        "Danger button",
        "Blue button",
        "Icon button",
        "Small icons",
        "Alerts",
        "Tabs",
        "Animated tabs",
        "Text input",
        "Textarea",
        "Key code input",
        "Masked phone input",
        "MynaUI icons",
        "Default modal",
        "Confirmation modal",
        "Danger modal",
    ]
    .into_iter()
    .filter(|item| item.to_lowercase().contains(&query))
    .map(slint::SharedString::from)
    .collect()
}

fn filter_icons(icons: &[MynaIcon], query: &str) -> Vec<MynaIcon> {
    let query = query.trim().to_lowercase();
    icons
        .iter()
        .filter(|icon| icon.name.to_lowercase().contains(&query))
        .cloned()
        .collect()
}

fn main() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    initialize_input_logic(&window);
    let weak_window = window.as_weak();
    window.on_search_edited(move |query| {
        if let Some(window) = weak_window.upgrade() {
            window.set_search_suggestions(
                std::rc::Rc::new(slint::VecModel::from(search_suggestions(&query))).into(),
            );
        }
    });
    let icons: Vec<MynaIcon> = window.global::<MynaIcons>().get_all().iter().collect();
    window.set_icon_items(std::rc::Rc::new(slint::VecModel::from(icons.clone())).into());
    let icons_window = window.as_weak();
    window.on_icon_search_edited(move |query| {
        if let Some(window) = icons_window.upgrade() {
            window.set_icon_items(
                std::rc::Rc::new(slint::VecModel::from(filter_icons(&icons, &query))).into(),
            );
        }
    });
    window.run()
}

#[cfg(test)]
mod tests {
    use super::{CodeInputMode, MynaIcon, edit_code, edit_mask, filter_icons, search_suggestions};
    use slint::Model;

    #[test]
    fn icon_search_matches_names_and_solid_variants_without_case_sensitivity() {
        let icons: Vec<MynaIcon> = ["arrow-left", "home", "home-solid"]
            .into_iter()
            .map(|name| MynaIcon {
                name: name.into(),
                source: slint::Image::default(),
            })
            .collect();
        assert_eq!(filter_icons(&icons, " HOME ").len(), 2);
        assert_eq!(filter_icons(&icons, "solid")[0].name, "home-solid");
        assert_eq!(filter_icons(&icons, "").len(), 3);
        assert!(filter_icons(&icons, "missing").is_empty());
    }

    #[test]
    fn code_filters_pasted_input_and_advances_by_accepted_characters() {
        let result = edit_code(&[], 0, "a1-2b3", 3, CodeInputMode::Number);
        assert_eq!(result.value, "123");
        assert_eq!(result.next_index, 2);
        assert!(result.complete);
        assert_eq!(result.cells.row_count(), 3);

        let result = edit_code(&["7".into()], 0, "abc", 3, CodeInputMode::Number);
        assert_eq!(result.value, "7");
        assert_eq!(result.next_index, 0);
        assert!(!result.complete);
    }

    #[test]
    fn code_supports_unicode_letters_and_unrestricted_printable_input() {
        let result = edit_code(&[], 0, "А1ї!B", 3, CodeInputMode::Text);
        assert_eq!(result.value, "АїB");
        assert!(result.complete);
        let result = edit_code(&[], 0, "🙂 1\n!", 4, CodeInputMode::Key);
        assert_eq!(result.value, "🙂 1!");
        assert!(result.complete);
    }

    #[test]
    fn code_preserves_empty_cells_and_supports_resizing() {
        let result = edit_code(
            &["1".into(), "2".into(), "3".into()],
            1,
            "",
            3,
            CodeInputMode::Number,
        );
        assert_eq!(result.value, "13");
        assert_eq!(result.cells.row_data(1).unwrap(), "");
        assert!(!result.complete);
        let result = edit_code(&["1".into()], -1, "", 100, CodeInputMode::Number);
        assert_eq!(result.cells.row_count(), 100);
        let result = edit_code(&[], 0, "1", 0, CodeInputMode::Number);
        assert_eq!(result.next_index, -1);
        assert!(!result.complete);
    }

    #[test]
    fn mask_formats_digits_without_putting_separators_in_the_value() {
        let result = edit_mask("XXX-XXX-XXX", "", "12a34567890", -1, 0);
        assert_eq!(result.text, "123-456-789");
        assert_eq!(result.value, "123456789");
        assert!(result.complete);
        let result = edit_mask("XXX XXX XXX", "", "123 456 789", -1, 0);
        assert_eq!(result.text, "123 456 789");
        assert_eq!(result.value, "123456789");
        assert_eq!(edit_mask("XXX-XXX-XXX", "", "123", -1, 0).text, "123");
    }

    #[test]
    fn mask_keeps_the_caret_next_to_edited_digits() {
        let result = edit_mask("XXX-XXX", "123", "1234", 4, 0);
        assert_eq!(result.text, "123-4");
        assert_eq!(result.cursor, 5);
        let result = edit_mask("XXX-XXX", "123-456", "193-456", 2, 0);
        assert_eq!(result.cursor, 2);
    }

    #[test]
    fn mask_deletion_skips_separators_in_both_directions() {
        let result = edit_mask("XXX-XXX", "123-456", "123456", 3, -1);
        assert_eq!(result.text, "124-56");
        assert_eq!(result.cursor, 2);
        let result = edit_mask("XXX-XXX", "123-456", "123456", 3, 1);
        assert_eq!(result.text, "123-56");
        assert_eq!(result.cursor, 3);
        assert!(!result.complete);
    }

    #[test]
    fn mask_handles_changed_lengths_empty_masks_and_unicode_input() {
        let result = edit_mask("XXX XXX XXXX", "", "1234567890", -1, 0);
        assert_eq!(result.value, "1234567890");
        assert_eq!(result.text, "123 456 7890");
        assert!(result.complete);
        let result = edit_mask("", "", "123", -1, 0);
        assert_eq!(result.value, "");
        assert_eq!(result.text, "");
        assert!(!result.complete);
        let result = edit_mask("XXX-XXX", "", "12ї3", 3, 0);
        assert_eq!(result.value, "123");
        assert_eq!(result.cursor, 2);
    }

    #[test]
    fn search_matches_case_insensitively_and_ignores_surrounding_spaces() {
        assert_eq!(search_suggestions("  GLASS  "), vec!["Glass button"]);
        assert_eq!(search_suggestions("mate"), vec!["Animated tabs"]);
    }

    #[test]
    fn search_handles_empty_and_missing_queries() {
        assert!(search_suggestions("   ").is_empty());
        assert!(search_suggestions("missing").is_empty());
    }

    #[test]
    fn search_returns_all_matches_for_scrolling() {
        let results = search_suggestions("button");
        assert_eq!(results.len(), 8);
        assert!(results.iter().any(|item| item == "Icon button"));
    }
}
