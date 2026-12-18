//! **依存を上げても、鍵・署名・封の形が変わらない**（0.1.76・ed25519-dalek 2 → 3、x25519-dalek 2 → 3）。
//!
//! 下の値は、上げる前の版（ed25519-dalek 2.2・x25519-dalek 2.0）で同じ手順から取ったもの。
//! ここが落ちたら、前の版の割符と身元・署名・封が合わなくなる。値を書き換えて通さない。

use warifu_core::Seed;

const 前の公開鍵: &str = "KTHQMAAADJJQVTCWXUAI7U7X4KMOX4SUA52OUUDCSUMS4RECAYKA";
const 前の署名: &str = "4506fe70da72bd5840c0196f6cde96d971c4dd90eaf93ef093e3f480a3388f5009a5ab0b02257b3c65c966647301861fdcc74c632764c9bfd94c4ae3e2e90904";
const 前の封: &str = "575246530177a96510cc5c1a7662f59f73504cc6699d931c504aac0fa92c402c16aac7e13d729c22c8c17dbb8057d0cf0d018071b2fd10d773a122d2ff16870fe0a455f4a52339704b1c66a11cee7bca";

fn 戻す(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("16 進"))
        .collect()
}

fn 機械() -> warifu_core::Device {
    Seed::from_bytes([7u8; 32]).profile("Personal").device("PC")
}

#[test]
fn 同じシードから_前の版と同じ公開鍵と署名が出る() {
    let d = 機械();
    assert_eq!(d.public_key().to_string(), 前の公開鍵);
    let 署名: Vec<u8> = d.sign(b"warifu-kat").to_bytes().to_vec();
    assert_eq!(署名, 戻す(前の署名));
}

#[test]
fn 前の版で封をしたものを_いまの版で開ける() {
    let 封 = warifu_seal::Sealed::from_bytes(&戻す(前の封)).expect("封の形");
    let 中身 = warifu_seal::open(&機械(), &封).expect("開ける");
    assert_eq!(中身, "前の版の封".as_bytes());
}
