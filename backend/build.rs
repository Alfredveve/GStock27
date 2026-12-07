// Recompile quand migrations/ change (sqlx::migrate! embarque les fichiers à la compilation).
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
