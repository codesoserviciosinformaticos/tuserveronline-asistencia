fn main() {
    #[cfg(windows)]
    {
        use std::io::Write;
        // Versión propia de TuServerOnline: año.mes.día[.compilación].
        let version = include_str!("../../tso/version.txt").trim();
        let mut n = [0u64; 4];
        for (i, p) in version.split('.').enumerate() {
            n[i] = p.parse::<u16>().expect("tso/version.txt no es válido").into();
        }
        let number = n[0] << 48 | n[1] << 32 | n[2] << 16 | n[3];
        let mut res = winres::WindowsResource::new();
        res.set("FileVersion", version)
            .set("ProductVersion", version)
            .set_version_info(winres::VersionInfo::FILEVERSION, number)
            .set_version_info(winres::VersionInfo::PRODUCTVERSION, number);
        res.set_icon("../../res/icon.ico")
            .set_language(winapi::um::winnt::MAKELANGID(
                winapi::um::winnt::LANG_ENGLISH,
                winapi::um::winnt::SUBLANG_ENGLISH_US,
            ))
            .set_manifest_file("../../res/manifest.xml");
        match res.compile() {
            Err(e) => {
                write!(std::io::stderr(), "{}", e).unwrap();
                std::process::exit(1);
            }
            Ok(_) => {}
        }
    }
}
