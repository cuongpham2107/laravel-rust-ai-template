use laravel::numeric::Decimal;

const DIGITS: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];

/// Đọc số tiền VND thành chữ tiếng Việt (vd `1_613_520` -> `"Một triệu, sáu trăm mười ba nghìn, năm trăm hai mươi đồng chẵn"`).
#[must_use]
pub fn vnd_to_vietnamese_words(amount: Decimal) -> String {
    let rounded = amount.round(0).with_scale(0);
    if rounded.is_zero() {
        return "Không đồng".to_owned();
    }

    let is_negative = rounded < Decimal::from(0);
    let unsigned = rounded.abs().to_string();
    let integer_digits = unsigned.split('.').next().unwrap_or("0");

    let triples = split_triples(integer_digits);
    let total_groups = triples.len();
    let mut parts = Vec::with_capacity(total_groups);
    let mut has_higher_group = false;

    for (index, triple) in triples.into_iter().enumerate() {
        if triple == 0 {
            continue;
        }

        let group_position = total_groups - 1 - index;
        let mut chunk = read_triple(triple, has_higher_group);
        let unit = group_unit(group_position);
        if !unit.is_empty() {
            chunk.push(' ');
            chunk.push_str(&unit);
        }

        parts.push(chunk);
        has_higher_group = true;
    }

    let body = parts.join(", ");
    let full = if is_negative {
        format!("âm {body} đồng chẵn")
    } else {
        format!("{body} đồng chẵn")
    };

    capitalize_first(&full)
}

fn split_triples(digits: &str) -> Vec<u16> {
    let bytes = digits.as_bytes();
    let mut reversed = Vec::with_capacity(bytes.len().div_ceil(3));
    let mut end = bytes.len();

    while end > 0 {
        let start = end.saturating_sub(3);
        let slice = std::str::from_utf8(&bytes[start..end]).unwrap_or("0");
        let value = slice.parse::<u16>().unwrap_or(0);
        reversed.push(value);
        end = start;
    }

    reversed.reverse();
    reversed
}

fn read_triple(triple: u16, has_higher_group: bool) -> String {
    let hundreds = usize::from(triple / 100);
    let tens = usize::from((triple % 100) / 10);
    let ones = usize::from(triple % 10);
    let mut words = Vec::with_capacity(5);

    if hundreds > 0 || has_higher_group {
        words.push(DIGITS[hundreds]);
        words.push("trăm");
    }

    if tens == 0 && ones > 0 && (hundreds > 0 || has_higher_group) {
        words.push("linh");
    } else if tens == 1 {
        words.push("mười");
    } else if tens >= 2 {
        words.push(DIGITS[tens]);
        words.push("mươi");
    }

    match ones {
        0 => {}
        1 if tens >= 2 => words.push("mốt"),
        5 if tens >= 1 => words.push("lăm"),
        digit => words.push(DIGITS[digit]),
    }

    words.join(" ")
}

fn group_unit(position: usize) -> String {
    if position == 0 {
        return String::new();
    }

    let mut unit_parts = Vec::new();
    match position % 3 {
        1 => unit_parts.push("nghìn"),
        2 => unit_parts.push("triệu"),
        _ => {}
    }

    unit_parts.extend(std::iter::repeat_n("tỷ", position / 3));

    unit_parts.join(" ")
}

fn capitalize_first(text: &str) -> String {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };

    let mut result: String = first.to_uppercase().collect();
    result.push_str(chars.as_str());
    result
}
