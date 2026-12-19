fn main() {
    println!("cargo:rerun-if-changed=app-icon.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    embed_resource::compile_for_everything("app-icon.rc", embed_resource::NONE)
        .manifest_required()
        .expect("compile the TinyASR icon");
}
