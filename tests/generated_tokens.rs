// Compile the generator here so a normal cargo test checks the committed output.
#[allow(dead_code)]
#[path = "../examples/gen_tokens.rs"]
mod generator;

#[test]
fn tokens_match_published_themes() {
    let root = std::path::Path::new(generator::THEMES);
    if !root.exists() {
        // The standalone public mirror ships only the generated constants.
        return;
    }
    let expected = generator::generate(
        &root.join("kit/tokens/tokens.json"),
        &root.join("data/products"),
        &root.join("data/app-palettes.json"),
    );
    assert!(
        include_str!("../src/tokens.rs").replace("\r\n", "\n") == expected,
        "stale src/tokens.rs, run cargo run --example gen_tokens"
    );
}
