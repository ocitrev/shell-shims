fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();

        // Get version from Cargo.toml
        let version = env!("CARGO_PKG_VERSION");

        res.set("CompanyName", "Eric Bouchard")
            .set("FileDescription", "sh shim")
            .set("FileVersion", version)
            .set("InternalName", "sh")
            .set("LegalCopyright", "Copyright © 2026")
            .set("OriginalFilename", "sh.exe")
            .set("ProductName", "Shell Shims")
            .set("ProductVersion", version);

        res.compile().unwrap();
    }
}
