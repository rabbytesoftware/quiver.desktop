fn main() {
    println!("cargo:rerun-if-changed=windows/platform.rc");
    println!("cargo:rerun-if-changed=windows/platform.manifest.xml");
    #[cfg(windows)]
    {
        let embedded =
            embed_resource::compile_for_everything("windows/platform.rc", embed_resource::NONE);
        if let Err(error) = embedded.manifest_required() {
            println!("cargo:warning=embedding the Windows manifest failed: {error}");
            std::process::exit(1);
        }
    }
}
