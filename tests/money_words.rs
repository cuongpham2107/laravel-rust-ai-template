use app::support::money_words::vnd_to_vietnamese_words;
use laravel::numeric::Decimal;

fn d(amount: i64) -> Decimal {
    Decimal::from(amount)
}

#[test]
fn converts_zero_and_small_amounts() {
    assert_eq!(vnd_to_vietnamese_words(d(0)), "Không đồng");
    assert_eq!(
        vnd_to_vietnamese_words("0.00".parse().expect("valid decimal")),
        "Không đồng"
    );
    assert_eq!(vnd_to_vietnamese_words(d(1)), "Một đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(5)), "Năm đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(10)), "Mười đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(11)), "Mười một đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(15)), "Mười lăm đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(21)), "Hai mươi mốt đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(25)), "Hai mươi lăm đồng chẵn");
}

#[test]
fn converts_hundreds_with_linh_and_mot_and_lam() {
    assert_eq!(vnd_to_vietnamese_words(d(100)), "Một trăm đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(101)), "Một trăm linh một đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(105)), "Một trăm linh năm đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(111)), "Một trăm mười một đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(115)), "Một trăm mười lăm đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(121)), "Một trăm hai mươi mốt đồng chẵn");
    assert_eq!(vnd_to_vietnamese_words(d(125)), "Một trăm hai mươi lăm đồng chẵn");
}

#[test]
fn converts_spec_milestones_and_large_numbers() {
    assert_eq!(
        vnd_to_vietnamese_words(d(1_005_021)),
        "Một triệu, không trăm linh năm nghìn, không trăm hai mươi mốt đồng chẵn"
    );
    assert_eq!(
        vnd_to_vietnamese_words(d(1_613_520)),
        "Một triệu, sáu trăm mười ba nghìn, năm trăm hai mươi đồng chẵn"
    );
    assert_eq!(
        vnd_to_vietnamese_words(d(3_500_000)),
        "Ba triệu, năm trăm nghìn đồng chẵn"
    );
    assert_eq!(vnd_to_vietnamese_words(d(25_000_000)), "Hai mươi lăm triệu đồng chẵn");
    assert_eq!(
        vnd_to_vietnamese_words(d(1_000_001)),
        "Một triệu, không trăm linh một đồng chẵn"
    );
    assert_eq!(vnd_to_vietnamese_words(d(1_000_000_000)), "Một tỷ đồng chẵn");
    assert_eq!(
        vnd_to_vietnamese_words(d(2_005_000_015)),
        "Hai tỷ, không trăm linh năm triệu, không trăm mười lăm đồng chẵn"
    );
    assert_eq!(vnd_to_vietnamese_words(d(1_000_000_000_000)), "Một nghìn tỷ đồng chẵn");
}

#[test]
fn rounds_fractional_vnd_and_handles_negative_amounts() {
    assert_eq!(
        vnd_to_vietnamese_words("1613520.00".parse().expect("valid decimal")),
        "Một triệu, sáu trăm mười ba nghìn, năm trăm hai mươi đồng chẵn"
    );
    assert_eq!(
        vnd_to_vietnamese_words("1234.6".parse().expect("valid decimal")),
        "Một nghìn, hai trăm ba mươi lăm đồng chẵn"
    );
    assert_eq!(vnd_to_vietnamese_words(d(-500_000)), "Âm năm trăm nghìn đồng chẵn");
}
