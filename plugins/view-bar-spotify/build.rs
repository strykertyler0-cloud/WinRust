// O manifesto libera janelas filhas transparentes (o mouse do fundo 3D) e a escala certa em cada monitor.
fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_required().unwrap();
}
