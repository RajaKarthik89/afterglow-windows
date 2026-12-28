fn main() {
    #[cfg(windows)]
    {
        if std::path::Path::new("assets/Afterglow.ico").exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/Afterglow.ico");
            res.set("ProductName", "Afterglow");
            res.set("FileDescription", "Afterglow — Lyric Studio & Music Visualizer");
            res.set("OriginalFilename", "Afterglow.exe");
            res.set("LegalCopyright", "MIT License");
            if let Err(err) = res.compile() {
                println!("cargo:warning=winres skipped: {err}");
            }
        }
    }
    println!("cargo:rerun-if-changed=assets/Afterglow.ico");
    println!("cargo:rerun-if-changed=shaders/afterglow.wgsl");
}
