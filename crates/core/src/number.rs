//! 数の字（どの言語でも同じ形）。額は 100 万分の 1 ドルで受ける。

/// 3 桁ごとに区切る（`12,345`）。
pub fn count(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    if n < 0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 額をドルの小数 2 桁にする（`$1,234.56`。四捨五入）。
pub fn dollars(micro: i64) -> String {
    let cents = micro.max(0).saturating_add(5_000) / 10_000;
    format!("${}.{:02}", count(cents / 100), cents % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 数は_3_桁ごとに区切り_額は小数_2_桁に丸める() {
        assert_eq!(count(0), "0");
        assert_eq!(count(999), "999");
        assert_eq!(count(1_000), "1,000");
        assert_eq!(count(-1_234_567), "-1,234,567");
        assert_eq!(dollars(1_000_000), "$1.00");
        assert_eq!(dollars(1_234_565_000), "$1,234.57");
        assert_eq!(dollars(4_999), "$0.00");
        assert_eq!(dollars(-5), "$0.00");
    }
}
