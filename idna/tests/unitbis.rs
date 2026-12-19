use idna::uts46::AsciiDenyList;
use idna::uts46::DnsLength;
use idna::uts46::ErrorPolicy;
use idna::uts46::Hyphens;
use idna::uts46::ProcessingError;

/// https://github.com/servo/rust-url/issues/373
#[test]
fn test_punycode_prefix_with_length_check() {
    let config = idna::uts46::Uts46::new();

    assert!(config
        .to_ascii(
            b"xn--",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn---",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn-----",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--.",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--...",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            b".xn--",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"...xn--",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--.xn--",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--.example.org",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
}

/// https://github.com/servo/rust-url/issues/373
#[test]
fn test_punycode_prefix_without_length_check() {
    let config = idna::uts46::Uts46::new();

    assert!(config
        .to_ascii(
            b"xn--",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn---",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn-----",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--.",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--...",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b".xn--",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"...xn--",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--.xn--",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
    assert!(config
        .to_ascii(
            b"xn--.example.org",
            AsciiDenyList::URL,
            Hyphens::Allow,
            DnsLength::Ignore
        )
        .is_err());
}
/*
// http://www.unicode.org/reports/tr46/#Table_Example_Processing
#[test]
fn test_examples() {
    let codec = idna::uts46bis::Uts46::new();
    let mut out = String::new();

    assert_matches!(codec.to_unicode("Bloß.de", &mut out), Ok(()));
    assert_eq!(out, "bloß.de");

    out.clear();
    assert_matches!(codec.to_unicode("xn--blo-7ka.de", &mut out), Ok(()));
    assert_eq!(out, "bloß.de");

    out.clear();
    assert_matches!(codec.to_unicode("u\u{308}.com", &mut out), Ok(()));
    assert_eq!(out, "ü.com");

    out.clear();
    assert_matches!(codec.to_unicode("xn--tda.com", &mut out), Ok(()));
    assert_eq!(out, "ü.com");

    out.clear();
    assert_matches!(codec.to_unicode("xn--u-ccb.com", &mut out), Err(_));

    out.clear();
    assert_matches!(codec.to_unicode("a⒈com", &mut out), Err(_));

    out.clear();
    assert_matches!(codec.to_unicode("xn--a-ecp.ru", &mut out), Err(_));

    out.clear();
    assert_matches!(codec.to_unicode("xn--0.pt", &mut out), Err(_));

    out.clear();
    assert_matches!(codec.to_unicode("日本語。ＪＰ", &mut out), Ok(()));
    assert_eq!(out, "日本語.jp");

    out.clear();
    assert_matches!(codec.to_unicode("☕.us", &mut out), Ok(()));
    assert_eq!(out, "☕.us");
}
*/

#[test]
fn test_v5() {
    let config = idna::uts46::Uts46::new();

    // IdnaTest:784 蔏｡𑰺
    assert!(config
        .to_ascii(
            "\u{11C3A}".as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            "\u{850f}.\u{11C3A}".as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            "\u{850f}\u{ff61}\u{11C3A}".as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
}

#[test]
fn test_v8_bidi_rules() {
    let config = idna::uts46::Uts46::new();

    assert_eq!(
        config
            .to_ascii(
                b"abc",
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "abc"
    );
    assert_eq!(
        config
            .to_ascii(
                b"123",
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "123"
    );
    assert_eq!(
        config
            .to_ascii(
                "אבּג".as_bytes(),
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "xn--kdb3bdf"
    );
    assert_eq!(
        config
            .to_ascii(
                "ابج".as_bytes(),
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "xn--mgbcm"
    );
    assert_eq!(
        config
            .to_ascii(
                "abc.ابج".as_bytes(),
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "abc.xn--mgbcm"
    );
    assert_eq!(
        config
            .to_ascii(
                "אבּג.ابج".as_bytes(),
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "xn--kdb3bdf.xn--mgbcm"
    );

    // Bidi domain names cannot start with digits
    assert!(config
        .to_ascii(
            "0a.\u{05D0}".as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
    assert!(config
        .to_ascii(
            "0à.\u{05D0}".as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());

    // Bidi chars may be punycode-encoded
    assert!(config
        .to_ascii(
            b"xn--0ca24w",
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
}

#[test]
fn emoji_domains() {
    // HOT BEVERAGE is allowed here...
    let config = idna::uts46::Uts46::new();
    assert_eq!(
        config
            .to_ascii(
                "☕.com".as_bytes(),
                AsciiDenyList::STD3,
                Hyphens::Check,
                DnsLength::Verify,
            )
            .unwrap(),
        "xn--53h.com"
    );
}

#[test]
fn unicode_before_delimiter() {
    let config = idna::uts46::Uts46::new();
    assert!(config
        .to_ascii(
            "xn--f\u{34a}-PTP".as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .is_err());
}

#[test]
fn upper_case_ascii_in_punycode() {
    let config = idna::uts46::Uts46::new();
    let (unicode, result) =
        config.to_unicode("xn--A-1ga".as_bytes(), AsciiDenyList::STD3, Hyphens::Check);
    assert!(result.is_ok());
    assert_eq!(&unicode, "aö");
}

/// https://github.com/servo/rust-url/issues/1181
#[test]
fn bidi_error_in_ascii_label_marks_errors() {
    let uts = idna::uts46::Uts46::new();

    // ASCII label failing CheckBidi (leading digit) after a Punycode RTL label.
    let mut sink = String::new();
    let res = uts.process(
        b"xn--ngbrx4e.0ab",
        AsciiDenyList::EMPTY,
        Hyphens::Allow,
        ErrorPolicy::MarkErrors,
        |_, _, _| false,
        &mut sink,
        None,
    );
    assert_eq!(res, Err(ProcessingError::ValidityError));
    assert_eq!(sink, "xn--ngbrx4e.\u{FFFD}ab");

    let (ui, res) = uts.to_user_interface(
        b"xn--ngbrx4e.0ab",
        AsciiDenyList::EMPTY,
        Hyphens::Allow,
        |_, _, _| false,
    );
    assert!(res.is_err());
    assert_eq!(ui, "xn--ngbrx4e.\u{FFFD}ab");

    let (unicode, res) = uts.to_unicode(b"xn--ngbrx4e.0ab", AsciiDenyList::EMPTY, Hyphens::Allow);
    assert!(res.is_err());
    assert!(unicode.ends_with(".\u{FFFD}ab"));

    // Invalid ASCII label before RTL label, mixed-case, trailing dot, and passthrough prefix.
    for (input, expected) in [
        (&b"0ab.xn--ngbrx4e"[..], "\u{FFFD}ab.xn--ngbrx4e"),
        (&b"xn--ngbrx4e.0AB"[..], "xn--ngbrx4e.\u{FFFD}ab"),
        (&b"xn--ngbrx4e.0ab."[..], "xn--ngbrx4e.\u{FFFD}ab."),
        (&b"a.xn--ngbrx4e.0ab"[..], "a.xn--ngbrx4e.\u{FFFD}ab"),
        // Last-character CheckBidi failure in LTR ASCII label (trailing hyphen).
        (&b"xn--ngbrx4e.a-"[..], "xn--ngbrx4e.a\u{FFFD}"),
        // Middle-character CheckBidi failure in LTR ASCII label (whitespace).
        (&b"xn--ngbrx4e.a b"[..], "xn--ngbrx4e.a\u{FFFD}b"),
    ] {
        let (ui, res) =
            uts.to_user_interface(input, AsciiDenyList::EMPTY, Hyphens::Allow, |_, _, _| false);
        assert!(res.is_err(), "expected error for {:?}", input);
        assert_eq!(ui, expected, "unexpected output for {:?}", input);
    }
}

/// The Punycode encode length limit applies to ToASCII but not to ToUnicode,
/// which never Punycode-encodes. https://github.com/whatwg/url/issues/824
#[test]
fn test_punycode_encode_limit_not_applied_by_to_unicode() {
    let config = idna::uts46::Uts46::new();
    let to_ascii = |s: &str| {
        config
            .to_ascii(
                s.as_bytes(),
                AsciiDenyList::URL,
                Hyphens::Allow,
                DnsLength::Ignore,
            )
            .map(|s| s.into_owned())
    };
    let to_unicode = |s: &str| {
        let (out, result) = config.to_unicode(s.as_bytes(), AsciiDenyList::URL, Hyphens::Allow);
        (out.into_owned(), result)
    };

    let at_limit: String = "ü".repeat(1000);
    let over_limit: String = "ü".repeat(1001);
    let ace_at_limit = format!("xn--{}", idna::punycode::encode_str(&at_limit).unwrap());
    let ace_over_limit = format!("xn--{}", idna::punycode::encode_str(&over_limit).unwrap());

    // ToASCII is limited.
    assert_eq!(to_ascii(&at_limit).unwrap(), ace_at_limit);
    assert!(to_ascii(&over_limit).is_err());
    assert!(to_ascii(&format!("a.{over_limit}.com")).is_err());
    assert!(to_ascii(&ace_over_limit).is_err());

    // ToUnicode is not limited, including for decoded Punycode labels.
    for (input, expected) in [
        (at_limit.clone(), at_limit.clone()),
        (over_limit.clone(), over_limit.clone()),
        (format!("a.{over_limit}.com"), format!("a.{over_limit}.com")),
        (ace_at_limit.clone(), at_limit.clone()),
        (ace_over_limit.clone(), over_limit.clone()),
    ] {
        let (out, result) = to_unicode(&input);
        assert!(result.is_ok());
        assert_eq!(out, expected);
    }
    let (out, result) = idna::domain_to_unicode(&over_limit);
    assert!(result.is_ok());
    assert_eq!(out, over_limit);
    #[allow(deprecated)]
    {
        let (out, result) = idna::Config::default().to_unicode(&ace_over_limit);
        assert!(result.is_ok());
        assert_eq!(out, over_limit);
    }

    // The decode limit is retained in both directions.
    let decode_over_limit = format!("xn--{}", "a".repeat(2001));
    assert!(to_unicode(&decode_over_limit).1.is_err());
    assert!(to_ascii(&decode_over_limit).is_err());
}
