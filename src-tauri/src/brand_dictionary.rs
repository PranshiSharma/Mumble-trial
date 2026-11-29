//! Conservative, opt-in corrections for the trial's named brands.
//! These are exact aliases, never global phonetic replacements.
use regex::Regex;
use std::sync::LazyLock;
use tauri::AppHandle;

static TERMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:blink[ \t]+it|blinkit|blanket|amazon|swiggy|somato|zomato|carva|canva|canvas|chokran|chalk|crayon)\b").unwrap()
});
static PROTECTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)```.*?```|`[^`]*`|https?://\S+|www\.\S+|[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}|"(?:[^"\\]|\\.)*"|“[^”]*”"#).unwrap()
});
static GROCERY_BEFORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:order(?:ed|ing)?|buy(?:ing)?|bought|get|getting|got)\b[^.!?;\n]{0,65}\b(?:groceries|grocery|vegetables|milk|essentials)\b[^.!?;\n]{0,25}\b(?:from|via|using|through)\s+$").unwrap()
});
static GROCERY_AFTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s+grocery(?:\s+delivery)?\s+app\b").unwrap());
static DESIGN_BEFORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:create[ds]?|creating|make|making|made|design(?:ed|ing)?|edit(?:ing)?|update|updating)\b[^.!?;\n]{0,65}\b(?:instagram|social\s+media)\b[^.!?;\n]{0,30}\b(?:in|using|with)\s+$").unwrap()
});
static DESIGN_AFTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s+(?:graphic\s+design|design)\s+(?:app|software|platform)\b").unwrap()
});
static LITERAL_CANVAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:paint(?:ed|ing)?|brush|fabric|cloth|tent|bag|easel|cotton|linen|blank|resize|resizing|dimensions|resolution|html|javascript|element|lms|learning|classroom|class|classes|course|school|student|teacher|lesson|assignment)\b").unwrap()
});
static APP_BEFORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:open|launch|install|download|update|restart|quit)\s+(?:(?:the|both)\s+)?(?:(?:chalk|crayon)\s+and\s+)?$").unwrap()
});
static APP_AFTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s+(?:app|software|application|editor)\b").unwrap());
static GUARDED_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:blankets?|canvas(?:es)?|blinkit|amazon|swiggy|zomato|canva|chalk|crayons?)\b",
    )
    .unwrap()
});
static SPOKEN_ADDRESS_AFTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(?:@|attherate|at\s+the\s+rate|at(?:\s+sign)?)\s*[a-z0-9-]+(?:\s*(?:\.|\bdot\b|\bperiod\b)\s*[a-z0-9-]+)+|^\s+(?:dot|period)\s+[a-z]{2,}\b").unwrap()
});

fn normalized(term: &str) -> String {
    term.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Avoid sending these names through the older context-free fuzzy matcher or
/// decode hint list when this dictionary is enabled.
pub fn owns_custom_word(word: &str) -> bool {
    matches!(
        normalized(word).as_str(),
        "blinkit"
            | "blink it"
            | "blanket"
            | "amazon"
            | "swiggy"
            | "somato"
            | "zomato"
            | "carva"
            | "canva"
            | "canvas"
            | "chalk"
            | "crayon"
            | "chalk and crayon"
            | "chokran"
    )
}

pub fn legacy_custom_words(words: &[String], enabled: bool) -> Vec<String> {
    words
        .iter()
        .filter(|word| !enabled || !owns_custom_word(word))
        .cloned()
        .collect()
}

fn segment_bounds(text: &str, start: usize, end: usize) -> (usize, usize) {
    let boundary: &[char] = &['.', '!', '?', ';', '\n'];
    let left = text[..start].rfind(boundary).map_or(0, |p| p + 1);
    let right = text[end..].find(boundary).map_or(text.len(), |p| end + p);
    (left, right)
}

pub fn format(text: &str, enabled: bool) -> String {
    if !enabled {
        return text.to_string();
    }
    let protected: Vec<_> = PROTECTED.find_iter(text).collect();
    let mut result = String::with_capacity(text.len());
    let mut cursor = 0;
    for term in TERMS.find_iter(text) {
        let mut suffix = text[term.end()..].chars();
        let identifier_suffix = match suffix.next() {
            Some('.') => suffix
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_'),
            Some(c) => "_/@\\-".contains(c),
            None => false,
        };
        if protected
            .iter()
            .any(|p| p.start() < term.end() && term.start() < p.end())
            || text[..term.start()]
                .chars()
                .next_back()
                .is_some_and(|c| "._/@\\-".contains(c))
            || identifier_suffix
        {
            continue;
        }
        let (left, right) = segment_bounds(text, term.start(), term.end());
        let before = &text[left..term.start()];
        let after = &text[term.end()..right];
        if SPOKEN_ADDRESS_AFTER.is_match(&text[term.end()..]) {
            continue;
        }
        let target = match normalized(term.as_str()).as_str() {
            "blinkit" => Some("Blinkit"),
            "amazon" => Some("Amazon"),
            "swiggy" => Some("Swiggy"),
            "somato" | "zomato" => Some("Zomato"),
            "carva" | "canva" => Some("Canva"),
            "chokran" => Some("Chalk and Crayon"),
            "blanket" | "blink it"
                if GROCERY_BEFORE.is_match(before) || GROCERY_AFTER.is_match(after) =>
            {
                Some("Blinkit")
            }
            "canvas"
                if !LITERAL_CANVAS.is_match(&text[left..right])
                    && (DESIGN_BEFORE.is_match(before) || DESIGN_AFTER.is_match(after)) =>
            {
                Some("Canva")
            }
            "chalk" if APP_BEFORE.is_match(before) || APP_AFTER.is_match(after) => Some("Chalk"),
            "crayon" if APP_BEFORE.is_match(before) || APP_AFTER.is_match(after) => Some("Crayon"),
            _ => None,
        };
        if let Some(target) = target {
            result.push_str(&text[cursor..term.start()]);
            result.push_str(target);
            cursor = term.end();
        }
    }
    result.push_str(&text[cursor..]);
    result
}

fn guarded_counts(text: &str) -> std::collections::BTreeMap<String, usize> {
    let mut counts = std::collections::BTreeMap::new();
    for word in GUARDED_WORDS.find_iter(text) {
        let lower = word.as_str().to_ascii_lowercase();
        let key = match lower.as_str() {
            "blankets" => "blanket",
            "canvases" => "canvas",
            "crayons" => "crayon",
            other => other,
        };
        *counts.entry(key.to_string()).or_default() += 1;
    }
    counts
}

/// A cleanup model may fix grammar, but cannot change unresolved ordinary words
/// into brands, invent a listed brand, or remove the resolved brand names.
pub fn cleanup_preserves_dictionary(prepared: &str, candidate: &str) -> bool {
    guarded_counts(prepared) == guarded_counts(candidate)
        && PROTECTED
            .find_iter(prepared)
            .all(|p| candidate.contains(p.as_str()))
}

#[tauri::command]
#[specta::specta]
pub fn set_brand_dictionary_enabled(app: AppHandle, enabled: bool) {
    let mut settings = crate::settings::get_settings(&app);
    settings.brand_dictionary_enabled = enabled;
    crate::settings::write_settings(&app, settings);
}

#[tauri::command]
#[specta::specta]
pub fn preview_brand_dictionary(app: AppHandle, text: String) -> Result<String, String> {
    if text.trim().is_empty() || text.chars().count() > 2000 {
        return Err("Enter between 1 and 2000 characters.".into());
    }
    Ok(format(
        &text,
        crate::settings::get_settings(&app).brand_dictionary_enabled,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrects_the_requested_names_with_clear_context() {
        for (input, expected) in [
            (
                "Order groceries from blanket",
                "Order groceries from Blinkit",
            ),
            (
                "Order groceries from blink it",
                "Order groceries from Blinkit",
            ),
            ("Use the blanket grocery app", "Use the Blinkit grocery app"),
            ("Order dinner on Somato", "Order dinner on Zomato"),
            (
                "Create an Instagram post in canvas",
                "Create an Instagram post in Canva",
            ),
            ("Create a poster in Carva", "Create a poster in Canva"),
            ("Open chalk and crayon", "Open Chalk and Crayon"),
            (
                "I use chokran for design work",
                "I use Chalk and Crayon for design work",
            ),
            (
                "amazon, swiggy, blinkit, zomato, canva",
                "Amazon, Swiggy, Blinkit, Zomato, Canva",
            ),
        ] {
            assert_eq!(format(input, true), expected, "{input}");
        }
    }

    #[test]
    fn preserves_ordinary_and_ambiguous_uses_exactly() {
        for input in [
            "Bring me a blanket",
            "Buy a blanket from Amazon",
            "Put the groceries on the blanket",
            "Paint on the canvas",
            "Resize the canvas",
            "The canvas is blank",
            "Open Canvas",
            "Upload the presentation to Canvas for class",
            "Create a painting using canvas",
            "Create a presentation in Canvas for class",
            "Create a template using canvas",
            "Create an Instagram post in Canvas for a school assignment",
            "Use a blanket to get groceries",
            "Use chalk and crayon to draw on paper",
            "a blanket and a canvas",
            "blink it twice",
        ] {
            assert_eq!(format(input, true), input, "{input}");
        }
    }

    #[test]
    fn handles_mixed_mentions_without_global_replacement() {
        assert_eq!(
            format("Order groceries from blanket and bring a blanket", true),
            "Order groceries from Blinkit and bring a blanket"
        );
        assert_eq!(
            format(
                "Create an Instagram post in canvas. Paint on the canvas.",
                true
            ),
            "Create an Instagram post in Canva. Paint on the canvas."
        );
        assert_eq!(
            format(
                "Create an Instagram post in canvas and paint on canvas",
                true
            ),
            "Create an Instagram post in canvas and paint on canvas"
        );
    }

    #[test]
    fn preserves_quotes_urls_addresses_and_identifiers() {
        for input in [
            "Say \"Order groceries from blanket\"",
            "Use `canvas` in code",
            "https://canvas.com/blanket",
            "canvas@example.com",
            "Open canvas.png",
            "Create an Instagram post in canvas.js",
            "somato at example dot com",
            "carva dot com",
        ] {
            assert_eq!(format(input, true), input);
        }
    }

    #[test]
    fn model_guard_blocks_wrong_common_word_and_brand_rewrites() {
        for (source, wrong) in [
            ("Bring a blanket", "Bring Blinkit"),
            ("Paint on the canvas", "Paint on Canva"),
            (
                "Order groceries from Blinkit and bring a blanket",
                "Order groceries from Blinkit and bring Blinkit",
            ),
            ("Bring a blanket", "Bring a blanket from Blinkit"),
        ] {
            assert!(!cleanup_preserves_dictionary(source, wrong));
        }
        assert!(cleanup_preserves_dictionary(
            "I needs two canvases",
            "I need two canvases."
        ));
        assert!(cleanup_preserves_dictionary(
            "Order groceries from Blinkit",
            "Order groceries from Blinkit."
        ));
    }

    #[test]
    fn disabled_is_exact_and_enabled_is_idempotent() {
        let input = "Order groceries from blanket and paint on canvas";
        assert_eq!(format(input, false), input);
        let first = format(input, true);
        assert_eq!(format(&first, true), first);
        assert!(owns_custom_word(" Blink It "));
        assert!(!owns_custom_word("AcmeAnalytics"));
    }
}
