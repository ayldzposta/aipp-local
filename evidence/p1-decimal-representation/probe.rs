use aiplus::decimal::Decimal;

fn decimal(text: &str) -> Decimal {
    Decimal::parse(text).unwrap_or_else(|| panic!("expected Decimal: {}", text))
}

fn main() {
    for input in ["NaNd", "nand", "Infinityd", "-Infinityd", "infd", "1e6145d"] {
        assert_eq!(Decimal::parse(input), None, "{}", input);
        println!("parse rejected {:?}", input);
    }

    for input in ["0d", "1e-6176d", "9.999999999999999999999999999999999e6144d"] {
        let value = decimal(input);
        assert_eq!(Decimal::parse(&format!("{}d", value)), Some(value), "{}", input);
        println!("finite parse/display roundtrip {}", input);
    }

    for input in [i64::MIN, i64::MAX] {
        let value = Decimal::integer(input);
        assert_eq!(value.to_string(), input.to_string());
        println!("exact Int constructor {}", input);
    }

    let finite = decimal("1e6144d");
    assert_eq!(finite.arithmetic("*", decimal("10d")), None);
    println!("overflow returned None");
    assert_eq!(finite.arithmetic("/", decimal("0d")), None);
    println!("division by zero returned None");
}
