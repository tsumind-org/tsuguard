//! Biên dịch regex cú pháp Go/RE2 (bộ luật gitleaks) bằng crate `regex`.

use regex::bytes::{Regex, RegexBuilder};

/// Go/RE2 coi `{` không mở một lượng từ hợp lệ (`{n}`, `{n,}`, `{n,m}`) là ký tự thường; crate `regex` báo lỗi.
/// Thoát những `{` đó (và `}` tương ứng) để giữ đúng nghĩa của Go.
pub fn go_to_rust(pattern: &str) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut i = 0;
    let mut in_class = false;
    let mut literal_open = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            out.push(c);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        match c {
            '[' if !in_class => in_class = true,
            ']' if in_class => in_class = false,
            '{' if !in_class && !is_quantifier(&chars[i + 1..]) => {
                out.push_str("\\{");
                literal_open += 1;
                i += 1;
                continue;
            }
            '}' if !in_class && literal_open > 0 => {
                out.push_str("\\}");
                literal_open -= 1;
                i += 1;
                continue;
            }
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    out
}

/// `rest` bắt đầu ngay sau `{`: có phải `n}`, `n,}` hoặc `n,m}` không.
fn is_quantifier(rest: &[char]) -> bool {
    let Some(end) = rest.iter().position(|&c| c == '}') else {
        return false;
    };
    let body: String = rest[..end].iter().collect();
    let mut parts = body.splitn(2, ',');
    let lo = parts.next().unwrap_or("");
    let hi = parts.next();
    !lo.is_empty()
        && lo.bytes().all(|b| b.is_ascii_digit())
        && hi.is_none_or(|h| h.bytes().all(|b| b.is_ascii_digit()))
}

/// Giới hạn kích thước để luật độc hại (cấu hình người dùng) không làm nổ bộ nhớ.
const SIZE_LIMIT: usize = 64 << 20;

/// Biên dịch: thử chế độ byte ASCII (giống `\w` của Go), lỗi thì thử Unicode.
pub fn compile(pattern: &str) -> Result<Regex, String> {
    let pattern = go_to_rust(pattern);
    let build = |unicode: bool| {
        RegexBuilder::new(&pattern)
            .unicode(unicode)
            .size_limit(SIZE_LIMIT)
            .dfa_size_limit(SIZE_LIMIT)
            .build()
    };
    build(false)
        .or_else(|_| build(true))
        .map_err(|e| e.to_string().lines().last().unwrap_or("").trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_braces_escaped_quantifiers_kept() {
        assert_eq!(go_to_rust("a{2}b{1,}c{3,4}"), "a{2}b{1,}c{3,4}");
        assert_eq!(go_to_rust(r"^\${(?:[A-Z_]+)}$"), r"^\$\{(?:[A-Z_]+)\}$");
        assert_eq!(go_to_rust("[{}]x"), "[{}]x");
        assert_eq!(go_to_rust(r"\{\d{0,2}}"), r"\{\d{0,2}}");
        assert_eq!(go_to_rust("{"), "\\{");
        assert_eq!(go_to_rust("x{a,b}"), "x\\{a,b\\}");
    }

    #[test]
    fn compiles_go_style() -> Result<(), String> {
        let re = compile(r"^\${(?:[A-Z_]+|[a-z_]+)}$")?;
        assert!(re.is_match(b"${HOME}"));
        Ok(())
    }

    #[test]
    fn rejects_garbage_without_panic() {
        assert!(compile("(unclosed").is_err());
        assert!(compile("a{99999999}").is_err());
    }
}
