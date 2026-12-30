use std::path::PathBuf;

pub fn binary() -> PathBuf {
    // scripts/test-on-windows.sh copies the tests to deps on a different host.
    #[cfg(windows)]
    {
        let test = std::env::current_exe().expect("a path to this test");
        let dir = test.parent().expect("a test directory");
        if dir.ends_with("deps") {
            return dir.with_file_name("onion-gen.exe");
        }
    }

    PathBuf::from(env!("CARGO_BIN_EXE_onion-gen"))
}
