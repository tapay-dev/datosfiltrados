// Recompila cuando cambia una migración: sqlx::migrate!() las incrusta en el binario.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
