/// Go `%v` 형식으로 float를 문자열로 바꾼다(오류 메시지를 다른 포트와 맞추기 위함).
///
/// NaN → "NaN", ±∞ → "+Inf"/"-Inf", 1e21 미만 정수값은 소수점 없이("2"),
/// 나머지는 가장 짧은 왕복 표현(지수는 `e+21`·`e-07` 꼴).
pub(crate) fn format_float(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "+Inf" } else { "-Inf" }.to_string();
    }
    let a = v.abs();
    if v == v.trunc() && a < 1e21 {
        return format!("{v:.0}");
    }
    if a != 0.0 && !(1e-4..1e21).contains(&a) {
        // Go: 지수 표기, 지수는 최소 두 자리에 부호를 붙인다.
        let s = format!("{v:e}");
        let (mant, exp) = s.split_once('e').unwrap_or((&s, "0"));
        let (sign, digits) = match exp.strip_prefix('-') {
            Some(d) => ('-', d),
            None => ('+', exp),
        };
        return format!("{mant}e{sign}{digits:0>2}");
    }
    format!("{v}")
}

#[cfg(test)]
mod tests {
    use super::format_float;

    #[test]
    fn go_style() {
        assert_eq!(format_float(f64::NAN), "NaN");
        assert_eq!(format_float(f64::INFINITY), "+Inf");
        assert_eq!(format_float(f64::NEG_INFINITY), "-Inf");
        assert_eq!(format_float(2.0), "2");
        assert_eq!(format_float(-2.0), "-2");
        assert_eq!(format_float(1.5), "1.5");
        assert_eq!(format_float(-1.0000001), "-1.0000001");
        assert_eq!(format_float(1e21), "1e+21");
        assert_eq!(format_float(1.5e300), "1.5e+300");
        assert_eq!(format_float(1e-7), "1e-07");
    }
}
