#[path = "../src/keccak.rs"]
mod keccak;
#[path = "../src/checksum.rs"]
mod checksum;

use checksum::{checksum_address, normalize_address};

#[test]
fn eip55_vectors() {
    let cases = [
        (
            "0x52908400098527886e0f7030069857d2e4169ee7",
            "0x52908400098527886E0F7030069857D2E4169EE7",
        ),
        (
            "0x8617e340b3d01fa5f11f306f4090fd50e238070d",
            "0x8617E340B3D01FA5F11F306F4090FD50E238070D",
        ),
        (
            "0xde709f2102306220921060314715629080e2fb77",
            "0xde709f2102306220921060314715629080e2fb77",
        ),
        (
            "0x27b1fdb04752bbc536007a920d24acb045561c26",
            "0x27b1fdb04752bbc536007a920d24acb045561c26",
        ),
        (
            "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed",
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        ),
        (
            "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        ),
        (
            "0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb",
            "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        ),
        (
            "0xd1220a0cf47c7b9be7a2e6ba89f429762e7b9adb",
            "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(checksum_address(input).unwrap(), expected);
    }
}

#[test]
fn accepts_missing_prefix_and_mixed_case() {
    let input = "FB6916095CA1DF60BB79CE92CE3EA74C37C5D359";
    assert_eq!(
        checksum_address(input).unwrap(),
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
    );
}

#[test]
fn normalizes_to_lowercase_without_prefix() {
    assert_eq!(
        normalize_address("0xFB6916095CA1DF60BB79CE92CE3EA74C37C5D359").unwrap(),
        "fb6916095ca1df60bb79ce92ce3ea74c37c5d359"
    );
}

#[test]
fn keccak_empty_input_vector() {
    let digest = keccak::keccak256(b"");
    assert_eq!(
        to_hex(&digest),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn rejects_short_address() {
    assert!(checksum_address("0x1234").is_err());
}

#[test]
fn rejects_non_hex_character() {
    assert!(checksum_address("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d35z").is_err());
}

fn to_hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}
