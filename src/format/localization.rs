pub(super) fn localized_i64(value: i64, lang: &str) -> String {
    if !uses_grouping_decimal_comma(lang) {
        return value.to_string();
    }
    let sign = if value < 0 { "-" } else { "" };
    let digits = value.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push('\u{00a0}');
        }
        grouped.push(ch);
    }
    format!("{sign}{}", grouped.chars().rev().collect::<String>())
}

pub(super) fn localized_usize(value: usize, lang: &str) -> String {
    localized_i64(value as i64, lang)
}

pub(super) fn localized_fixed0(value: f64, lang: &str) -> String {
    localized_i64(value.round() as i64, lang)
}

pub(super) fn localized_fixed1(value: f64, lang: &str) -> String {
    let value = format!("{value:.1}");
    if uses_grouping_decimal_comma(lang) {
        value.replace('.', ",")
    } else {
        value
    }
}

pub(super) fn localized_fixed2(value: f64, lang: &str) -> String {
    let value = format!("{value:.2}");
    if uses_grouping_decimal_comma(lang) {
        value.replace('.', ",")
    } else {
        value
    }
}

pub(super) fn yaml_float(value: f64) -> String {
    if value.is_nan() {
        return ".nan".to_string();
    }
    if value == f64::INFINITY {
        return ".inf".to_string();
    }
    if value == f64::NEG_INFINITY {
        return "-.inf".to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    if !(1e-4..1e6).contains(&abs) {
        return normalize_go_exponent(format!("{value:e}"));
    }
    format!("{value}")
}

fn normalize_go_exponent(mut value: String) -> String {
    let Some(index) = value.find('e') else {
        return value;
    };
    let exponent = value[index + 1..].parse::<i32>().unwrap_or(0);
    value.truncate(index);
    if value.contains('.') {
        while value.ends_with('0') {
            value.pop();
        }
        if value.ends_with('.') {
            value.pop();
        }
    }
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{value}e{sign}{:02}", exponent.unsigned_abs())
}

fn uses_grouping_decimal_comma(lang: &str) -> bool {
    matches!(
        lang.split(['.', '_', '-']).next().unwrap_or_default(),
        "ru" | "be" | "uk"
    )
}
