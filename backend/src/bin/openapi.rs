//! Affiche la spécification OpenAPI : `cargo run --bin openapi > openapi.json`.

fn main() -> Result<(), serde_json::Error> {
    println!(
        "{}",
        gstock27_backend::openapi::document().to_pretty_json()?
    );
    Ok(())
}
